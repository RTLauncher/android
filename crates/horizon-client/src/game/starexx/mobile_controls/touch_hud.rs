// game-module-cfg: target_os = "android"
//! Input dispatcher and state sync for the Touch HUD controls.
//! Visual rendering runs natively in Android (`ControlsOverlayView.java`) using the system font,
//! preventing double-drawn controls during editing and matching `ControlEditorActivity` 1:1.
use horizon_client::gamepad::{Button as PadButton, PadState};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};
use winit::event::TouchPhase;

const RELOAD_INTERVAL: Duration = Duration::from_millis(350);
const DEFAULT_BG_ARGB: u32 = 0x9900_0000;
const DEFAULT_STROKE_ARGB: u32 = 0xFFFF_FFFF;
/// Hard-push threshold beyond the joystick edge (`raw_y > 1.65`) to engage forward lock.
const FORWARD_LOCK_PUSH: f32 = 1.65;

#[derive(Clone, Debug)]
pub(super) enum ControlEvent {
    Key(String, bool),
    ToggleMouse,
    ToggleGui,
    ToggleKeyboard,
}

#[derive(Clone, Debug)]
struct HudBtn {
    name: String,
    cx: f32,
    cy: f32,
    /// Width in Android dp.
    w: f32,
    /// Height in Android dp.
    h: f32,
    map: [String; 4],
    bg_argb: u32,
    stroke_argb: u32,
    stroke_width: i32,
    corner_radius: i32,
    opacity: i32,
    in_game: bool,
    in_menus: bool,
    toggleable: bool,
    mouse_pass_thru: bool,
    swipeable: bool,
    /// Allows holding this button and dragging the same finger to aim/look around.
    aim: bool,
    image: String,
}

impl HudBtn {
    fn has_special_gui(&self) -> bool {
        self.map
            .iter()
            .any(|m| matches!(m.as_str(), "SPECIAL_GUI" | "GUI"))
    }
}

#[derive(Clone, Debug)]
struct HudStick {
    cx: f32,
    cy: f32,
    /// Width in Android dp.
    w: f32,
    /// Height in Android dp.
    h: f32,
    bg_argb: u32,
    stroke_argb: u32,
    stroke_width: i32,
    opacity: i32,
    in_game: bool,
    in_menus: bool,
    forward_lock: bool,
    absolute_tracking: bool,
    floating: bool,
    image: String,
}

pub(super) struct TouchHud {
    buttons: Vec<HudBtn>,
    sticks: Vec<HudStick>,
    loaded: bool,
    active_file: String,
    active_mtime: Option<SystemTime>,
    json_mtime: Option<SystemTime>,
    last_check: Option<Instant>,
    /// Ref-counted active raw/mouse tokens held by buttons.
    key_counts: HashMap<String, usize>,
    /// Held finger -> button index (for direct non-swipeable buttons).
    finger_btn: HashMap<u64, usize>,
    /// Held finger -> active swipeable button index.
    swipe_finger: HashMap<u64, Option<usize>>,
    /// Per-button toggle latch state.
    toggles: Vec<bool>,
    /// Active joystick state: `(finger_id, stick_idx, anchor_gui, raw_xy_up_positive)`.
    stick_state: Option<(u64, usize, [f32; 2], [f32; 2])>,
    /// Forward-lock latch triggered by a hard upward push on a `forward_lock` joystick.
    forward_locked: bool,
    /// Camera look drag finger in world space: `(finger_id, last_norm_xy)`.
    look_finger: Option<(u64, [f32; 2])>,
    /// Active fingers held on `aim: true` buttons: `finger_id -> last_norm_xy`.
    aim_fingers: HashMap<u64, [f32; 2]>,
    /// Pass-thru fingers so release cleans up button keys without blocking menu/look release.
    pass_thru_fingers: HashSet<u64>,
    /// Cached signature of last state pushed to Android `ControlsOverlayView`.
    last_overlay_sig: String,
    overlay_dirty: bool,
}

impl Default for TouchHud {
    fn default() -> Self {
        Self {
            buttons: Vec::new(),
            sticks: Vec::new(),
            loaded: false,
            active_file: String::new(),
            active_mtime: None,
            json_mtime: None,
            last_check: None,
            key_counts: HashMap::new(),
            finger_btn: HashMap::new(),
            swipe_finger: HashMap::new(),
            toggles: Vec::new(),
            stick_state: None,
            forward_locked: false,
            look_finger: None,
            aim_fingers: HashMap::new(),
            pass_thru_fingers: HashSet::new(),
            last_overlay_sig: String::new(),
            overlay_dirty: true,
        }
    }
}

impl TouchHud {
    pub(super) fn held_tokens(&self) -> impl Iterator<Item = &str> {
        self.key_counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(tok, _)| tok.as_str())
    }

    /// Analog joystick state matching `GoyDevv/Horizon-Android` (`touch.rs:1325-1347`):
    /// smooth unit-circle `state.left` with auto-sprint (`Button::LeftStick`) strictly when
    /// pushed past the joystick radius (`raw_y > 1.0`) or while forward-locked.
    pub(super) fn pad_state(&self, auto_sprint: bool) -> PadState {
        let mut state = PadState::default();
        if let Some((_, idx, _, raw)) = self.stick_state {
            let allow_lock = self.sticks.get(idx).is_some_and(|s| s.forward_lock);
            let mag = raw[0].hypot(raw[1]);
            if allow_lock && self.forward_locked && raw[1] >= -0.35 {
                state.left = [0.0, 1.0];
                if auto_sprint {
                    state.set(PadButton::LeftStick, true);
                }
            } else if mag >= 0.06 {
                let sprint = raw[1] > 1.0;
                let len = mag.max(1.0);
                state.left = [raw[0] / len, raw[1] / len];
                if auto_sprint && sprint {
                    state.set(PadButton::LeftStick, true);
                }
            }
        } else if self.forward_locked {
            state.left = [0.0, 1.0];
            if auto_sprint {
                state.set(PadButton::LeftStick, true);
            }
        }
        state
    }

    pub(super) fn ensure_loaded(&mut self) {
        if !self.loaded {
            self.force_reload();
        }
    }

    pub(super) fn poll_reload(&mut self) {
        let now = Instant::now();
        if self.loaded
            && self
                .last_check
                .is_some_and(|t| now.duration_since(t) < RELOAD_INTERVAL)
        {
            return;
        }
        self.last_check = Some(now);
        let dir = controls_dir();
        let active_path = dir.join("active.txt");
        let active_mtime = file_mtime(&active_path);
        let wanted = read_active_name(&dir);
        let json_path = dir.join(&wanted);
        let json_mtime = file_mtime(&json_path);
        if !self.loaded
            || wanted != self.active_file
            || active_mtime != self.active_mtime
            || json_mtime != self.json_mtime
        {
            self.force_reload();
        }
    }

    pub(super) fn force_reload(&mut self) {
        let dir = controls_dir();
        let _ = fs::create_dir_all(&dir);
        let mut active = read_active_name(&dir);
        let mut path = dir.join(&active);
        if !path.is_file() {
            if let Some(first) = first_json_in(&dir) {
                active = first;
                path = dir.join(&active);
                let _ = fs::write(dir.join("active.txt"), active.as_bytes());
            } else {
                let (btns, sticks) = seed_defaults();
                let json = encode_compact_json(&btns, &sticks);
                active = "default.json".to_owned();
                path = dir.join(&active);
                let _ = fs::write(&path, json.as_bytes());
                let _ = fs::write(dir.join("active.txt"), active.as_bytes());
                self.buttons = btns;
                self.sticks = sticks;
                self.reset_runtime_state();
                self.active_file = active;
                self.active_mtime = file_mtime(&dir.join("active.txt"));
                self.json_mtime = file_mtime(&path);
                self.loaded = true;
                self.overlay_dirty = true;
                self.last_check = Some(Instant::now());
                return;
            }
        }
        match fs::read_to_string(&path).ok().and_then(|s| parse_json(&s)) {
            Some((btns, sticks)) => {
                self.buttons = btns;
                self.sticks = sticks;
            }
            None if !self.loaded => {
                let (btns, sticks) = seed_defaults();
                self.buttons = btns;
                self.sticks = sticks;
            }
            None => {}
        }
        self.reset_runtime_state();
        self.active_file = active;
        self.active_mtime = file_mtime(&dir.join("active.txt"));
        self.json_mtime = file_mtime(&path);
        self.loaded = true;
        self.overlay_dirty = true;
        self.last_check = Some(Instant::now());
    }

    fn reset_runtime_state(&mut self) {
        self.toggles = vec![false; self.buttons.len()];
        self.finger_btn.clear();
        self.swipe_finger.clear();
        self.pass_thru_fingers.clear();
        self.aim_fingers.clear();
        self.stick_state = None;
        self.forward_locked = false;
        self.look_finger = None;
        self.key_counts.clear();
        self.overlay_dirty = true;
    }

    pub(super) fn release_all(&mut self, clear_toggles: bool) -> Vec<ControlEvent> {
        let mut events = Vec::new();
        let held_btns: Vec<usize> = self.finger_btn.drain().map(|(_, i)| i).collect();
        for idx in held_btns {
            if let Some(btn) = self.buttons.get(idx).cloned()
                && !btn.toggleable
            {
                self.emit_button_release(&btn, &mut events);
            }
        }
        let swiped: Vec<Option<usize>> = self.swipe_finger.drain().map(|(_, i)| i).collect();
        for idx in swiped.into_iter().flatten() {
            if let Some(btn) = self.buttons.get(idx).cloned()
                && !btn.toggleable
            {
                self.emit_button_release(&btn, &mut events);
            }
        }
        self.pass_thru_fingers.clear();
        self.aim_fingers.clear();
        self.stick_state = None;
        self.look_finger = None;
        if clear_toggles {
            self.forward_locked = false;
            for idx in 0..self.toggles.len() {
                if self.toggles[idx] {
                    self.toggles[idx] = false;
                    if let Some(btn) = self.buttons.get(idx).cloned() {
                        self.emit_button_release(&btn, &mut events);
                    }
                }
            }
        }
        self.overlay_dirty = true;
        events
    }

    /// Push the current overlay visual state to Android `ControlsOverlayView` only when changed.
    pub(super) fn sync_overlay(
        &mut self,
        visible: bool,
        in_menu: bool,
        hide_gui: bool,
        global_opacity: f32,
        gui_size: [f32; 2],
        dp_to_gui: f32,
    ) {
        let mut active_indices = Vec::new();
        for i in 0..self.buttons.len() {
            if self.is_btn_active(i) {
                active_indices.push(i.to_string());
            }
        }
        let active_btns = active_indices.join(",");
        let vw = gui_size[0].max(1.0);
        let vh = gui_size[1].max(1.0);
        let (stick_idx, ax, ay, kx, ky) = match self.stick_state {
            Some((_, idx, anchor, raw)) => {
                let rad = self
                    .sticks
                    .get(idx)
                    .map_or(75.0, |s| s.w.min(s.h) * 0.5)
                    * dp_to_gui.max(0.5);
                let [rx, ry] = clamp_unit(raw);
                // Convert `ry` (up-positive) back to screen-Y-down for drawing.
                (
                    idx as i32,
                    (anchor[0] / vw).clamp(0.0, 1.0),
                    (anchor[1] / vh).clamp(0.0, 1.0),
                    ((anchor[0] + rx * rad * 0.72) / vw).clamp(0.0, 1.0),
                    ((anchor[1] - ry * rad * 0.72) / vh).clamp(0.0, 1.0),
                )
            }
            None => (-1, 0.0, 0.0, 0.0, 0.0),
        };
        let op = global_opacity.clamp(0.0, 1.0);
        let sig = format!(
            "{visible}|{in_menu}|{hide_gui}|{op:.2}|{active_btns}|{stick_idx}|{ax:.3}|{ay:.3}|{kx:.3}|{ky:.3}|{}|{}",
            self.forward_locked, self.active_file
        );
        if !self.overlay_dirty && sig == self.last_overlay_sig {
            return;
        }
        self.last_overlay_sig = sig;
        self.overlay_dirty = false;
        crate::android::update_controls_overlay(
            visible,
            in_menu,
            hide_gui,
            op,
            &active_btns,
            stick_idx,
            ax,
            ay,
            kx,
            ky,
            self.forward_locked,
        );
    }

    /// Returns `(consumed, emitted_events, triggered_haptic, aim_delta_norm)`.
    /// When `consumed` is `false` on `Started`, the touch may fall through to hotbar / look / menu UI.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn handle_touch(
        &mut self,
        finger: u64,
        phase: TouchPhase,
        gui_pos: [f32; 2],
        norm_pos: [f32; 2],
        gui_size: [f32; 2],
        dp_to_gui: f32,
        in_menu: bool,
        hide_gui: bool,
        allow_floating: bool,
    ) -> (bool, Vec<ControlEvent>, bool, Option<[f32; 2]>) {
        let mut events = Vec::new();
        let scale = dp_to_gui.max(0.5);
        match phase {
            TouchPhase::Started => {
                if let Some(idx) = self.hit_btn(gui_pos, gui_size, scale, in_menu, hide_gui) {
                    let btn = self.buttons[idx].clone();
                    let pass_thru = btn.mouse_pass_thru;
                    if btn.aim && !in_menu {
                        self.aim_fingers.insert(finger, norm_pos);
                    }
                    if btn.toggleable {
                        let on = self.toggles.get(idx).copied().unwrap_or(false);
                        let next = !on;
                        if let Some(slot) = self.toggles.get_mut(idx) {
                            *slot = next;
                        }
                        if next {
                            self.emit_button_press(&btn, &mut events);
                        } else {
                            self.emit_button_release(&btn, &mut events);
                        }
                        if !pass_thru {
                            self.finger_btn.insert(finger, idx);
                        }
                    } else if btn.swipeable {
                        self.swipe_finger.insert(finger, Some(idx));
                        self.emit_button_press(&btn, &mut events);
                    } else {
                        self.finger_btn.insert(finger, idx);
                        self.emit_button_press(&btn, &mut events);
                    }
                    self.overlay_dirty = true;
                    if pass_thru {
                        self.pass_thru_fingers.insert(finger);
                        return (false, events, true, None);
                    }
                    return (true, events, true, None);
                }
                if !hide_gui
                    && self.stick_state.is_none()
                    && let Some(si) = self.hit_fixed_stick(gui_pos, gui_size, scale, in_menu)
                {
                    let stick = self.sticks[si].clone();
                    let anchor = if stick.absolute_tracking {
                        gui_pos
                    } else {
                        [stick.cx * gui_size[0], stick.cy * gui_size[1]]
                    };
                    let rad = (stick.w.min(stick.h) * 0.5) * scale;
                    // Up-positive vector matching `GoyDevv/Horizon-Android` `touch.rs:1327-1330`.
                    let raw = if rad > 1.0 {
                        [(gui_pos[0] - anchor[0]) / rad, (anchor[1] - gui_pos[1]) / rad]
                    } else {
                        [0.0, 0.0]
                    };
                    if stick.forward_lock && raw[1] < -0.35 {
                        self.forward_locked = false;
                    }
                    self.stick_state = Some((finger, si, anchor, raw));
                    self.overlay_dirty = true;
                    return (true, events, true, None);
                }
                // Floating joystick: dragging anywhere on the left half spawns it under the finger.
                if allow_floating
                    && !hide_gui
                    && self.stick_state.is_none()
                    && gui_pos[0] <= gui_size[0] * 0.5
                    && let Some(si) = self.find_floating_stick(in_menu)
                {
                    self.forward_locked = false;
                    self.stick_state = Some((finger, si, gui_pos, [0.0, 0.0]));
                    self.overlay_dirty = true;
                    return (true, events, false, None);
                }
                (false, events, false, None)
            }
            TouchPhase::Moved => {
                if let Some((sf, si, anchor, _)) = self.stick_state
                    && sf == finger
                {
                    let stick = self.sticks[si].clone();
                    let rad = (stick.w.min(stick.h) * 0.5) * scale;
                    let raw = if rad > 1.0 {
                        [(gui_pos[0] - anchor[0]) / rad, (anchor[1] - gui_pos[1]) / rad]
                    } else {
                        [0.0, 0.0]
                    };
                    if stick.forward_lock {
                        if raw[1] > FORWARD_LOCK_PUSH && raw[0].abs() < 0.75 {
                            self.forward_locked = true;
                        } else if raw[1] < -0.35 {
                            self.forward_locked = false;
                        }
                    }
                    self.stick_state = Some((sf, si, anchor, raw));
                    self.overlay_dirty = true;
                    return (true, events, false, None);
                }
                let aim_delta = if let Some(prev) = self.aim_fingers.get_mut(&finger) {
                    let d = [norm_pos[0] - prev[0], norm_pos[1] - prev[1]];
                    *prev = norm_pos;
                    Some(d)
                } else {
                    None
                };
                if let Some(prev_opt) = self.swipe_finger.get(&finger).copied() {
                    let next_opt = self
                        .hit_btn(gui_pos, gui_size, scale, in_menu, hide_gui)
                        .filter(|&i| self.buttons[i].swipeable);
                    if prev_opt != next_opt {
                        if let Some(pi) = prev_opt {
                            let prev_btn = self.buttons[pi].clone();
                            if !prev_btn.toggleable {
                                self.emit_button_release(&prev_btn, &mut events);
                            }
                        }
                        if let Some(ni) = next_opt {
                            let next_btn = self.buttons[ni].clone();
                            if !next_btn.toggleable {
                                self.emit_button_press(&next_btn, &mut events);
                            }
                        }
                        self.swipe_finger.insert(finger, next_opt);
                        self.overlay_dirty = true;
                    }
                    return (true, events, false, aim_delta);
                }
                if self.finger_btn.contains_key(&finger) {
                    let pass_thru = self.pass_thru_fingers.contains(&finger);
                    return (!pass_thru, events, false, aim_delta);
                }
                (false, events, false, aim_delta)
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                let pass_thru = self.pass_thru_fingers.remove(&finger);
                self.aim_fingers.remove(&finger);
                if let Some((sf, _, _, _)) = self.stick_state
                    && sf == finger
                {
                    self.stick_state = None;
                    if phase == TouchPhase::Cancelled {
                        self.forward_locked = false;
                    }
                    self.overlay_dirty = true;
                    return (true, events, false, None);
                }
                if let Some(prev_opt) = self.swipe_finger.remove(&finger) {
                    if let Some(pi) = prev_opt {
                        let btn = self.buttons[pi].clone();
                        if !btn.toggleable {
                            self.emit_button_release(&btn, &mut events);
                        }
                    }
                    self.overlay_dirty = true;
                    return (!pass_thru, events, false, None);
                }
                if let Some(idx) = self.finger_btn.remove(&finger) {
                    let btn = self.buttons[idx].clone();
                    if !btn.toggleable {
                        self.emit_button_release(&btn, &mut events);
                    }
                    self.overlay_dirty = true;
                    return (!pass_thru, events, false, None);
                }
                (false, events, false, None)
            }
        }
    }

    pub(super) fn start_look(&mut self, finger: u64, norm_pos: [f32; 2]) {
        if self.look_finger.is_none() {
            self.look_finger = Some((finger, norm_pos));
        }
    }

    pub(super) fn move_look(&mut self, finger: u64, norm_pos: [f32; 2]) -> Option<[f32; 2]> {
        let (lf, last) = self.look_finger.as_mut()?;
        if *lf != finger {
            return None;
        }
        let delta = [norm_pos[0] - last[0], norm_pos[1] - last[1]];
        *last = norm_pos;
        Some(delta)
    }

    pub(super) fn end_look(&mut self, finger: u64) -> bool {
        if self.look_finger.is_some_and(|(lf, _)| lf == finger) {
            self.look_finger = None;
            true
        } else {
            false
        }
    }

    fn hit_btn(
        &self,
        gui_pos: [f32; 2],
        gui_size: [f32; 2],
        dp_to_gui: f32,
        in_menu: bool,
        hide_gui: bool,
    ) -> Option<usize> {
        let [vw, vh] = gui_size;
        for (i, b) in self.buttons.iter().enumerate().rev() {
            if !visible_in(b.in_game, b.in_menus, in_menu) {
                continue;
            }
            if hide_gui && !b.has_special_gui() {
                continue;
            }
            let pw = b.w * dp_to_gui;
            let ph = b.h * dp_to_gui;
            let cx = b.cx * vw;
            let cy = b.cy * vh;
            if (cx - pw * 0.5..=cx + pw * 0.5).contains(&gui_pos[0])
                && (cy - ph * 0.5..=cy + ph * 0.5).contains(&gui_pos[1])
            {
                return Some(i);
            }
        }
        None
    }

    fn hit_fixed_stick(
        &self,
        gui_pos: [f32; 2],
        gui_size: [f32; 2],
        dp_to_gui: f32,
        in_menu: bool,
    ) -> Option<usize> {
        let [vw, vh] = gui_size;
        for (i, j) in self.sticks.iter().enumerate().rev() {
            if j.floating || !visible_in(j.in_game, j.in_menus, in_menu) {
                continue;
            }
            let pw = j.w * dp_to_gui;
            let ph = j.h * dp_to_gui;
            let cx = j.cx * vw;
            let cy = j.cy * vh;
            if (cx - pw * 0.5..=cx + pw * 0.5).contains(&gui_pos[0])
                && (cy - ph * 0.5..=cy + ph * 0.5).contains(&gui_pos[1])
            {
                return Some(i);
            }
        }
        None
    }

    fn find_floating_stick(&self, in_menu: bool) -> Option<usize> {
        self.sticks
            .iter()
            .enumerate()
            .rev()
            .find(|(_, j)| j.floating && visible_in(j.in_game, j.in_menus, in_menu))
            .map(|(i, _)| i)
    }

    fn is_btn_active(&self, idx: usize) -> bool {
        self.toggles.get(idx).copied().unwrap_or(false)
            || self.finger_btn.values().any(|&i| i == idx)
            || self.swipe_finger.values().any(|&o| o == Some(idx))
    }

    fn emit_button_press(&mut self, btn: &HudBtn, events: &mut Vec<ControlEvent>) {
        for raw in &btn.map {
            match map_editor_token(raw) {
                MappedToken::None => {}
                MappedToken::ToggleMouse => events.push(ControlEvent::ToggleMouse),
                MappedToken::ToggleGui => events.push(ControlEvent::ToggleGui),
                MappedToken::ToggleKeyboard => events.push(ControlEvent::ToggleKeyboard),
                MappedToken::Input(tok) => {
                    let count = self.key_counts.entry(tok.to_owned()).or_insert(0);
                    *count += 1;
                    if *count == 1 {
                        events.push(ControlEvent::Key(tok.to_owned(), true));
                    }
                }
            }
        }
    }

    fn emit_button_release(&mut self, btn: &HudBtn, events: &mut Vec<ControlEvent>) {
        for raw in &btn.map {
            if let MappedToken::Input(tok) = map_editor_token(raw) {
                let release = if let Some(count) = self.key_counts.get_mut(tok) {
                    *count = count.saturating_sub(1);
                    *count == 0
                } else {
                    false
                };
                if release {
                    self.key_counts.remove(tok);
                    events.push(ControlEvent::Key(tok.to_owned(), false));
                }
            }
        }
    }
}

fn visible_in(in_game: bool, in_menus: bool, is_menu: bool) -> bool {
    if is_menu { in_menus } else { in_game }
}

fn clamp_unit([x, y]: [f32; 2]) -> [f32; 2] {
    let len = x.hypot(y);
    if len > 1.0 {
        [x / len, y / len]
    } else {
        [x, y]
    }
}

enum MappedToken<'a> {
    None,
    ToggleMouse,
    ToggleGui,
    ToggleKeyboard,
    Input(&'a str),
}

fn map_editor_token(raw: &str) -> MappedToken<'_> {
    let t = raw.trim();
    let norm = t.strip_prefix("KEY_").unwrap_or(t);
    match norm {
        "" | "UNKNOWN" => MappedToken::None,
        "SPECIAL_MOUSE" | "VIRTUAL_MOUSE" => MappedToken::ToggleMouse,
        "SPECIAL_GUI" | "GUI" => MappedToken::ToggleGui,
        "SPECIAL_KEYBOARD" | "KEYBOARD" => MappedToken::ToggleKeyboard,
        "MOUSE_LEFT" => MappedToken::Input("key.mouse.left"),
        "MOUSE_RIGHT" => MappedToken::Input("key.mouse.right"),
        "MOUSE_MIDDLE" => MappedToken::Input("key.mouse.middle"),
        "W" => MappedToken::Input("key.keyboard.w"),
        "A" => MappedToken::Input("key.keyboard.a"),
        "S" => MappedToken::Input("key.keyboard.s"),
        "D" => MappedToken::Input("key.keyboard.d"),
        "SPACE" => MappedToken::Input("key.keyboard.space"),
        "LEFT_SHIFT" | "SHIFT" => MappedToken::Input("key.keyboard.left.shift"),
        "RIGHT_SHIFT" => MappedToken::Input("key.keyboard.right.shift"),
        "LEFT_CONTROL" | "CTRL" => MappedToken::Input("key.keyboard.left.control"),
        "RIGHT_CONTROL" => MappedToken::Input("key.keyboard.right.control"),
        "LEFT_ALT" | "ALT" => MappedToken::Input("key.keyboard.left.alt"),
        "RIGHT_ALT" => MappedToken::Input("key.keyboard.right.alt"),
        "TAB" => MappedToken::Input("key.keyboard.tab"),
        "ESCAPE" | "ESC" => MappedToken::Input("key.keyboard.escape"),
        "ENTER" => MappedToken::Input("key.keyboard.enter"),
        "BACKSPACE" => MappedToken::Input("key.keyboard.backspace"),
        "Q" | "DROP" => MappedToken::Input("key.keyboard.q"),
        "E" | "INV" => MappedToken::Input("key.keyboard.e"),
        "R" => MappedToken::Input("key.keyboard.r"),
        "T" | "CHAT" => MappedToken::Input("key.keyboard.t"),
        "Y" => MappedToken::Input("key.keyboard.y"),
        "U" => MappedToken::Input("key.keyboard.u"),
        "I" => MappedToken::Input("key.keyboard.i"),
        "O" => MappedToken::Input("key.keyboard.o"),
        "P" => MappedToken::Input("key.keyboard.p"),
        "F" | "SWAP" => MappedToken::Input("key.keyboard.f"),
        "G" => MappedToken::Input("key.keyboard.g"),
        "H" => MappedToken::Input("key.keyboard.h"),
        "J" => MappedToken::Input("key.keyboard.j"),
        "K" => MappedToken::Input("key.keyboard.k"),
        "L" => MappedToken::Input("key.keyboard.l"),
        "Z" => MappedToken::Input("key.keyboard.z"),
        "X" => MappedToken::Input("key.keyboard.x"),
        "C" => MappedToken::Input("key.keyboard.c"),
        "V" => MappedToken::Input("key.keyboard.v"),
        "B" => MappedToken::Input("key.keyboard.b"),
        "N" => MappedToken::Input("key.keyboard.n"),
        "M" => MappedToken::Input("key.keyboard.m"),
        "0" => MappedToken::Input("key.keyboard.0"),
        "1" => MappedToken::Input("key.keyboard.1"),
        "2" => MappedToken::Input("key.keyboard.2"),
        "3" => MappedToken::Input("key.keyboard.3"),
        "4" => MappedToken::Input("key.keyboard.4"),
        "5" => MappedToken::Input("key.keyboard.5"),
        "6" => MappedToken::Input("key.keyboard.6"),
        "7" => MappedToken::Input("key.keyboard.7"),
        "8" => MappedToken::Input("key.keyboard.8"),
        "9" => MappedToken::Input("key.keyboard.9"),
        "F1" => MappedToken::Input("key.keyboard.f1"),
        "F2" => MappedToken::Input("key.keyboard.f2"),
        "F3" | "DEBUG" => MappedToken::Input("key.keyboard.f3"),
        "F4" => MappedToken::Input("key.keyboard.f4"),
        "F5" | "PERSPECTIVE" => MappedToken::Input("key.keyboard.f5"),
        "F6" => MappedToken::Input("key.keyboard.f6"),
        "F7" => MappedToken::Input("key.keyboard.f7"),
        "F8" => MappedToken::Input("key.keyboard.f8"),
        "F9" => MappedToken::Input("key.keyboard.f9"),
        "F10" => MappedToken::Input("key.keyboard.f10"),
        "F11" => MappedToken::Input("key.keyboard.f11"),
        "F12" => MappedToken::Input("key.keyboard.f12"),
        "SLASH" | "/" => MappedToken::Input("key.keyboard.slash"),
        "PERIOD" => MappedToken::Input("key.keyboard.period"),
        "COMMA" => MappedToken::Input("key.keyboard.comma"),
        "MINUS" => MappedToken::Input("key.keyboard.minus"),
        "EQUAL" => MappedToken::Input("key.keyboard.equal"),
        "GRAVE_ACCENT" => MappedToken::Input("key.keyboard.grave.accent"),
        "UP" => MappedToken::Input("key.keyboard.up"),
        "DOWN" => MappedToken::Input("key.keyboard.down"),
        "LEFT" => MappedToken::Input("key.keyboard.left"),
        "RIGHT" => MappedToken::Input("key.keyboard.right"),
        other if other.starts_with("key.") || other.starts_with("action:") => {
            MappedToken::Input(other)
        }
        _ => MappedToken::None,
    }
}

fn controls_dir() -> PathBuf {
    let home = horizon_client::logging::game_home();
    horizon_client::logging::controls_dir(&home)
}

fn read_active_name(dir: &Path) -> String {
    fs::read_to_string(dir.join("active.txt"))
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty() && !s.contains('/') && !s.contains('\\'))
        .map(|s| {
            if s.to_ascii_lowercase().ends_with(".json") {
                s
            } else {
                format!("{s}.json")
            }
        })
        .unwrap_or_else(|| "default.json".to_owned())
}

fn first_json_in(dir: &Path) -> Option<String> {
    let mut files: Vec<String> = fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let name = p.file_name()?.to_str()?;
            (p.is_file() && name.to_ascii_lowercase().ends_with(".json")).then(|| name.to_owned())
        })
        .collect();
    files.sort();
    files.into_iter().next()
}

fn file_mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

fn parse_hex_argb(raw: &str, fallback: u32) -> u32 {
    let s = raw.trim().trim_start_matches('#');
    match s.len() {
        6 => u32::from_str_radix(s, 16)
            .map(|rgb| 0xFF00_0000 | rgb)
            .unwrap_or(fallback),
        8 => u32::from_str_radix(s, 16).unwrap_or(fallback),
        _ => fallback,
    }
}

fn to_hex_argb(argb: u32) -> String {
    format!("#{argb:08X}")
}

fn parse_json(text: &str) -> Option<(Vec<HudBtn>, Vec<HudStick>)> {
    let root: Value = serde_json::from_str(text).ok()?;
    let mut buttons = Vec::new();
    if let Some(ba) = root.get("b").and_then(Value::as_array) {
        for o in ba {
            let mut map = [
                "UNKNOWN".to_owned(),
                "UNKNOWN".to_owned(),
                "UNKNOWN".to_owned(),
                "UNKNOWN".to_owned(),
            ];
            if let Some(ma) = o.get("m").and_then(Value::as_array) {
                for (k, v) in ma.iter().take(4).enumerate() {
                    if let Some(s) = v.as_str() {
                        map[k] = s.to_owned();
                    }
                }
            }
            let bg_argb = o
                .get("bg")
                .and_then(Value::as_str)
                .map_or(DEFAULT_BG_ARGB, |s| parse_hex_argb(s, DEFAULT_BG_ARGB));
            let stroke_argb = o
                .get("sc")
                .and_then(Value::as_str)
                .map_or(DEFAULT_STROKE_ARGB, |s| {
                    parse_hex_argb(s, DEFAULT_STROKE_ARGB)
                });
            buttons.push(HudBtn {
                name: o
                    .get("n")
                    .and_then(Value::as_str)
                    .unwrap_or("NEW")
                    .to_owned(),
                cx: o.get("x").and_then(Value::as_f64).unwrap_or(0.5) as f32,
                cy: o.get("y").and_then(Value::as_f64).unwrap_or(0.5) as f32,
                w: o.get("w").and_then(Value::as_f64).unwrap_or(64.0) as f32,
                h: o.get("h").and_then(Value::as_f64).unwrap_or(64.0) as f32,
                map,
                bg_argb,
                stroke_argb,
                stroke_width: o.get("sw").and_then(Value::as_i64).unwrap_or(0) as i32,
                corner_radius: o.get("cr").and_then(Value::as_i64).unwrap_or(0) as i32,
                opacity: o.get("op").and_then(Value::as_i64).unwrap_or(100) as i32,
                in_game: o.get("ig").and_then(Value::as_i64).unwrap_or(1) != 0,
                in_menus: o.get("im").and_then(Value::as_i64).unwrap_or(1) != 0,
                toggleable: o.get("tg").and_then(Value::as_i64).unwrap_or(0) != 0,
                mouse_pass_thru: o.get("mp").and_then(Value::as_i64).unwrap_or(0) != 0,
                swipeable: o.get("sp").and_then(Value::as_i64).unwrap_or(0) != 0,
                aim: o.get("am").and_then(Value::as_i64).unwrap_or(0) != 0,
                image: o
                    .get("img")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            });
        }
    }
    let mut sticks = Vec::new();
    if let Some(ja) = root.get("j").and_then(Value::as_array) {
        for o in ja {
            let bg_argb = o
                .get("bg")
                .and_then(Value::as_str)
                .map_or(DEFAULT_BG_ARGB, |s| parse_hex_argb(s, DEFAULT_BG_ARGB));
            let stroke_argb = o
                .get("sc")
                .and_then(Value::as_str)
                .map_or(DEFAULT_STROKE_ARGB, |s| {
                    parse_hex_argb(s, DEFAULT_STROKE_ARGB)
                });
            sticks.push(HudStick {
                cx: o.get("x").and_then(Value::as_f64).unwrap_or(0.2) as f32,
                cy: o.get("y").and_then(Value::as_f64).unwrap_or(0.72) as f32,
                w: o.get("w").and_then(Value::as_f64).unwrap_or(150.0) as f32,
                h: o.get("h").and_then(Value::as_f64).unwrap_or(150.0) as f32,
                bg_argb,
                stroke_argb,
                stroke_width: o.get("sw").and_then(Value::as_i64).unwrap_or(0) as i32,
                opacity: o.get("op").and_then(Value::as_i64).unwrap_or(100) as i32,
                in_game: o.get("ig").and_then(Value::as_i64).unwrap_or(1) != 0,
                in_menus: o.get("im").and_then(Value::as_i64).unwrap_or(1) != 0,
                forward_lock: o.get("fl").and_then(Value::as_i64).unwrap_or(0) != 0,
                absolute_tracking: o.get("at").and_then(Value::as_i64).unwrap_or(0) != 0,
                floating: o.get("ft").and_then(Value::as_i64).unwrap_or(0) != 0,
                image: o
                    .get("img")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            });
        }
    }
    Some((buttons, sticks))
}

fn encode_compact_json(buttons: &[HudBtn], sticks: &[HudStick]) -> String {
    let ba: Vec<Value> = buttons
        .iter()
        .map(|b| {
            let mut o = serde_json::Map::new();
            o.insert("n".into(), Value::from(b.name.as_str()));
            o.insert("x".into(), Value::from((b.cx * 1000.0).round() / 1000.0));
            o.insert("y".into(), Value::from((b.cy * 1000.0).round() / 1000.0));
            o.insert("w".into(), Value::from((b.w * 10.0).round() / 10.0));
            o.insert("h".into(), Value::from((b.h * 10.0).round() / 10.0));
            o.insert(
                "m".into(),
                Value::Array(b.map.iter().map(|s| Value::from(s.as_str())).collect()),
            );
            if !b.image.is_empty() {
                o.insert("img".into(), Value::from(b.image.as_str()));
            } else {
                o.insert("bg".into(), Value::from(to_hex_argb(b.bg_argb)));
                o.insert("sc".into(), Value::from(to_hex_argb(b.stroke_argb)));
                if b.stroke_width != 0 {
                    o.insert("sw".into(), Value::from(b.stroke_width));
                }
                if b.corner_radius != 0 {
                    o.insert("cr".into(), Value::from(b.corner_radius));
                }
            }
            if b.opacity != 100 {
                o.insert("op".into(), Value::from(b.opacity));
            }
            if !b.in_game {
                o.insert("ig".into(), Value::from(0));
            }
            if !b.in_menus {
                o.insert("im".into(), Value::from(0));
            }
            if b.toggleable {
                o.insert("tg".into(), Value::from(1));
            }
            if b.mouse_pass_thru {
                o.insert("mp".into(), Value::from(1));
            }
            if b.swipeable {
                o.insert("sp".into(), Value::from(1));
            }
            if b.aim {
                o.insert("am".into(), Value::from(1));
            }
            Value::Object(o)
        })
        .collect();
    let ja: Vec<Value> = sticks
        .iter()
        .map(|j| {
            let mut o = serde_json::Map::new();
            o.insert("x".into(), Value::from((j.cx * 1000.0).round() / 1000.0));
            o.insert("y".into(), Value::from((j.cy * 1000.0).round() / 1000.0));
            o.insert("w".into(), Value::from((j.w * 10.0).round() / 10.0));
            o.insert("h".into(), Value::from((j.h * 10.0).round() / 10.0));
            if !j.image.is_empty() {
                o.insert("img".into(), Value::from(j.image.as_str()));
            } else {
                o.insert("bg".into(), Value::from(to_hex_argb(j.bg_argb)));
                o.insert("sc".into(), Value::from(to_hex_argb(j.stroke_argb)));
                if j.stroke_width != 0 {
                    o.insert("sw".into(), Value::from(j.stroke_width));
                }
            }
            if j.opacity != 100 {
                o.insert("op".into(), Value::from(j.opacity));
            }
            if !j.in_game {
                o.insert("ig".into(), Value::from(0));
            }
            if !j.in_menus {
                o.insert("im".into(), Value::from(0));
            }
            if j.forward_lock {
                o.insert("fl".into(), Value::from(1));
            }
            if j.absolute_tracking {
                o.insert("at".into(), Value::from(1));
            }
            if j.floating {
                o.insert("ft".into(), Value::from(1));
            }
            Value::Object(o)
        })
        .collect();
    let mut root = serde_json::Map::new();
    root.insert("b".into(), Value::Array(ba));
    root.insert("j".into(), Value::Array(ja));
    Value::Object(root).to_string()
}

#[allow(clippy::too_many_arguments)]
fn preset_btn(
    name: &str,
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    key: &str,
    in_game: bool,
    in_menus: bool,
    toggleable: bool,
) -> HudBtn {
    HudBtn {
        name: name.to_owned(),
        cx,
        cy,
        w,
        h,
        map: [
            key.to_owned(),
            "UNKNOWN".to_owned(),
            "UNKNOWN".to_owned(),
            "UNKNOWN".to_owned(),
        ],
        bg_argb: DEFAULT_BG_ARGB,
        stroke_argb: DEFAULT_STROKE_ARGB,
        stroke_width: 0,
        corner_radius: 0,
        opacity: 100,
        in_game,
        in_menus,
        toggleable,
        mouse_pass_thru: false,
        swipeable: false,
        aim: false,
        image: String::new(),
    }
}

fn seed_defaults() -> (Vec<HudBtn>, Vec<HudStick>) {
    let buttons = vec![
        preset_btn("DEBUG", 0.067, 0.037, 90.0, 32.0, "F3", true, false, false),
        preset_btn("CHAT", 0.162, 0.037, 90.0, 32.0, "T", true, false, false),
        preset_btn("ESCAPE", 0.258, 0.037, 90.0, 32.0, "ESCAPE", true, false, false),
        preset_btn("TAB", 0.354, 0.037, 90.0, 32.0, "TAB", true, false, false),
        preset_btn("3RD", 0.067, 0.112, 90.0, 32.0, "F5", true, false, false),
        preset_btn("MOUSE", 0.95, 0.037, 90.0, 32.0, "SPECIAL_MOUSE", false, true, false),
        preset_btn("PRI", 0.055, 0.651, 50.0, 50.0, "MOUSE_LEFT", true, false, false),
        preset_btn("▲", 0.108, 0.651, 50.0, 50.0, "W", true, false, false),
        preset_btn("SEC", 0.161, 0.651, 50.0, 50.0, "MOUSE_RIGHT", true, false, false),
        preset_btn("◄", 0.055, 0.769, 50.0, 50.0, "A", true, false, false),
        preset_btn("◇", 0.108, 0.769, 50.0, 50.0, "LEFT_SHIFT", true, false, true),
        preset_btn("►", 0.161, 0.769, 50.0, 50.0, "D", true, false, false),
        preset_btn("GUI", 0.055, 0.887, 50.0, 50.0, "SPECIAL_GUI", true, false, false),
        preset_btn("▼", 0.108, 0.887, 50.0, 50.0, "S", true, false, false),
        preset_btn("INV", 0.161, 0.887, 50.0, 50.0, "E", true, false, false),
        preset_btn("⬛", 0.881, 0.74, 50.0, 50.0, "SPACE", true, false, false),
        preset_btn("BACK", 0.95, 0.112, 90.0, 32.0, "ESCAPE", false, true, false),
    ];
    (buttons, Vec::new())
}
