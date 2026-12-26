package live.starexx;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.util.TypedValue;
import android.view.View;
import android.view.Window;
import android.widget.Button;
import android.widget.TextView;

/** Shared Material Design 2 styling for native Android AlertDialogs across the app. */
final class Md2Dialog {
    static final int RED_BUTTON = 0xFFF0323E;
    private static final int LIGHT_SURFACE = 0xFFFFFFFF;
    private static final int LIGHT_BORDER = 0xFFE0E0E0;
    private static final int LIGHT_TITLE = 0xFF1A1A1A;
    private static final int LIGHT_BODY = 0xFF424242;

    private static final int DARK_SURFACE = 0xFF1E1E1E;
    private static final int DARK_BORDER = 0xFF333333;
    private static final int DARK_TITLE = 0xFFF0F0F0;
    private static final int DARK_BODY = 0xFFC8C8C8;

    private Md2Dialog() {}

    static AlertDialog.Builder light(Activity activity) {
        return new AlertDialog.Builder(activity, android.R.style.Theme_Material_Light_Dialog_Alert);
    }

    static AlertDialog.Builder dark(Activity activity) {
        return new AlertDialog.Builder(activity, android.R.style.Theme_Material_Dialog_Alert);
    }

    static Typeface font(Context ctx, boolean bold) {
        return Typeface.create(
                bold ? "sans-serif-medium" : "sans-serif",
                bold ? Typeface.BOLD : Typeface.NORMAL);
    }

    static int dp(Context ctx, float value) {
        return (int) (value * ctx.getResources().getDisplayMetrics().density + 0.5f);
    }

    static AlertDialog showLight(Activity activity, AlertDialog dialog) {
        return showStyled(activity, dialog, LIGHT_SURFACE, LIGHT_BORDER, LIGHT_TITLE, LIGHT_BODY, false);
    }

    static AlertDialog showDark(Activity activity, AlertDialog dialog) {
        return showStyled(activity, dialog, DARK_SURFACE, DARK_BORDER, DARK_TITLE, DARK_BODY, false);
    }

    private static AlertDialog showStyled(
            Activity activity,
            AlertDialog dialog,
            int surface,
            int border,
            int titleColor,
            int bodyColor,
            boolean keepMessageMono) {
        dialog.show();
        Window window = dialog.getWindow();
        if (window != null) {
            GradientDrawable bg = new GradientDrawable();
            bg.setColor(surface);
            bg.setCornerRadius(dp(activity, 8));
            bg.setStroke(dp(activity, 1), border);
            window.setBackgroundDrawable(bg);
            View decor = window.getDecorView();
            if (decor != null) {
                decor.setElevation(dp(activity, 24));
            }
        }
        Typeface regular = font(activity, false);
        Typeface semibold = font(activity, true);
        int titleId = dialog.getContext().getResources().getIdentifier("alertTitle", "id", "android");
        if (titleId != 0) {
            TextView title = dialog.findViewById(titleId);
            if (title != null) {
                title.setTypeface(semibold);
                title.setTextColor(titleColor);
                title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
            }
        }
        TextView message = dialog.findViewById(android.R.id.message);
        if (message != null) {
            message.setTypeface(keepMessageMono ? Typeface.MONOSPACE : regular);
            message.setTextColor(bodyColor);
            message.setLineSpacing(dp(activity, 2), 1.0f);
        }
        for (int which : new int[] {
            DialogInterface.BUTTON_POSITIVE,
            DialogInterface.BUTTON_NEUTRAL,
            DialogInterface.BUTTON_NEGATIVE
        }) {
            Button btn = dialog.getButton(which);
            if (btn != null) {
                btn.setTypeface(semibold);
                btn.setTextColor(RED_BUTTON);
                btn.setAllCaps(true);
                btn.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13);
            }
        }
        return dialog;
    }
}
