package live.starexx;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.graphics.drawable.ColorDrawable;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.text.Editable;
import android.text.InputType;
import android.text.TextWatcher;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.CompoundButton;
import android.widget.EditText;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.RadioButton;
import android.widget.RadioGroup;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.Switch;
import android.widget.TextView;
import android.widget.Toast;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Native Android Controls Editor using Noto Sans (system sans-serif), #222 (30% opacity)
 * backdrop, native Switch / SeekBar / RadioButton / CheckBox / bottom-outlined EditText /
 * ModalDrawer-style relative sidebars, and compact <control_name>.json persistence.
 * Zero sound effects, no MCPE/Classic styles, no Bedrock images.
 */
public final class ControlEditorActivity extends Activity {
    private static final int PICK_IMAGE = 5101;
    private static final String PREFS_NAME = "app_prefs";
    private static final String PREF_ACTIVE_MAP = "active_controlmap";
    private static final int BG_BACKDROP = 0x99333333; // #333 at 60% opacity over Game screen
    private static final String DEFAULT_JSON_URL = "https://raw.githubusercontent.com/RTLauncher/android/main/controls/default.json";
    private static final int PANEL_BG = 0xFF111111;    // solid #111, no transparency
    private static final int PANEL_BORDER = 0xFF2A2A2A;
    private static final int ACCENT = 0xFFF0323E;
    private static final int ACCENT_TRACK = 0x80F0323E;
    private static final int DEFAULT_BTN_COLOR = 0x99000000; // black at 60% opacity
    private static final int DEFAULT_STROKE_COLOR = 0xFFFFFFFF;

    private static final String[] KEY_MAPPINGS = {
        "UNKNOWN",
        "MOUSE_LEFT", "MOUSE_RIGHT", "MOUSE_MIDDLE",
        "SPECIAL_MOUSE", "SPECIAL_GUI", "SPECIAL_KEYBOARD",
        "W", "A", "S", "D", "SPACE",
        "LEFT_SHIFT", "RIGHT_SHIFT", "LEFT_CONTROL", "RIGHT_CONTROL",
        "LEFT_ALT", "RIGHT_ALT", "TAB", "ESCAPE", "ENTER", "BACKSPACE",
        "Q", "E", "R", "T", "Y", "U", "I", "O", "P",
        "F", "G", "H", "J", "K", "L",
        "Z", "X", "C", "V", "B", "N", "M",
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "0",
        "F1", "F2", "F3", "F4", "F5", "F6",
        "F7", "F8", "F9", "F10", "F11", "F12",
        "SLASH", "PERIOD", "COMMA", "MINUS", "EQUAL", "GRAVE_ACCENT",
        "UP", "DOWN", "LEFT", "RIGHT"
    };

    private Typeface noto;
    private FrameLayout root;
    private EditorCanvas canvas;
    private View drawerScrim;
    private LinearLayout drawerPanel;
    private LinearLayout floatingActions;
    private final List<ControlBtn> buttons = new ArrayList<>();
    private final List<ControlStick> sticks = new ArrayList<>();
    private final Map<String, Bitmap> bitmapCache = new HashMap<>();

    private ControlBtn selectedBtn;
    private ControlStick selectedStick;
    private EditText activePxEdit;
    private EditText activePyEdit;
    private boolean updatingCoords;
    private String activeName = "default";
    private String lastSavedSnapshot = "";
    private boolean drawerOpen;
    private boolean contextDrawerOpen;
    private boolean pickingForStick;

    private static final class ControlBtn {
        String name = "NEW";
        float cx = 0.5f;
        float cy = 0.5f;
        float w = 64f;
        float h = 64f;
        String[] map = {"UNKNOWN", "UNKNOWN", "UNKNOWN", "UNKNOWN"};
        int bgColor = DEFAULT_BTN_COLOR;
        int strokeColor = DEFAULT_STROKE_COLOR;
        int strokeWidth = 0; // 0..100 %
        int cornerRadius = 0; // 0..100 %
        int opacity = 100; // 0..100 %
        boolean inGame = true;
        boolean inMenus = true;
        boolean toggleable = false;
        boolean mousePassThru = false;
        boolean swipeable = false;
        boolean aim = false;
        String image = "";

        ControlBtn copy() {
            ControlBtn c = new ControlBtn();
            c.name = name;
            c.cx = Math.min(0.95f, cx + 0.04f);
            c.cy = Math.min(0.95f, cy + 0.04f);
            c.w = w;
            c.h = h;
            c.map = Arrays.copyOf(map, 4);
            c.bgColor = bgColor;
            c.strokeColor = strokeColor;
            c.strokeWidth = strokeWidth;
            c.cornerRadius = cornerRadius;
            c.opacity = opacity;
            c.inGame = inGame;
            c.inMenus = inMenus;
            c.toggleable = toggleable;
            c.mousePassThru = mousePassThru;
            c.swipeable = swipeable;
            c.aim = aim;
            c.image = image;
            return c;
        }
    }

    private static final class ControlStick {
        float cx = 0.2f;
        float cy = 0.72f;
        float w = 150f;
        float h = 150f;
        int bgColor = DEFAULT_BTN_COLOR;
        int strokeColor = DEFAULT_STROKE_COLOR;
        int strokeWidth = 0; // 0..100 %
        int opacity = 100; // 0..100 %
        boolean inGame = true;
        boolean inMenus = true;
        boolean forwardLock = false;
        boolean absoluteTracking = false;
        boolean floating = false;
        String image = "";

        ControlStick copy() {
            ControlStick c = new ControlStick();
            c.cx = Math.min(0.95f, cx + 0.06f);
            c.cy = cy;
            c.w = w;
            c.h = h;
            c.bgColor = bgColor;
            c.strokeColor = strokeColor;
            c.strokeWidth = strokeWidth;
            c.opacity = opacity;
            c.inGame = inGame;
            c.inMenus = inMenus;
            c.forwardLock = forwardLock;
            c.absoluteTracking = absoluteTracking;
            c.floating = floating;
            c.image = image;
            return c;
        }
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        getWindow().setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));
        if (Build.VERSION.SDK_INT >= 31) {
            try {
                getWindow().addFlags(WindowManager.LayoutParams.FLAG_BLUR_BEHIND);
                WindowManager.LayoutParams wlp = getWindow().getAttributes();
                wlp.setBlurBehindRadius(5);
                getWindow().setAttributes(wlp);
            } catch (Throwable ignored) {
            }
        }
        noto = Typeface.create("sans-serif", Typeface.NORMAL);

        SharedPreferences prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE);
        String savedFile = prefs.getString(PREF_ACTIVE_MAP, "default.json");
        try {
            File activeFile = new File(controlsDir(), "active.txt");
            if (activeFile.isFile()) {
                String fromDisk = new String(readAll(new FileInputStream(activeFile)), StandardCharsets.UTF_8).trim();
                if (!fromDisk.isEmpty()) savedFile = fromDisk;
            }
        } catch (Throwable ignored) {}
        activeName = stripJsonExt(savedFile);
        if (activeName.isEmpty()) {
            activeName = "default";
        }
        loadControlMap(controlsFile(activeName), true);
        lastSavedSnapshot = serializeSnapshot();

        root = new FrameLayout(this);
        root.setBackgroundColor(BG_BACKDROP);
        silence(root);

        canvas = new EditorCanvas();
        root.addView(canvas, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));

        drawerScrim = new View(this);
        drawerScrim.setBackgroundColor(0x00000000);
        drawerScrim.setVisibility(View.GONE);
        silence(drawerScrim);
        drawerScrim.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                closeSidebars();
            }
        });
        root.addView(drawerScrim, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));

        floatingActions = new LinearLayout(this);
        floatingActions.setOrientation(LinearLayout.HORIZONTAL);
        floatingActions.setVisibility(View.GONE);
        silence(floatingActions);
        root.addView(floatingActions, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT));

        drawerPanel = new LinearLayout(this);
        drawerPanel.setOrientation(LinearLayout.VERTICAL);
        drawerPanel.setBackgroundColor(PANEL_BG);
        drawerPanel.setVisibility(View.GONE);
        drawerPanel.setClickable(true);
        silence(drawerPanel);
        root.addView(drawerPanel, new FrameLayout.LayoutParams(
                dp(276), ViewGroup.LayoutParams.MATCH_PARENT, Gravity.END));

        setContentView(root);
        try { hideBars(); } catch (Throwable ignored) {}
    }

    @Override
    protected void onResume() {
        super.onResume();
        try { hideBars(); } catch (Throwable ignored) {}
    }

    @Override
    public void finish() {
        super.finish();
        overridePendingTransition(0, 0);
    }

    @SuppressWarnings("deprecation")
    private void hideBars() {
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController c = getWindow().getInsetsController();
            if (c != null) {
                c.hide(WindowInsets.Type.systemBars());
                c.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
        }
    }

    private void silence(View v) {
        if (v == null) return;
        v.setSoundEffectsEnabled(false);
        if (v instanceof ViewGroup) {
            ViewGroup vg = (ViewGroup) v;
            for (int i = 0; i < vg.getChildCount(); i++) {
                silence(vg.getChildAt(i));
            }
        }
    }

    private int dp(float v) {
        return Math.round(TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()));
    }

    private File controlsDir() {
        String shared = null;
        try { shared = MainActivity.sharedFolder(this); } catch (Throwable ignored) {}
        File base = shared != null ? new File(shared) : getFilesDir();
        File dir = new File(base, "config/controls");
        if (!dir.exists()) {
            dir.mkdirs();
        }
        return dir;
    }

    private File imagesDir() {
        File dir = new File(controlsDir(), "images");
        if (!dir.exists()) {
            dir.mkdirs();
        }
        return dir;
    }

    private File controlsFile(String name) {
        String clean = sanitizeFileName(name);
        if (clean.isEmpty()) clean = "default";
        return new File(controlsDir(), clean + ".json");
    }

    private static String stripJsonExt(String name) {
        if (name == null) return "";
        String s = name.trim();
        if (s.toLowerCase(Locale.ROOT).endsWith(".json")) {
            s = s.substring(0, s.length() - 5);
        }
        return s;
    }

    private static String sanitizeFileName(String raw) {
        if (raw == null) return "";
        String s = stripJsonExt(raw).trim().replace('/', '_').replace('\\', '_');
        if (s.equals(".") || s.equals("..")) return "default";
        return s;
    }

    private static String toHex(int color) {
        return String.format(Locale.ROOT, "#%08X", color);
    }

    private static int parseHex(String text, int fallback) {
        if (text == null) return fallback;
        String s = text.trim();
        if (s.startsWith("#")) s = s.substring(1);
        try {
            if (s.length() == 3) {
                s = "FF" + s.charAt(0) + s.charAt(0) + s.charAt(1) + s.charAt(1)
                        + s.charAt(2) + s.charAt(2);
            } else if (s.length() == 4) {
                s = "" + s.charAt(0) + s.charAt(0) + s.charAt(1) + s.charAt(1)
                        + s.charAt(2) + s.charAt(2) + s.charAt(3) + s.charAt(3);
            } else if (s.length() == 6) {
                s = "FF" + s;
            }
            if (s.length() != 8) return fallback;
            return (int) Long.parseLong(s, 16);
        } catch (Throwable ignored) {
            return fallback;
        }
    }

    private static int applyOpacity(int color, int opacityPct) {
        int a = Color.alpha(color);
        int outA = Math.max(0, Math.min(255, Math.round(a * (opacityPct / 100f))));
        return Color.argb(outA, Color.red(color), Color.green(color), Color.blue(color));
    }

    private Bitmap loadBitmap(String fileName) {
        if (fileName == null || fileName.isEmpty()) return null;
        if (bitmapCache.containsKey(fileName)) return bitmapCache.get(fileName);
        File f = new File(imagesDir(), fileName);
        if (!f.isFile()) return null;
        Bitmap bmp = BitmapFactory.decodeFile(f.getPath());
        if (bmp != null) bitmapCache.put(fileName, bmp);
        return bmp;
    }

    private void seedDefaults() {
        buttons.clear();
        sticks.clear();
        addPresetBtn("DEBUG", 0.067f, 0.037f, 90f, 32f, "F3", true, false, false);
        addPresetBtn("CHAT", 0.162f, 0.037f, 90f, 32f, "T", true, false, false);
        addPresetBtn("ESCAPE", 0.258f, 0.037f, 90f, 32f, "ESCAPE", true, false, false);
        addPresetBtn("TAB", 0.354f, 0.037f, 90f, 32f, "TAB", true, false, false);
        addPresetBtn("3RD", 0.067f, 0.112f, 90f, 32f, "F5", true, false, false);
        addPresetBtn("MOUSE", 0.95f, 0.037f, 90f, 32f, "SPECIAL_MOUSE", false, true, false);
        addPresetBtn("PRI", 0.055f, 0.651f, 50f, 50f, "MOUSE_LEFT", true, false, false);
        addPresetBtn("▲", 0.108f, 0.651f, 50f, 50f, "W", true, false, false);
        addPresetBtn("SEC", 0.161f, 0.651f, 50f, 50f, "MOUSE_RIGHT", true, false, false);
        addPresetBtn("◄", 0.055f, 0.769f, 50f, 50f, "A", true, false, false);
        addPresetBtn("◇", 0.108f, 0.769f, 50f, 50f, "LEFT_SHIFT", true, false, true);
        addPresetBtn("►", 0.161f, 0.769f, 50f, 50f, "D", true, false, false);
        addPresetBtn("GUI", 0.055f, 0.887f, 50f, 50f, "SPECIAL_GUI", true, false, false);
        addPresetBtn("▼", 0.108f, 0.887f, 50f, 50f, "S", true, false, false);
        addPresetBtn("INV", 0.161f, 0.887f, 50f, 50f, "E", true, false, false);
        addPresetBtn("⬛", 0.881f, 0.74f, 50f, 50f, "SPACE", true, false, false);
        addPresetBtn("BACK", 0.95f, 0.112f, 90f, 32f, "ESCAPE", false, true, false);
    }

    private void addPresetBtn(String name, float cx, float cy, float w, float h, String key,
                              boolean inGame, boolean inMenus, boolean toggleable) {
        ControlBtn b = new ControlBtn();
        b.name = name;
        b.cx = cx;
        b.cy = cy;
        b.w = w;
        b.h = h;
        b.map[0] = key;
        b.inGame = inGame;
        b.inMenus = inMenus;
        b.toggleable = toggleable;
        buttons.add(b);
    }

    private void loadControlMap(File file, boolean allowSeed) {
        if (!file.isFile()) {
            if (allowSeed) seedDefaults();
            return;
        }
        try {
            byte[] bytes = readAll(new FileInputStream(file));
            JSONObject rootObj = new JSONObject(new String(bytes, StandardCharsets.UTF_8));
            buttons.clear();
            sticks.clear();
            JSONArray ba = rootObj.optJSONArray("b");
            if (ba != null) {
                for (int i = 0; i < ba.length(); i++) {
                    JSONObject o = ba.getJSONObject(i);
                    ControlBtn b = new ControlBtn();
                    b.name = o.optString("n", "NEW");
                    b.cx = (float) o.optDouble("x", 0.5);
                    b.cy = (float) o.optDouble("y", 0.5);
                    b.w = (float) o.optDouble("w", 64.0);
                    b.h = (float) o.optDouble("h", 64.0);
                    JSONArray ma = o.optJSONArray("m");
                    if (ma != null) {
                        for (int k = 0; k < 4 && k < ma.length(); k++) {
                            b.map[k] = ma.optString(k, "UNKNOWN");
                        }
                    }
                    b.bgColor = parseHex(o.optString("bg", "#99000000"), DEFAULT_BTN_COLOR);
                    b.strokeColor = parseHex(o.optString("sc", "#FFFFFFFF"), DEFAULT_STROKE_COLOR);
                    b.strokeWidth = o.optInt("sw", 0);
                    b.cornerRadius = o.optInt("cr", 0);
                    b.opacity = o.optInt("op", 100);
                    b.inGame = o.optInt("ig", 1) != 0;
                    b.inMenus = o.optInt("im", 1) != 0;
                    b.toggleable = o.optInt("tg", 0) != 0;
                    b.mousePassThru = o.optInt("mp", 0) != 0;
                    b.swipeable = o.optInt("sp", 0) != 0;
                    b.aim = o.optInt("am", 0) != 0;
                    b.image = o.optString("img", "");
                    buttons.add(b);
                }
            }
            JSONArray ja = rootObj.optJSONArray("j");
            if (ja != null) {
                for (int i = 0; i < ja.length(); i++) {
                    JSONObject o = ja.getJSONObject(i);
                    ControlStick j = new ControlStick();
                    j.cx = (float) o.optDouble("x", 0.2);
                    j.cy = (float) o.optDouble("y", 0.72);
                    j.w = (float) o.optDouble("w", 150.0);
                    j.h = (float) o.optDouble("h", 150.0);
                    j.bgColor = parseHex(o.optString("bg", "#99000000"), DEFAULT_BTN_COLOR);
                    j.strokeColor = parseHex(o.optString("sc", "#FFFFFFFF"), DEFAULT_STROKE_COLOR);
                    j.strokeWidth = o.optInt("sw", 0);
                    j.opacity = o.optInt("op", 100);
                    j.inGame = o.optInt("ig", 1) != 0;
                    j.inMenus = o.optInt("im", 1) != 0;
                    j.forwardLock = o.optInt("fl", 0) != 0;
                    j.absoluteTracking = o.optInt("at", 0) != 0;
                    j.floating = o.optInt("ft", 0) != 0;
                    j.image = o.optString("img", "");
                    sticks.add(j);
                }
            }
        } catch (Throwable e) {
            Toast.makeText(this, "Could not load controlmap: " + e.getMessage(), Toast.LENGTH_SHORT).show();
            if (allowSeed) seedDefaults();
        }
    }

    private String serializeSnapshot() {
        try {
            JSONObject out = new JSONObject();
            JSONArray ba = new JSONArray();
            for (ControlBtn b : buttons) {
                JSONObject o = new JSONObject();
                o.put("n", b.name);
                o.put("x", round3(b.cx));
                o.put("y", round3(b.cy));
                o.put("w", round1(b.w));
                o.put("h", round1(b.h));
                JSONArray ma = new JSONArray();
                for (int k = 0; k < 4; k++) ma.put(b.map[k]);
                o.put("m", ma);
                if (!b.image.isEmpty()) {
                    o.put("img", b.image);
                } else {
                    o.put("bg", toHex(b.bgColor));
                    o.put("sc", toHex(b.strokeColor));
                    if (b.strokeWidth != 0) o.put("sw", b.strokeWidth);
                    if (b.cornerRadius != 0) o.put("cr", b.cornerRadius);
                }
                if (b.opacity != 100) o.put("op", b.opacity);
                if (!b.inGame) o.put("ig", 0);
                if (!b.inMenus) o.put("im", 0);
                if (b.toggleable) o.put("tg", 1);
                if (b.mousePassThru) o.put("mp", 1);
                if (b.swipeable) o.put("sp", 1);
                if (b.aim) o.put("am", 1);
                ba.put(o);
            }
            JSONArray ja = new JSONArray();
            for (ControlStick j : sticks) {
                JSONObject o = new JSONObject();
                o.put("x", round3(j.cx));
                o.put("y", round3(j.cy));
                o.put("w", round1(j.w));
                o.put("h", round1(j.h));
                if (!j.image.isEmpty()) {
                    o.put("img", j.image);
                } else {
                    o.put("bg", toHex(j.bgColor));
                    o.put("sc", toHex(j.strokeColor));
                    if (j.strokeWidth != 0) o.put("sw", j.strokeWidth);
                }
                if (j.opacity != 100) o.put("op", j.opacity);
                if (!j.inGame) o.put("ig", 0);
                if (!j.inMenus) o.put("im", 0);
                if (j.forwardLock) o.put("fl", 1);
                if (j.absoluteTracking) o.put("at", 1);
                if (j.floating) o.put("ft", 1);
                ja.put(o);
            }
            out.put("b", ba);
            out.put("j", ja);
            return out.toString();
        } catch (Throwable e) {
            return "";
        }
    }

    private boolean hasUnsavedChanges() {
        return !serializeSnapshot().equals(lastSavedSnapshot);
    }

    private void attemptExit() {
        if (!hasUnsavedChanges()) {
            finish();
            return;
        }
        AlertDialog dialog = Md2Dialog.dark(this)
                .setTitle("Unsaved changes")
                .setMessage("You have unsaved changes. Save before exiting?")
                .setPositiveButton("SAVE", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface d, int w) {
                        if (saveControlMap(activeName)) finish();
                    }
                })
                .setNeutralButton("DISCARD", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface d, int w) {
                        finish();
                    }
                })
                .setNegativeButton("CANCEL", null)
                .create();
        Md2Dialog.showDark(this, dialog);
    }

    @Override
    public void onBackPressed() {
        if (drawerPanel != null && drawerPanel.getVisibility() == View.VISIBLE) {
            closeSidebars();
            return;
        }
        attemptExit();
    }

    private boolean saveControlMap(String name) {
        String clean = sanitizeFileName(name);
        if (clean.isEmpty()) clean = "default";
        try {
            String json = serializeSnapshot();
            File target = controlsFile(clean);
            FileOutputStream fos = new FileOutputStream(target);
            fos.write(json.getBytes(StandardCharsets.UTF_8));
            fos.close();
            activeName = clean;
            lastSavedSnapshot = json;
            writeActiveFile(clean + ".json");
            getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
                    .edit()
                    .putString(PREF_ACTIVE_MAP, clean + ".json")
                    .apply();
            return true;
        } catch (Throwable e) {
            Toast.makeText(this, "Save failed: " + e.getMessage(), Toast.LENGTH_SHORT).show();
            return false;
        }
    }

    private static double round3(float v) {
        return Math.round(v * 1000.0) / 1000.0;
    }

    private static double round1(float v) {
        return Math.round(v * 10.0) / 10.0;
    }

    private static byte[] readAll(InputStream is) throws Exception {
        try {
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            byte[] buf = new byte[4096];
            int n;
            while ((n = is.read(buf)) != -1) bos.write(buf, 0, n);
            return bos.toByteArray();
        } finally {
            is.close();
        }
    }

    private boolean drawerOnRight = true;

    private static final String CONTROLS_API_URL = "https://api.github.com/repos/RTLauncher/android/contents/controls";

    private static boolean isSafeJsonName(String name) {
        return name != null
                && !name.isEmpty()
                && name.toLowerCase(Locale.ROOT).endsWith(".json")
                && !name.contains("/")
                && !name.contains("\\")
                && !name.contains("..");
    }

    private static byte[] downloadBytes(String urlStr, boolean githubApi) throws Exception {
        java.net.URL url = new java.net.URL(urlStr);
        java.net.HttpURLConnection conn = (java.net.HttpURLConnection) url.openConnection();
        conn.setConnectTimeout(5000);
        conn.setReadTimeout(5000);
        conn.setInstanceFollowRedirects(true);
        conn.setRequestProperty("User-Agent", "RTLauncher");
        if (githubApi) {
            conn.setRequestProperty("Accept", "application/vnd.github+json");
        }
        try {
            if (conn.getResponseCode() != 200) {
                return null;
            }
            return readAll(conn.getInputStream());
        } finally {
            conn.disconnect();
        }
    }

    private static boolean isValidControlJson(byte[] data) {
        if (data == null || data.length == 0) {
            return false;
        }
        try {
            String body = new String(data, StandardCharsets.UTF_8);
            JSONObject check = new JSONObject(body);
            return check.has("b") || check.has("j");
        } catch (Throwable ignored) {
            return false;
        }
    }

    static void fetchDefaultAsync(final Context ctx, final boolean switchActive, final Runnable onDone) {
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    String shared = null;
                    try { shared = MainActivity.sharedFolder(ctx); } catch (Throwable ignored) {}
                    File base = shared != null ? new File(shared) : ctx.getFilesDir();
                    File dir = new File(base, "config/controls");
                    if (!dir.exists()) dir.mkdirs();

                    String preferred = null;
                    int savedCount = 0;
                    try {
                        byte[] listingBytes = downloadBytes(CONTROLS_API_URL, true);
                        if (listingBytes != null) {
                            JSONArray items = new JSONArray(new String(listingBytes, StandardCharsets.UTF_8));
                            for (int i = 0; i < items.length(); i++) {
                                JSONObject item = items.optJSONObject(i);
                                if (item == null || !"file".equals(item.optString("type"))) {
                                    continue;
                                }
                                String name = item.optString("name");
                                String dlUrl = item.optString("download_url");
                                if (!isSafeJsonName(name) || dlUrl == null || !dlUrl.startsWith("https://")) {
                                    continue;
                                }
                                byte[] data = downloadBytes(dlUrl, false);
                                if (!isValidControlJson(data)) {
                                    continue;
                                }
                                File target = new File(dir, name);
                                FileOutputStream fos = new FileOutputStream(target);
                                fos.write(data);
                                fos.close();
                                savedCount++;
                                if ("default.json".equalsIgnoreCase(name)) {
                                    preferred = name;
                                } else if (preferred == null) {
                                    preferred = name;
                                }
                            }
                        }
                    } catch (Throwable ignored) {
                    }

                    if (savedCount == 0) {
                        byte[] data = downloadBytes(DEFAULT_JSON_URL, false);
                        if (!isValidControlJson(data)) {
                            return;
                        }
                        File target = new File(dir, "default.json");
                        FileOutputStream fos = new FileOutputStream(target);
                        fos.write(data);
                        fos.close();
                        preferred = "default.json";
                    }

                    File active = new File(dir, "active.txt");
                    if (preferred != null && (switchActive || !active.isFile())) {
                        FileOutputStream af = new FileOutputStream(active);
                        af.write(preferred.getBytes(StandardCharsets.UTF_8));
                        af.close();
                    }
                    if (onDone != null && ctx instanceof Activity) {
                        ((Activity) ctx).runOnUiThread(onDone);
                    }
                } catch (Throwable ignored) {
                }
            }
        }).start();
    }

    private void writeActiveFile(String fileName) {
        try {
            FileOutputStream af = new FileOutputStream(new File(controlsDir(), "active.txt"));
            af.write(fileName.getBytes(StandardCharsets.UTF_8));
            af.close();
        } catch (Throwable ignored) {}
    }

    private void closeSidebars() {
        if (!drawerOpen) {
            selectedBtn = null;
            selectedStick = null;
            floatingActions.setVisibility(View.GONE);
            canvas.invalidate();
            return;
        }
        drawerOpen = false;
        contextDrawerOpen = false;
        selectedBtn = null;
        selectedStick = null;
        activePxEdit = null;
        activePyEdit = null;
        floatingActions.setVisibility(View.GONE);
        float exitX = drawerOnRight ? dp(276) : -dp(276);
        drawerPanel.animate().cancel();
        drawerScrim.animate().cancel();
        drawerScrim.animate().alpha(0f).setDuration(180).withEndAction(new Runnable() {
            @Override public void run() {
                if (!drawerOpen) drawerScrim.setVisibility(View.GONE);
            }
        }).start();
        drawerPanel.animate()
                .translationX(exitX)
                .setDuration(200)
                .setInterpolator(new android.view.animation.DecelerateInterpolator())
                .withEndAction(new Runnable() {
                    @Override public void run() {
                        if (!drawerOpen) drawerPanel.setVisibility(View.GONE);
                    }
                })
                .start();
        canvas.invalidate();
    }

    private void dockSidebar(boolean onRight) {
        boolean wasOpen = drawerOpen && drawerOnRight == onRight;
        drawerOnRight = onRight;
        FrameLayout.LayoutParams lp = (FrameLayout.LayoutParams) drawerPanel.getLayoutParams();
        lp.gravity = onRight ? Gravity.END : Gravity.START;
        drawerPanel.setLayoutParams(lp);
        drawerPanel.setBackgroundColor(PANEL_BG);
        drawerPanel.setElevation(dp(8));
        drawerScrim.setBackgroundColor(0x26000000);
        drawerPanel.animate().cancel();
        drawerScrim.animate().cancel();
        drawerScrim.setVisibility(View.GONE);
        if (!wasOpen) {
            float startX = onRight ? dp(276) : -dp(276);
            drawerPanel.setTranslationX(startX);
            drawerPanel.setVisibility(View.VISIBLE);
            drawerPanel.animate()
                    .translationX(0f)
                    .setDuration(220)
                    .setInterpolator(new android.view.animation.DecelerateInterpolator())
                    .start();
        } else {
            drawerPanel.setTranslationX(0f);
            drawerPanel.setVisibility(View.VISIBLE);
        }
        drawerOpen = true;
    }

    private void showFloatingActions(float targetX, float targetY, boolean onRight) {
        floatingActions.removeAllViews();
        Button del = makeActionBtn("DELETE");
        del.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (selectedBtn != null) buttons.remove(selectedBtn);
                if (selectedStick != null) sticks.remove(selectedStick);
                closeSidebars();
            }
        });
        Button clone = makeActionBtn("CLONE");
        clone.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (selectedBtn != null) {
                    ControlBtn copy = selectedBtn.copy();
                    buttons.add(copy);
                    openButtonSidebar(copy);
                } else if (selectedStick != null) {
                    ControlStick copy = selectedStick.copy();
                    sticks.add(copy);
                    openStickSidebar(copy);
                }
                canvas.invalidate();
            }
        });
        LinearLayout.LayoutParams gap = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, dp(36));
        gap.setMargins(dp(4), 0, dp(4), 0);
        floatingActions.addView(del, gap);
        floatingActions.addView(clone, gap);
        silence(floatingActions);

        FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        lp.gravity = Gravity.TOP | (onRight ? Gravity.START : Gravity.END);
        int sideMargin = dp(20);
        if (onRight) lp.leftMargin = sideMargin;
        else lp.rightMargin = sideMargin;
        int top = Math.max(dp(16), Math.min(root.getHeight() - dp(64), Math.round(targetY - dp(60))));
        lp.topMargin = top;
        floatingActions.setLayoutParams(lp);
        floatingActions.setVisibility(View.VISIBLE);
    }

    private Button makeActionBtn(String label) {
        Button b = new Button(this);
        b.setText(label);
        b.setTypeface(noto, Typeface.BOLD);
        b.setTextColor(Color.WHITE);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        b.setAllCaps(false);
        b.setBackgroundColor(0xFF424242);
        b.setPadding(dp(14), 0, dp(14), 0);
        b.setSoundEffectsEnabled(false);
        return b;
    }

    private void openContextSidebar() {
        selectedBtn = null;
        selectedStick = null;
        contextDrawerOpen = true;
        floatingActions.setVisibility(View.GONE);
        drawerPanel.removeAllViews();
        drawerPanel.setPadding(0, dp(8), 0, dp(8));

        ScrollView scroll = new ScrollView(this);
        LinearLayout list = new LinearLayout(this);
        list.setOrientation(LinearLayout.VERTICAL);
        addDrawerRow(list, "Add button", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                ControlBtn b = new ControlBtn();
                b.name = "NEW";
                b.map = new String[]{"UNKNOWN", "UNKNOWN", "UNKNOWN", "UNKNOWN"};
                b.bgColor = DEFAULT_BTN_COLOR;
                b.strokeColor = DEFAULT_STROKE_COLOR;
                b.strokeWidth = 0;
                b.cornerRadius = 0;
                b.opacity = 100;
                buttons.add(b);
                openButtonSidebar(b);
                canvas.invalidate();
            }
        });
        addDrawerRow(list, "Add joystick", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                ControlStick s = new ControlStick();
                s.cx = 0.25f;
                s.cy = 0.72f;
                s.w = 150f;
                s.h = 150f;
                s.bgColor = DEFAULT_BTN_COLOR;
                s.strokeColor = DEFAULT_STROKE_COLOR;
                s.strokeWidth = 0;
                s.opacity = 100;
                sticks.add(s);
                openStickSidebar(s);
                canvas.invalidate();
            }
        });
        addDrawerRow(list, "Load", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                showLoadDialog();
            }
        });
        addDrawerRow(list, "Save", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                showSaveDialog();
            }
        });
        addDrawerRow(list, "Fetch controls", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                Toast.makeText(ControlEditorActivity.this, "Fetching controls…", Toast.LENGTH_SHORT).show();
                fetchDefaultAsync(ControlEditorActivity.this, true, new Runnable() {
                    @Override
                    public void run() {
                        String chosen = "default.json";
                        try {
                            File active = new File(controlsDir(), "active.txt");
                            if (active.isFile()) {
                                String raw = new String(readAll(new FileInputStream(active)), StandardCharsets.UTF_8).trim();
                                if (isSafeJsonName(raw)) {
                                    chosen = raw;
                                }
                            }
                        } catch (Throwable ignored) {
                        }
                        activeName = stripJsonExt(chosen);
                        loadControlMap(new File(controlsDir(), chosen), true);
                        closeSidebars();
                        canvas.invalidate();
                        Toast.makeText(ControlEditorActivity.this, "Controls updated", Toast.LENGTH_SHORT).show();
                    }
                });
            }
        });
        addDrawerRow(list, "Exit", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                attemptExit();
            }
        });
        scroll.addView(list);
        drawerPanel.addView(scroll);
        silence(drawerPanel);
        dockSidebar(true);
        canvas.invalidate();
    }

    private void addDrawerRow(LinearLayout parent, String label, View.OnClickListener click) {
        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTypeface(noto);
        tv.setTextColor(Color.WHITE);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        tv.setPadding(dp(20), dp(15), dp(20), dp(15));
        tv.setOnClickListener(click);
        tv.setSoundEffectsEnabled(false);
        parent.addView(tv, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        View div = new View(this);
        div.setBackgroundColor(PANEL_BORDER);
        parent.addView(div, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(1)));
    }

    private void openButtonSidebar(final ControlBtn b) {
        selectedBtn = b;
        selectedStick = null;
        contextDrawerOpen = false;
        boolean onRight = b.cx < 0.5f;
        drawerPanel.removeAllViews();
        drawerPanel.setPadding(dp(16), dp(12), dp(16), dp(12));

        ScrollView scroll = new ScrollView(this);
        LinearLayout form = new LinearLayout(this);
        form.setOrientation(LinearLayout.VERTICAL);

        final boolean hasImg = b.image != null && !b.image.isEmpty();

        if (!hasImg) {
            form.addView(makeLabel("Name"));
            EditText nameEdit = makeBottomOutlinedEdit(b.name, InputType.TYPE_CLASS_TEXT);
            nameEdit.setGravity(Gravity.CENTER_HORIZONTAL);
            nameEdit.addTextChangedListener(new SimpleWatcher() {
                @Override
                public void after(String s) {
                    b.name = s;
                    canvas.invalidate();
                }
            });
            form.addView(nameEdit);
        }

        form.addView(makeLabel("Size"));
        LinearLayout sizeRow = new LinearLayout(this);
        sizeRow.setOrientation(LinearLayout.HORIZONTAL);
        sizeRow.setGravity(Gravity.CENTER_VERTICAL);
        EditText wEdit = makeBottomOutlinedEdit(trimNum(b.w),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        wEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        wEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                try {
                    float v = Float.parseFloat(s.trim());
                    if (v >= 16f && v <= 600f) {
                        b.w = v;
                        canvas.invalidate();
                    }
                } catch (Throwable ignored) {
                }
            }
        });
        TextView xTv = makeLabel("  x  ");
        EditText hEdit = makeBottomOutlinedEdit(trimNum(b.h),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        hEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        hEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                try {
                    float v = Float.parseFloat(s.trim());
                    if (v >= 16f && v <= 600f) {
                        b.h = v;
                        canvas.invalidate();
                    }
                } catch (Throwable ignored) {
                }
            }
        });
        sizeRow.addView(wEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        sizeRow.addView(xTv);
        sizeRow.addView(hEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        form.addView(sizeRow);

        form.addView(makeLabel("Coordinate"));
        LinearLayout posRow = new LinearLayout(this);
        posRow.setOrientation(LinearLayout.HORIZONTAL);
        posRow.setGravity(Gravity.CENTER_VERTICAL);
        final float vwRef = Math.max(1f, root.getWidth());
        final float vhRef = Math.max(1f, root.getHeight());
        EditText pxEdit = makeBottomOutlinedEdit(trimNum(b.cx * vwRef),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        pxEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        pxEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                if (updatingCoords) return;
                try {
                    float px = Float.parseFloat(s.trim());
                    b.cx = Math.max(0.02f, Math.min(0.98f, px / vwRef));
                    canvas.invalidate();
                } catch (Throwable ignored) {}
            }
        });
        EditText pyEdit = makeBottomOutlinedEdit(trimNum(b.cy * vhRef),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        pyEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        pyEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                if (updatingCoords) return;
                try {
                    float py = Float.parseFloat(s.trim());
                    b.cy = Math.max(0.02f, Math.min(0.98f, py / vhRef));
                    canvas.invalidate();
                } catch (Throwable ignored) {}
            }
        });
        activePxEdit = pxEdit;
        activePyEdit = pyEdit;
        posRow.addView(makeLabel("X "));
        posRow.addView(pxEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        posRow.addView(makeLabel("  Y "));
        posRow.addView(pyEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        form.addView(posRow);

        form.addView(makeLabel("Mapping"));
        form.addView(makeMappingRow(b, 0, 1));
        form.addView(makeMappingRow(b, 2, 3));

        form.addView(makeSwitchRow("Toggleable", b.toggleable, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { b.toggleable = on; }
        }));
        form.addView(makeSwitchRow("Mouse pass-thru", b.mousePassThru, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { b.mousePassThru = on; }
        }));
        form.addView(makeSwitchRow("Swipeable", b.swipeable, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { b.swipeable = on; }
        }));
        form.addView(makeSwitchRow("Aim", b.aim, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { b.aim = on; }
        }));

        form.addView(makeNavRow(hasImg ? "Background image (Clear / Change)" : "Background image", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (hasImg) {
                    AlertDialog imgDialog = Md2Dialog.dark(ControlEditorActivity.this)
                            .setTitle("Background image")
                            .setPositiveButton("Change", new DialogInterface.OnClickListener() {
                                @Override public void onClick(DialogInterface d, int w) {
                                    pickingForStick = false;
                                    launchImagePicker();
                                }
                            })
                            .setNeutralButton("Remove", new DialogInterface.OnClickListener() {
                                @Override public void onClick(DialogInterface d, int w) {
                                    b.image = "";
                                    openButtonSidebar(b);
                                    canvas.invalidate();
                                }
                            })
                            .setNegativeButton("Cancel", null)
                            .create();
                    Md2Dialog.showDark(ControlEditorActivity.this, imgDialog);
                    if (imgDialog.getWindow() != null) silence(imgDialog.getWindow().getDecorView());
                } else {
                    pickingForStick = false;
                    launchImagePicker();
                }
            }
        }));

        if (!hasImg) {
            form.addView(makeNavRow("Background color  " + toHex(b.bgColor), new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    showHexDialog("Background color (HEX)", b.bgColor, new ColorConsumer() {
                        @Override public void accept(int c) {
                            b.bgColor = c;
                            openButtonSidebar(b);
                            canvas.invalidate();
                        }
                    });
                }
            }));
            form.addView(makeNavRow("Stroke color  " + toHex(b.strokeColor), new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    showHexDialog("Stroke color (HEX)", b.strokeColor, new ColorConsumer() {
                        @Override public void accept(int c) {
                            b.strokeColor = c;
                            openButtonSidebar(b);
                            canvas.invalidate();
                        }
                    });
                }
            }));
            form.addView(makeSlider("Stroke width", b.strokeWidth, new IntConsumer() {
                @Override public void accept(int val) {
                    b.strokeWidth = val;
                    canvas.invalidate();
                }
            }));
            form.addView(makeSlider("Corner radius", b.cornerRadius, new IntConsumer() {
                @Override public void accept(int val) {
                    b.cornerRadius = val;
                    canvas.invalidate();
                }
            }));
        }

        form.addView(makeSlider("Button Opacity", b.opacity, new IntConsumer() {
            @Override public void accept(int val) {
                b.opacity = val;
                canvas.invalidate();
            }
        }));

        form.addView(makeLabel("Visibility"));
        form.addView(makeCheck("In-game", b.inGame, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { b.inGame = on; }
        }));
        form.addView(makeCheck("In menus", b.inMenus, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { b.inMenus = on; }
        }));

        scroll.addView(form);
        drawerPanel.addView(scroll);
        silence(drawerPanel);
        dockSidebar(onRight);
        showFloatingActions(b.cx * root.getWidth(), b.cy * root.getHeight(), onRight);
        canvas.invalidate();
    }

    private void openStickSidebar(final ControlStick j) {
        selectedBtn = null;
        selectedStick = j;
        contextDrawerOpen = false;
        boolean onRight = j.cx < 0.5f;
        drawerPanel.removeAllViews();
        drawerPanel.setPadding(dp(16), dp(12), dp(16), dp(12));

        ScrollView scroll = new ScrollView(this);
        LinearLayout form = new LinearLayout(this);
        form.setOrientation(LinearLayout.VERTICAL);

        final boolean hasImg = j.image != null && !j.image.isEmpty();

        form.addView(makeLabel("Size"));
        LinearLayout sizeRow = new LinearLayout(this);
        sizeRow.setOrientation(LinearLayout.HORIZONTAL);
        sizeRow.setGravity(Gravity.CENTER_VERTICAL);
        EditText wEdit = makeBottomOutlinedEdit(trimNum(j.w),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        wEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        wEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                try {
                    float v = Float.parseFloat(s.trim());
                    if (v >= 40f && v <= 900f) {
                        j.w = v;
                        canvas.invalidate();
                    }
                } catch (Throwable ignored) {
                }
            }
        });
        EditText hEdit = makeBottomOutlinedEdit(trimNum(j.h),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        hEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        hEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                try {
                    float v = Float.parseFloat(s.trim());
                    if (v >= 40f && v <= 900f) {
                        j.h = v;
                        canvas.invalidate();
                    }
                } catch (Throwable ignored) {
                }
            }
        });
        sizeRow.addView(wEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        sizeRow.addView(makeLabel("  x  "));
        sizeRow.addView(hEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        form.addView(sizeRow);

        form.addView(makeLabel("Coordinate"));
        LinearLayout posRow = new LinearLayout(this);
        posRow.setOrientation(LinearLayout.HORIZONTAL);
        posRow.setGravity(Gravity.CENTER_VERTICAL);
        final float vwRef = Math.max(1f, root.getWidth());
        final float vhRef = Math.max(1f, root.getHeight());
        EditText pxEdit = makeBottomOutlinedEdit(trimNum(j.cx * vwRef),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        pxEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        pxEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                if (updatingCoords) return;
                try {
                    float px = Float.parseFloat(s.trim());
                    j.cx = Math.max(0.02f, Math.min(0.98f, px / vwRef));
                    canvas.invalidate();
                } catch (Throwable ignored) {}
            }
        });
        EditText pyEdit = makeBottomOutlinedEdit(trimNum(j.cy * vhRef),
                InputType.TYPE_CLASS_NUMBER | InputType.TYPE_NUMBER_FLAG_DECIMAL);
        pyEdit.setGravity(Gravity.CENTER_HORIZONTAL);
        pyEdit.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                if (updatingCoords) return;
                try {
                    float py = Float.parseFloat(s.trim());
                    j.cy = Math.max(0.02f, Math.min(0.98f, py / vhRef));
                    canvas.invalidate();
                } catch (Throwable ignored) {}
            }
        });
        activePxEdit = pxEdit;
        activePyEdit = pyEdit;
        posRow.addView(makeLabel("X "));
        posRow.addView(pxEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        posRow.addView(makeLabel("  Y "));
        posRow.addView(pyEdit, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        form.addView(posRow);

        form.addView(makeSwitchRow("Floating", j.floating, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) {
                j.floating = on;
                canvas.invalidate();
            }
        }));
        form.addView(makeSwitchRow("Forward lock", j.forwardLock, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { j.forwardLock = on; }
        }));
        form.addView(makeSwitchRow("Absolute finger tracking", j.absoluteTracking, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { j.absoluteTracking = on; }
        }));

        form.addView(makeNavRow(hasImg ? "Background image (Clear / Change)" : "Background image", new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                if (hasImg) {
                    AlertDialog imgDialog = Md2Dialog.dark(ControlEditorActivity.this)
                            .setTitle("Background image")
                            .setPositiveButton("Change", new DialogInterface.OnClickListener() {
                                @Override public void onClick(DialogInterface d, int w) {
                                    pickingForStick = true;
                                    launchImagePicker();
                                }
                            })
                            .setNeutralButton("Remove", new DialogInterface.OnClickListener() {
                                @Override public void onClick(DialogInterface d, int w) {
                                    j.image = "";
                                    openStickSidebar(j);
                                    canvas.invalidate();
                                }
                            })
                            .setNegativeButton("Cancel", null)
                            .create();
                    Md2Dialog.showDark(ControlEditorActivity.this, imgDialog);
                    if (imgDialog.getWindow() != null) silence(imgDialog.getWindow().getDecorView());
                } else {
                    pickingForStick = true;
                    launchImagePicker();
                }
            }
        }));

        if (!hasImg) {
            form.addView(makeNavRow("Background color  " + toHex(j.bgColor), new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    showHexDialog("Background color (HEX)", j.bgColor, new ColorConsumer() {
                        @Override public void accept(int c) {
                            j.bgColor = c;
                            openStickSidebar(j);
                            canvas.invalidate();
                        }
                    });
                }
            }));
            form.addView(makeNavRow("Stroke color  " + toHex(j.strokeColor), new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    showHexDialog("Stroke color (HEX)", j.strokeColor, new ColorConsumer() {
                        @Override public void accept(int c) {
                            j.strokeColor = c;
                            openStickSidebar(j);
                            canvas.invalidate();
                        }
                    });
                }
            }));
            form.addView(makeSlider("Stroke width", j.strokeWidth, new IntConsumer() {
                @Override public void accept(int val) {
                    j.strokeWidth = val;
                    canvas.invalidate();
                }
            }));
        }

        form.addView(makeSlider("Button Opacity", j.opacity, new IntConsumer() {
            @Override public void accept(int val) {
                j.opacity = val;
                canvas.invalidate();
            }
        }));

        form.addView(makeLabel("Visibility"));
        form.addView(makeCheck("In-game", j.inGame, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { j.inGame = on; }
        }));
        form.addView(makeCheck("In menus", j.inMenus, new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton cb, boolean on) { j.inMenus = on; }
        }));

        scroll.addView(form);
        drawerPanel.addView(scroll);
        silence(drawerPanel);
        dockSidebar(onRight);
        showFloatingActions(j.cx * root.getWidth(), j.cy * root.getHeight(), onRight);
        canvas.invalidate();
    }

    private LinearLayout makeMappingRow(final ControlBtn b, final int idxA, final int idxB) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER);
        row.setPadding(0, dp(6), 0, dp(6));
        TextView a = makeMappingChip(b, idxA);
        TextView plus = makeLabel("  +  ");
        TextView c = makeMappingChip(b, idxB);
        row.addView(a, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        row.addView(plus);
        row.addView(c, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        return row;
    }

    private TextView makeMappingChip(final ControlBtn b, final int idx) {
        TextView tv = new TextView(this);
        tv.setText(b.map[idx]);
        tv.setTypeface(noto, Typeface.BOLD);
        tv.setTextColor(Color.WHITE);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        tv.setGravity(Gravity.CENTER);
        tv.setPadding(dp(4), dp(8), dp(4), dp(8));
        tv.setSoundEffectsEnabled(false);
        tv.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                showMappingDialog(b, idx);
            }
        });
        return tv;
    }

    private void showMappingDialog(final ControlBtn b, final int idx) {
        ScrollView sv = new ScrollView(this);
        RadioGroup rg = new RadioGroup(this);
        rg.setOrientation(RadioGroup.VERTICAL);
        rg.setPadding(dp(16), dp(8), dp(16), dp(8));
        silence(rg);
        final AlertDialog dialog = Md2Dialog.dark(this)
                .setView(sv)
                .create();
        for (int i = 0; i < KEY_MAPPINGS.length; i++) {
            final String key = KEY_MAPPINGS[i];
            RadioButton rb = new RadioButton(this);
            rb.setId(i + 100);
            rb.setText(key);
            rb.setTypeface(noto);
            rb.setTextColor(Color.WHITE);
            rb.setButtonTintList(accentStates(0xFFBBBBBB));
            rb.setSoundEffectsEnabled(false);
            String cur = b.map[idx] == null ? "" : b.map[idx];
            if (cur.startsWith("KEY_")) cur = cur.substring(4);
            if ("SHIFT".equals(cur)) cur = "LEFT_SHIFT";
            else if ("CTRL".equals(cur)) cur = "LEFT_CONTROL";
            else if ("ALT".equals(cur)) cur = "LEFT_ALT";
            else if ("ESC".equals(cur)) cur = "ESCAPE";
            else if ("VIRTUAL_MOUSE".equals(cur)) cur = "SPECIAL_MOUSE";
            else if ("GUI".equals(cur)) cur = "SPECIAL_GUI";
            else if ("KEYBOARD".equals(cur)) cur = "SPECIAL_KEYBOARD";
            rb.setChecked(key.equals(cur));
            rb.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    b.map[idx] = key;
                    dialog.dismiss();
                    openButtonSidebar(b);
                }
            });
            rg.addView(rb);
        }
        sv.addView(rg);
        Md2Dialog.showDark(this, dialog);
        if (dialog.getWindow() != null) silence(dialog.getWindow().getDecorView());
    }

    private void showHexDialog(String title, int current, final ColorConsumer consumer) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(20), dp(12), dp(20), dp(8));
        final View swatch = new View(this);
        swatch.setBackgroundColor(current);
        box.addView(swatch, new LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(36)));
        final EditText input = makeBottomOutlinedEdit(toHex(current), InputType.TYPE_CLASS_TEXT);
        input.addTextChangedListener(new SimpleWatcher() {
            @Override
            public void after(String s) {
                swatch.setBackgroundColor(parseHex(s, Color.TRANSPARENT));
            }
        });
        box.addView(input);
        silence(box);
        AlertDialog dialog = Md2Dialog.dark(this)
                .setTitle(title)
                .setView(box)
                .setPositiveButton("OK", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface d, int w) {
                        consumer.accept(parseHex(input.getText().toString(), current));
                    }
                })
                .setNegativeButton("CANCEL", null)
                .create();
        Md2Dialog.showDark(this, dialog);
        if (dialog.getWindow() != null) silence(dialog.getWindow().getDecorView());
    }

    private void showLoadDialog() {
        File dir = controlsDir();
        File[] files = dir.listFiles();
        final List<String> names = new ArrayList<>();
        if (files != null) {
            for (File f : files) {
                if (f.isFile() && f.getName().toLowerCase(Locale.ROOT).endsWith(".json")) {
                    names.add(f.getName());
                }
            }
        }
        Collections.sort(names, new java.util.Comparator<String>() {
            @Override
            public int compare(String a, String b) {
                boolean aDef = "default.json".equalsIgnoreCase(a);
                boolean bDef = "default.json".equalsIgnoreCase(b);
                if (aDef != bDef) return aDef ? -1 : 1;
                return a.compareToIgnoreCase(b);
            }
        });
        if (names.isEmpty()) {
            names.add("default.json");
        }
        CharSequence[] items = names.toArray(new CharSequence[0]);
        AlertDialog dialog = Md2Dialog.dark(this)
                .setTitle(dir.getPath())
                .setItems(items, new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface d, int which) {
                        String file = names.get(which);
                        activeName = stripJsonExt(file);
                        loadControlMap(new File(controlsDir(), file), false);
                        writeActiveFile(file);
                        getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
                                .edit()
                                .putString(PREF_ACTIVE_MAP, file)
                                .apply();
                        closeSidebars();
                        canvas.invalidate();
                    }
                })
                .setNegativeButton("CANCEL", null)
                .create();
        Md2Dialog.showDark(this, dialog);
        if (dialog.getWindow() != null) silence(dialog.getWindow().getDecorView());
    }

    private void showSaveDialog() {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(20), dp(12), dp(20), dp(4));
        final EditText input = makeBottomOutlinedEdit(activeName, InputType.TYPE_CLASS_TEXT);
        box.addView(input);
        silence(box);
        AlertDialog dialog = Md2Dialog.dark(this)
                .setTitle("Save")
                .setView(box)
                .setNeutralButton("SAVE AND EXIT", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface d, int w) {
                        String name = input.getText().toString().replaceFirst("^\\./", "");
                        if (saveControlMap(name)) finish();
                    }
                })
                .setNegativeButton("CANCEL", null)
                .setPositiveButton("OK", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface d, int w) {
                        String name = input.getText().toString().replaceFirst("^\\./", "");
                        if (saveControlMap(name)) closeSidebars();
                    }
                })
                .create();
        Md2Dialog.showDark(this, dialog);
        if (dialog.getWindow() != null) silence(dialog.getWindow().getDecorView());
    }

    private void launchImagePicker() {
        try {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType("image/*");
            startActivityForResult(intent, PICK_IMAGE);
        } catch (Throwable e) {
            Toast.makeText(this, "Image picker unavailable", Toast.LENGTH_SHORT).show();
        }
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != PICK_IMAGE || resultCode != RESULT_OK || data == null || data.getData() == null) {
            return;
        }
        try {
            Uri uri = data.getData();
            byte[] bytes = readAll(getContentResolver().openInputStream(uri));
            MessageDigest md = MessageDigest.getInstance("SHA-256");
            byte[] digest = md.digest(bytes);
            StringBuilder sb = new StringBuilder();
            for (int i = 0; i < 8; i++) sb.append(String.format(Locale.ROOT, "%02x", digest[i]));
            String fileName = sb.toString() + ".png";
            File out = new File(imagesDir(), fileName);
            FileOutputStream fos = new FileOutputStream(out);
            fos.write(bytes);
            fos.close();
            bitmapCache.remove(fileName);
            if (pickingForStick && selectedStick != null) {
                selectedStick.image = fileName;
                openStickSidebar(selectedStick);
            } else if (!pickingForStick && selectedBtn != null) {
                selectedBtn.image = fileName;
                openButtonSidebar(selectedBtn);
            }
            canvas.invalidate();
        } catch (Throwable e) {
            Toast.makeText(this, "Could not load image: " + e.getMessage(), Toast.LENGTH_SHORT).show();
        }
    }

    private TextView makeLabel(String text) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTypeface(noto);
        tv.setTextColor(0xFFCCCCCC);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        tv.setPadding(0, dp(10), 0, dp(2));
        return tv;
    }

    private EditText makeBottomOutlinedEdit(String value, int inputType) {
        EditText et = new EditText(this);
        et.setText(value);
        et.setTypeface(noto);
        et.setTextColor(Color.WHITE);
        et.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
        et.setInputType(inputType);
        et.setSingleLine(true);
        et.setSoundEffectsEnabled(false);
        GradientDrawable underline = new GradientDrawable();
        underline.setColor(Color.TRANSPARENT);
        underline.setStroke(dp(1), 0xFFBBBBBB);
        et.setBackground(new BottomLineDrawable());
        et.setPadding(dp(4), dp(6), dp(4), dp(6));
        return et;
    }

    private static ColorStateList accentStates(int uncheckedColor) {
        return new ColorStateList(
                new int[][] {
                    new int[] { android.R.attr.state_checked },
                    new int[] {}
                },
                new int[] { ACCENT, uncheckedColor });
    }

    private LinearLayout makeSwitchRow(String label, boolean checked, CompoundButton.OnCheckedChangeListener listener) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(8), 0, dp(8));
        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTypeface(noto);
        tv.setTextColor(Color.WHITE);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        Switch sw = new Switch(this);
        sw.setChecked(checked);
        sw.setThumbTintList(accentStates(0xFFBDBDBD));
        sw.setTrackTintList(new ColorStateList(
                new int[][] {
                    new int[] { android.R.attr.state_checked },
                    new int[] {}
                },
                new int[] { ACCENT_TRACK, 0x55FFFFFF }));
        sw.setSoundEffectsEnabled(false);
        sw.setOnCheckedChangeListener(listener);
        row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        row.addView(sw);
        return row;
    }

    private LinearLayout makeNavRow(String label, View.OnClickListener click) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(10), 0, dp(10));
        row.setSoundEffectsEnabled(false);
        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTypeface(noto);
        tv.setTextColor(Color.WHITE);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        TextView arrow = new TextView(this);
        arrow.setText("›");
        arrow.setTypeface(noto, Typeface.BOLD);
        arrow.setTextColor(Color.WHITE);
        arrow.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        row.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        row.addView(arrow);
        row.setOnClickListener(click);
        return row;
    }

    private LinearLayout makeSlider(String label, int initial, final IntConsumer consumer) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(0, dp(8), 0, dp(6));
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        TextView tv = new TextView(this);
        tv.setText(label);
        tv.setTypeface(noto);
        tv.setTextColor(Color.WHITE);
        tv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        final TextView valTv = new TextView(this);
        valTv.setText(initial + "%");
        valTv.setTypeface(noto);
        valTv.setTextColor(Color.WHITE);
        valTv.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        header.addView(tv, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        header.addView(valTv);
        SeekBar bar = new SeekBar(this);
        bar.setMax(100);
        bar.setProgress(Math.max(0, Math.min(100, initial)));
        bar.setProgressTintList(ColorStateList.valueOf(ACCENT));
        bar.setThumbTintList(ColorStateList.valueOf(ACCENT));
        bar.setProgressBackgroundTintList(ColorStateList.valueOf(0x55FFFFFF));
        bar.setSoundEffectsEnabled(false);
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override
            public void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser) {
                valTv.setText(progress + "%");
                consumer.accept(progress);
            }
            @Override public void onStartTrackingTouch(SeekBar seekBar) {}
            @Override public void onStopTrackingTouch(SeekBar seekBar) {}
        });
        box.addView(header);
        box.addView(bar);
        return box;
    }

    private CheckBox makeCheck(String label, boolean checked, CompoundButton.OnCheckedChangeListener listener) {
        CheckBox cb = new CheckBox(this);
        cb.setText(label);
        cb.setTypeface(noto);
        cb.setTextColor(Color.WHITE);
        cb.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
        cb.setButtonTintList(accentStates(0xFFBBBBBB));
        cb.setChecked(checked);
        cb.setSoundEffectsEnabled(false);
        cb.setOnCheckedChangeListener(listener);
        return cb;
    }

    private static String trimNum(float v) {
        if (Math.abs(v - Math.round(v)) < 0.05f) return String.valueOf(Math.round(v));
        return String.format(Locale.ROOT, "%.1f", v);
    }

    private interface IntConsumer { void accept(int v); }
    private interface ColorConsumer { void accept(int c); }

    private abstract static class SimpleWatcher implements TextWatcher {
        @Override public void beforeTextChanged(CharSequence s, int start, int count, int after) {}
        @Override public void onTextChanged(CharSequence s, int start, int before, int count) {}
        @Override public void afterTextChanged(Editable s) { after(s.toString()); }
        abstract void after(String s);
    }

    private final class BottomLineDrawable extends android.graphics.drawable.Drawable {
        private final Paint paint = new Paint();
        BottomLineDrawable() {
            paint.setColor(0xFFCCCCCC);
            paint.setStrokeWidth(dp(1.5f));
        }
        @Override
        public void draw(Canvas c) {
            android.graphics.Rect r = getBounds();
            c.drawLine(r.left, r.bottom - paint.getStrokeWidth(), r.right, r.bottom - paint.getStrokeWidth(), paint);
        }
        @Override public void setAlpha(int alpha) { paint.setAlpha(alpha); }
        @Override public void setColorFilter(android.graphics.ColorFilter cf) { paint.setColorFilter(cf); }
        @Override public int getOpacity() { return android.graphics.PixelFormat.TRANSLUCENT; }
    }

    private final class EditorCanvas extends View {
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF rect = new RectF();
        private final int touchSlop;

        private ControlBtn dragBtn;
        private ControlStick dragStick;
        private float downX, downY, startCx, startCy;
        private boolean moved;

        EditorCanvas() {
            super(ControlEditorActivity.this);
            setSoundEffectsEnabled(false);
            touchSlop = ViewConfiguration.get(ControlEditorActivity.this).getScaledTouchSlop();
            textPaint.setTypeface(noto);
            textPaint.setTextAlign(Paint.Align.CENTER);
            textPaint.setColor(Color.WHITE);
            strokePaint.setStyle(Paint.Style.STROKE);
        }

        @Override
        protected void onDraw(Canvas c) {
            super.onDraw(c);
            int vw = getWidth();
            int vh = getHeight();
            if (vw <= 0 || vh <= 0) return;

            for (ControlStick j : sticks) {
                float pw = dp(j.w);
                float ph = dp(j.h);
                float left = j.cx * vw - pw / 2f;
                float top = j.cy * vh - ph / 2f;
                rect.set(left, top, left + pw, top + ph);
                Bitmap bmp = loadBitmap(j.image);
                if (bmp != null) {
                    paint.setAlpha(Math.round(255 * (j.opacity / 100f)));
                    c.drawBitmap(bmp, null, rect, paint);
                } else {
                    float rad = Math.min(pw, ph) / 2f;
                    paint.setStyle(Paint.Style.FILL);
                    paint.setColor(applyOpacity(j.bgColor, j.opacity));
                    c.drawCircle(rect.centerX(), rect.centerY(), rad, paint);
                    if (j.strokeWidth > 0) {
                        strokePaint.setColor(applyOpacity(j.strokeColor, j.opacity));
                        strokePaint.setStrokeWidth(Math.max(1f, dp(j.strokeWidth * 0.08f)));
                        c.drawCircle(rect.centerX(), rect.centerY(), rad, strokePaint);
                    }
                    paint.setColor(applyOpacity(0xCC000000, j.opacity));
                    c.drawCircle(rect.centerX(), rect.centerY(), rad * 0.34f, paint);
                }
                if (j.floating) {
                    textPaint.setColor(applyOpacity(Color.WHITE, Math.max(60, j.opacity)));
                    textPaint.setTextSize(TypedValue.applyDimension(
                            TypedValue.COMPLEX_UNIT_SP, 10, getResources().getDisplayMetrics()));
                    Paint.FontMetrics fm = textPaint.getFontMetrics();
                    float base = rect.centerY() - (fm.ascent + fm.descent) / 2f;
                    c.drawText("FLOAT", rect.centerX(), base, textPaint);
                }
                if (j == selectedStick) {
                    strokePaint.setColor(ACCENT);
                    strokePaint.setStrokeWidth(dp(2));
                    c.drawRect(rect, strokePaint);
                }
            }

            for (ControlBtn b : buttons) {
                float pw = dp(b.w);
                float ph = dp(b.h);
                float left = b.cx * vw - pw / 2f;
                float top = b.cy * vh - ph / 2f;
                rect.set(left, top, left + pw, top + ph);
                Bitmap bmp = loadBitmap(b.image);
                if (bmp != null) {
                    paint.setAlpha(Math.round(255 * (b.opacity / 100f)));
                    c.drawBitmap(bmp, null, rect, paint);
                } else {
                    float rad = (Math.min(pw, ph) / 2f) * (b.cornerRadius / 100f);
                    paint.setStyle(Paint.Style.FILL);
                    paint.setColor(applyOpacity(b.bgColor, b.opacity));
                    c.drawRoundRect(rect, rad, rad, paint);
                    if (b.strokeWidth > 0) {
                        strokePaint.setColor(applyOpacity(b.strokeColor, b.opacity));
                        strokePaint.setStrokeWidth(Math.max(1f, dp(b.strokeWidth * 0.08f)));
                        c.drawRoundRect(rect, rad, rad, strokePaint);
                    }
                    textPaint.setColor(applyOpacity(Color.WHITE, b.opacity));
                    textPaint.setTextSize(TypedValue.applyDimension(
                            TypedValue.COMPLEX_UNIT_SP, 12, getResources().getDisplayMetrics()));
                    Paint.FontMetrics fm = textPaint.getFontMetrics();
                    float base = rect.centerY() - (fm.ascent + fm.descent) / 2f;
                    c.drawText(b.name, rect.centerX(), base, textPaint);
                }
                if (b == selectedBtn) {
                    strokePaint.setColor(ACCENT);
                    strokePaint.setStrokeWidth(dp(2));
                    c.drawRect(rect, strokePaint);
                }
            }
        }

        @Override
        public boolean onTouchEvent(MotionEvent e) {
            int vw = getWidth();
            int vh = getHeight();
            if (vw <= 0 || vh <= 0) return false;
            float x = e.getX();
            float y = e.getY();
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                    downX = x;
                    downY = y;
                    moved = false;
                    dragBtn = hitBtn(x, y, vw, vh);
                    dragStick = dragBtn == null ? hitStick(x, y, vw, vh) : null;
                    if (dragBtn != null) {
                        startCx = dragBtn.cx;
                        startCy = dragBtn.cy;
                    } else if (dragStick != null) {
                        startCx = dragStick.cx;
                        startCy = dragStick.cy;
                    }
                    return true;
                case MotionEvent.ACTION_MOVE:
                    if (dragBtn != null || dragStick != null) {
                        float dx = x - downX;
                        float dy = y - downY;
                        if (!moved && (Math.abs(dx) > touchSlop || Math.abs(dy) > touchSlop)) {
                            moved = true;
                        }
                        if (moved) {
                            float ncx = Math.max(0.02f, Math.min(0.98f, startCx + dx / vw));
                            float ncy = Math.max(0.02f, Math.min(0.98f, startCy + dy / vh));
                            if (dragBtn != null) {
                                dragBtn.cx = ncx;
                                dragBtn.cy = ncy;
                                if (drawerOpen && dragBtn == selectedBtn && activePxEdit != null && activePyEdit != null) {
                                    updatingCoords = true;
                                    activePxEdit.setText(trimNum(ncx * vw));
                                    activePyEdit.setText(trimNum(ncy * vh));
                                    updatingCoords = false;
                                }
                            } else {
                                dragStick.cx = ncx;
                                dragStick.cy = ncy;
                                if (drawerOpen && dragStick == selectedStick && activePxEdit != null && activePyEdit != null) {
                                    updatingCoords = true;
                                    activePxEdit.setText(trimNum(ncx * vw));
                                    activePyEdit.setText(trimNum(ncy * vh));
                                    updatingCoords = false;
                                }
                            }
                            invalidate();
                        }
                    }
                    return true;
                case MotionEvent.ACTION_UP:
                    if (dragBtn != null) {
                        if (!moved) {
                            openButtonSidebar(dragBtn);
                        }
                    } else if (dragStick != null) {
                        if (!moved) {
                            openStickSidebar(dragStick);
                        }
                    } else if (drawerOpen) {
                        closeSidebars();
                    } else {
                        openContextSidebar();
                    }
                    dragBtn = null;
                    dragStick = null;
                    return true;
                default:
                    dragBtn = null;
                    dragStick = null;
                    return false;
            }
        }

        private ControlBtn hitBtn(float x, float y, int vw, int vh) {
            for (int i = buttons.size() - 1; i >= 0; i--) {
                ControlBtn b = buttons.get(i);
                float pw = dp(b.w), ph = dp(b.h);
                if (x >= b.cx * vw - pw / 2f && x <= b.cx * vw + pw / 2f
                        && y >= b.cy * vh - ph / 2f && y <= b.cy * vh + ph / 2f) {
                    return b;
                }
            }
            return null;
        }

        private ControlStick hitStick(float x, float y, int vw, int vh) {
            for (int i = sticks.size() - 1; i >= 0; i--) {
                ControlStick j = sticks.get(i);
                float pw = dp(j.w), ph = dp(j.h);
                if (x >= j.cx * vw - pw / 2f && x <= j.cx * vw + pw / 2f
                        && y >= j.cy * vh - ph / 2f && y <= j.cy * vh + ph / 2f) {
                    return j;
                }
            }
            return null;
        }
    }
}
