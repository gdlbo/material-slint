package dev.materialslint.android

import android.annotation.TargetApi
import android.app.Activity
import android.app.ActivityManager
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Color
import android.os.Build
import android.view.View
import android.view.WindowManager

/**
 * Configures edge-to-edge rendering, cutout handling, high-refresh-rate voting,
 * Recents task colors, font scaling, dark mode, and Android 12+ Material You
 * 40-color palette extraction for a Slint Android activity.
 */
class MaterialSlintAppearance(
    private val activity: Activity,
    private val appLabel: String = activity.applicationInfo.loadLabel(activity.packageManager).toString(),
    private val taskIconResId: Int = activity.applicationInfo.icon,
    private val darkSurfaceColor: Int = 0xFF111318.toInt(),
    private val lightSurfaceColor: Int = 0xFFF5F6FA.toInt(),
    private val publishNightMode: (Boolean) -> Unit = MaterialSlintBridge::setSystemDark,
    private val publishAccents: (IntArray) -> Unit = MaterialSlintBridge::setSystemAccents,
    private val publishFontScale: (Float) -> Unit = MaterialSlintBridge::setFontScale,
) {
    private var themeMode = 0
    private var taskDescriptionKey: Pair<String, Int>? = null

    @Suppress("DEPRECATION") // Compatibility for Android 8-10 and pre-API 35 edge-to-edge.
    fun attach(initialTheme: Int = 0) {
        val window = activity.window
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(false)
        } else {
            val decor = window.decorView
            decor.systemUiVisibility =
                decor.systemUiVisibility or
                View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        }
        if (Build.VERSION.SDK_INT < 35) {
            window.statusBarColor = Color.TRANSPARENT
            window.navigationBarColor = Color.TRANSPARENT
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
            window.isStatusBarContrastEnforced = false
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            window.attributes =
                window.attributes.apply {
                    layoutInDisplayCutoutMode =
                        if (Build.VERSION.SDK_INT >= 35) {
                            WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                        } else {
                            WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
                        }
                }
        }
        setThemeMode(initialTheme)
        refresh()
    }

    fun setThemeMode(mode: Int) {
        themeMode = mode
        updateTaskDescription()
    }

    /** Re-reads night mode, Material You palette, font scale, and display refresh rate. */
    fun refresh() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val display = activity.display
            val mode = display?.mode
            val fastest =
                display
                    ?.supportedModes
                    ?.filter { it.physicalWidth == mode?.physicalWidth && it.physicalHeight == mode?.physicalHeight }
                    ?.maxByOrNull { it.refreshRate }
            val window = activity.window
            if (fastest != null &&
                fastest.refreshRate > 60f &&
                window.attributes.preferredRefreshRate != fastest.refreshRate
            ) {
                window.attributes =
                    window.attributes.apply { preferredRefreshRate = fastest.refreshRate }
            }
        }
        publishNightMode(systemDark())
        publishFontScale(
            activity.resources.configuration.fontScale
                .coerceIn(0.85f, 1.75f),
        )
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            publishAccents(extractMaterialYouPalette())
        }
        updateTaskDescription()
    }

    @TargetApi(Build.VERSION_CODES.S)
    private fun extractMaterialYouPalette(): IntArray =
        intArrayOf(
            // Accent pairs: light/dark primary, on-primary, primary-container,
            // on-primary-container, secondary-container, on-secondary-container, secondary.
            color(android.R.color.system_accent1_600),
            color(android.R.color.system_accent1_200),
            Color.WHITE,
            color(android.R.color.system_accent1_800),
            color(android.R.color.system_accent1_100),
            color(android.R.color.system_accent1_700),
            color(android.R.color.system_accent1_900),
            color(android.R.color.system_accent1_100),
            color(android.R.color.system_accent2_100),
            color(android.R.color.system_accent2_700),
            color(android.R.color.system_accent2_900),
            color(android.R.color.system_accent2_100),
            color(android.R.color.system_accent2_600),
            color(android.R.color.system_accent2_200),
            // neutral1 ramp, tones 100 down to 0.
            color(android.R.color.system_neutral1_0),
            color(android.R.color.system_neutral1_10),
            color(android.R.color.system_neutral1_50),
            color(android.R.color.system_neutral1_100),
            color(android.R.color.system_neutral1_200),
            color(android.R.color.system_neutral1_300),
            color(android.R.color.system_neutral1_400),
            color(android.R.color.system_neutral1_500),
            color(android.R.color.system_neutral1_600),
            color(android.R.color.system_neutral1_700),
            color(android.R.color.system_neutral1_800),
            color(android.R.color.system_neutral1_900),
            color(android.R.color.system_neutral1_1000),
            // neutral2 (neutral variant) ramp, tones 100 down to 0.
            color(android.R.color.system_neutral2_0),
            color(android.R.color.system_neutral2_10),
            color(android.R.color.system_neutral2_50),
            color(android.R.color.system_neutral2_100),
            color(android.R.color.system_neutral2_200),
            color(android.R.color.system_neutral2_300),
            color(android.R.color.system_neutral2_400),
            color(android.R.color.system_neutral2_500),
            color(android.R.color.system_neutral2_600),
            color(android.R.color.system_neutral2_700),
            color(android.R.color.system_neutral2_800),
            color(android.R.color.system_neutral2_900),
            color(android.R.color.system_neutral2_1000),
        )

    private fun updateTaskDescription() {
        val dark = themeMode == 2 || (themeMode == 0 && systemDark())
        val color = if (dark) darkSurfaceColor else lightSurfaceColor
        val key = appLabel to color
        if (taskDescriptionKey == key) return
        taskDescriptionKey = key
        activity.setTaskDescription(buildTaskDescription(appLabel, color))
    }

    private fun buildTaskDescription(
        label: String,
        color: Int,
    ): ActivityManager.TaskDescription =
        when {
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU ->
                buildTaskDescriptionApi33(label, color)
            Build.VERSION.SDK_INT >= Build.VERSION_CODES.P ->
                buildTaskDescriptionApi28(label, color)
            else -> buildTaskDescriptionLegacy(label, color)
        }

    @TargetApi(Build.VERSION_CODES.TIRAMISU)
    private fun buildTaskDescriptionApi33(
        label: String,
        color: Int,
    ): ActivityManager.TaskDescription =
        ActivityManager.TaskDescription
            .Builder()
            .setLabel(label)
            .apply { if (taskIconResId != 0) setIcon(taskIconResId) }
            .setPrimaryColor(color)
            .setBackgroundColor(color)
            .build()

    @Suppress("DEPRECATION")
    @TargetApi(Build.VERSION_CODES.P)
    private fun buildTaskDescriptionApi28(
        label: String,
        color: Int,
    ): ActivityManager.TaskDescription =
        ActivityManager.TaskDescription(label, taskIconResId, color)

    @Suppress("DEPRECATION")
    private fun buildTaskDescriptionLegacy(
        label: String,
        color: Int,
    ): ActivityManager.TaskDescription =
        ActivityManager.TaskDescription(label, null as Bitmap?, color)

    private fun systemDark(): Boolean =
        activity.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES

    private fun color(id: Int): Int = activity.resources.getColor(id, activity.theme)
}
