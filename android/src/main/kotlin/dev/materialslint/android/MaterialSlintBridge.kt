package dev.materialslint.android

import java.lang.ref.WeakReference

/**
 * Static JNI bridge matching `material_slint::android` (Rust `android` feature).
 * Load your app's native library before calling [attach].
 */
object MaterialSlintBridge {
    @Volatile
    private var backHandler = WeakReference<MaterialSlintBackHandler>(null)

    @Volatile
    private var haptics = WeakReference<MaterialSlintHaptics>(null)

    fun attach(
        backHandler: MaterialSlintBackHandler,
        haptics: MaterialSlintHaptics,
    ) {
        initNativeBridge()
        this.backHandler = WeakReference(backHandler)
        this.haptics = WeakReference(haptics)
    }

    fun detach(
        backHandler: MaterialSlintBackHandler,
        haptics: MaterialSlintHaptics,
    ) {
        if (this.backHandler.get() === backHandler) {
            this.backHandler.clear()
        }
        if (this.haptics.get() === haptics) {
            this.haptics.clear()
        }
    }

    @JvmStatic
    fun setBackEnabled(enabled: Int) {
        backHandler.get()?.setEnabled(enabled != 0)
    }

    @JvmStatic
    fun haptic(kind: Int) {
        haptics.get()?.perform(kind)
    }

    @JvmStatic
    external fun backGestureStart(edge: Int)

    @JvmStatic
    external fun backGestureProgress(
        progress: Float,
        edge: Int,
    )

    @JvmStatic
    external fun backGestureCancel()

    @JvmStatic
    external fun backPressed()

    @JvmStatic
    external fun setSystemDark(dark: Boolean)

    @JvmStatic
    external fun setSystemAccents(colors: IntArray)

    @JvmStatic
    external fun setFontScale(scale: Float)

    @JvmStatic
    private external fun initNativeBridge()
}
