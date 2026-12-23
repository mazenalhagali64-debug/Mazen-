package ai.phoenix.car

/**
 * Boundary between Android lifecycle events and the offline engine.
 * A native ASR/TTS implementation can provide this bridge later.
 */
interface RuntimeMemoryBridge {
    fun onTrimMemory(level: Int)
    fun onAppBackgrounded()
    fun onAppForegrounded()
}
