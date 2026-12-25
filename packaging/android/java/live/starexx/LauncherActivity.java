package live.starexx;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.database.Cursor;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.provider.OpenableColumns;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * What runs before the game (MainActivity) when it is handed something, in a process and a
 * task of its own: a file opened with RTLauncher or shared to it (a resource pack, a world, a mod,
 * the prepared resources) is copied into the game's import inbox, which the game installs from
 * (crates/android/src/import.rs); and a restart the game asked for starts it again once
 * its old process has ended.
 */
public final class LauncherActivity extends Activity {
    /** The game's process id: start the game again once it has ended. */
    static final String AFTER = "live.starexx.AFTER";
    /** What the restart screen says while the game starts again (MainActivity.restart). */
    static final String MESSAGE = "live.starexx.MESSAGE";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        Intent intent = getIntent();
        final int after = intent == null ? 0 : intent.getIntExtra(AFTER, 0);
        Uri file = handedFile(intent);
        if (after != 0) {
            showRestarting(intent.getStringExtra(MESSAGE));
            new Thread(new Runnable() {
                @Override
                public void run() {
                    // A few seconds at most: the game saves and ends as its activity finishes.
                    for (int i = 0; i < 100 && new File("/proc/" + after).exists(); i++) {
                        try {
                            Thread.sleep(50);
                        } catch (InterruptedException e) {
                            break;
                        }
                    }
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            play();
                        }
                    });
                }
            }, "app-restart").start();
        } else if (file != null) {
                final AlertDialog copying = Md2Dialog.showLight(
                        this,
                        Md2Dialog.light(this)
                                .setMessage("Importing file...")
                                .setCancelable(false)
                                .create());
            receive(this, file, new Runnable() {
                @Override
                public void run() {
                    copying.dismiss();
                    play();
                }
            });
        } else if (StartupRecovery.interrupted(this)) {
            // Auto-retry launching the game instead of interrupting startup with the diagnostics screen.
            StartupRecovery.shown(this);
            play();
        } else {
            play();
        }
    }

    private void play() {
        // The game's own task (singleTask): it stays in the recents, this one does not.
        Intent game = new Intent(this, GameActivity.class);
        game.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        startActivity(game);
        finish();
        // Straight into the game's black first frame, no window animation between.
        overridePendingTransition(0, 0);
    }

    /**
     * While the game starts again (a world whose mods are not the running ones): a screen of its
     * own, black, landscape and without bars as the game is, so the phone does not show what is
     * under this see-through activity between the two processes, as if the game had closed.
     */
    @SuppressWarnings("deprecation")
    private void showRestarting(String message) {
        // Android 8.0 refuses an orientation to a see-through activity (it throws).
        if (Build.VERSION.SDK_INT != Build.VERSION_CODES.O) {
            try {
                setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);
            } catch (IllegalStateException e) {
                // As it is, then.
            }
        }
        // Clean solid #F0323E Mojang-style loading transition while switching processes.
        setContentView(new RestartView(this,
                message != null && !message.isEmpty() ? message : "",
                restartLook(this)));
        View decor = getWindow().getDecorView();
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController bars = decor.getWindowInsetsController();
            if (bars != null) {
                bars.hide(WindowInsets.Type.systemBars());
                bars.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            decor.setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        }
    }

    /**
     * The launcher's colours as the game kept them before asking for the restart (android.rs
     * `keep_restart_look`): background, plate, plate border, accent, text, muted text and bar
     * track. Horizon Android's default dark theme when there are none.
     */
    private static int[] restartLook(Context context) {
        int[] look = {0xFF13111C, 0xFF1E1A2B, 0xFF5A5468, 0xFF8B78F0, 0xFFF5F2FC, 0xFFA39BBF,
                0xFF2C2839};
        File file = new File(context.getFilesDir(), "restart-look");
        try (FileInputStream in = new FileInputStream(file)) {
            byte[] bytes = new byte[256];
            int n = in.read(bytes);
            String[] parts = new String(bytes, 0, Math.max(n, 0), "UTF-8").trim().split(" ");
            if (parts.length == look.length) {
                int[] read = new int[look.length];
                for (int i = 0; i < read.length; i++) {
                    read[i] = (int) Long.parseLong(parts[i], 16);
                }
                return read;
            }
        } catch (Exception e) {
            // The default look, then.
        }
        return look;
    }

    /**
     * The restart screen: Horizon Android's launcher intro as it ends (android_control_theme.rs
     * `draw_horizon_intro`, its first frame in the new process), the bar moving until the game
     * is back, and the game's line under it.
     */
    private static final class RestartView extends View {
        private final String message;
        private final int[] look;
        private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        private final RectF rect = new RectF();
        private final Rect srcHalf = new Rect();
        private final RectF dstHalf = new RectF();
        private final Bitmap mojangLogo;
        private final Typeface titleFont;
        private final long start = SystemClock.uptimeMillis();

        RestartView(Context context, String message, int[] look) {
            super(context);
            this.message = message;
            this.look = look;
            this.mojangLogo = BitmapFactory.decodeResource(context.getResources(), R.drawable.mojang_studios);
            this.titleFont = Typeface.create("sans-serif-medium", Typeface.BOLD);
        }

        private static int alpha(int color, float a) {
            return (Math.round((color >>> 24) * a) << 24) | (color & 0x00FFFFFF);
        }

        private void rounded(float x, float y, float w, float h, float r, int color) {
            paint.setStyle(Paint.Style.FILL);
            paint.setColor(color);
            rect.set(x, y, x + w, y + h);
            canvas.drawRoundRect(rect, r, r, paint);
        }

        private void stroke(float x, float y, float w, float h, float r, float width, int color) {
            paint.setStyle(Paint.Style.STROKE);
            paint.setStrokeWidth(width);
            paint.setColor(color);
            rect.set(x, y, x + w, y + h);
            canvas.drawRoundRect(rect, r, r, paint);
        }

        /** Text centred on `cx` with its top at `top`, as the launcher's `text_centered`. */
        private void text(String s, float cx, float top, float size, Typeface face, int color) {
            paint.setStyle(Paint.Style.FILL);
            paint.setTypeface(face);
            paint.setTextSize(size);
            paint.setTextAlign(Paint.Align.CENTER);
            paint.setColor(color);
            canvas.drawText(s, cx, top - paint.ascent(), paint);
        }

        private Canvas canvas;

        @Override
        protected void onDraw(Canvas canvas) {
            this.canvas = canvas;
            int bg = 0xFFF0323E;
            int white = 0xFFFFFFFF;
            float width = getWidth(), height = getHeight();
            float u = Math.max(height / 450f, 1f);
            float w = width / u, h = height / u;
            canvas.drawColor(bg);

            float cx = w * 0.5f;
            float cy = h * 0.5f;
            float logoH = Math.min(w * 0.75f, h) * 0.25f;
            float halfW = logoH * 2.0f;
            if (mojangLogo != null && mojangLogo.getWidth() > 0 && mojangLogo.getHeight() > 1) {
                int lw = mojangLogo.getWidth();
                int lh = mojangLogo.getHeight();
                int midH = lh / 2;
                float topPx = (cy - logoH * 0.5f) * u;
                float botPx = (cy + logoH * 0.5f) * u;
                float leftPx = (cx - halfW) * u;
                float midPx = cx * u;
                float rightPx = (cx + halfW) * u;
                paint.setFilterBitmap(true);
                srcHalf.set(0, 0, lw, midH);
                dstHalf.set(leftPx, topPx, midPx, botPx);
                canvas.drawBitmap(mojangLogo, srcHalf, dstHalf, paint);
                srcHalf.set(0, midH, lw, lh);
                dstHalf.set(midPx, topPx, rightPx, botPx);
                canvas.drawBitmap(mojangLogo, srcHalf, dstHalf, paint);
            } else {
                float titleSize = Math.max(18f, Math.min(logoH * 0.42f, 44f));
                text("MOJANG STUDIOS", cx * u, (cy - titleSize * 0.5f) * u, titleSize * u,
                        titleFont, white);
            }

            float barY = h * 0.8325f;
            float x0 = (cx - halfW) * u;
            float x1 = (cx + halfW) * u;
            float y0 = (barY - 5f) * u;
            float y1 = (barY + 5f) * u;
            stroke(x0, y0, x1 - x0, y1 - y0, 0f, Math.max(1f, u), white);
            float t = (SystemClock.uptimeMillis() - start) / 1000f;
            float innerW = Math.max(4f, (x1 - x0) - 4f * u);
            float segW = innerW * 0.30f;
            float phase = 0.5f - 0.5f * (float) Math.cos(t * Math.PI);
            float fillX = x0 + 2f * u + (innerW - segW) * phase;
            rounded(fillX, y0 + 2f * u, segW, Math.max(2f, (y1 - y0) - 4f * u), 0f, white);
            postInvalidateOnAnimation();
        }
    }

    /** The file an "Open with" or a share hands to Horizon, if any. */
    @SuppressWarnings("deprecation")
    private static Uri handedFile(Intent intent) {
        if (intent == null) {
            return null;
        }
        if (Intent.ACTION_VIEW.equals(intent.getAction())) {
            return intent.getData();
        }
        if (Intent.ACTION_SEND.equals(intent.getAction())) {
            return intent.getParcelableExtra(Intent.EXTRA_STREAM);
        }
        return null;
    }

    /**
     * Copy a file into the game's import inbox as `name.part`, renamed to `name` once complete,
     * on a thread of its own; then `done` on the UI thread (if any).
     */
    static void receive(final Activity activity, final Uri file, final Runnable done) {
        final File inbox = new File(activity.getFilesDir(), "import-inbox");
        final String name = displayName(activity, file);
        new Thread(new Runnable() {
            @Override
            public void run() {
                inbox.mkdirs();
                File part = new File(inbox, name + ".part");
                try (InputStream in = activity.getContentResolver().openInputStream(file);
                        OutputStream out = new FileOutputStream(part)) {
                    if (in == null) {
                        throw new java.io.IOException("nothing to read");
                    }
                    byte[] buffer = new byte[1 << 16];
                    for (int n; (n = in.read(buffer)) > 0; ) {
                        out.write(buffer, 0, n);
                    }
                } catch (Exception e) {
                    part.delete();
                    android.util.Log.w("rtlauncher", "could not receive " + name, e);
                }
                if (part.exists() && !part.renameTo(new File(inbox, name))) {
                    part.delete();
                }
                if (done != null) {
                    activity.runOnUiThread(done);
                }
            }
        }, "app-receive").start();
    }

    /** The file's name as the app it came from shows it, without folders. */
    private static String displayName(Context context, Uri file) {
        String name = null;
        try (Cursor cursor = context.getContentResolver().query(
                file, new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                name = cursor.getString(0);
            }
        } catch (Exception e) {
            // A file:// or an odd provider: the path below.
        }
        if (name == null) {
            name = file.getLastPathSegment();
        }
        if (name == null || name.isEmpty()) {
            name = "imported";
        }
        name = name.replaceAll("[/\\\\:*?\"<>|]", "_");
        // ".part" is the inbox's mark for a file still arriving.
        return name.endsWith(".part") ? name + "_" : name;
    }
}
