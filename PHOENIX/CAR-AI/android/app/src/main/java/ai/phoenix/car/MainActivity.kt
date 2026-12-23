package ai.phoenix.car

import android.app.Activity
import android.os.Bundle
import android.view.Gravity
import android.widget.TextView

class MainActivity : Activity() {
    private lateinit var status: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        status = TextView(this).apply {
            text = "PHOENIX CAR AI\nجاهز — المحركات الصوتية غير مفعّلة بعد"
            textSize = 20f
            gravity = Gravity.CENTER
            setPadding(24, 24, 24, 24)
        }
        setContentView(status)
    }

    override fun onStart() {
        super.onStart()
        (application as PhoenixCarAiApplication).runtimeMemoryBridge?.onAppForegrounded()
    }

    override fun onStop() {
        (application as PhoenixCarAiApplication).runtimeMemoryBridge?.onAppBackgrounded()
        super.onStop()
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        (application as PhoenixCarAiApplication).runtimeMemoryBridge?.onTrimMemory(level)
    }
}
