package com.aicadcontrol.app

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.core.content.FileProvider
import org.json.JSONObject
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit

class MainActivity : Activity() {
    private lateinit var webView: WebView
    private var pageLoaded = false
    private var pendingDxf: String? = null
    private var inboxPoller: ScheduledExecutorService? = null
    @Volatile private var pollInProgress = false
    private val inboxUrl = "https://raw.githubusercontent.com/mazenalhagali64-debug/Mazen-/ai-cad-control/bootstrap-v0.1/AI-CAD-CONTROL/inbox/command.json"

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        webView = WebView(this)
        webView.settings.javaScriptEnabled = true
        webView.settings.domStorageEnabled = true
        webView.webViewClient = object : WebViewClient() {
            override fun onPageFinished(view: WebView?, url: String?) {
                super.onPageFinished(view, url)
                pageLoaded = true
                pendingDxf?.let { deliverDxf(it) }
                pendingDxf = null
            }
        }
        webView.webChromeClient = WebChromeClient()
        webView.addJavascriptInterface(AndroidCadBridge(), "AndroidCadBridge")
        setContentView(webView)
        webView.loadUrl("file:///android_asset/index.html")
        handleIncoming(intent)
    }

    override fun onResume() { super.onResume(); startInboxPolling() }
    override fun onPause() { stopInboxPolling(); super.onPause() }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIncoming(intent)
    }

    private fun startInboxPolling() {
        if (inboxPoller != null) return
        inboxPoller = Executors.newSingleThreadScheduledExecutor()
        inboxPoller?.scheduleWithFixedDelay({
            if (!pollInProgress) {
                pollInProgress = true
                try { checkInbox() } finally { pollInProgress = false }
            }
        }, 2, 6, TimeUnit.SECONDS)
    }

    private fun stopInboxPolling() {
        inboxPoller?.shutdownNow()
        inboxPoller = null
    }

    private fun checkInbox() {
        var connection: HttpURLConnection? = null
        try {
            connection = (URL(inboxUrl + "?t=" + System.currentTimeMillis()).openConnection() as HttpURLConnection).apply {
                connectTimeout = 7000
                readTimeout = 7000
                requestMethod = "GET"
                setRequestProperty("Cache-Control", "no-cache")
            }
            if (connection.responseCode != HttpURLConnection.HTTP_OK) return
            val body = connection.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
            if (body.length > 16_000_000) return
            val command = JSONObject(body)
            val id = command.optString("id")
            val dxf = command.optString("dxf")
            if (id.isBlank() || dxf.isBlank()) return
            val prefs = getSharedPreferences("cad_inbox", MODE_PRIVATE)
            if (prefs.getString("last_command_id", "") == id) return
            if (!dxf.startsWith("0\nSECTION") || !dxf.contains("ENDSEC")) return
            if (!id.matches(Regex("[A-Za-z0-9_-]{1,80}"))) return
            prefs.edit().putString("last_command_id", id).apply()
            runOnUiThread { openDxfInTargetApp(dxf, id) }
        } catch (_: Exception) {
            // Retry automatically on the next poll.
        } finally {
            connection?.disconnect()
        }
    }

    private fun openDxfInTargetApp(contents: String, commandId: String) {
        try {
            val folder = File(cacheDir, "inbox").apply { mkdirs() }
            val file = File(folder, "chatgpt-$commandId.dxf")
            file.writeText(contents, Charsets.UTF_8)
            val uri = FileProvider.getUriForFile(this, "$packageName.provider", file)
            val view = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/dxf")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            startActivity(Intent.createChooser(view, "فتح الرسم في DWG FastView"))
            notifyPage("وصل رسم جديد من ChatGPT. اختر DWG FastView لفتحه.")
        } catch (e: Exception) {
            notifyPage("وصل رسم جديد، لكن تعذر فتح قائمة التطبيقات: ${e.message ?: "خطأ"}")
        }
    }

    private fun handleIncoming(intent: Intent?) {
        if (intent == null) return
        val uri: Uri? = when (intent.action) {
            Intent.ACTION_VIEW -> intent.data
            Intent.ACTION_SEND -> {
                @Suppress("DEPRECATION")
                (intent.getParcelableExtra(Intent.EXTRA_STREAM) as? Uri)
            }
            else -> null
        }
        if (uri == null) return
        try {
            val name = queryDisplayName(uri).lowercase()
            if (!name.endsWith(".dxf")) {
                notifyPage("يقبل الربط الحالي ملفات DXF فقط. ملف DWG لم يُحوّل أو يُعدّل.")
                return
            }
            val text = contentResolver.openInputStream(uri)?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }
                ?: throw IllegalStateException("تعذر قراءة الملف")
            if (text.length > 15_000_000) throw IllegalArgumentException("الملف أكبر من الحد المسموح (15 MB)")
            runOnUiThread {
                pendingDxf = text
                if (pageLoaded) { deliverDxf(text); pendingDxf = null }
            }
        } catch (e: Exception) {
            notifyPage("تعذر استقبال ملف CAD: ${e.message ?: "خطأ غير معروف"}")
        }
    }

    private fun deliverDxf(text: String) {
        val encoded = JSONObject.quote(text)
        webView.evaluateJavascript("window.importDXFText && window.importDXFText($encoded);", null)
    }

    private fun queryDisplayName(uri: Uri): String {
        contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) return c.getString(0) ?: "drawing.dxf"
        }
        return uri.lastPathSegment ?: "drawing.dxf"
    }

    private fun notifyPage(message: String) {
        val encoded = JSONObject.quote(message)
        runOnUiThread {
            if (::webView.isInitialized) webView.evaluateJavascript("document.getElementById('linkStatus').textContent=$encoded;", null)
        }
    }

    inner class AndroidCadBridge {
        @JavascriptInterface
        fun shareDxf(contents: String) {
            runOnUiThread {
                try {
                    val folder = File(cacheDir, "shared").apply { mkdirs() }
                    val file = File(folder, "ai-cad-project.dxf")
                    file.writeText(contents, Charsets.UTF_8)
                    val uri = FileProvider.getUriForFile(this@MainActivity, "$packageName.provider", file)
                    val send = Intent(Intent.ACTION_SEND).apply {
                        type = "application/dxf"
                        putExtra(Intent.EXTRA_STREAM, uri)
                        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    }
                    startActivity(Intent.createChooser(send, "إرسال رسم DXF إلى تطبيق"))
                } catch (e: Exception) {
                    notifyPage("تعذر مشاركة DXF: ${e.message ?: "خطأ غير معروف"}")
                }
            }
        }
    }
}
