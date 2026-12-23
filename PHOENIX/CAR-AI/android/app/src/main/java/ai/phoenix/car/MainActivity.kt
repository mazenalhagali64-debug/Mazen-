package ai.phoenix.car

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast

class MainActivity : Activity() {
    private lateinit var status: TextView
    private lateinit var deviceDetails: TextView
    private lateinit var copyButton: Button
    private var latestDeviceProfileText: String = ""

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            setPadding(24, 32, 24, 32)
        }

        val title = TextView(this).apply {
            text = "PHOENIX CAR AI"
            textSize = 24f
            gravity = Gravity.CENTER
        }

        status = TextView(this).apply {
            text = "مرحباً!\nالنسخة التجريبية جاهزة للفحص. محركات الصوت غير مفعّلة بعد."
            textSize = 18f
            gravity = Gravity.CENTER
            setPadding(0, 24, 0, 24)
        }

        val inspectButton = Button(this).apply {
            text = "فحص توافق الجهاز"
            setOnClickListener {
                latestDeviceProfileText =
                    DeviceProfileReader.read(this@MainActivity).toDisplayText()
                deviceDetails.text = latestDeviceProfileText
                deviceDetails.visibility = TextView.VISIBLE
                copyButton.visibility = Button.VISIBLE
                status.text = "اكتمل الفحص محلياً. انسخ النتيجة وأرسلها لتحديد نسخة محرك الصوت المناسبة."
            }
        }

        copyButton = Button(this).apply {
            text = "نسخ معلومات الجهاز"
            visibility = Button.GONE
            setOnClickListener {
                if (latestDeviceProfileText.isNotBlank()) {
                    val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                    clipboard.setPrimaryClip(
                        ClipData.newPlainText("Phoenix device profile", latestDeviceProfileText)
                    )
                    Toast.makeText(
                        this@MainActivity,
                        "تم نسخ معلومات الجهاز",
                        Toast.LENGTH_SHORT
                    ).show()
                }
            }
        }

        deviceDetails = TextView(this).apply {
            textSize = 15f
            setTextIsSelectable(true)
            visibility = TextView.GONE
            setPadding(0, 24, 0, 0)
        }

        content.addView(title)
        content.addView(status)
        content.addView(inspectButton)
        content.addView(copyButton)
        content.addView(deviceDetails)

        setContentView(ScrollView(this).apply { addView(content) })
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
