package dev.materialslint.android

import android.annotation.TargetApi
import android.app.Activity
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.window.BackEvent
import android.window.OnBackAnimationCallback
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import java.lang.ref.WeakReference

/**
 * Routes Back to the Slint UI while it has an in-app destination (dialog,
 * sheet, sub-screen, or tab history). At the root nothing is registered so the
 * system exits the app normally. Below Android 13 the UI receives `Key.Back`
 * through `M3BackHost` instead.
 *
 * Uses `PRIORITY_DEFAULT` because the patched `SlintAndroidJavaHelper.kt`
 * removes Slint's unconditional callback, allowing Android 14+ predictive back
 * animations to run smoothly.
 */
class MaterialSlintBackHandler(
    activity: Activity,
    private val onStart: (edge: Int) -> Unit = MaterialSlintBridge::backGestureStart,
    private val onProgress: (progress: Float, edge: Int) -> Unit = MaterialSlintBridge::backGestureProgress,
    private val onCancel: () -> Unit = MaterialSlintBridge::backGestureCancel,
    private val onCommit: () -> Unit = MaterialSlintBridge::backPressed,
) {
    private val activityRef = WeakReference(activity)
    private val mainHandler = Handler(Looper.getMainLooper())

    @Volatile
    private var wanted = false

    @Volatile
    private var detached = false
    private var registered = false
    private var callback: OnBackInvokedCallback? = null

    /** Safe to call from any thread (including Rust JNI). */
    fun setEnabled(enabled: Boolean) {
        if (detached) return
        wanted = enabled
        runOnMain { apply() }
    }

    /** Re-registers on resume/focus if the window stack was rebuilt while backgrounded. */
    fun refresh() {
        if (detached) return
        runOnMain {
            if (wanted && registered) {
                unregister()
            }
            apply()
        }
    }

    fun detach() {
        detached = true
        wanted = false
        runOnMain { apply() }
    }

    private fun runOnMain(block: () -> Unit) {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            block()
        } else {
            mainHandler.post(block)
        }
    }

    private fun unregister() {
        val activity = activityRef.get() ?: return
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        callback?.let { activity.onBackInvokedDispatcher.unregisterOnBackInvokedCallback(it) }
        registered = false
    }

    private fun apply() {
        val activity = activityRef.get() ?: return
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
        if (wanted == registered) return
        if (wanted) {
            if (activity.isFinishing || activity.isDestroyed) return
            val cb = callback ?: createCallback().also { callback = it }
            activity.onBackInvokedDispatcher.registerOnBackInvokedCallback(
                OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                cb,
            )
            registered = true
        } else {
            unregister()
        }
    }

    @TargetApi(Build.VERSION_CODES.TIRAMISU)
    private fun createCallback(): OnBackInvokedCallback =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            createAnimationCallback()
        } else {
            OnBackInvokedCallback { onCommit() }
        }

    @TargetApi(Build.VERSION_CODES.UPSIDE_DOWN_CAKE)
    private fun createAnimationCallback(): OnBackInvokedCallback =
        object : OnBackAnimationCallback {
            override fun onBackStarted(backEvent: BackEvent) {
                onStart(backEvent.swipeEdge)
            }

            override fun onBackProgressed(backEvent: BackEvent) {
                onProgress(backEvent.progress, backEvent.swipeEdge)
            }

            override fun onBackCancelled() {
                onCancel()
            }

            override fun onBackInvoked() {
                onCommit()
            }
        }
}
