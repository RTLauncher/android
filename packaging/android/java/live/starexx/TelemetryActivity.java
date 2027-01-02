package live.starexx;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.ThreadFactory;

/**
 * Redesigned grey-shade Diagnostics screen in its own process.
 * Opening it does not load the game renderer or create a GPU context.
 */
public final class TelemetryActivity extends Activity {
    private static final String GRAPHICS_FILE = "config/settings.yml";
    private static final String LEGACY_JSON_FILE = "config/settings.json";
    private static final String LEGACY_GRAPHICS_FILE = "horizon-graphics.txt";
    private static final String GRAPHICS_KEY = "graphicsApi:";
    private static final String RENDERER_MARKER = "other/horizon-renderer-pending";

    private static final int BG_PAGE = 0xFF141414;
    private static final int BG_CARD = 0xFF1E1E1E;
    private static final int BG_BUTTON = 0xFF2B2B2B;
    private static final int BG_PILL = 0xFF2A2A2A;
    private static final int BORDER = 0xFF333333;
    private static final int INK = 0xFFF0F0F0;
    private static final int INK_SOFT = 0xFFC2C2C2;
    private static final int MUTED = 0xFF8C8C8C;
    private static final int ACCENT_RED = 0xFFF0323E;
    private static final int RIPPLE = 0x28FFFFFF;

    private static final String[] APIS = {"auto", "vulkan", "opengl"};
    private static final int[] API_LABELS = {
        R.string.diagnostics_api_auto,
        R.string.diagnostics_api_vulkan,
        R.string.diagnostics_api_opengl,
    };

    private final Button[] apiButtons = new Button[APIS.length];
    private final ArrayList<Button> actions = new ArrayList<Button>();
    private TextView status;
    private TextView apiBadge;
    private TextView reportBadge;
    private String latest;
    private boolean recovery;
    private int intro;
    private Typeface regular;
    private Typeface semibold;

    private int dp(float value) {
        return Md2Dialog.dp(this, value);
    }

    private GradientDrawable shape(int fill, float radius, int strokeColor) {
        GradientDrawable drawable = new GradientDrawable();
        drawable.setColor(fill);
        drawable.setCornerRadius(dp(radius));
        if (strokeColor != 0) {
            drawable.setStroke(dp(1), strokeColor);
        }
        return drawable;
    }

    private LinearLayout card(LinearLayout parent) {
        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(18), dp(16), dp(18), dp(16));
        box.setBackground(shape(BG_CARD, 14, BORDER));
        box.setElevation(dp(4));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.bottomMargin = dp(12);
        parent.addView(box, lp);
        return box;
    }

    private TextView sectionLabel(LinearLayout parent, String text) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextSize(11);
        tv.setTextColor(MUTED);
        tv.setTypeface(semibold);
        tv.setLetterSpacing(0.08f);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.bottomMargin = dp(10);
        parent.addView(tv, lp);
        return tv;
    }

    private TextView badge(String text, int bgColor, int fgColor) {
        TextView tv = new TextView(this);
        tv.setText(text);
        tv.setTextSize(11);
        tv.setTextColor(fgColor);
        tv.setTypeface(semibold);
        tv.setPadding(dp(10), dp(4), dp(10), dp(4));
        tv.setBackground(shape(bgColor, 99, 0));
        return tv;
    }

    private LinearLayout row(LinearLayout parent, int topMarginDp) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, -2);
        lp.topMargin = dp(topMarginDp);
        parent.addView(row, lp);
        return row;
    }

    private native String makeReport(String privateFolder, String gameFolder, boolean export)
            throws java.io.IOException;

    /** Keep a single persistent thread so mimalloc never reuses a dead main-thread slot. */
    private static final ExecutorService NATIVE = Executors.newSingleThreadExecutor(new ThreadFactory() {
        @Override
        public Thread newThread(Runnable work) {
            return new Thread(work, "diagnostic-export");
        }
    });

    @Override
    public void onCreate(Bundle saved) {
        super.onCreate(saved);
        recovery = getIntent().getBooleanExtra(StartupRecovery.RECOVERY, false);
        intro = recovery ? R.string.diagnostics_recovery_intro : R.string.diagnostics_intro;
        regular = Md2Dialog.font(this, false);
        semibold = Md2Dialog.font(this, true);

        findLatestReport();

        ScrollView scroller = new ScrollView(this);
        scroller.setBackgroundColor(BG_PAGE);
        scroller.setFillViewport(true);

        LinearLayout container = new LinearLayout(this);
        container.setOrientation(LinearLayout.VERTICAL);
        container.setGravity(Gravity.CENTER_HORIZONTAL);
        container.setPadding(dp(20), dp(20), dp(20), dp(28));

        LinearLayout column = new LinearLayout(this);
        column.setOrientation(LinearLayout.VERTICAL);
        int maxWidth = Math.min(dp(640), getResources().getDisplayMetrics().widthPixels - dp(40));
        container.addView(column, new LinearLayout.LayoutParams(Math.max(dp(280), maxWidth), -2));

        // Top App Bar
        LinearLayout header = new LinearLayout(this);
        header.setOrientation(LinearLayout.HORIZONTAL);
        header.setGravity(Gravity.CENTER_VERTICAL);
        header.setPadding(dp(4), dp(4), dp(4), dp(14));

        LinearLayout titleWrap = new LinearLayout(this);
        titleWrap.setOrientation(LinearLayout.VERTICAL);
        TextView title = new TextView(this);
        title.setText(R.string.diagnostics_title);
        title.setTextSize(22);
        title.setTextColor(INK);
        title.setTypeface(semibold);
        titleWrap.addView(title);
        TextView subtitle = new TextView(this);
        subtitle.setText("Logs, Reports & Graphics Recovery");
        subtitle.setTextSize(12);
        subtitle.setTextColor(MUTED);
        subtitle.setTypeface(regular);
        titleWrap.addView(subtitle);
        header.addView(titleWrap, new LinearLayout.LayoutParams(0, -2, 1));

        Button closeTop = makeButton(getString(R.string.diagnostics_close), false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                finish();
            }
        });
        closeTop.setTextColor(ACCENT_RED);
        closeTop.setBackground(new RippleDrawable(ColorStateList.valueOf(RIPPLE), shape(0x00000000, 8, 0), null));
        header.addView(closeTop, new LinearLayout.LayoutParams(-2, dp(38)));
        column.addView(header);

        // Card 1: Status & Recovery Overview
        LinearLayout overview = card(column);
        LinearLayout pills = row(overview, 0);
        pills.addView(badge(
                recovery ? "RECOVERY MODE" : "DIAGNOSTICS READY",
                recovery ? ACCENT_RED : BG_PILL,
                recovery ? 0xFFFFFFFF : INK_SOFT));
        View spacer = new View(this);
        pills.addView(spacer, new LinearLayout.LayoutParams(dp(8), 1));
        apiBadge = badge("", BG_PILL, INK);
        pills.addView(apiBadge);

        status = new TextView(this);
        status.setTextSize(13);
        status.setTextColor(INK_SOFT);
        status.setTypeface(regular);
        status.setLineSpacing(dp(3), 1.0f);
        status.setPadding(0, dp(12), 0, dp(10));
        status.setText(intro);
        overview.addView(status);

        reportBadge = new TextView(this);
        reportBadge.setTextSize(11);
        reportBadge.setTextColor(MUTED);
        reportBadge.setTypeface(regular);
        updateReportBadge();
        overview.addView(reportBadge);

        View.OnClickListener retry = new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                startActivity(new Intent(TelemetryActivity.this, GameActivity.class)
                        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK));
                finish();
            }
        };

        // Card 2: Logs & Reports (2 buttons per row)
        LinearLayout logsCard = card(column);
        sectionLabel(logsCard, "LOGS & REPORTS");
        LinearLayout logRow1 = row(logsCard, 0);
        addRowButton(logRow1, R.string.diagnostics_export, true, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                report(true);
            }
        });
        addRowButton(logRow1, R.string.diagnostics_share, false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                share();
            }
        });
        LinearLayout logRow2 = row(logsCard, 8);
        addRowButton(logRow2, R.string.diagnostics_view_log, false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                report(false);
            }
        });
        addRowButton(logRow2, R.string.diagnostics_reset_gpu_driver, false, new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                resetGpuDriver();
            }
        });

        // Card 3: Graphics & Startup
        LinearLayout gfxCard = card(column);
        sectionLabel(gfxCard, "GRAPHICS & STARTUP");
        TextView apiHint = new TextView(this);
        apiHint.setText(R.string.diagnostics_api);
        apiHint.setTextSize(12);
        apiHint.setTextColor(INK_SOFT);
        apiHint.setTypeface(regular);
        gfxCard.addView(apiHint);

        LinearLayout apiRow = row(gfxCard, 8);
        for (int i = 0; i < APIS.length; i++) {
            final String api = APIS[i];
            apiButtons[i] = addRowButton(apiRow, API_LABELS[i], false, new View.OnClickListener() {
                @Override
                public void onClick(View view) {
                    chooseApi(api);
                }
            });
        }
        showApi(graphicsApi());

        LinearLayout bottomRow = row(gfxCard, 10);
        addRowButton(bottomRow, R.string.diagnostics_start, recovery, retry);

        scroller.addView(container);
        setContentView(scroller);

        if (recovery) {
            StartupRecovery.offered(this);
        }
    }

    private void findLatestReport() {
        File[] files = new File(gameFolder(), "diagnostic/reports").listFiles();
        if (files != null) {
            for (File file : files) {
                if (file.isFile()
                        && file.getName().matches("([a-z0-9-]+-)?diagnostics-[0-9]+\\.zip")
                        && (latest == null || latest.compareTo(file.getName()) < 0)) {
                    latest = file.getName();
                }
            }
        }
    }

    private void updateReportBadge() {
        reportBadge.setText(latest == null
                ? "Latest report: none exported yet"
                : "Latest report: " + latest);
    }

    private Button makeButton(String text, boolean primary, View.OnClickListener listener) {
        Button button = new Button(this);
        button.setText(text);
        button.setAllCaps(false);
        button.setTextSize(13);
        button.setTypeface(semibold);
        button.setMinHeight(dp(42));
        button.setMinimumHeight(dp(42));
        button.setPadding(dp(12), dp(8), dp(12), dp(8));
        style(button, primary);
        button.setOnClickListener(listener);
        actions.add(button);
        return button;
    }

    private Button addRowButton(LinearLayout parent, int textRes, boolean primary, View.OnClickListener listener) {
        Button button = makeButton(getString(textRes), primary, listener);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(0, -2, 1);
        if (parent.getChildCount() > 0) {
            lp.leftMargin = dp(8);
        }
        parent.addView(button, lp);
        return button;
    }

    private void style(Button button, boolean primary) {
        int ink = primary ? 0xFFFFFFFF : INK;
        button.setTextColor(new ColorStateList(
                new int[][] {new int[] {-android.R.attr.state_enabled}, new int[] {}},
                new int[] {(ink & 0xFFFFFF) | 0x66000000, ink}));
        int fill = primary ? ACCENT_RED : BG_BUTTON;
        int border = primary ? 0 : BORDER;
        button.setBackground(new RippleDrawable(
                ColorStateList.valueOf(RIPPLE),
                shape(fill, 10, border),
                null));
    }

    private void busy(boolean value) {
        for (Button button : actions) {
            button.setEnabled(!value);
        }
    }

    private File gameFolder() {
        return GameFolder.choose(getFilesDir(), MainActivity.sharedFolder(this)).root();
    }

    private String graphicsApi() {
        File ymlFile = new File(gameFolder(), GRAPHICS_FILE);
        if (ymlFile.isFile()) {
            try (BufferedReader in = new BufferedReader(new InputStreamReader(new FileInputStream(ymlFile), StandardCharsets.UTF_8))) {
                boolean inGraphics = false;
                for (String raw = in.readLine(); raw != null; raw = in.readLine()) {
                    String trimmed = raw.trim();
                    if (trimmed.isEmpty() || trimmed.startsWith("#")) {
                        continue;
                    }
                    if (!raw.startsWith(" ") && !raw.startsWith("\t")) {
                        inGraphics = trimmed.equals("graphics:");
                        continue;
                    }
                    if (inGraphics && trimmed.startsWith(GRAPHICS_KEY)) {
                        String val = trimmed.substring(GRAPHICS_KEY.length()).trim();
                        val = val.replace("\"", "").replace("'", "");
                        if (!val.isEmpty()) {
                            return val;
                        }
                    }
                }
            } catch (IOException ignored) {
            }
        }
        File jsonFile = new File(gameFolder(), LEGACY_JSON_FILE);
        try (BufferedReader in = new BufferedReader(new InputStreamReader(new FileInputStream(jsonFile), StandardCharsets.UTF_8))) {
            StringBuilder sb = new StringBuilder();
            for (String line = in.readLine(); line != null; line = in.readLine()) {
                sb.append(line).append('\n');
            }
            org.json.JSONObject root = new org.json.JSONObject(sb.toString());
            org.json.JSONObject gfx = root.optJSONObject("graphics");
            if (gfx != null) {
                String api = gfx.optString("graphicsApi", "").trim();
                if (!api.isEmpty()) {
                    return api;
                }
            }
        } catch (Exception ignored) {
        }
        File file = new File(gameFolder(), LEGACY_GRAPHICS_FILE);
        try (BufferedReader in = new BufferedReader(new InputStreamReader(new FileInputStream(file), StandardCharsets.UTF_8))) {
            for (String line = in.readLine(); line != null; line = in.readLine()) {
                if (line.startsWith(GRAPHICS_KEY)) {
                    return line.substring(GRAPHICS_KEY.length()).trim();
                }
            }
        } catch (IOException ignored) {
        }
        return "auto";
    }

    private void showApi(String api) {
        for (int i = 0; i < APIS.length; i++) {
            boolean active = APIS[i].equals(api);
            style(apiButtons[i], active);
            if (active && apiBadge != null) {
                apiBadge.setText("API: " + getString(API_LABELS[i]));
            }
        }
    }

    private void chooseApi(String api) {
        File folder = gameFolder();
        File file = new File(folder, GRAPHICS_FILE);
        try {
            ArrayList<String> lines = new ArrayList<String>();
            if (file.isFile()) {
                try (BufferedReader in = new BufferedReader(new InputStreamReader(new FileInputStream(file), StandardCharsets.UTF_8))) {
                    for (String raw = in.readLine(); raw != null; raw = in.readLine()) {
                        lines.add(raw);
                    }
                }
            }
            int gfxIdx = -1;
            int keyIdx = -1;
            int insertIdx = -1;
            boolean inGraphics = false;
            for (int i = 0; i < lines.size(); i++) {
                String raw = lines.get(i);
                String trimmed = raw.trim();
                if (!raw.startsWith(" ") && !raw.startsWith("\t") && !trimmed.isEmpty() && !trimmed.startsWith("#")) {
                    if (inGraphics) {
                        insertIdx = i;
                        break;
                    }
                    if (trimmed.equals("graphics:")) {
                        inGraphics = true;
                        gfxIdx = i;
                    } else if (trimmed.equals("graphics: {}")) {
                        lines.set(i, "graphics:");
                        gfxIdx = i;
                        insertIdx = i + 1;
                        break;
                    }
                } else if (inGraphics && trimmed.startsWith(GRAPHICS_KEY)) {
                    keyIdx = i;
                    break;
                }
            }
            if (keyIdx >= 0) {
                lines.set(keyIdx, "  " + GRAPHICS_KEY + " " + api);
            } else if (gfxIdx >= 0) {
                int at = insertIdx >= 0 ? insertIdx : lines.size();
                lines.add(at, "  " + GRAPHICS_KEY + " " + api);
            } else {
                if (!lines.isEmpty() && !lines.get(lines.size() - 1).trim().isEmpty()) {
                    lines.add("");
                }
                lines.add("graphics:");
                lines.add("  " + GRAPHICS_KEY + " " + api);
            }
            StringBuilder outText = new StringBuilder();
            for (String line : lines) {
                outText.append(line).append('\n');
            }
            if (file.getParentFile() != null) {
                file.getParentFile().mkdirs();
            }
            try (OutputStream out = new FileOutputStream(file)) {
                out.write(outText.toString().getBytes(StandardCharsets.UTF_8));
            }
            new File(folder, RENDERER_MARKER).delete();
            new File(folder, "horizon-renderer-pending").delete();
        } catch (Exception error) {
            status.setText(getString(R.string.diagnostics_failed, String.valueOf(error.getMessage())));
            return;
        }
        showApi(api);
        for (int i = 0; i < APIS.length; i++) {
            if (APIS[i].equals(api)) {
                status.setText(getString(R.string.diagnostics_api_set, getString(API_LABELS[i])));
            }
        }
    }

    private void report(final boolean export) {
        busy(true);
        status.setText(R.string.diagnostics_working);
        final String privateFolder = getFilesDir().getAbsolutePath();
        String shared = MainActivity.sharedFolder(this);
        final String game = shared == null ? privateFolder : shared;
        NATIVE.execute(new Runnable() {
            @Override
            public void run() {
                try {
                    System.loadLibrary("horizon_android");
                    final String result = makeReport(privateFolder, game, export);
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            if (isFinishing() || isDestroyed()) {
                                return;
                            }
                            busy(false);
                            if (export) {
                                latest = result;
                                updateReportBadge();
                                status.setText(R.string.diagnostics_exported);
                            } else {
                                showLog(result);
                                status.setText(intro);
                            }
                        }
                    });
                } catch (final Throwable error) {
                    runOnUiThread(new Runnable() {
                        @Override
                        public void run() {
                            if (isFinishing() || isDestroyed()) {
                                return;
                            }
                            busy(false);
                            status.setText(getString(R.string.diagnostics_failed, String.valueOf(error.getMessage())));
                        }
                    });
                }
            }
        });
    }

    private void showLog(final String result) {
        TextView text = new TextView(this);
        text.setTextIsSelectable(true);
        text.setText(result);
        text.setTypeface(Typeface.MONOSPACE);
        text.setTextSize(11);
        text.setTextColor(INK_SOFT);
        text.setPadding(dp(20), dp(12), dp(20), dp(12));

        ScrollView scroll = new ScrollView(this);
        scroll.addView(text);
        FrameLayout wrapper = new FrameLayout(this);
        int maxH = Math.min(dp(340), (int) (getResources().getDisplayMetrics().heightPixels * 0.58f));
        wrapper.addView(scroll, new FrameLayout.LayoutParams(-1, maxH));

        AlertDialog dialog = Md2Dialog.dark(this)
                .setTitle(R.string.diagnostics_view_log)
                .setView(wrapper)
                .setNeutralButton("Copy", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface ignored, int which) {
                        ClipboardManager cm = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
                        if (cm != null) {
                            cm.setPrimaryClip(ClipData.newPlainText("RTLauncher Log", result));
                            Toast.makeText(TelemetryActivity.this, "Log copied", Toast.LENGTH_SHORT).show();
                        }
                    }
                })
                .setPositiveButton(R.string.diagnostics_close, null)
                .create();
        Md2Dialog.showDark(this, dialog);
    }

    private void share() {
        if (latest == null) {
            status.setText(R.string.diagnostics_no_report);
            return;
        }
        Uri uri = Uri.parse("content://" + getPackageName() + ".updates/diagnostics/" + latest);
        Intent send = new Intent(Intent.ACTION_SEND).setType("application/zip");
        send.putExtra(Intent.EXTRA_STREAM, uri);
        send.setClipData(ClipData.newRawUri(getString(R.string.diagnostics_title), uri));
        send.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try {
            startActivity(Intent.createChooser(send, null));
        } catch (android.content.ActivityNotFoundException error) {
            status.setText(getString(R.string.diagnostics_failed, String.valueOf(error.getMessage())));
        }
    }

    private void resetGpuDriver() {
        File drivers = new File(getFilesDir(), "gpu-drivers");
        boolean reset = new File(drivers, "current").delete() | new File(drivers, "starts").delete();
        status.setText(reset ? R.string.diagnostics_gpu_driver_reset : R.string.diagnostics_gpu_driver_system);
    }
}
