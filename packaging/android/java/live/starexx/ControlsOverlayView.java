package live.starexx;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.util.TypedValue;
import android.view.View;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

/**
 * Native Android overlay that draws the New Controls preset directly over the game surface
 * using the system font (sans-serif), smooth vector shapes, and optional PNG images.
 * Touch events pass straight through to the game; state updates arrive from Rust via JNI.
 */
public final class ControlsOverlayView extends View {
    private static final int DEFAULT_BG_COLOR = 0x99000000;
    private static final int DEFAULT_STROKE_COLOR = 0xFFFFFFFF;

    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint strokePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint textPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final RectF rect = new RectF();
    private final List<Btn> buttons = new ArrayList<>();
    private final List<Stick> sticks = new ArrayList<>();
    private final Map<String, Bitmap> bitmapCache = new HashMap<>();
    private final Set<Integer> activeButtons = new HashSet<>();

    private String loadedActiveName = "";
    private long loadedActiveMtime = -1L;
    private long loadedJsonMtime = -1L;
    private long lastCheckMs = 0L;

    private boolean inMenu = true;
    private boolean hideGui = false;
    private float globalOpacity = 1.0f;
    private int activeStickIdx = -1;
    private float stickAnchorX = 0f;
    private float stickAnchorY = 0f;
    private float stickKnobX = 0f;
    private float stickKnobY = 0f;
    private boolean forwardLocked = false;

    private static final class Btn {
        String name = "NEW";
        float cx = 0.5f;
        float cy = 0.5f;
        float w = 64f;
        float h = 64f;
        int bgColor = DEFAULT_BG_COLOR;
        int strokeColor = DEFAULT_STROKE_COLOR;
        int strokeWidth = 0;
        int cornerRadius = 0;
        int opacity = 100;
        boolean inGame = true;
        boolean inMenus = true;
        boolean hasSpecialGui = false;
        String image = "";
    }

    private static final class Stick {
        float cx = 0.2f;
        float cy = 0.72f;
        float w = 150f;
        float h = 150f;
        int bgColor = DEFAULT_BG_COLOR;
        int strokeColor = DEFAULT_STROKE_COLOR;
        int strokeWidth = 0;
        int opacity = 100;
        boolean inGame = true;
        boolean inMenus = true;
        boolean forwardLock = false;
        boolean floating = false;
        String image = "";
    }

    public ControlsOverlayView(Context context) {
        super(context);
        setClickable(false);
        setFocusable(false);
        setFocusableInTouchMode(false);
        setSoundEffectsEnabled(false);
        setWillNotDraw(false);
        strokePaint.setStyle(Paint.Style.STROKE);
        textPaint.setTypeface(Typeface.create("sans-serif", Typeface.NORMAL));
        textPaint.setTextAlign(Paint.Align.CENTER);
        textPaint.setColor(Color.WHITE);
        reloadIfNeeded(true);
    }

    void updateState(
            boolean inMenu,
            boolean hideGui,
            float globalOpacity,
            String activeBtnsCsv,
            int activeStickIdx,
            float stickAnchorX,
            float stickAnchorY,
            float stickKnobX,
            float stickKnobY,
            boolean forwardLocked) {
        reloadIfNeeded(false);
        this.inMenu = inMenu;
        this.hideGui = hideGui;
        this.globalOpacity = Math.max(0f, Math.min(1f, globalOpacity));
        this.activeButtons.clear();
        if (activeBtnsCsv != null && !activeBtnsCsv.isEmpty()) {
            String[] parts = activeBtnsCsv.split(",");
            for (String p : parts) {
                try {
                    this.activeButtons.add(Integer.parseInt(p.trim()));
                } catch (Throwable ignored) {
                }
            }
        }
        this.activeStickIdx = activeStickIdx;
        this.stickAnchorX = stickAnchorX;
        this.stickAnchorY = stickAnchorY;
        this.stickKnobX = stickKnobX;
        this.stickKnobY = stickKnobY;
        this.forwardLocked = forwardLocked;
        invalidate();
    }

    void reloadIfNeeded(boolean force) {
        long now = System.currentTimeMillis();
        if (!force && now - lastCheckMs < 350L) {
            return;
        }
        lastCheckMs = now;
        File dir = controlsDir();
        File activeFile = new File(dir, "active.txt");
        long activeMtime = activeFile.isFile() ? activeFile.lastModified() : -1L;
        String wanted = readActiveFileName(activeFile);
        File jsonFile = new File(dir, wanted);
        long jsonMtime = jsonFile.isFile() ? jsonFile.lastModified() : -1L;
        if (!force
                && wanted.equals(loadedActiveName)
                && activeMtime == loadedActiveMtime
                && jsonMtime == loadedJsonMtime) {
            return;
        }
        loadedActiveName = wanted;
        loadedActiveMtime = activeMtime;
        loadedJsonMtime = jsonMtime;
        if (!jsonFile.isFile()) {
            File[] list = dir.listFiles();
            if (list != null) {
                for (File f : list) {
                    if (f.isFile() && f.getName().toLowerCase(java.util.Locale.ROOT).endsWith(".json")) {
                        jsonFile = f;
                        loadedActiveName = f.getName();
                        loadedJsonMtime = f.lastModified();
                        break;
                    }
                }
            }
        }
        if (jsonFile.isFile()) {
            parseJson(jsonFile);
        } else {
            buttons.clear();
            sticks.clear();
        }
        invalidate();
    }

    private File controlsDir() {
        String shared = null;
        try {
            shared = MainActivity.sharedFolder(getContext());
        } catch (Throwable ignored) {
        }
        File base = shared != null ? new File(shared) : getContext().getFilesDir();
        return new File(base, "config/controls");
    }

    private String readActiveFileName(File activeFile) {
        if (!activeFile.isFile()) {
            return "default.json";
        }
        try {
            String raw = new String(readAll(new FileInputStream(activeFile)), StandardCharsets.UTF_8).trim();
            if (!raw.isEmpty() && !raw.contains("/") && !raw.contains("\\")) {
                return raw.toLowerCase(java.util.Locale.ROOT).endsWith(".json") ? raw : raw + ".json";
            }
        } catch (Throwable ignored) {
        }
        return "default.json";
    }

    private void parseJson(File file) {
        try {
            String text = new String(readAll(new FileInputStream(file)), StandardCharsets.UTF_8);
            JSONObject rootObj = new JSONObject(text);
            buttons.clear();
            sticks.clear();
            JSONArray ba = rootObj.optJSONArray("b");
            if (ba != null) {
                for (int i = 0; i < ba.length(); i++) {
                    JSONObject o = ba.getJSONObject(i);
                    Btn b = new Btn();
                    b.name = o.optString("n", "NEW");
                    b.cx = (float) o.optDouble("x", 0.5);
                    b.cy = (float) o.optDouble("y", 0.5);
                    b.w = (float) o.optDouble("w", 64.0);
                    b.h = (float) o.optDouble("h", 64.0);
                    JSONArray ma = o.optJSONArray("m");
                    if (ma != null) {
                        for (int k = 0; k < ma.length(); k++) {
                            String tok = ma.optString(k, "");
                            if ("SPECIAL_GUI".equals(tok) || "GUI".equals(tok)) {
                                b.hasSpecialGui = true;
                            }
                        }
                    }
                    b.bgColor = parseHex(o.optString("bg", "#99000000"), DEFAULT_BG_COLOR);
                    b.strokeColor = parseHex(o.optString("sc", "#FFFFFFFF"), DEFAULT_STROKE_COLOR);
                    b.strokeWidth = o.optInt("sw", 0);
                    b.cornerRadius = o.optInt("cr", 0);
                    b.opacity = o.optInt("op", 100);
                    b.inGame = o.optInt("ig", 1) != 0;
                    b.inMenus = o.optInt("im", 1) != 0;
                    b.image = o.optString("img", "");
                    buttons.add(b);
                }
            }
            JSONArray ja = rootObj.optJSONArray("j");
            if (ja != null) {
                for (int i = 0; i < ja.length(); i++) {
                    JSONObject o = ja.getJSONObject(i);
                    Stick j = new Stick();
                    j.cx = (float) o.optDouble("x", 0.2);
                    j.cy = (float) o.optDouble("y", 0.72);
                    j.w = (float) o.optDouble("w", 150.0);
                    j.h = (float) o.optDouble("h", 150.0);
                    j.bgColor = parseHex(o.optString("bg", "#99000000"), DEFAULT_BG_COLOR);
                    j.strokeColor = parseHex(o.optString("sc", "#FFFFFFFF"), DEFAULT_STROKE_COLOR);
                    j.strokeWidth = o.optInt("sw", 0);
                    j.opacity = o.optInt("op", 100);
                    j.inGame = o.optInt("ig", 1) != 0;
                    j.inMenus = o.optInt("im", 1) != 0;
                    j.forwardLock = o.optInt("fl", 0) != 0;
                    j.floating = o.optInt("ft", 0) != 0;
                    j.image = o.optString("img", "");
                    sticks.add(j);
                }
            }
        } catch (Throwable ignored) {
        }
    }

    @Override
    protected void onDraw(Canvas c) {
        super.onDraw(c);
        int vw = getWidth();
        int vh = getHeight();
        if (vw <= 0 || vh <= 0) {
            return;
        }
        if (globalOpacity <= 0.01f && !hideGui) {
            return;
        }

        // Joysticks (hidden when GUI is hidden; floating joysticks hidden when unused).
        if (!hideGui) {
            for (int i = 0; i < sticks.size(); i++) {
                Stick j = sticks.get(i);
                if (inMenu ? !j.inMenus : !j.inGame) {
                    continue;
                }
                boolean isActive = (activeStickIdx == i);
                if (j.floating && !isActive) {
                    continue;
                }
                float effOp = Math.max(0f, Math.min(1f, j.opacity / 100f)) * globalOpacity;
                if (effOp <= 0.01f) {
                    continue;
                }
                float pw = dp(j.w);
                float ph = dp(j.h);
                float cx = isActive ? stickAnchorX * vw : j.cx * vw;
                float cy = isActive ? stickAnchorY * vh : j.cy * vh;
                float rad = Math.min(pw, ph) / 2f;
                rect.set(cx - pw / 2f, cy - ph / 2f, cx + pw / 2f, cy + ph / 2f);
                Bitmap bmp = loadBitmap(j.image);
                if (bmp != null) {
                    paint.setAlpha(Math.round(255f * effOp));
                    c.drawBitmap(bmp, null, rect, paint);
                    paint.setAlpha(255);
                } else {
                    paint.setStyle(Paint.Style.FILL);
                    paint.setColor(applyAlpha(j.bgColor, effOp));
                    c.drawCircle(cx, cy, rad, paint);
                    if (j.strokeWidth > 0) {
                        strokePaint.setColor(applyAlpha(j.strokeColor, effOp));
                        strokePaint.setStrokeWidth(Math.max(1f, dp(j.strokeWidth * 0.08f)));
                        c.drawCircle(cx, cy, rad, strokePaint);
                    }
                }
                float kx;
                float ky;
                if (isActive) {
                    kx = stickKnobX * vw;
                    ky = stickKnobY * vh;
                } else if (forwardLocked && j.forwardLock) {
                    kx = cx;
                    ky = cy - rad * 0.72f;
                } else {
                    kx = cx;
                    ky = cy;
                }
                paint.setStyle(Paint.Style.FILL);
                paint.setColor(applyAlpha(0xAAFFFFFF, effOp));
                c.drawCircle(kx, ky, Math.max(dp(6), rad * 0.34f), paint);
            }
        }

        // Buttons (when GUI hidden, keep only SPECIAL_GUI buttons visible to toggle back on).
        float textSizePx = TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_SP, 12, getResources().getDisplayMetrics());
        textPaint.setTextSize(textSizePx);
        Paint.FontMetrics fm = textPaint.getFontMetrics();

        for (int i = 0; i < buttons.size(); i++) {
            Btn b = buttons.get(i);
            if (inMenu ? !b.inMenus : !b.inGame) {
                continue;
            }
            if (hideGui && !b.hasSpecialGui) {
                continue;
            }
            float effOp = b.hasSpecialGui
                    ? Math.max(0.25f, Math.min(1f, b.opacity / 100f))
                    : Math.max(0f, Math.min(1f, b.opacity / 100f)) * globalOpacity;
            if (effOp <= 0.01f) {
                continue;
            }
            float pw = dp(b.w);
            float ph = dp(b.h);
            float left = b.cx * vw - pw / 2f;
            float top = b.cy * vh - ph / 2f;
            rect.set(left, top, left + pw, top + ph);
            float rad = (Math.min(pw, ph) / 2f) * (Math.max(0, Math.min(100, b.cornerRadius)) / 100f);
            boolean active = activeButtons.contains(i);

            Bitmap bmp = loadBitmap(b.image);
            if (bmp != null) {
                paint.setAlpha(Math.round(255f * effOp));
                c.drawBitmap(bmp, null, rect, paint);
                paint.setAlpha(255);
                if (active) {
                    paint.setStyle(Paint.Style.FILL);
                    paint.setColor(applyAlpha(0x38FFFFFF, Math.max(0.35f, effOp)));
                    c.drawRoundRect(rect, rad, rad, paint);
                }
            } else {
                paint.setStyle(Paint.Style.FILL);
                paint.setColor(applyAlpha(b.bgColor, effOp));
                c.drawRoundRect(rect, rad, rad, paint);
                if (active) {
                    // Active highlight only (no extra border ring for toggled buttons).
                    paint.setStyle(Paint.Style.FILL);
                    paint.setColor(applyAlpha(0x38FFFFFF, Math.max(0.35f, effOp)));
                    c.drawRoundRect(rect, rad, rad, paint);
                }
                if (b.strokeWidth > 0) {
                    strokePaint.setColor(applyAlpha(b.strokeColor, effOp));
                    strokePaint.setStrokeWidth(Math.max(1f, dp(b.strokeWidth * 0.08f)));
                    c.drawRoundRect(rect, rad, rad, strokePaint);
                }
                if (!b.name.isEmpty()) {
                    textPaint.setColor(applyAlpha(Color.WHITE, effOp));
                    float base = rect.centerY() - (fm.ascent + fm.descent) / 2f;
                    c.drawText(b.name, rect.centerX(), base, textPaint);
                }
            }
        }
    }

    private Bitmap loadBitmap(String name) {
        if (name == null || name.isEmpty()) {
            return null;
        }
        if (bitmapCache.containsKey(name)) {
            return bitmapCache.get(name);
        }
        File f = new File(new File(controlsDir(), "images"), name);
        Bitmap bmp = null;
        if (f.isFile()) {
            try {
                bmp = BitmapFactory.decodeFile(f.getAbsolutePath());
            } catch (Throwable ignored) {
            }
        }
        bitmapCache.put(name, bmp);
        return bmp;
    }

    private float dp(float v) {
        return TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics());
    }

    private static int parseHex(String s, int fallback) {
        try {
            String h = s.trim();
            if (!h.startsWith("#")) {
                h = "#" + h;
            }
            return Color.parseColor(h);
        } catch (Throwable ignored) {
            return fallback;
        }
    }

    private static int applyAlpha(int color, float factor) {
        int a = Math.round(Color.alpha(color) * Math.max(0f, Math.min(1f, factor)));
        return Color.argb(a, Color.red(color), Color.green(color), Color.blue(color));
    }

    private static byte[] readAll(InputStream is) throws Exception {
        try {
            ByteArrayOutputStream bos = new ByteArrayOutputStream();
            byte[] buf = new byte[4096];
            int n;
            while ((n = is.read(buf)) != -1) {
                bos.write(buf, 0, n);
            }
            return bos.toByteArray();
        } finally {
            is.close();
        }
    }
}
