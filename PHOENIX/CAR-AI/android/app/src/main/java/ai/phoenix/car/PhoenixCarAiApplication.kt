package ai.phoenix.car

import android.app.Application

class PhoenixCarAiApplication : Application() {
    @Volatile
    var offlineRuntimeController: OfflineRuntimeController? = null

    @Volatile
    var runtimeMemoryBridge: RuntimeMemoryBridge? = null
        private set

    override fun onCreate() {
        super.onCreate()
        runtimeMemoryBridge = AndroidRuntimeMemoryBridge { offlineRuntimeController }
    }
}
