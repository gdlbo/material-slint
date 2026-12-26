package dev.materialslint.android

import android.annotation.SuppressLint
import android.app.Activity
import android.os.Build
import android.os.SystemClock
import android.view.HapticFeedbackConstants

/**
 * Maps semantic haptic kinds from `M3Haptics.perform(int)` to Android
 * `HapticFeedbackConstants` with API-level guards and tick throttling.
 */
class MaterialSlintHaptics(
    private val activity: Activity,
) {
    @Volatile
    private var lastTickMs = 0L

    // Kinds: 0 tick, 1 confirm, 2 segment switch, 3 toggle on,
    // 4 toggle off, 5 reject, 6 gesture threshold.
    @SuppressLint("InlinedApi")
    fun perform(kind: Int) {
        val api = Build.VERSION.SDK_INT
        val feedback =
            when {
                kind == 1 && api >= Build.VERSION_CODES.R -> HapticFeedbackConstants.CONFIRM
                kind == 1 -> HapticFeedbackConstants.KEYBOARD_TAP
                kind == 2 && api >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE -> HapticFeedbackConstants.SEGMENT_TICK
                kind == 3 && api >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE -> HapticFeedbackConstants.TOGGLE_ON
                kind == 4 && api >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE -> HapticFeedbackConstants.TOGGLE_OFF
                kind == 5 && api >= Build.VERSION_CODES.R -> HapticFeedbackConstants.REJECT
                kind == 5 -> HapticFeedbackConstants.LONG_PRESS
                kind == 6 && api >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE ->
                    HapticFeedbackConstants.GESTURE_THRESHOLD_ACTIVATE
                kind == 6 && api >= Build.VERSION_CODES.R -> HapticFeedbackConstants.GESTURE_START
                else -> HapticFeedbackConstants.CLOCK_TICK
            }
        if (kind == 0 || kind == 2) {
            val now = SystemClock.uptimeMillis()
            if (now - lastTickMs < 40) return
            lastTickMs = now
        }
        activity.runOnUiThread {
            activity.window.decorView.performHapticFeedback(feedback)
        }
    }
}
