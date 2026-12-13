package dev.phoenix.mobile

import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.documentfile.provider.DocumentFile
import java.io.BufferedReader
import java.io.InputStreamReader

@OptIn(ExperimentalMaterial3Api::class)
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val prefs = getSharedPreferences("phoenix", MODE_PRIVATE)

        setContent {
            MaterialTheme {
                var projects by remember {
                    mutableStateOf<List<String>>(
                        prefs.getStringSet("projects", emptySet<String>())?.toList()?.sorted() ?: emptyList<String>()
                    )
                }
                var projectName by remember { mutableStateOf("") }
                var screen by remember { mutableStateOf("الرئيسية") }
                var workspaceUri by remember {
                    mutableStateOf(prefs.getString("workspace_uri", null)?.let(Uri::parse))
                }
                val workspaceRoot = remember(workspaceUri) {
                    workspaceUri?.let { DocumentFile.fromTreeUri(this@MainActivity, it) }
                }
                var currentFolder by remember { mutableStateOf<DocumentFile?>(null) }
                var files by remember { mutableStateOf(emptyList<DocumentFile>()) }
                var newFileName by remember { mutableStateOf("") }
                var newFolderName by remember { mutableStateOf("") }
                var editorUri by remember { mutableStateOf<Uri?>(null) }
                var editorName by remember { mutableStateOf("") }
                var editorContent by remember { mutableStateOf("") }
                var status by remember { mutableStateOf("جاهز للعمل") }
                var websiteUrl by remember { mutableStateOf("https://") }
                var websiteAppName by remember { mutableStateOf("") }

                fun refreshFiles(folder: DocumentFile? = currentFolder) {
                    files = folder?.listFiles()
                        ?.sortedWith(compareBy<DocumentFile>({ !it.isDirectory }, { it.name?.lowercase() ?: "" }))
                        ?: emptyList()
                }

                LaunchedEffect(workspaceRoot) {
                    currentFolder = workspaceRoot
                    refreshFiles(workspaceRoot)
                }

                val folderPicker = rememberLauncherForActivityResult(
                    ActivityResultContracts.OpenDocumentTree()
                ) { uri ->
                    if (uri != null) {
                        try {
                            contentResolver.takePersistableUriPermission(
                                uri,
                                android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION or
                                    android.content.Intent.FLAG_GRANT_WRITE_URI_PERMISSION
                            )
                            prefs.edit().putString("workspace_uri", uri.toString()).apply()
                            workspaceUri = uri
                            status = "تم ربط مجلد العمل"
                        } catch (e: Exception) {
                            status = "تعذر ربط المجلد: ${e.message}"
                        }
                    }
                }

                fun openTextFile(file: DocumentFile) {
                    val allowed = setOf("txt", "kt", "java", "xml", "json", "md", "html", "css", "js", "kts", "gradle", "yml", "yaml", "properties", "csv")
                    val extension = file.name?.substringAfterLast('.', "")?.lowercase().orEmpty()
                    if (extension !in allowed) {
                        status = "هذا النوع غير مدعوم في محرر النصوص حالياً"
                        return
                    }
                    if (file.length() > 1024L * 1024L) {
                        status = "الملف أكبر من 1MB؛ تم منع فتحه لتجنب استهلاك الذاكرة"
                        return
                    }
                    try {
                        val text = contentResolver.openInputStream(file.uri)?.use { stream ->
                            BufferedReader(InputStreamReader(stream, Charsets.UTF_8)).readText()
                        } ?: ""
                        editorUri = file.uri
                        editorName = file.name ?: "ملف نصي"
                        editorContent = text
                        screen = "المحرر"
                        status = "تم فتح ${file.name}"
                    } catch (e: Exception) {
                        status = "تعذر فتح الملف: ${e.message}"
                    }
                }

                Scaffold(
                    topBar = {
                        TopAppBar(
                            title = {
                                Column {
                                    Text("PHOENIX", style = MaterialTheme.typography.titleLarge)
                                    Text("Mobile Studio • 0.3.1", style = MaterialTheme.typography.labelSmall)
                                }
                            },
                            actions = {
                                TextButton(onClick = { folderPicker.launch(null) }) {
                                    Text(if (workspaceUri == null) "ربط مجلد" else "المجلد")
                                }
                            }
                        )
                    },
                    bottomBar = {
                        NavigationBar {
                            listOf("الرئيسية", "المشاريع", "الملفات", "المحرر", "تحويل رابط").forEach { item ->
                                NavigationBarItem(
                                    selected = screen == item,
                                    onClick = { screen = item },
                                    icon = { Text(item.take(1)) },
                                    label = { Text(item) }
                                )
                            }
                        }
                    }
                ) { padding ->
                    Column(
                        Modifier.fillMaxSize().padding(padding).padding(horizontal = 16.dp, vertical = 12.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        when (screen) {
                            "الرئيسية" -> {
                                ElevatedCard(Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text("مساحة عملك، من هاتفك", style = MaterialTheme.typography.headlineSmall)
                                        Text("إدارة مشاريع وملفات المصدر ضمن واجهة Android أصلية.")
                                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                            AssistChip(onClick = { screen = "المشاريع" }, label = { Text("مشاريعي: ${projects.size}") })
                                            AssistChip(onClick = { screen = "الملفات" }, label = { Text("ملفات: ${files.size}") })
                                        }
                                    }
                                }
                                Text("الأدوات", style = MaterialTheme.typography.titleMedium)
                                ElevatedCard(onClick = { screen = "المشاريع" }, modifier = Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(16.dp)) {
                                        Text("إدارة المشاريع", style = MaterialTheme.typography.titleMedium)
                                        Text("إنشاء قائمة مشاريع محلية وحفظها على الجهاز.")
                                    }
                                }
                                ElevatedCard(onClick = { screen = "الملفات" }, modifier = Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(16.dp)) {
                                        Text("مستكشف الملفات", style = MaterialTheme.typography.titleMedium)
                                        Text("تصفح مجلد العمل وإنشاء ملفات ومجلدات.")
                                    }
                                }
                                ElevatedCard(onClick = { screen = "المحرر" }, modifier = Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(16.dp)) {
                                        Text("محرر المصدر", style = MaterialTheme.typography.titleMedium)
                                        Text("فتح الملفات النصية وتعديلها وحفظها.")
                                    }
                                }
                            }
                            "المشاريع" -> {
                                Text("مشاريعك", style = MaterialTheme.typography.headlineSmall)
                                OutlinedTextField(
                                    value = projectName,
                                    onValueChange = { projectName = it },
                                    label = { Text("اسم المشروع الجديد") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth()
                                )
                                Button(
                                    onClick = {
                                        val name = projectName.trim()
                                        if (name.isNotEmpty() && name !in projects) {
                                            projects = (projects + name).sorted()
                                            prefs.edit().putStringSet("projects", projects.toSet()).apply()
                                            projectName = ""
                                            status = "تم إنشاء المشروع"
                                        } else status = "اكتب اسماً جديداً للمشروع"
                                    },
                                    modifier = Modifier.fillMaxWidth()
                                ) { Text("إنشاء مشروع") }
                                LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                    items(projects, key = { it }) { project ->
                                        ElevatedCard(modifier = Modifier.fillMaxWidth()) {
                                            Row(
                                                Modifier.fillMaxWidth().padding(14.dp),
                                                horizontalArrangement = Arrangement.SpaceBetween
                                            ) {
                                                Text(project, modifier = Modifier.weight(1f))
                                                TextButton(onClick = {
                                                    projects = projects.filterNot { it == project }
                                                    prefs.edit().putStringSet("projects", projects.toSet()).apply()
                                                    status = "تم حذف سجل المشروع"
                                                }) { Text("حذف") }
                                            }
                                        }
                                    }
                                }
                            }
                            "الملفات" -> {
                                Text("مستكشف الملفات", style = MaterialTheme.typography.headlineSmall)
                                if (workspaceUri == null) {
                                    Text("اربط مجلد عمل من أعلى الشاشة للبدء.")
                                    Button(onClick = { folderPicker.launch(null) }) { Text("اختيار مجلد العمل") }
                                } else {
                                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                        OutlinedButton(
                                            onClick = {
                                                if (currentFolder?.uri != workspaceRoot?.uri) {
                                                    val parent = currentFolder?.parentFile ?: workspaceRoot
                                                    currentFolder = parent
                                                    refreshFiles(parent)
                                                }
                                            },
                                            enabled = currentFolder?.uri != workspaceRoot?.uri
                                        ) { Text("رجوع") }
                                        Text(
                                            currentFolder?.name ?: "مجلد العمل",
                                            modifier = Modifier.weight(1f),
                                            style = MaterialTheme.typography.titleMedium
                                        )
                                    }
                                    OutlinedTextField(
                                        value = newFolderName,
                                        onValueChange = { newFolderName = it },
                                        label = { Text("اسم مجلد جديد") },
                                        singleLine = true,
                                        modifier = Modifier.fillMaxWidth()
                                    )
                                    OutlinedButton(
                                        onClick = {
                                            val name = newFolderName.trim()
                                            if (name.isBlank() || name.contains("/")) status = "اسم المجلد غير صالح"
                                            else {
                                                val created = currentFolder?.createDirectory(name)
                                                if (created != null) {
                                                    newFolderName = ""
                                                    refreshFiles()
                                                    status = "تم إنشاء المجلد"
                                                } else status = "تعذر إنشاء المجلد"
                                            }
                                        },
                                        modifier = Modifier.fillMaxWidth()
                                    ) { Text("إنشاء مجلد") }
                                    OutlinedTextField(
                                        value = newFileName,
                                        onValueChange = { newFileName = it },
                                        label = { Text("اسم ملف جديد مثل Main.kt") },
                                        singleLine = true,
                                        modifier = Modifier.fillMaxWidth()
                                    )
                                    Button(
                                        onClick = {
                                            val name = newFileName.trim()
                                            if (name.isBlank() || name.contains("/")) status = "اسم الملف غير صالح"
                                            else {
                                                val created = currentFolder?.createFile("text/plain", name)
                                                if (created != null) {
                                                    newFileName = ""
                                                    refreshFiles()
                                                    status = "تم إنشاء الملف"
                                                } else status = "تعذر إنشاء الملف"
                                            }
                                        },
                                        modifier = Modifier.fillMaxWidth()
                                    ) { Text("إنشاء ملف") }
                                    HorizontalDivider()
                                    LazyColumn(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                        items(files, key = { it.uri.toString() }) { file ->
                                            ListItem(
                                                headlineContent = { Text(file.name ?: "بدون اسم") },
                                                supportingContent = {
                                                    Text(if (file.isDirectory) "مجلد" else "${file.length()} بايت")
                                                },
                                                trailingContent = { Text(if (file.isDirectory) "فتح" else "تحرير") },
                                                modifier = Modifier.fillMaxWidth(),
                                                leadingContent = { Text(if (file.isDirectory) "📁" else "📄") }
                                            )
                                            HorizontalDivider()
                                            if (file.isDirectory) {
                                                TextButton(onClick = {
                                                    currentFolder = file
                                                    refreshFiles(file)
                                                }) { Text("فتح المجلد: ${file.name}") }
                                            } else {
                                                TextButton(onClick = { openTextFile(file) }) {
                                                    Text("فتح: ${file.name}")
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            "تحويل رابط" -> {
                                Text("تحويل موقع إلى مشروع تطبيق", style = MaterialTheme.typography.headlineSmall)
                                Text("أدخل رابط موقع تملكه أو لديك إذن بتغليفه. سينشئ PHOENIX مشروع Flutter قابلاً للتعديل، ثم يمكنك طلب بناء المنصات من GitHub Actions.")
                                OutlinedTextField(
                                    value = websiteUrl,
                                    onValueChange = { websiteUrl = it.trim() },
                                    label = { Text("رابط الموقع HTTPS") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth()
                                )
                                OutlinedTextField(
                                    value = websiteAppName,
                                    onValueChange = { websiteAppName = it },
                                    label = { Text("اسم التطبيق") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth()
                                )
                                Button(
                                    onClick = {
                                        val parsed = runCatching { Uri.parse(websiteUrl.trim()) }.getOrNull()
                                        val host = parsed?.host
                                        val publicDomain = !host.isNullOrBlank() &&
                                            host.matches(Regex("(?i)^(?=.{1,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\\.)+[a-z]{2,63}$")) &&
                                            !host.endsWith(".local", true) &&
                                            !host.endsWith(".localhost", true) &&
                                            !host.endsWith(".internal", true) &&
                                            !host.endsWith(".test", true) &&
                                            !host.endsWith(".invalid", true)
                                        val valid = parsed?.scheme == "https" &&
                                            publicDomain &&
                                            parsed.userInfo == null
                                        val safeName = websiteAppName.trim()
                                            .replace(Regex("[^A-Za-z0-9 _-]"), "")
                                            .replace(Regex("\\s+"), " ")
                                            .take(40)
                                        val encodedUrl = android.util.Base64.encodeToString(
                                            websiteUrl.trim().toByteArray(Charsets.UTF_8),
                                            android.util.Base64.NO_WRAP
                                        )
                                        val root = currentFolder
                                        if (!valid) {
                                            status = "أدخل رابط HTTPS صالحاً بدون بيانات دخول"
                                        } else if (safeName.isBlank()) {
                                            status = "اكتب اسم التطبيق"
                                        } else if (root == null) {
                                            status = "اربط مجلد عمل أولاً من أعلى الشاشة"
                                        } else {
                                            try {
                                                val folderName = safeName.lowercase()
                                                    .replace(Regex("[^a-z0-9]+"), "_")
                                                    .trim('_')
                                                    .ifBlank { "website_app" }
                                                val project = root.createDirectory(folderName)
                                                    ?: throw IllegalStateException("يوجد مجلد بنفس الاسم أو تعذر إنشاؤه")
                                                val config = org.json.JSONObject()
                                                    .put("schemaVersion", 1)
                                                    .put("kind", "phoenix-url-app")
                                                    .put("sourceUrl", websiteUrl.trim())
                                                    .put("appName", safeName)
                                                    .put("strategy", "webview-mobile-browser-desktop")
                                                    .put("targets", org.json.JSONArray(listOf("android", "ios", "windows", "macos", "linux", "web")))
                                                    .put("notes", "Mobile targets use an embedded WebView. Desktop and web targets open the site externally in this starter.")
                                                    .toString(2)
                                                val readme = """# $safeName

Generated by PHOENIX URL-to-App Factory.

Source website: ${websiteUrl.trim()}

This is a Flutter starter wrapper, not a reconstruction of the website's private source code or backend.

- Android/iOS: embedded WebView.
- Windows/macOS/Linux/Web: opens the website using the system/browser URL handler in this starter.
- Offline use is not guaranteed.
- Review permissions, privacy policy, navigation, cookies and store requirements before release.
- Build each target on its supported host. iOS/macOS require macOS and Xcode.

Run `flutter pub get`, then use the platform build commands documented in PHOENIX.
"""
                                                val pubspec = """name: phoenix_url_app
description: Website wrapper generated by PHOENIX.
publish_to: "none"
version: 1.0.0+1

environment:
  sdk: ">=3.3.0 <4.0.0"

dependencies:
  flutter:
    sdk: flutter
  webview_flutter: ^4.10.0
  url_launcher: ^6.3.1

flutter:
  uses-material-design: true
"""
                                                val dart = """import 'dart:convert';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:url_launcher/url_launcher.dart';
import 'package:webview_flutter/webview_flutter.dart';

final String websiteUrl = utf8.decode(base64Decode('$encodedUrl'));

void main() => runApp(const WebsiteWrapperApp());

class WebsiteWrapperApp extends StatelessWidget {
  const WebsiteWrapperApp({super.key});

  @override
  Widget build(BuildContext context) => MaterialApp(
    title: '$safeName',
    theme: ThemeData(colorSchemeSeed: const Color(0xFF6750A4), useMaterial3: true),
    home: const WebsitePage(),
  );
}

class WebsitePage extends StatefulWidget {
  const WebsitePage({super.key});

  @override
  State<WebsitePage> createState() => _WebsitePageState();
}

class _WebsitePageState extends State<WebsitePage> {
  WebViewController? controller;
  String? error;

  @override
  void initState() {
    super.initState();
    _prepare();
  }

  Future<void> _prepare() async {
    if (kIsWeb || defaultTargetPlatform == TargetPlatform.windows ||
        defaultTargetPlatform == TargetPlatform.linux) {
      final uri = Uri.parse(websiteUrl);
      if (!await launchUrl(uri, mode: LaunchMode.externalApplication)) {
        setState(() => error = 'Could not open website: $websiteUrl');
      }
      return;
    }
    try {
      final web = WebViewController()
        ..setJavaScriptMode(JavaScriptMode.unrestricted)
        ..setNavigationDelegate(NavigationDelegate(
          onWebResourceError: (e) => setState(() => error = e.description),
        ))
        ..loadRequest(Uri.parse(websiteUrl));
      setState(() => controller = web);
    } catch (e) {
      setState(() => error = e.toString());
    }
  }

  @override
  Widget build(BuildContext context) {
    final web = controller;
    return Scaffold(
      appBar: AppBar(title: const Text('$safeName')),
      body: error != null
        ? Center(child: Padding(
            padding: const EdgeInsets.all(24),
            child: Text(error!, textAlign: TextAlign.center),
          ))
        : web == null
          ? const Center(child: CircularProgressIndicator())
          : WebViewWidget(controller: web),
    );
  }
}
"""
                                                fun writeFile(name: String, mime: String, data: String) {
                                                    val file = project.createFile(mime, name)
                                                        ?: throw IllegalStateException("تعذر إنشاء $name")
                                                    contentResolver.openOutputStream(file.uri, "wt")?.use {
                                                        it.write(data.toByteArray(Charsets.UTF_8))
                                                    } ?: throw IllegalStateException("تعذرت كتابة $name")
                                                }
                                                writeFile("url-project.json", "application/json", config)
                                                writeFile("README.md", "text/markdown", readme)
                                                writeFile("pubspec.yaml", "text/yaml", pubspec)
                                                val lib = project.createDirectory("lib")
                                                    ?: throw IllegalStateException("تعذر إنشاء مجلد lib")
                                                val dartFile = lib.createFile("text/x-dart", "main.dart")
                                                    ?: throw IllegalStateException("تعذر إنشاء main.dart")
                                                contentResolver.openOutputStream(dartFile.uri, "wt")?.use {
                                                    it.write(dart.toByteArray(Charsets.UTF_8))
                                                } ?: throw IllegalStateException("تعذرت كتابة main.dart")
                                                currentFolder = root
                                                refreshFiles(root)
                                                status = "تم إنشاء قالب Flutter للموقع. راجع README قبل البناء."
                                                screen = "الملفات"
                                            } catch (e: Exception) {
                                                status = "فشل إنشاء المشروع: ${e.message}"
                                            }
                                        }
                                    },
                                    modifier = Modifier.fillMaxWidth()
                                ) { Text("إنشاء مشروع من الرابط") }
                                Text("تنبيه: لا يستخرج الرابط الكود الأصلي للموقع. هذا قالب تغليف يحتاج مراجعة واختباراً، ونسخة سطح المكتب والويب تفتح الموقع بالمتصفح في هذا الإصدار.", style = MaterialTheme.typography.bodySmall)
                            }
                            "المحرر" -> {
                                Text(if (editorName.isBlank()) "محرر النصوص" else editorName, style = MaterialTheme.typography.headlineSmall)
                                if (editorUri == null) {
                                    Text("افتح ملفاً نصياً من مستكشف الملفات لبدء التحرير.")
                                    Button(onClick = { screen = "الملفات" }) { Text("فتح مستكشف الملفات") }
                                } else {
                                    OutlinedTextField(
                                        value = editorContent,
                                        onValueChange = { editorContent = it },
                                        modifier = Modifier.fillMaxWidth().weight(1f),
                                        label = { Text("محتوى الملف") }
                                    )
                                    Button(
                                        onClick = {
                                            try {
                                                contentResolver.openOutputStream(editorUri!!, "wt")?.use {
                                                    it.write(editorContent.toByteArray(Charsets.UTF_8))
                                                } ?: throw IllegalStateException("تعذر فتح الملف للكتابة")
                                                status = "تم حفظ التغييرات"
                                            } catch (e: Exception) {
                                                status = "فشل الحفظ: ${e.message}"
                                            }
                                        },
                                        modifier = Modifier.fillMaxWidth()
                                    ) { Text("حفظ التغييرات") }
                                }
                            }
                        }
                        Text(status, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.secondary)
                    }
                }
            }
        }
    }
}
