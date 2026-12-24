package ai.phoenix.car

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RadialGradient
import android.graphics.Shader
import android.graphics.Typeface
import android.animation.ValueAnimator
import android.view.animation.AccelerateDecelerateInterpolator
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.View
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

    private val backgroundColor = Color.rgb(10, 18, 30)
    private val panelColor = Color.rgb(22, 34, 51)
    private val accentColor = Color.rgb(41, 174, 190)
    private val primaryText = Color.rgb(239, 246, 252)
    private val secondaryText = Color.rgb(160, 180, 198)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.statusBarColor = backgroundColor
        window.navigationBarColor = backgroundColor
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_LOW_PROFILE

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(backgroundColor)
            setPadding(dp(22), dp(18), dp(22), dp(18))
        }

        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        val brand = TextView(this).apply {
            text = "PHOENIX"
            textSize = 25f
            setTextColor(primaryText)
            typeface = Typeface.DEFAULT_BOLD
        }
        val edition = TextView(this).apply {
            text = "CAR AI  •  X5 PLUS"
            textSize = 13f
            setTextColor(accentColor)
            gravity = Gravity.CENTER_VERTICAL
        }
        header.addView(brand, LinearLayout.LayoutParams(0, dp(48), 1f))
        header.addView(edition)

        val welcome = TextView(this).apply {
            text = "أهلاً وسهلاً"
            textSize = 28f
            setTextColor(primaryText)
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
            setPadding(0, dp(14), 0, dp(4))
        }
        status = TextView(this).apply {
            text = "مساعدك المحلي للسيارة"
            textSize = 16f
            setTextColor(secondaryText)
            gravity = Gravity.CENTER
            setPadding(0, 0, 0, dp(16))
        }

        val voicePanel = panel()
        val voiceTitle = TextView(this).apply {
            text = "المحادثة الصوتية"
            textSize = 19f
            setTextColor(primaryText)
            typeface = Typeface.DEFAULT_BOLD
            gravity = Gravity.CENTER
        }
        val voiceButton = Button(this).apply {
            text = "محرك الصوت قيد التجهيز"
            isEnabled = false
            textSize = 17f
            setTextColor(secondaryText)
            contentDescription = "زر التحدث غير متاح قبل دمج محرك الصوت المحلي"
        }
        val voiceNote = TextView(this).apply {
            text = "سيعمل بزر ضغط للتحدث، دون استماع دائم أو اتصال بالإنترنت."
            textSize = 14f
            setTextColor(secondaryText)
            gravity = Gravity.CENTER
            setPadding(dp(8), dp(8), dp(8), 0)
        }
        voicePanel.addView(voiceTitle, matchWrap())
        voicePanel.addView(AssistantOrbView(this).apply {
            contentDescription = "دويرة المساعد PHOENIX، وضع الاستعداد"
        }, LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, dp(208)
        ).apply { topMargin = dp(6) })
        voicePanel.addView(voiceButton, LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT, dp(64)
        ).apply { topMargin = dp(12) })
        voicePanel.addView(voiceNote, matchWrap())

        val climatePanel = panel()
        val climateTitle = TextView(this).apply {
            text = "حالة المكيّف"
            textSize = 18f
            setTextColor(primaryText)
            typeface = Typeface.DEFAULT_BOLD
        }
        val climateValue = TextView(this).apply {
            text = "غير متصل ببيانات السيارة"
            textSize = 15f
            setTextColor(secondaryText)
            setPadding(0, dp(8), 0, 0)
        }
        climatePanel.addView(climateTitle)
        climatePanel.addView(climateValue)

        val toolsRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
        }
        val inspectButton = Button(this).apply {
            text = "فحص توافق الشاشة"
            setOnClickListener {
                latestDeviceProfileText =
                    DeviceProfileReader.read(this@MainActivity).toDisplayText()
                deviceDetails.text = latestDeviceProfileText
                deviceDetails.visibility = View.VISIBLE
                copyButton.visibility = View.VISIBLE
                status.text = "اكتمل الفحص المحلي. انسخ التقرير لتحديد مكتبات الصوت المناسبة."
            }
        }
        copyButton = Button(this).apply {
            text = "نسخ التقرير"
            visibility = View.GONE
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
        toolsRow.addView(inspectButton, LinearLayout.LayoutParams(0, dp(52), 1f))
        toolsRow.addView(copyButton, LinearLayout.LayoutParams(0, dp(52), 1f))

        deviceDetails = TextView(this).apply {
            textSize = 14f
            setTextColor(primaryText)
            setTextIsSelectable(true)
            visibility = View.GONE
            setPadding(dp(8), dp(16), dp(8), dp(8))
        }

        root.addView(header)
        root.addView(welcome)
        root.addView(status)
        root.addView(voicePanel, matchWrap().apply { bottomMargin = dp(12) })
        root.addView(climatePanel, matchWrap().apply { bottomMargin = dp(12) })
        root.addView(toolsRow)
        root.addView(deviceDetails)

        setContentView(ScrollView(this).apply {
            isFillViewport = true
            setBackgroundColor(backgroundColor)
            addView(root)
        })
    }

    private fun panel(): LinearLayout = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER
        setPadding(dp(18), dp(16), dp(18), dp(16))
        background = GradientDrawable().apply {
            setColor(panelColor)
            cornerRadius = dp(16).toFloat()
            setStroke(dp(1), Color.rgb(42, 62, 82))
        }
    }

    private fun matchWrap() = LinearLayout.LayoutParams(
        LinearLayout.LayoutParams.MATCH_PARENT,
        LinearLayout.LayoutParams.WRAP_CONTENT
    )

    private fun dp(value: Int): Int =
        (value * resources.displayMetrics.density).toInt()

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


/**
 * Decorative, offline-safe assistant orb. It has no microphone or vehicle hooks.
 * The animation is visual only until a real local speech engine is integrated.
 */
private class AssistantOrbView(context: Context) : View(context) {
    private val outerPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1.5f)
        color = Color.argb(95, 74, 220, 235)
    }
    private val ringPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(2f)
        color = Color.argb(185, 73, 208, 226)
    }
    private val corePaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val highlightPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(210, 210, 252, 255)
    }
    private var pulse = 0f
    private val animator = ValueAnimator.ofFloat(0f, 1f).apply {
        duration = 2600L
        repeatCount = ValueAnimator.INFINITE
        repeatMode = ValueAnimator.REVERSE
        interpolator = AccelerateDecelerateInterpolator()
        addUpdateListener {
            pulse = it.animatedValue as Float
            invalidate()
        }
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        animator.start()
    }

    override fun onDetachedFromWindow() {
        animator.cancel()
        super.onDetachedFromWindow()
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val cx = width / 2f
        val cy = height / 2f
        val base = minOf(width, height) * 0.285f
        val radius = base * (0.94f + pulse * 0.045f)

        outerPaint.alpha = (48 + pulse * 55).toInt()
        canvas.drawCircle(cx, cy, radius * (1.42f + pulse * 0.08f), outerPaint)
        ringPaint.alpha = (125 + pulse * 75).toInt()
        canvas.drawCircle(cx, cy, radius * 1.18f, ringPaint)
        ringPaint.alpha = (70 + pulse * 55).toInt()
        ringPaint.strokeWidth = dp(1f)
        canvas.drawCircle(cx, cy, radius * 1.31f, ringPaint)

        corePaint.shader = RadialGradient(
            cx - radius * 0.22f,
            cy - radius * 0.28f,
            radius * 1.55f,
            intArrayOf(
                Color.rgb(174, 250, 255),
                Color.rgb(39, 183, 205),
                Color.rgb(15, 57, 91),
                Color.rgb(8, 24, 43)
            ),
            floatArrayOf(0f, 0.34f, 0.72f, 1f),
            Shader.TileMode.CLAMP
        )
        canvas.drawCircle(cx, cy, radius, corePaint)
        corePaint.shader = null

        highlightPaint.alpha = (100 + pulse * 80).toInt()
        canvas.drawCircle(cx - radius * 0.28f, cy - radius * 0.34f,
            radius * 0.12f, highlightPaint)
    }

    private fun dp(value: Float): Float =
        value * resources.displayMetrics.density
}
