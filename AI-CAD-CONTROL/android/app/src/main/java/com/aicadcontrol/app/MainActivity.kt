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
import java.io.File

class MainActivity : Activity() {
    private lateinit var webView: WebView
    private var pageLoaded = false
    private var pendingDxf: String? = null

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

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIncoming(intent)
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
                if (pageLoaded) {
                    deliverDxf(text)
                    pendingDxf = null
                }
            }
        } catch (e: Exception) {
            notifyPage("تعذر استقبال ملف CAD: ${e.message ?: "خطأ غير معروف"}")
        }
    }

    private fun deliverDxf(text: String) {
        val encoded = org.json.JSONObject.quote(text)
        webView.evaluateJavascript("window.importDXFText && window.importDXFText($encoded);", null)
    }

    private fun queryDisplayName(uri: Uri): String {
        contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) return c.getString(0) ?: "drawing.dxf"
        }
        return uri.lastPathSegment ?: "drawing.dxf"
    }

    private fun notifyPage(message: String) {
        val encoded = org.json.JSONObject.quote(message)
        runOnUiThread { if (::webView.isInitialized) webView.evaluateJavascript("document.getElementById('linkStatus').textContent=$encoded;", null) }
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
                    startActivity(Intent.createChooser(send, "فتح الرسم في DWG FastView أو تطبيق CAD آخر"))
                } catch (e: Exception) {
                    notifyPage("تعذر مشاركة DXF: ${e.message ?: "خطأ غير معروف"}")
                }
            }
        }
    }
}
