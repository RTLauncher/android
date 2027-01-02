// game-module-cfg: target_os = "android"
// Adapted from Horizon Android at fa548eb7abe91c194d3780e4580b9746323cd606 (MIT).
// Copyright (c) 2026 Ludovic Marie and the Horizon contributors.
// See THIRD_PARTY_NOTICES.md and LICENSE.
//! Extra desktop keys, a touch keyboard and menu scrolling on Android.
use super::input_trace::InputOrigin;
use super::*;
use horizon_client::{
    android_control_keyboard::Output,
    android_control_ui::{Action, Gesture},
    debug_keys::KeyAction,
};
use winit::event::{Touch, TouchPhase};
mod cursor_icon;
mod mobile_platform;
mod touch_hud;

#[derive(Default)]
pub(super) struct MobileControls {
    pub controls: horizon_client::android_controls::TouchControls,
    pub touch_hud: touch_hud::TouchHud,
    pub keypad: horizon_client::keypad::Keypad,
    pub ui: horizon_client::android_control_ui::TouchUi,
    custom_keys: std::collections::HashSet<KeyCode>,
    custom_pressed_at: std::collections::HashMap<String, u64>,
    late_custom_releases: Vec<String>,
    hardware_keys: std::collections::HashSet<KeyCode>,
    pub touch_shield: bool,
    pub touch_aim: Option<[f32; 2]>,
    pub loaded: bool,
    frame_at: Option<Instant>,
    was_in_menu: Option<bool>,
    /// The options changed the touch settings since they were last written (`mobile_options_apply`).
    touch_unsaved: bool,
    cursor_icon_key: Option<(String, Option<std::time::SystemTime>, u64)>,
    cursor_icon_rgba: Option<Vec<u8>>,
    cursor_icon_checked_at: Option<Instant>,
}

/// Whether the touch controls draw: their menu state `drawn` is this frame's `now` (not one
/// from before the screen changed), and they are either the menu's or a world's (`in_world`).
fn controls_drawn(now: bool, drawn: bool, in_world: bool) -> bool {
    now == drawn && (now || in_world)
}

impl Game<'_> {
    pub(in crate::game) fn mobile_keypad_key(
        &mut self,
        events: &dyn super::event_loop::EventLoopCtl,
        event: &winit::event::KeyEvent,
    ) -> bool {
        if !self.settings.keypad.enabled {
            return false;
        }
        let Some(key) = horizon_client::keypad::resolve_key(event.physical_key, &event.logical_key)
        else {
            return false;
        };
        if self.options_waiting_for_key() || mobile_platform::active() || self.text_field_focused()
        {
            return false;
        }
        if self.pad_in_menu() {
            if let Some(button) = self.settings.keypad.menu_button(key) {
                if !event.repeat {
                    self.pad.in_use = true;
                    self.pad_menu_button(events, button, event.state == ElementState::Pressed)
                        .unwrap_or_else(|e| log::warn!("Keypad menu: {e}"));
                }
                return true;
            }
            if event.state != ElementState::Released {
                return false;
            }
        }
        self.mobile.keypad.configure(&self.settings.keypad);
        self.mobile
            .keypad
            .key(key, event.state == ElementState::Pressed)
    }

    fn mobile_rocket_boost(&self) -> bool {
        self.player.as_ref().is_some_and(|p| p.fall_flying)
            && self
                .held()
                .into_iter()
                .chain(self.offhand.as_ref())
                .any(|s| s.item.as_ref() == "minecraft:firework_rocket")
    }
    fn mobile_hold_uses_item(&self) -> bool {
        self.mobile_rocket_boost()
            || self
                .held()
                .into_iter()
                .chain(self.offhand.as_ref())
                .any(|s| {
                    !horizon_client::android_controls::item_uses_on_tap(&s.item)
                        && self
                            .items()
                            .get(&s.item)
                            .is_some_and(super::remote::item_has_use)
                })
    }
    pub(in crate::game) fn mobile_controls_enabled(&self) -> bool {
        cfg!(target_os = "android")
    }
    pub(in crate::game) fn mobile_pad_end(&mut self, released: bool) {
        if released {
            self.mobile.touch_aim = None;
        }
    }
    pub(in crate::game) fn mobile_back_key(&mut self, event: &winit::event::KeyEvent) -> bool {
        use winit::keyboard::{KeyCode, PhysicalKey};
        if event.state != ElementState::Pressed {
            return false;
        }
        if event.physical_key == PhysicalKey::Code(KeyCode::Escape)
            || event.logical_key
                == winit::keyboard::Key::Named(winit::keyboard::NamedKey::BrowserBack)
        {
            if mobile_platform::active() {
                mobile_platform::hide();
                return true;
            }
            if self.dialog_open() {
                if let Err(e) = self.dialog_key(KeyCode::Escape, None, None) {
                    log::warn!("Dialog Back: {e}");
                }
                return true;
            }
            if self.mobile.controls.editor.is_some() {
                self.mobile.controls.request_editor_back();
                return true;
            }
            if self.mobile.ui.floating_menu {
                self.mobile.ui.floating_menu = false;
                return true;
            }
        }
        if let PhysicalKey::Code(key) = event.physical_key {
            if self.mobile.controls.editor.is_some()
                && self.mobile.controls.capture_custom_key_code(key)
            {
                return true;
            }
            if let Some(token) = self.mobile.ui.capture_custom_input_key(key) {
                self.android_custom_token_tap(&token);
                return true;
            }
        }
        false
    }
    /// GoY's virtual Shift is independent of Android's physical modifier reports.
    pub(in crate::game) fn mobile_sneak_held(&self) -> bool {
        self.screen == Screen::Playing
            && self.title.is_none()
            && (self.mobile.custom_keys.contains(&KeyCode::ShiftLeft)
                || self.mobile.custom_keys.contains(&KeyCode::ShiftRight))
    }
    pub(in crate::game) fn mobile_shift_down(&self) -> bool {
        (matches!(self.screen, Screen::Inventory | Screen::Creative)
            && self.mobile.controls.inventory_shift)
            || self.mobile.ui.modifier_latched(KeyCode::ShiftLeft)
            || self.mobile.custom_keys.contains(&KeyCode::ShiftLeft)
            || self.mobile.custom_keys.contains(&KeyCode::ShiftRight)
    }
    pub(in crate::game) fn mobile_control_down(&self) -> bool {
        self.mobile.ui.modifier_latched(KeyCode::ControlLeft)
            || self.mobile.custom_keys.contains(&KeyCode::ControlLeft)
            || self.mobile.custom_keys.contains(&KeyCode::ControlRight)
    }
    fn mobile_click_feedback(&mut self) {
        if std::mem::take(&mut self.mobile.controls.clicked) {
            self.audio.play_button_click();
            self.android_touch_haptic(10);
        }
    }
    /// The options' touch settings as the controls use them. With `save`, they are written when
    /// they changed since last written: once when a slider is let go (`Event::Changed`), not at
    /// every step of its drag.
    ///
    /// Every slider's drag comes here (`Event::SliderDrag`), several times a frame, the graphics
    /// sliders as much as the controls' own. Writing the layout puts ~37 KB on shared storage after
    /// reading the default one back, ~50 ms a time on a POCO F6 Pro: the touch events that queued
    /// behind each write kept the game frozen for as long as a finger moved any slider, 0.1 to 3.5 s.
    pub(in crate::game) fn mobile_options_apply(&mut self, save: bool) {
        if self.mobile.controls.settings != self.settings.touch {
            self.mobile.controls.settings = self.settings.touch.clone();
            self.mobile.touch_unsaved = true;
        }
        self.mobile.ui.classic_mode = false;
        self.mobile.ui.hub_visible = false;
        self.mobile.ui.more_button_visible = self.mobile.controls.settings.show_control_hub;
        if self.mobile.ui.quick_keys_drag.is_none() {
            self.mobile.ui.quick_keys_pos = self.mobile.controls.settings.quick_keys_pos;
        }
        let opacity = self.mobile.controls.settings.global_opacity.clamp(0.0, 1.0);
        self.mobile.controls.hud_opacity_scale = opacity;
        horizon_client::android_controls::set_current_hud_opacity_scale(opacity);
        let disable_anim = self.mobile.controls.settings.disable_game_animations;
        horizon_client::android_control_theme::motion::set_game_animations_disabled(disable_anim);
        if let Some(r) = self.renderer.as_mut() {
            r.animated_textures = self.settings.horizon.animated_textures && !disable_anim;
        }
        self.mobile.ui.pause_in_background = self.settings.file.bool("pauseOnLostFocus");
        self.mobile.ui.menu_direct_pointer = self.settings.touch.virtual_mouse_hidden;
        self.input_used(self.input_mode);
        if save
            && std::mem::take(&mut self.mobile.touch_unsaved)
            && let Err(e) = self.mobile.controls.settings.save()
        {
            log::warn!("Controls settings: {e}");
        }
    }
    pub(in crate::game) fn mobile_options_open(&mut self) {
        self.mobile_init();
        self.settings.touch = self.mobile.controls.settings.clone();
    }
    fn mobile_init(&mut self) {
        if self.mobile.loaded {
            return;
        }
        self.mobile.loaded = true;
        self.input_used(self.input_mode);
        if let Some(w) = &self.window {
            horizon_client::android_control_theme::set_android_dpi(w.scale_factor() as f32);
        }
        self.mobile.controls.settings = self.settings.touch.clone();
        self.mobile.ui.quick_keys_pos = self.mobile.controls.settings.quick_keys_pos;
        if let Some(b) = self.gui_batch() {
            self.restore_virtual_cursor([b.width, b.height]);
        }
        self.refresh_cursor_icon(true);
        self.settings.touch.virtual_mouse_hidden = true;
        self.mobile.controls.settings.virtual_mouse_hidden = true;
        self.mobile.ui.menu_direct_pointer = true;
        self.mobile.ui.classic_in_game_mouse = false;
        self.mobile.touch_hud.ensure_loaded();
    }
    fn refresh_cursor_icon(&mut self, force: bool) {
        let now = Instant::now();
        if !force
            && self
                .mobile
                .cursor_icon_checked_at
                .is_some_and(|at| now.duration_since(at) < std::time::Duration::from_secs(2))
        {
            return;
        }
        self.mobile.cursor_icon_checked_at = Some(now);
        let configured = self.mobile.controls.settings.virtual_mouse_icon.clone();
        let Some(path) = cursor_icon::resolve_cursor_path(&Self::game_dir(), &configured) else {
            self.mobile.cursor_icon_key = None;
            self.mobile.cursor_icon_rgba = None;
            return;
        };
        let meta = std::fs::metadata(&path).ok();
        let key = (
            path.to_string_lossy().into_owned(),
            meta.as_ref().and_then(|m| m.modified().ok()),
            meta.as_ref().map_or(0, |m| m.len()),
        );
        if self.mobile.cursor_icon_key.as_ref() == Some(&key) {
            return;
        }
        self.mobile.cursor_icon_key = Some(key);
        match cursor_icon::load_cursor_rgba(&path) {
            Ok(rgba) => self.mobile.cursor_icon_rgba = Some(rgba),
            Err(err) => {
                log::warn!("Custom cursor icon {}: {err}", path.display());
                self.mobile.cursor_icon_rgba = None;
            }
        }
    }
    fn restore_virtual_cursor(&mut self, [w, h]: [f32; 2]) {
        if !w.is_finite() || !h.is_finite() || w <= 1.0 || h <= 1.0 {
            return;
        }
        let [nx, ny] = self.mobile.controls.settings.virtual_mouse_pos;
        let nx = if nx.is_finite() { nx.clamp(0.0, 1.0) } else { 0.5 };
        let ny = if ny.is_finite() { ny.clamp(0.0, 1.0) } else { 0.5 };
        self.cursor = (
            (nx * w).clamp(0.0, (w - 1.0).max(0.0)),
            (ny * h).clamp(0.0, (h - 1.0).max(0.0)),
        );
        self.mobile.ui.cursor_initialized = true;
        self.mobile.ui.last_viewport = Some((w, h));
    }
    fn capture_virtual_cursor_pos(&mut self, [w, h]: [f32; 2]) -> bool {
        if !w.is_finite()
            || !h.is_finite()
            || w <= 1.0
            || h <= 1.0
            || !self.cursor.0.is_finite()
            || !self.cursor.1.is_finite()
        {
            return false;
        }
        let next = [
            (self.cursor.0 / w).clamp(0.0, 1.0),
            (self.cursor.1 / h).clamp(0.0, 1.0),
        ];
        let prev = self.mobile.controls.settings.virtual_mouse_pos;
        if (next[0] - prev[0]).abs() <= 0.001 && (next[1] - prev[1]).abs() <= 0.001 {
            return false;
        }
        self.mobile.controls.settings.virtual_mouse_pos = next;
        self.settings.touch.virtual_mouse_pos = next;
        true
    }
    pub(in crate::game) fn mobile_keyboard_active(&self) -> bool {
        mobile_platform::active()
    }
    pub(in crate::game) fn mobile_open_editor(&mut self) {
        self.mobile_init();
        self.android_release_touch_keys(true);
        self.capture(false);
        horizon_client::android::open_control_editor();
    }
    pub(in crate::game) fn mobile_frame(&mut self, events: &dyn super::event_loop::EventLoopCtl) {
        self.mobile_init();
        self.mobile.ui.hub_visible = false;
        self.mobile.ui.more_button_visible = self.mobile.controls.settings.show_control_hub;
        self.mobile.ui.floating_menu = false;
        self.mobile.ui.pause_in_background = self.settings.file.bool("pauseOnLostFocus");
        self.mobile.ui.utility_offset_y = if self.screen == Screen::Playing
            && horizon_client::accounts::in_game()
            && self
                .title
                .as_ref()
                .is_some_and(|t| matches!(t.mode, horizon_client::title::Mode::Main))
        {
            24.
        } else {
            0.
        };
        self.android_poll_keyboard();
        self.refresh_cursor_icon(false);
        self.mobile.touch_hud.poll_reload();
        self.mobile.frame_at = Some(Instant::now());
        let in_menu = self.pad_in_menu();
        // The F3+F4 switcher opens while F3 is held and picks the mode when F3 is let go: going
        // into it lets go of nothing, else the cancelled F3 closed it the next frame (#461).
        if self
            .mobile
            .was_in_menu
            .replace(in_menu)
            .is_some_and(|old| old != in_menu)
            && self.screen != Screen::GameModeSwitcher
        {
            self.android_release_touch_keys(true);
            self.pad.set_touch_state(Default::default());
        }
        self.mobile.controls.in_menu = in_menu;
        self.mobile.controls.in_inventory = matches!(self.screen, Screen::Inventory | Screen::Creative);
        self.mobile.touch_shield = false;
        let auto_sprint = self.mobile.controls.settings.sprint_with_joystick;
        let pad_state = if in_menu || !self.focused {
            Default::default()
        } else {
            self.mobile.touch_hud.pad_state(auto_sprint)
        };
        self.pad.set_touch_state(pad_state);
        self.sync_controls_overlay();

        self.android_custom_events();
        self.android_virtual_mouse_clicks(events);
        let ticking = self.title.is_none() && self.screen == Screen::Playing && !self.pause;
        for token in std::mem::take(&mut self.mobile.late_custom_releases) {
            if !ticking || self.mobile.custom_pressed_at.get(&token) != Some(&self.ticks) {
                self.android_dispatch_custom_token(&token, false);
            } else {
                self.mobile.late_custom_releases.push(token);
            }
        }
        self.touch_gyro();
    }
    fn sync_controls_overlay(&mut self) {
        let [w, h] = self.touch_size();
        let b = HudBatch::new([w, h], self.settings.gui_scale_inputs());
        let density = self
            .window
            .as_ref()
            .map_or(2.0, |win| win.scale_factor() as f32);
        let dp_to_gui = density.max(1.0) / b.scale.max(0.5);
        let in_menu = self.pad_in_menu();
        let in_world = self.screen == Screen::Playing && self.player.is_some();
        let visible = (self.has_touch() || self.settings.keypad.enabled)
            && controls_drawn(in_menu, self.mobile.controls.in_menu, in_world);
        self.mobile.touch_hud.sync_overlay(
            visible,
            in_menu,
            self.ui.hide_gui,
            self.mobile.controls.settings.global_opacity,
            [b.width, b.height],
            dp_to_gui,
        );
    }
    pub(in crate::game) fn mobile_draw(&self, b: &mut HudBatch) {
        use horizon_client::android_control_ui as ui;
        if !self.has_touch() && !self.settings.keypad.enabled {
            return;
        }
        let tc = &self.mobile.controls;
        let in_menu = self.pad_in_menu();
        // Quick Keys and its buttons stay visible and usable even when GUI is hidden.
        let insets = self.button_safe_insets(b);
        let area = hud_room::HudArea::begin(b, insets);
        note_hub_layout(
            "draw",
            b.scale,
            insets,
            b.width,
            self.mobile.ui.utility_offset_y,
        );
        self.mobile
            .ui
            .resolution_scale
            .set(self.settings.horizon.resolution_scale.clamp(20, 100));
        self.mobile.ui.draw(b, &self.gui.atlas, in_menu);
        area.finish(b);
        self.mobile.ui.draw_keyboard(b, &self.gui.atlas);
        if in_menu && self.mobile.ui.virtual_mouse {
            let [x, y] = self.interface_origin();
            let custom = self
                .mobile
                .cursor_icon_rgba
                .as_deref()
                .map(|rgba| (cursor_icon::SPRITE, rgba));
            ui::draw_pointer_with_sprite(
                b,
                &self.gui.atlas,
                (self.cursor.0 + x, self.cursor.1 + y),
                tc.settings.virtual_mouse_pointer_scale,
                custom,
            );
        }
    }
    pub(in crate::game) fn mobile_touch(
        &mut self,
        t: &Touch,
        events: &dyn super::event_loop::EventLoopCtl,
        id: WindowId,
    ) {
        self.mobile_init();
        let [w, h] = self.touch_size();
        if self.touch_menu_owns(t.id) {
            self.android_menu_touch(t, events, id);
            return;
        }
        let mut b = HudBatch::new([w, h], self.settings.gui_scale_inputs());
        let p = [t.location.x as f32 / b.scale, t.location.y as f32 / b.scale];
        let n = [
            t.location.x as f32 / w.max(1) as f32,
            t.location.y as f32 / h.max(1) as f32,
        ];
        if t.phase == TouchPhase::Started
            && let Some(out) = self.mobile.ui.keyboard_touch(&mut b, &self.gui.atlas, p)
        {
            self.android_preset_typing(&out);
            return;
        }
        match self.android_aux_touch(t, events, id) {
            Ok(true) => {
                self.mobile_click_feedback();
                return;
            }
            Err(e) => {
                log::warn!("Touch: {e}");
                return;
            }
            _ => {}
        }
        let in_menu = self.pad_in_menu();
        let effective_menu =
            in_menu && !(self.screen == Screen::Options && self.options_waiting_for_key());
        self.mobile.controls.in_menu = effective_menu;
        let density = self.window.as_ref().map_or(2.0, |win| win.scale_factor() as f32);
        let dp_to_gui = density.max(1.0) / b.scale.max(0.5);
        let [left, top, right, bottom] = self.hud_safe_insets(&b);
        let hotbar_hit = !in_menu
            && t.phase == TouchPhase::Started
            && horizon_client::android_controls::hotbar_slot(
                b.width - left - right,
                b.height - top - bottom,
                [p[0] - left, p[1] - top],
            )
            .is_some();
        let (consumed, ctrl_events, haptic, aim_delta) = self.mobile.touch_hud.handle_touch(
            t.id,
            t.phase,
            p,
            n,
            [b.width, b.height],
            dp_to_gui,
            effective_menu,
            self.ui.hide_gui,
            !effective_menu && !hotbar_hit,
        );
        self.dispatch_new_control_events(ctrl_events);
        let auto_sprint = self.mobile.controls.settings.sprint_with_joystick;
        if !in_menu && self.focused {
            self.pad.set_touch_state(self.mobile.touch_hud.pad_state(auto_sprint));
        }
        if let Some(delta) = aim_delta
            && !in_menu
            && delta != [0.0, 0.0]
        {
            let turn = horizon_client::android_controls::camera_delta_with_mouse(
                delta,
                w,
                h,
                &self.mobile.controls.settings,
                self.settings.sensitivity,
                self.settings.invert_x,
                self.settings.invert_y,
                self.zoom_turn_scale() as f32,
            );
            if turn != [0., 0.] {
                self.tutorial.mouse(turn[0] as f64, turn[1] as f64);
                self.turn_player(turn[0] as f64 / 0.15, turn[1] as f64 / 0.15);
            }
        }
        self.sync_controls_overlay();
        if haptic {
            self.android_touch_haptic(10);
        }
        if consumed {
            return;
        }
        if self.mobile.controls.consume_ignored(
            t.id,
            matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled),
        ) {
            return;
        }
        if in_menu {
            if !self.mobile.ui.virtual_mouse
                && !self.has_shift_down()
                && self.slot_touch_event(events, id, t)
            {
                // A tap on a slot decides the keyboard as a tap beside the text field does: an
                // item tapped after typing in a search puts it away.
                self.keyboard_after_tap(t, [t.location.x as f32, t.location.y as f32]);
                return;
            }
            self.android_menu_touch(t, events, id);
            return;
        }
        if t.phase == TouchPhase::Started
            && let Some(slot) = horizon_client::android_controls::hotbar_slot(
                b.width - left - right,
                b.height - top - bottom,
                [p[0] - left, p[1] - top],
            )
        {
            use std::sync::Mutex;
            use std::time::{Duration, Instant};
            static LAST_HOTBAR_TAP: Mutex<Option<(usize, Instant)>> = Mutex::new(None);
            let now = Instant::now();
            let double_tap = {
                let mut guard = LAST_HOTBAR_TAP.lock().unwrap_or_else(|e| e.into_inner());
                let matched = guard
                    .is_some_and(|(prev, at)| prev == slot && now.duration_since(at) <= Duration::from_millis(350));
                *guard = if matched { None } else { Some((slot, now)) };
                matched
            };
            self.selected = slot;
            if double_tap {
                let _ = self.pad_action("action:key.swapOffhand", true)
                    .and_then(|()| self.pad_action("action:key.swapOffhand", false));
            }
            self.mobile.controls.ignore(t.id);
            return;
        }
        if !self.captured && self.focused {
            self.capture(true);
        }
        let delta = match t.phase {
            TouchPhase::Started => {
                self.mobile.touch_hud.start_look(t.id, n);
                [0.0, 0.0]
            }
            TouchPhase::Moved => self
                .mobile
                .touch_hud
                .move_look(t.id, n)
                .unwrap_or([0.0, 0.0]),
            TouchPhase::Ended | TouchPhase::Cancelled => {
                self.mobile.touch_hud.end_look(t.id);
                [0.0, 0.0]
            }
        };
        let turn = horizon_client::android_controls::camera_delta_with_mouse(
            delta,
            w,
            h,
            &self.mobile.controls.settings,
            self.settings.sensitivity,
            self.settings.invert_x,
            self.settings.invert_y,
            self.zoom_turn_scale() as f32,
        );
        if self.mobile.ui.virtual_mouse {
            let speed = self
                .mobile
                .controls
                .settings
                .virtual_mouse_sensitivity
                .clamp(0.25, 4.);
            self.cursor = (
                (self.cursor.0 + delta[0] * b.width * speed).clamp(0., b.width),
                (self.cursor.1 + delta[1] * b.height * speed).clamp(0., b.height),
            );
        }
        if turn != [0., 0.] {
            self.tutorial.mouse(turn[0] as f64, turn[1] as f64);
            self.turn_player(turn[0] as f64 / 0.15, turn[1] as f64 / 0.15);
        }
    }
    pub(in crate::game) fn mobile_layout_command(
        &mut self,
        words: &[&str],
    ) -> Result<Option<serde_json::Value>> {
        self.mobile_init();
        match words.get(1).copied() {
            Some("edit") => self.mobile_open_editor(),
            Some("done") => {
                self.mobile.controls.editor = None;
                self.mobile.controls.settings.save()?;
            }
            Some("reset") => {
                self.mobile.controls.settings = Default::default();
                self.mobile.controls.settings.save()?;
            }
            None => {}
            Some(other) => return Err(format!("unknown touch-layout action: {other}").into()),
        }
        self.settings.touch = self.mobile.controls.settings.clone();
        Ok(Some(
            serde_json::json!({"ok":true,"editing":self.mobile.controls.editor.is_some(),"layout":self.mobile.controls.settings}),
        ))
    }

    fn android_label_typing(&mut self, out: &Output) -> bool {
        let controls = &mut self.mobile.controls;
        let Some(ed) = controls.editor.as_mut() else {
            return false;
        };
        if !ed.editing_label {
            return false;
        }
        if ed.key_picker {
            ed.editing_label = false;
            return false;
        }
        let selected_custom = ed.selected_custom;
        let selected_builtin = ed.selected;
        let mut done = false;
        if let Some(idx) = selected_custom {
            let Some(btn) = controls.settings.custom_buttons.get_mut(idx) else {
                ed.editing_label = false;
                return false;
            };
            match out {
                Output::Text(t) => {
                    btn.has_custom_label = true;
                    for ch in t.chars() {
                        if !ch.is_control() {
                            btn.custom_label.push(ch);
                        }
                    }
                }
                Output::Backspace | Output::Key(KeyCode::Backspace) => {
                    btn.has_custom_label = true;
                    btn.custom_label.pop();
                }
                Output::Enter | Output::Close | Output::Key(KeyCode::Enter | KeyCode::Escape) => {
                    btn.has_custom_label = true;
                    done = true;
                }
                _ => {}
            }
        } else if let Some(c) = selected_builtin {
            let mut label = controls.settings.control_label(c);
            match out {
                Output::Text(t) => {
                    for ch in t.chars() {
                        if !ch.is_control() {
                            label.push(ch);
                        }
                    }
                    controls.settings.set_control_label(c, label);
                }
                Output::Backspace | Output::Key(KeyCode::Backspace) => {
                    label.pop();
                    controls.settings.set_control_label(c, label);
                }
                Output::Enter | Output::Close | Output::Key(KeyCode::Enter | KeyCode::Escape) => {
                    controls.settings.set_control_label(c, label);
                    done = true;
                }
                _ => {}
            }
        } else {
            ed.editing_label = false;
            return false;
        }
        if done {
            ed.editing_label = false;
            let _ = controls.settings.save();
        }
        true
    }
    pub(in crate::game) fn android_show_keyboard(&mut self) {
        if let Some(lbl) = self
            .mobile
            .controls
            .editor
            .as_ref()
            .filter(|e| e.editing_label)
            .and_then(|e| {
                if let Some(idx) = e.selected_custom {
                    self.mobile
                        .controls
                        .settings
                        .custom_buttons
                        .get(idx)
                        .map(|b| b.custom_label.clone())
                } else {
                    e.selected
                        .map(|c| self.mobile.controls.settings.control_label(c))
                }
            })
        {
            mobile_platform::show_unlimited(&lbl);
        } else if let Some(ed) = &self.mobile.controls.editor {
            mobile_platform::show(if ed.editing_save_desc {
                &ed.save_desc_input
            } else {
                &ed.save_name_input
            });
        } else if let Some(dlg) = &self.mobile.ui.preset_dialog {
            mobile_platform::show(if dlg.editing_desc {
                &dlg.desc_input
            } else {
                &dlg.name_input
            });
        } else {
            self.touch_request_keyboard();
        }
    }
    fn mobile_osk_output(&mut self, out: Output) {
        use horizon_client::osk::Output as O;
        match out {
            Output::Text(s) => self.pad_osk_output(O::Text(s)),
            Output::Backspace => self.pad_osk_output(O::Backspace),
            Output::Enter => self.pad_osk_output(O::Enter),
            Output::Close => self.pad_osk_output(O::Close),
            Output::Key(k) => {
                let _ = self.control_key_down(k, k);
                self.keys.remove(&k);
                self.physical_keys.remove(&k);
            }
        }
    }
    fn android_poll_keyboard(&mut self) {
        self.android_custom_events();
        self.android_sync_pointer();
        if let Some(ed) = &mut self.mobile.controls.editor
            && std::mem::take(&mut ed.keyboard_request)
        {
            self.android_show_keyboard();
        }
        for out in mobile_platform::poll() {
            let captured = if self.mobile.controls.editor.is_some() {
                match &out {
                    Output::Text(t) => self.mobile.controls.capture_custom_text(t),
                    Output::Key(k) => self.mobile.controls.capture_custom_key_code(*k),
                    Output::Backspace => self
                        .mobile
                        .controls
                        .capture_custom_key_code(KeyCode::Backspace),
                    Output::Enter => self.mobile.controls.capture_custom_key_code(KeyCode::Enter),
                    Output::Close => false,
                }
            } else {
                false
            };
            if captured {
                mobile_platform::hide();
                continue;
            }
            let token = match &out {
                Output::Text(t) => self.mobile.ui.capture_custom_input_text(t),
                Output::Key(k) => self.mobile.ui.capture_custom_input_key(*k),
                _ => None,
            };
            if let Some(token) = token {
                self.android_custom_token_tap(&token);
                mobile_platform::hide();
                continue;
            }
            if self.android_preset_typing(&out) {
                continue;
            }
            self.mobile_osk_output(out);
        }
    }

    /// A custom binding still owns this key until its last touch is released.
    pub(super) fn android_custom_key_held(&self, key: KeyCode) -> bool {
        self.mobile
            .touch_hud
            .held_tokens()
            .chain(self.mobile.controls.held_custom_tokens())
            .chain(self.mobile.late_custom_releases.iter().map(String::as_str))
            .any(|token| {
                if let Some(mapping) = token.strip_prefix("action:") {
                    horizon_client::keybinds::key_code(
                        horizon_client::keybinds::KeyBinds::default_of(mapping),
                    ) == Some(key)
                } else {
                    horizon_client::keybinds::key_code(token).is_some_and(|physical| {
                        physical == key
                            || self
                                .settings
                                .keys
                                .translate_all(physical)
                                .contains(&Ok(key))
                    })
                }
            })
    }
    pub(super) fn android_custom_mouse_held(&self, button: MouseButton) -> bool {
        self.mobile
            .touch_hud
            .held_tokens()
            .chain(self.mobile.controls.held_custom_tokens())
            .chain(self.mobile.late_custom_releases.iter().map(String::as_str))
            .any(|token| {
                if let Some(mapping) = token.strip_prefix("action:") {
                    horizon_client::keybinds::mouse_button(
                        horizon_client::keybinds::KeyBinds::default_of(mapping),
                    ) == Some(button)
                } else if horizon_client::keybinds::mouse_button(token) == Some(button) {
                    true
                } else {
                    horizon_client::keybinds::key_code(token).is_some_and(|physical| {
                        self.settings
                            .keys
                            .translate_all(physical)
                            .contains(&Err(button))
                    })
                }
            })
    }
    /// Shared toggle for both the Controls overlay `GUI` button (`SPECIAL_GUI`)
    /// and the built-in Quick Keys `GUI` button (`Action::ToggleGui`).
    /// Does not hide Quick Keys or its buttons.
    fn toggle_gui_visibility(&mut self) {
        self.ui.hide_gui = !self.ui.hide_gui;
    }

    /// Shared toggle for both the Controls overlay `MOUSE` button (`SPECIAL_MOUSE`)
    /// and the built-in Quick Keys `Mouse` button (`Action::VirtualMouse`).
    fn toggle_virtual_mouse(&mut self) {
        if matches!(self.screen, Screen::Inventory | Screen::Creative) {
            self.inv_clicks = Default::default();
            self.inv_drag = None;
            self.creative_screen.release();
            self.loom_release();
        }
        self.mobile.ui.release_all_mouse();
        self.mobile.ui.cancel();
        let enable = !self.mobile.ui.virtual_mouse;
        if let Some(b) = self.gui_batch() {
            if !enable {
                self.capture_virtual_cursor_pos([b.width, b.height]);
            } else if !self.mobile.ui.cursor_initialized {
                self.restore_virtual_cursor([b.width, b.height]);
            }
        }
        let in_menu = self.pad_in_menu();
        self.mobile.controls.settings.virtual_mouse_enabled = enable;
        self.mobile.controls.settings.virtual_mouse_hidden = !enable;
        self.mobile.ui.virtual_mouse = enable && in_menu;
        self.mobile.ui.menu_direct_pointer = !enable;
        self.mobile.ui.classic_in_game_mouse = false;
        self.settings.touch = self.mobile.controls.settings.clone();
        let _ = self.mobile.controls.settings.save_home(&Self::game_dir());
        self.android_sync_pointer();
        self.android_touch_haptic(14);
    }

    pub(super) fn dispatch_new_control_events(&mut self, events: Vec<touch_hud::ControlEvent>) {
        for ev in events {
            match ev {
                touch_hud::ControlEvent::Key(tok, down) => {
                    self.android_custom_token_edge(&tok, down);
                }
                touch_hud::ControlEvent::ToggleMouse => self.toggle_virtual_mouse(),
                touch_hud::ControlEvent::ToggleGui => self.toggle_gui_visibility(),
                touch_hud::ControlEvent::ToggleKeyboard => {
                    if mobile_platform::active() {
                        mobile_platform::hide();
                    } else {
                        self.android_show_keyboard();
                    }
                }
            }
        }
    }
    pub(super) fn android_custom_events(&mut self) {
        for (name, down) in self.mobile.controls.key_events() {
            self.android_custom_token_edge(&name, down);
        }
    }

    pub(super) fn android_custom_token_edge(&mut self, token: &str, down: bool) {
        let ticking = self.title.is_none()
            && self.screen == Screen::Playing
            && !self.pause
            && !self.pad_in_menu();
        if down {
            if let Some(i) = self
                .mobile
                .late_custom_releases
                .iter()
                .position(|t| t == token)
            {
                let prev = self.mobile.late_custom_releases.remove(i);
                self.android_dispatch_custom_token(&prev, false);
            }
            self.mobile
                .custom_pressed_at
                .insert(token.to_owned(), self.ticks);
        } else if ticking && self.mobile.custom_pressed_at.get(token) == Some(&self.ticks) {
            if !self.mobile.late_custom_releases.iter().any(|t| t == token) {
                self.mobile.late_custom_releases.push(token.to_owned());
            }
            return;
        }
        self.android_dispatch_custom_token(token, down);
    }

    pub(super) fn android_custom_token_tap(&mut self, token: &str) {
        self.android_custom_token_edge(token, true);
        if token != "mouse.virtual.toggle"
            && token != "mouse.scroll.up"
            && token != "mouse.scroll.down"
        {
            self.android_custom_token_edge(token, false);
        }
    }

    pub(super) fn android_dispatch_custom_token(&mut self, name: &str, down: bool) {
        self.last_input = Instant::now();
        self.pad.in_use = true;
        if down && !self.pad_in_menu() && !self.captured && self.focused {
            self.capture(true);
        }
        if self.screen == Screen::Options && self.options_waiting_for_key() {
            if !down {
                return;
            }
            if let Some(mapping) = name.strip_prefix("action:") {
                let default = horizon_client::keybinds::KeyBinds::default_of(mapping);
                if let Some(key) = horizon_client::keybinds::key_code(default) {
                    let _ = self.options_key(key, None);
                } else if let Some(button) = horizon_client::keybinds::mouse_button(default) {
                    let _ = self.options_bind_mouse(button);
                }
                return;
            }
            if let Some(button) = horizon_client::keybinds::mouse_button(name) {
                let _ = self.options_bind_mouse(button);
                return;
            }
            if let Some(key) = horizon_client::keybinds::key_code(name) {
                let _ = self.options_key(key, None);
                return;
            }
        }
        if let Some(mapping) = name.strip_prefix("action:") {
            if mapping == "key.sneak" || mapping == "key.sprint" {
                let slot = usize::from(mapping == "key.sprint");
                let key = [KeyCode::ShiftLeft, KeyCode::ControlLeft][slot];
                if down {
                    self.mobile.custom_keys.insert(key);
                    self.physical_keys.insert(key);
                    self.keys.insert(key);
                } else {
                    self.mobile.custom_keys.remove(&key);
                    self.physical_keys.remove(&key);
                    self.keys.remove(&key);
                }
                if slot == 1 {
                    self.toggles.0[slot].set_down(down, false);
                }
                self.sync_toggle(slot);
                if slot == 1
                    && !down
                    && let Some(player) = &mut self.player
                {
                    player.sprinting = false;
                }
                return;
            }
            if self.pad_in_menu()
                && down
                && mapping == "key.inventory"
                && matches!(self.screen, Screen::Inventory | Screen::Creative)
            {
                let _ = self.pad_back();
                return;
            }
            let default = horizon_client::keybinds::KeyBinds::default_of(mapping);
            let result = if let Some(key) = horizon_client::keybinds::key_code(default) {
                self.mapped_key(
                    key,
                    down,
                    false,
                    key,
                    horizon_client::held::Source::Keyboard,
                )
            } else if let Some(button) = horizon_client::keybinds::mouse_button(default) {
                self.android_custom_mouse(button, down)
            } else {
                Ok(())
            };
            if let Err(error) = result {
                log::warn!("Custom touch action: {error}");
            }
            if down && self.screen == Screen::Chat {
                self.android_show_keyboard();
            }
            return;
        }
        if let Some(button) = horizon_client::keybinds::mouse_button(name) {
            if let Err(error) = self.android_custom_mouse(button, down) {
                log::warn!("Custom mouse button: {error}");
            }
            return;
        }
        if name == "mouse.scroll.up" || name == "mouse.scroll.down" {
            if down {
                let delta = if name == "mouse.scroll.up" { 8.0 } else { 1.0 };
                let next = horizon_client::mouse::ScrollWheelHandler::next_selection(
                    delta,
                    self.selected as i32,
                    9,
                );
                self.selected = next as usize;
            }
            return;
        }
        if name == "mouse.look" {
            return;
        }
        if name == "mouse.virtual.toggle" {
            if down {
                if !self.mobile.controls.settings.virtual_mouse_enabled {
                    return;
                }
                if self.pad_in_menu() {
                    self.mobile.controls.settings.virtual_mouse_hidden ^= true;
                    self.mobile.ui.menu_direct_pointer =
                        self.mobile.controls.settings.virtual_mouse_hidden;
                    self.settings.touch = self.mobile.controls.settings.clone();
                    let _ = self.mobile.controls.settings.save();
                } else {
                    self.mobile.ui.classic_in_game_mouse ^= true;
                    self.mobile.ui.menu_direct_pointer = !self.mobile.ui.classic_in_game_mouse;
                }
                self.android_sync_pointer();
                self.android_touch_haptic(14);
            }
            return;
        }
        let Some(key) = horizon_client::keybinds::key_code(name) else {
            return;
        };
        if down {
            self.mobile.custom_keys.insert(key);
            self.physical_keys.insert(key);
        } else {
            self.mobile.custom_keys.remove(&key);
            self.physical_keys.remove(&key);
        }
        if down
            && horizon_client::keybinds::key_name(key)
                == Some(self.settings.keys.get("key.fullscreen"))
        {
            self.toggle_fullscreen();
            return;
        }
        if down && self.screenshot_shortcut(key, false) {
            return;
        }
        let action = if down {
            KeyAction::Press
        } else {
            KeyAction::Release
        };
        if self.debug_key(key, action) {
            return;
        }
        self.native_panel_key_event(key, down, false);
        if self.screen == Screen::Options {
            if down {
                let _ = self.options_key(key, None);
            }
            return;
        }
        // Raw Shift and Control are the touch Sneak and Sprint buttons:
        // set their toggle state directly so both Hold and Toggle modes work reliably,
        // and also update `self.keys` so inventory Shift-click works.
        if matches!(
            key,
            KeyCode::ShiftLeft | KeyCode::ShiftRight | KeyCode::ControlLeft | KeyCode::ControlRight
        ) {
            if down {
                self.keys.insert(key);
            } else {
                self.keys.remove(&key);
            }
            let slot = usize::from(matches!(key, KeyCode::ControlLeft | KeyCode::ControlRight));
            if slot == 1 {
                self.toggles.0[slot].set_down(down, false);
            }
            self.sync_toggle(slot);
            if slot == 1
                && !down
                && let Some(player) = &mut self.player
            {
                player.sprinting = false;
            }
            for mapped in self.settings.keys.translate_all(key) {
                match mapped {
                    Ok(code)
                        if !matches!(
                            code,
                            KeyCode::ShiftLeft
                                | KeyCode::ShiftRight
                                | KeyCode::ControlLeft
                                | KeyCode::ControlRight
                        ) =>
                    {
                        let _ = self.mapped_key(
                            code,
                            down,
                            false,
                            code,
                            horizon_client::held::Source::Keyboard,
                        );
                    }
                    Err(button) => {
                        let _ = self.android_custom_mouse(button, down);
                    }
                    _ => {}
                }
            }
            return;
        }
        if self.pad_in_menu() && down {
            if key == KeyCode::Escape {
                let _ = self.pad_back();
                return;
            }
            if key == KeyCode::KeyE && matches!(self.screen, Screen::Inventory | Screen::Creative) {
                let _ = self.pad_back();
                return;
            }
            if self.screen == Screen::Inventory
                && (self.merchant_key(key) || self.recipe_book_key(key))
            {
                return;
            }
            if self.screen == Screen::Chat && self.title.is_none() {
                self.keys.insert(key);
                self.chat_key_code(key, None);
                return;
            }
            if self.title.is_some() {
                let (w, h) = self.gui_size();
                let shift = self.has_shift_down();
                if let Some(t) = self.title.as_mut() {
                    match key {
                        KeyCode::Escape => {
                            t.escape();
                            self.save_title_options();
                        }
                        KeyCode::F5 => t.refresh_servers(),
                        KeyCode::Tab => t.tab_dir(shift, (w, h)),
                        KeyCode::ArrowLeft
                        | KeyCode::ArrowRight
                        | KeyCode::ArrowUp
                        | KeyCode::ArrowDown => t.arrow_key(key, (w, h), false),
                        KeyCode::Backspace => self.title_edit(None, true),
                        _ => {}
                    }
                }
                return;
            }
        }
        if !down && self.screen == Screen::Chat && self.title.is_none() {
            self.keys.remove(&key);
        }
        if self.screen == Screen::Playing
            && down
            && horizon_client::keybinds::key_name(key)
                .is_some_and(|n| self.settings.keys.get("key.smoothCamera") == n)
        {
            self.smooth_camera = !self.smooth_camera;
        }
        let translated = self.settings.keys.translate_all(key);
        if translated.is_empty() {
            if down && matches!(self.screen, Screen::Inventory | Screen::Creative) {
                let _ = self.key_pressed(key, key);
            }
        } else {
            for mapped in translated {
                let result = match mapped {
                    Ok(code) => self.mapped_key(
                        code,
                        down,
                        false,
                        code,
                        horizon_client::held::Source::Keyboard,
                    ),
                    Err(button) => self.android_custom_mouse(button, down),
                };
                if let Err(error) = result {
                    log::warn!("Custom touch key: {error}");
                }
            }
        }
        if down && matches!(key, KeyCode::KeyT | KeyCode::Slash) && self.screen == Screen::Chat {
            self.android_show_keyboard();
        }
    }

    pub(super) fn android_touch_haptic(&self, millis: u32) {
        if self.mobile.controls.settings.ui_vibrate {
            mobile_platform::vibrate(horizon_client::gamepad::Pulse {
                strong: 0.30,
                weak: 0.55,
                millis,
            });
        }
    }

    pub(super) fn android_set_virtual_mouse(&mut self, enabled: bool) {
        if !enabled {
            self.mobile.ui.cancel_relative();
            for right in self.mobile.ui.release_all_mouse() {
                let button = if right {
                    MouseButton::Right
                } else {
                    MouseButton::Left
                };
                let _ = self.android_custom_mouse(button, false);
            }
            self.mobile.ui.virtual_mouse = false;
            return;
        }
        self.mobile.ui.virtual_mouse = true;
        if let Some(b) = self.gui_batch() {
            if !self.mobile.ui.cursor_initialized {
                self.restore_virtual_cursor([b.width, b.height]);
            } else {
                self.mobile
                    .ui
                    .sync_viewport_cursor(&mut self.cursor, [b.width, b.height]);
            }
        }
    }

    /// State-driven Virtual Mouse visibility synchronization across MCPE and GoyControl.
    pub(super) fn android_sync_pointer(&mut self) {
        self.mobile.ui.pointer_off = !self.mobile.controls.settings.virtual_mouse_enabled;
        let in_menu = self.pad_in_menu();
        if let Some(b) = self.gui_batch() {
            self.mobile
                .ui
                .sync_viewport_cursor(&mut self.cursor, [b.width, b.height]);
        }
        let want = self.mobile.ui.compute_virtual_mouse_visibility(
            &self.mobile.controls,
            in_menu,
            self.ui.hide_gui,
            self.touch_shown(),
            self.captured,
        );
        if self.mobile.ui.virtual_mouse != want {
            self.android_set_virtual_mouse(want);
        }
    }

    fn android_custom_mouse(&mut self, button: MouseButton, down: bool) -> Result<()> {
        if self.screen == Screen::Options && self.options_waiting_for_key() {
            if down {
                return self.options_bind_mouse(button);
            }
            return Ok(());
        }
        if self.pad_in_menu() && !matches!(self.screen, Screen::Inventory | Screen::Creative) {
            let right = button == MouseButton::Right;
            if matches!(button, MouseButton::Left | MouseButton::Right) {
                let id = self.window.as_ref().map_or(WindowId::dummy(), |w| w.id());
                return self.android_menu_mouse(&SyntheticLoop, id, right, down);
            }
            return Ok(());
        }
        if !matches!(self.screen, Screen::Inventory | Screen::Creative) {
            if down && !self.captured && self.focused {
                self.capture(true);
            }
            self.extras_mouse(button, down);
            self.native_mouse_button_post(
                match button {
                    MouseButton::Left => 0,
                    MouseButton::Right => 1,
                    MouseButton::Middle => 2,
                    MouseButton::Back => 3,
                    MouseButton::Forward => 4,
                    MouseButton::Other(i) => i as i32,
                },
                down,
                0,
            );
            if down
                && self.settings.keys.get("key.smoothCamera")
                    == horizon_client::keybinds::mouse_name(button)
            {
                self.smooth_camera = !self.smooth_camera;
            }
            let mapped = self.settings.keys.translate_mouse_all(button);
            if mapped.is_empty() {
                return self.play_mouse(button, down);
            }
            for item in mapped {
                match item {
                    Err(b) => self.play_mouse(b, down)?,
                    Ok(k) => {
                        self.mapped_key(k, down, false, k, horizon_client::held::Source::Keyboard)?
                    }
                }
            }
            return Ok(());
        }
        if let Some(key) = self
            .settings
            .keys
            .container_mouse_key(button, self.creative)
        {
            if down && self.carried.is_none() {
                self.inventory_hotkey(key);
            }
            return Ok(());
        }
        let right = button == MouseButton::Right;
        if !matches!(button, MouseButton::Left | MouseButton::Right) {
            if self.settings.keys.get("key.pickItem")
                == horizon_client::keybinds::mouse_name(button)
            {
                if down {
                    self.inventory_pick_press();
                } else {
                    self.inventory_pick_release();
                }
                if let Some(container) = self.container {
                    self.container_changed(container);
                }
            }
            return Ok(());
        }
        if down {
            if self.screen == Screen::Creative {
                self.click_creative(right);
            } else {
                self.inventory_press(right);
            }
            if let Some(container) = self.container {
                self.container_changed(container);
            }
        } else {
            self.inventory_mouse_release(right);
            if self.screen == Screen::Creative && !right {
                self.creative_screen.release();
            }
            self.station_release();
            self.recipe_book_release();
            self.loom_release();
        }
        Ok(())
    }

    fn android_menu_mouse(
        &mut self,
        events: &dyn super::event_loop::EventLoopCtl,
        id: WindowId,
        right: bool,
        down: bool,
    ) -> Result<()> {
        let button = if right {
            MouseButton::Right
        } else {
            MouseButton::Left
        };
        if matches!(self.screen, Screen::Inventory | Screen::Creative) {
            self.android_custom_mouse(button, down)
        } else {
            let id = if id == WindowId::dummy() {
                self.window.as_ref().map_or(WindowId::dummy(), |w| w.id())
            } else {
                id
            };
            self.pad_synthetic_event(
                events,
                id,
                WindowEvent::MouseInput {
                    device_id: DeviceId::dummy(),
                    button,
                    state: if down {
                        ElementState::Pressed
                    } else {
                        ElementState::Released
                    },
                },
            );
            if !right && !down {
                self.touch_field_click();
                if self.on_text_field() == Some(true) {
                    self.android_show_keyboard();
                }
            }
            Ok(())
        }
    }
    pub(super) fn android_aux_touch(
        &mut self,
        t: &Touch,
        events: &dyn super::event_loop::EventLoopCtl,
        id: WindowId,
    ) -> Result<bool> {
        self.mobile.ui.classic_mode = false;
        self.mobile.ui.hub_visible = false;
        self.mobile.ui.more_button_visible = self.mobile.controls.settings.show_control_hub;
        if t.phase == TouchPhase::Ended
            && let Some((right, last)) = self.mobile.ui.release_mouse(t.id)
        {
            self.mobile.controls.consume_ignored(t.id, true);
            if last {
                self.android_menu_mouse(events, id, right, false)?;
            }
            return Ok(true);
        }
        if t.phase == TouchPhase::Cancelled {
            self.mobile.ui.cancel();
            self.android_release_touch_keys(true);
            return Ok(true);
        }
        if t.phase == TouchPhase::Ended && self.mobile.ui.owns_key(t.id) {
            self.mobile.controls.consume_ignored(t.id, true);
            if let Some(key) = self.mobile.ui.key_up(t.id) {
                self.android_key_up(key);
            }
            return Ok(true);
        }
        let size = if let Some(r) = self.renderer.as_ref() {
            winit::dpi::PhysicalSize::new(r.config.width, r.config.height)
        } else if let Some(window) = self.window.as_ref() {
            window.inner_size()
        } else {
            return Ok(false);
        };
        let mut b = HudBatch::new([size.width, size.height], self.settings.gui_scale_inputs());
        let insets = self.button_safe_insets(&b);
        let area = hud_room::HudArea::begin(&mut b, insets);
        note_hub_layout(
            "hit",
            b.scale,
            insets,
            b.width,
            self.mobile.ui.utility_offset_y,
        );
        let p = area.local_point([t.location.x as f32, t.location.y as f32], b.scale);
        if let Some((owner, start, grab_offset, mut moved)) = self.mobile.ui.quick_keys_drag
            && owner == t.id
        {
            match t.phase {
                TouchPhase::Moved => {
                    if (p[0] - start[0]).hypot(p[1] - start[1]) > 5.0 {
                        moved = true;
                    }
                    if moved {
                        self.mobile
                            .ui
                            .move_quick_keys(b.width, b.height, grab_offset, p);
                    }
                    self.mobile.ui.quick_keys_drag = Some((owner, start, grab_offset, moved));
                    return Ok(true);
                }
                TouchPhase::Ended => {
                    self.mobile.ui.quick_keys_drag = None;
                    self.mobile.controls.consume_ignored(t.id, true);
                    if moved {
                        self.mobile.controls.settings.quick_keys_pos =
                            self.mobile.ui.quick_keys_pos;
                        self.settings.touch.quick_keys_pos = self.mobile.ui.quick_keys_pos;
                        let _ = self.mobile.controls.settings.save_home(&Self::game_dir());
                    } else {
                        self.mobile.ui.expanded = !self.mobile.ui.expanded;
                    }
                    return Ok(true);
                }
                _ => {
                    self.mobile.ui.quick_keys_drag = None;
                    self.mobile.controls.consume_ignored(t.id, true);
                    return Ok(true);
                }
            }
        }
        if t.phase == TouchPhase::Moved {
            return Ok(false);
        }
        if t.phase == TouchPhase::Started
            && !self.mobile.ui.owns_relative(t.id)
            && !self.mobile.ui.owns_gesture(t.id)
            && let Some(origin) = self.mobile.ui.hit_quick_keys_handle(b.width, b.height, p)
        {
            self.mobile.controls.clear();
            self.mobile.controls.ignore(t.id);
            self.mobile.ui.quick_keys_drag = Some((
                t.id,
                p,
                [p[0] - origin[0], p[1] - origin[1]],
                false,
            ));
            return Ok(true);
        }
        // The button layout and pointer share the hub's safe-area coordinates.
        if t.phase == TouchPhase::Started
            && !self.mobile.ui.owns_relative(t.id)
            && !self.mobile.ui.owns_gesture(t.id)
            && let Some(action) = self
                .mobile
                .ui
                .action(b.width, b.height, p, self.pad_in_menu())
        {
            {
                self.mobile.controls.clear();
                self.mobile.controls.ignore(t.id);
                match action {
                    Action::LatchF3 => {
                        let was = self.mobile.ui.key_held(KeyCode::F3);
                        self.mobile.ui.f3_latched = !self.mobile.ui.f3_latched;
                        let now = self.mobile.ui.key_held(KeyCode::F3);
                        if !was && now {
                            self.physical_keys.insert(KeyCode::F3);
                            self.debug_key(KeyCode::F3, KeyAction::Press);
                        }
                        if was && !now {
                            self.android_key_up(KeyCode::F3);
                        }
                    }
                    Action::Pick => {
                        self.play_mouse(MouseButton::Middle, true)?;
                        self.play_mouse(MouseButton::Middle, false)?;
                    }
                    Action::DebugCombo(key) => {
                        let held = self.mobile.ui.key_held(KeyCode::F3);
                        if !held {
                            self.debug_key(KeyCode::F3, KeyAction::Press);
                        }
                        self.debug_key(key, KeyAction::Press);
                        self.debug_key(key, KeyAction::Release);
                        if !held {
                            self.debug_key(KeyCode::F3, KeyAction::Release);
                        }
                    }
                    Action::MouseButton(right) => {
                        if self.mobile.ui.press_mouse(t.id, right) {
                            self.android_menu_mouse(events, id, right, true)?;
                        }
                    }
                    Action::VirtualMouse => {
                        for right in self.mobile.ui.release_all_mouse() {
                            self.android_menu_mouse(events, id, right, false)?;
                        }
                        self.toggle_virtual_mouse();
                    }
                    Action::ToggleGui => self.toggle_gui_visibility(),
                    Action::More => self.mobile.ui.expanded = !self.mobile.ui.expanded,
                    Action::CustomHud => {
                        self.mobile.ui.expanded = false;
                        self.android_touch_haptic(14);
                        horizon_client::android::open_control_editor();
                    }
                    Action::CycleRes => {
                        let cur = self.settings.horizon.resolution_scale.clamp(20, 100);
                        let next = if cur <= 20 {
                            100
                        } else {
                            (cur.saturating_sub(10)).max(20)
                        };
                        self.settings.horizon.resolution_scale = next;
                        self.mobile.ui.resolution_scale.set(next);
                        self.apply_settings();
                        self.settings.save(&Self::options_path());
                        self.android_touch_haptic(12);
                    }
                    Action::Keyboard => {
                        if mobile_platform::active() {
                            mobile_platform::hide();
                        } else {
                            self.android_show_keyboard();
                        }
                    }
                    Action::Key(key) => {
                        if key == KeyCode::Escape {
                            mobile_platform::hide();
                            self.pad_back()?;
                        } else if matches!(
                            key,
                            KeyCode::Tab | KeyCode::ShiftLeft | KeyCode::ControlLeft | KeyCode::AltLeft
                        ) {
                            let down = if key == KeyCode::Tab {
                                if self.physical_keys.remove(&key) {
                                    false
                                } else {
                                    self.physical_keys.insert(key);
                                    true
                                }
                            } else {
                                self.mobile.ui.toggle_modifier(key)
                            };
                            if !self.pad_in_menu() {
                                self.mapped_key(
                                    key,
                                    down,
                                    false,
                                    key,
                                    horizon_client::held::Source::Keyboard,
                                )?;
                            }
                        } else {
                            if !self.mobile.ui.key_down(t.id, key) {
                                return Ok(true);
                            }
                            self.physical_keys.insert(key);
                            if !self.debug_key(key, KeyAction::Press) {
                                self.key_pressed(key, key)?;
                            }
                            if matches!(key, KeyCode::KeyT | KeyCode::Slash)
                                && self.screen == Screen::Chat
                            {
                                self.android_show_keyboard();
                            }
                        }
                    }
                }
            }
            return Ok(true);
        }
        let _ = (events, id);
        Ok(false)
    }

    /// Text from the Android keyboard while a preset naming field has focus.
    /// Both naming dialogs (the editor's save-as and the hub's copy) type here
    /// instead of showing a keyboard inside the dialog.
    fn android_preset_typing(&mut self, out: &Output) -> bool {
        if self.android_label_typing(out) {
            if horizon_client::android_control_ui::output_dismisses(out) {
                mobile_platform::hide();
            }
            return true;
        }
        let handled = horizon_client::android_control_ui::apply_editor_or_preset_output(
            self.mobile.controls.editor.as_mut(),
            self.mobile.ui.preset_dialog.as_mut(),
            out,
        );
        if handled && horizon_client::android_control_ui::output_dismisses(out) {
            mobile_platform::hide();
        }
        handled
    }

    pub(super) fn android_key_up(&mut self, key: KeyCode) {
        if self.mobile.custom_keys.contains(&key) {
            return;
        }
        self.physical_keys.remove(&key);
        self.keys.remove(&key);
        self.debug_key(key, KeyAction::Release);
    }
    pub(super) fn android_release_touch_keys(&mut self, cancelled: bool) {
        self.mobile.ui.clear_modifiers();
        if cancelled && matches!(self.screen, Screen::Inventory | Screen::Creative) {
            self.inv_clicks = Default::default();
            self.inv_drag = None;
            self.creative_screen.release();
            self.loom_release();
        }
        self.mobile.ui.cancel_relative();
        for right in self.mobile.ui.release_all_mouse() {
            let button = if right {
                MouseButton::Right
            } else {
                MouseButton::Left
            };
            if let Err(error) = self.android_custom_mouse(button, false) {
                log::warn!("Release virtual mouse: {error}");
            }
        }

        if cancelled {
            self.mobile.hardware_keys.clear();
            mobile_platform::cancel_vibration();
            self.mobile.controls.clear();
            self.mobile.touch_aim = None;
            let rel = self.mobile.touch_hud.release_all(true);
            self.dispatch_new_control_events(rel);
        }
        self.android_custom_events();
        for key in self.mobile.ui.release_keys() {
            if cancelled && key == KeyCode::F3 {
                self.physical_keys.remove(&key);
                self.debug_keys.modifier_down = false;
                self.debug_keys.used_debug_key_as_modifier = false;
                if self.screen == Screen::GameModeSwitcher {
                    self.close_gamemode_switcher(false);
                }
            } else {
                self.android_key_up(key);
            }
        }
    }
    fn android_menu_touch_release(&mut self, phase: TouchPhase) {
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            self.ui.options.release_touch_focus();
            self.cursor = (-1., -1.);
        }
    }
    pub(super) fn android_menu_touch(
        &mut self,
        t: &Touch,
        events: &dyn super::event_loop::EventLoopCtl,
        id: WindowId,
    ) {
        self.android_sync_pointer();
        let point = [t.location.x as f32, t.location.y as f32];
        if self.touch_menu_owns(t.id)
            || (self.screen == Screen::Options
                && (!self.mobile.ui.virtual_mouse
                    || t.phase == TouchPhase::Started && self.on_wardrobe_preview(point)))
        {
            let [w, h] = self.touch_size();
            let slop = horizon_client::touch::slop(w as f32, h as f32);
            self.touch_menu_pointer(events, id, t, point, slop);
            self.android_menu_touch_release(t.phase);
            return;
        }
        if self.mobile.ui.virtual_mouse {
            self.android_virtual_touch(t, events, id);
            return;
        }
        let Some(b) = self.gui_batch() else {
            return;
        };
        let (x, y) = self.interface_point([t.location.x as f32, t.location.y as f32], b.scale);
        let p = [x, y];
        let track = self.on_scrollbar([t.location.x as f32, t.location.y as f32]);
        // A list of sliders scrolls under a thumb: a slider takes the finger only moving clearly
        // sideways (`TouchPointer::prefer_slider`'s rule).
        // Every screen's: a finger that starts dragging scrolls, and changes nothing unless it goes
        // clearly sideways on a slider.
        self.mobile.ui.defer_sliders = true;
        self.mobile.ui.slider_slop = 12.0 / b.scale;
        let direct = self.mobile.ui.direct_pointer(t.id, p, t.phase, track);
        if let Some(start) = self.mobile.ui.take_slider_press() {
            self.handle_window_event(
                events,
                id,
                WindowEvent::CursorMoved {
                    device_id: t.device_id,
                    position: self.interface_window_point((start[0], start[1]), b.scale),
                },
                InputOrigin::User,
            );
            self.handle_window_event(
                events,
                id,
                WindowEvent::MouseInput {
                    device_id: t.device_id,
                    button: MouseButton::Left,
                    state: ElementState::Pressed,
                },
                InputOrigin::User,
            );
        }
        self.handle_window_event(
            events,
            id,
            WindowEvent::CursorMoved {
                device_id: t.device_id,
                position: t.location,
            },
            InputOrigin::User,
        );
        if direct {
            if t.phase != TouchPhase::Moved {
                self.handle_window_event(
                    events,
                    id,
                    WindowEvent::MouseInput {
                        device_id: t.device_id,
                        button: MouseButton::Left,
                        state: if t.phase == TouchPhase::Started {
                            ElementState::Pressed
                        } else {
                            ElementState::Released
                        },
                    },
                    InputOrigin::User,
                );
            }
            self.keyboard_after_tap(t, [t.location.x as f32, t.location.y as f32]);
            self.android_menu_touch_release(t.phase);
            return;
        }
        let gesture =
            self.mobile
                .ui
                .gesture(t.id, [t.location.x as f32, t.location.y as f32], t.phase);
        // Gesture deltas are physical pixels / 30; lists scroll 18 GUI pixels
        // per wheel step. Convert once, independent of display GUI scale.
        let gesture = match gesture {
            Gesture::Scroll(y) => Gesture::Scroll(y * 30. / (b.scale * 18.)),
            other => other,
        };
        match gesture {
            Gesture::Tap => {
                let field = mobile_platform::field_at(p);
                for state in [ElementState::Pressed, ElementState::Released] {
                    self.handle_window_event(
                        events,
                        id,
                        WindowEvent::MouseInput {
                            device_id: t.device_id,
                            button: MouseButton::Left,
                            state,
                        },
                        InputOrigin::User,
                    );
                }
                // A tap that opened a screen did not tap its focused box (Create New World's name).
                let opened = self.keyboard_after_tap(t, [t.location.x as f32, t.location.y as f32]);
                if (field && !opened) || self.sign_edit.is_some() {
                    self.android_show_keyboard();
                }
            }
            Gesture::Scroll(y) if self.screen == Screen::Options => {
                self.ui
                    .options
                    .scroll_at(&self.settings, (b.width, b.height), (p[0], p[1]), y);
            }
            Gesture::Scroll(y) => self.handle_window_event(
                events,
                id,
                WindowEvent::MouseWheel {
                    device_id: t.device_id,
                    delta: MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(
                        0.,
                        f64::from(y * 30. / self.settings.mouse_wheel_sensitivity.max(0.01)),
                    )),
                    phase: TouchPhase::Moved,
                },
                InputOrigin::User,
            ),
            Gesture::None => {}
        }
        self.android_menu_touch_release(t.phase);
    }
    pub(super) fn android_virtual_touch(
        &mut self,
        t: &Touch,
        events: &dyn super::event_loop::EventLoopCtl,
        id: WindowId,
    ) {
        let Some(b) = self.gui_batch() else {
            return;
        };
        let position = self.mobile.ui.relative_touch(
            t.id,
            [t.location.x as f32 / b.scale, t.location.y as f32 / b.scale],
            t.phase,
            [self.cursor.0, self.cursor.1],
            [b.width, b.height],
            self.mobile.controls.settings.virtual_mouse_sensitivity,
            !self.mobile.ui.mouse_held(),
        );
        self.cursor = (position[0], position[1]);
        self.handle_window_event(
            events,
            id,
            WindowEvent::CursorMoved {
                device_id: t.device_id,
                position: self.interface_window_point(self.cursor, b.scale),
            },
            InputOrigin::User,
        );
        if t.phase == TouchPhase::Ended {
            self.android_virtual_mouse_clicks(events);
        }
        if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)
            && self.capture_virtual_cursor_pos([b.width, b.height])
        {
            let _ = self.mobile.controls.settings.save_home(&Self::game_dir());
        }
    }
    pub(super) fn android_virtual_mouse_clicks(
        &mut self,
        events: &dyn super::event_loop::EventLoopCtl,
    ) {
        if !self.focused || !self.mobile.ui.virtual_mouse {
            self.mobile.ui.cancel_relative();
            for right in self.mobile.ui.release_all_mouse() {
                if let Some(id) = self.window.as_ref().map(|w| w.id())
                    && let Err(error) = self.android_menu_mouse(events, id, right, false)
                {
                    log::warn!("Release virtual mouse: {error}");
                }
            }
            return;
        }
        if !self.pad_in_menu() {
            return;
        }
        let Some(right) = self.mobile.ui.relative_click(true) else {
            return;
        };
        let button = if right {
            MouseButton::Right
        } else {
            MouseButton::Left
        };
        if matches!(self.screen, Screen::Inventory | Screen::Creative) {
            if let Err(e) = self
                .android_custom_mouse(button, true)
                .and_then(|()| self.android_custom_mouse(button, false))
            {
                log::warn!("Virtual mouse click: {e}");
            }
        } else if let Some(id) = self.window.as_ref().map(|w| w.id()) {
            for state in [ElementState::Pressed, ElementState::Released] {
                self.handle_window_event(
                    events,
                    id,
                    WindowEvent::MouseInput {
                        device_id: DeviceId::dummy(),
                        state,
                        button,
                    },
                    InputOrigin::User,
                );
            }
        }
        if !right {
            self.touch_field_click();
            if self.on_text_field() == Some(true) {
                self.android_show_keyboard();
            }
        }
    }
}

struct SyntheticLoop;
impl super::event_loop::EventLoopCtl for SyntheticLoop {
    fn exit(&self) {}
    fn set_control_flow(&self, _: winit::event_loop::ControlFlow) {}
}

impl Game<'_> {
    pub(super) fn touch_entity_accepts_use(&mut self) -> bool {
        if [
            self.boat_hit().map(|h| h.1),
            self.cart_hit().map(|h| h.1),
            self.armor_stand_hit().map(|h| h.1),
            self.frame_hit().map(|h| h.1),
        ]
        .into_iter()
        .flatten()
        .any(|distance| self.before_block(distance))
        {
            return true;
        }
        self.mob_hit()
            .filter(|(_, distance, _)| self.before_block(*distance))
            .is_some_and(|(i, _, _)| {
                self.remote_mob_would_take(i, horizon_client::first_person::Hand::Main)
                    || self.remote_mob_would_take(i, horizon_client::first_person::Hand::Off)
            })
    }
    pub(super) fn touch_context_use(&mut self) -> bool {
        if self.touch_entity_accepts_use()
            || [
                self.boat_hit().map(|h| h.1),
                self.cart_hit().map(|h| h.1),
                self.armor_stand_hit().map(|h| h.1),
                self.frame_hit().map(|h| h.1),
            ]
            .into_iter()
            .flatten()
            .any(|d| self.before_block(d))
        {
            return true;
        }
        let Some(hit) = self.pick() else {
            return false;
        };
        let state = self.world.block(hit.pos[0], hit.pos[1], hit.pos[2]);
        let b = self.res.behaviours();
        let data = b.data(state);
        let p = b.props;
        let table = &b.table;
        use horizon_world::level::classes::Class;
        data.chain.iter().any(|c| match c {
            Class::Door | Class::TrapDoor => {
                data.set_type.as_ref().is_some_and(|s| s.can_open_by_hand)
            }
            Class::Cake | Class::CandleCake => {
                self.creative
                    || self
                        .player
                        .as_ref()
                        .is_some_and(|p| p.health.food.food < 20)
            }
            Class::Composter => table.int(state, p.level) == 8,
            Class::CaveVines | Class::CaveVinesPlant => table.bool(state, p.berries),
            Class::SweetBerryBush => table.int(state, p.age) > 1,
            Class::Repeater | Class::Comparator | Class::DaylightDetector | Class::RedstoneWire => {
                self.mode != horizon_client::command::args::GameMode::Adventure
            }
            Class::FenceGate
            | Class::Button
            | Class::Lever
            | Class::Note
            | Class::Bell
            | Class::FlowerPot
            | Class::DragonEgg
            | Class::AbstractBed
            | Class::RespawnAnchor
            | Class::AbstractFurnace
            | Class::Anvil
            | Class::Barrel
            | Class::Beacon
            | Class::BrewingStand
            | Class::CartographyTable
            | Class::Chest
            | Class::Crafter
            | Class::CraftingTable
            | Class::Dispenser
            | Class::EnchantingTable
            | Class::EnderChest
            | Class::Grindstone
            | Class::Hopper
            | Class::Loom
            | Class::ShulkerBox
            | Class::Sign
            | Class::SmithingTable
            | Class::Stonecutter
            | Class::Lectern => true,
            _ => false,
        })
    }
}

#[cfg(test)]
mod controls_drawn_tests {
    use super::controls_drawn;

    #[test]
    fn the_in_world_controls_do_not_draw_outside_a_world() {
        // The loading screen's handoff: no menu yet, no player.
        assert!(!controls_drawn(false, false, false));
        // A frame before the controls learned the title is a menu.
        assert!(!controls_drawn(true, false, false));
        assert!(!controls_drawn(false, true, true));
    }

    #[test]
    fn the_controls_draw_in_a_world_and_in_a_menu() {
        assert!(controls_drawn(false, false, true));
        assert!(controls_drawn(true, true, false));
    }
}

/// Logs the hub's layout inputs where it is drawn (`side` "draw") and where a touch is tested
/// against it ("hit") when they change: the "H" and "..." buttons were drawn and hit apart on a
/// phone with a camera cutout after sync 7, with no cause found in the code. Each side logs once
/// per change, so the log shows what differs between the two.
fn note_hub_layout(side: &'static str, scale: f32, insets: [f32; 4], width: f32, offset: f32) {
    static LAST: std::sync::Mutex<[Option<String>; 2]> = std::sync::Mutex::new([None, None]);
    let line = format!("scale {scale} insets {insets:?} width {width} utility offset {offset}");
    let slot = usize::from(side == "hit");
    let mut last = LAST
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if last[slot].as_deref() != Some(line.as_str()) {
        log::info!("Horizon: touch hub {side}: {line}");
        last[slot] = Some(line);
    }
}
