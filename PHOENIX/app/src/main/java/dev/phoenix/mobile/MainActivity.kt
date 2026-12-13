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
                            listOf("الرئيسية", "المشاريع", "الملفات", "المحرر").forEach { item ->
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
