package dev.materialslint.gallery

import android.content.res.Configuration
import android.os.Bundle
import com.google.androidgamesdk.GameActivity
import dev.materialslint.android.MaterialSlintAppearance
import dev.materialslint.android.MaterialSlintBackHandler
import dev.materialslint.android.MaterialSlintBridge
import dev.materialslint.android.MaterialSlintHaptics

class MainActivity : GameActivity() {
    private lateinit var backHandler: MaterialSlintBackHandler
    private lateinit var haptics: MaterialSlintHaptics
    private lateinit var appearance: MaterialSlintAppearance

    override fun onCreate(savedInstanceState: Bundle?) {
        backHandler = MaterialSlintBackHandler(this)
        haptics = MaterialSlintHaptics(this)
        MaterialSlintBridge.attach(backHandler, haptics)
        super.onCreate(savedInstanceState)
        appearance = MaterialSlintAppearance(this)
        appearance.attach()
    }

    override fun onResume() {
        super.onResume()
        appearance.refresh()
        backHandler.refresh()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        appearance.refresh()
    }

    override fun onDestroy() {
        backHandler.detach()
        MaterialSlintBridge.detach(backHandler, haptics)
        super.onDestroy()
    }

    companion object {
        init {
            System.loadLibrary("material_slint_gallery_android")
        }
    }
}
