package ai.phoenix.car

import android.app.Application

class PhoenixCarAiApplication : Application() {
    @Volatile
    var runtimeMemoryBridge: RuntimeMemoryBridge? = null
}
