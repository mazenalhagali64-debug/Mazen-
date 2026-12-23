package ai.phoenix.car

import android.content.ComponentCallbacks2
import android.content.res.Configuration

/**
 * Narrow contract implemented by the eventual native ASR/TTS runtime.
 * Calls must release optional model memory only; they must never touch vehicle controls.
 */
interface OfflineRuntimeController {
    fun releaseTextToSpeech()
    fun releaseSpeechRecognition()
    fun pauseInference()
}

/**
 * Concrete Android lifecycle adapter. It is intentionally safe when no native
 * speech runtime has been attached yet.
 */
class AndroidRuntimeMemoryBridge(
    private val runtime: () -> OfflineRuntimeController?
) : RuntimeMemoryBridge {

    override fun onTrimMemory(level: Int) {
        val engine = runtime() ?: return
        when {
            level >= ComponentCallbacks2.TRIM_MEMORY_COMPLETE -> {
                engine.releaseTextToSpeech()
                engine.releaseSpeechRecognition()
                engine.pauseInference()
            }
            level >= ComponentCallbacks2.TRIM_MEMORY_MODERATE -> {
                engine.releaseTextToSpeech()
                engine.releaseSpeechRecognition()
            }
            level >= ComponentCallbacks2.TRIM_MEMORY_RUNNING_LOW -> {
                engine.releaseTextToSpeech()
            }
        }
    }

    override fun onAppBackgrounded() {
        runtime()?.let {
            it.releaseTextToSpeech()
            it.pauseInference()
        }
    }

    override fun onAppForegrounded() {
        // Models remain lazy-loaded. Foregrounding alone must not allocate memory.
    }
}
