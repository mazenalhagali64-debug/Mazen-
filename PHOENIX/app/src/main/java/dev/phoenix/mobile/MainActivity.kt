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
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.documentfile.provider.DocumentFile
import java.io.BufferedReader
import java.io.InputStreamReader

class MainActivity : ComponentActivity() {
    @OptIn(ExperimentalMaterial3Api::class)
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val prefs = getSharedPreferences("phoenix", MODE_PRIVATE)
        setContent {
            MaterialTheme {
                var projects by remember {
                    mutableStateOf(prefs.getStringSet("projects", emptySet())?.toList()?.sorted() ?: emptyList())
                }
                var newName by remember { mutableStateOf("") }
                var selected by remember { mutableStateOf("الرئيسية") }
                var treeUri by remember { mutableStateOf(prefs.getString("workspace_uri", null)?.let(Uri::parse)) }
                var entries by remember { mutableStateOf(emptyList<Pair<String, Uri>>()) }
                var fileName by remember { mutableStateOf("") }
                var editorUri by remember { mutableStateOf<Uri?>(null) }
                var editorTitle by remember { mutableStateOf("") }
                var editorText by remember { mutableStateOf("") }
                var status by remember { mutableStateOf("جاهز") }

                fun refreshWorkspace() {
                    val uri = treeUri ?: return
                    val root = DocumentFile.fromTreeUri(this@MainActivity, uri)
                    entries = root?.listFiles()?.sortedBy { it.name?.lowercase() ?: "" }
                        ?.map { (it.name ?: "بدون اسم") to it.uri } ?: emptyList()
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
                            treeUri = uri
                            prefs.edit().putString("workspace_uri", uri.toString()).apply()
                            refreshWorkspace()
                            status = "تم ربط مجلد العمل"
                        } catch (e: Exception) {
                            status = "تعذر الوصول للمجلد: ${e.message}"
                        }
                    }
                }

                LaunchedEffect(treeUri) { refreshWorkspace() }

                Scaffold(
                    topBar = { TopAppBar(title = { Text("PHOENIX") }) }
                ) { padding ->
                    Column(
                        Modifier.fillMaxSize().padding(padding).padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        Text("PHOENIX Mobile • v0.2.0", style = MaterialTheme.typography.titleMedium)
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            listOf("الرئيسية", "المشاريع", "الملفات", "المحرر", "حول").forEach { tab ->
                                FilterChip(
                                    selected = selected == tab,
                                    onClick = { selected = tab },
                                    label = { Text(tab) }
                                )
                            }
                        }
                        when (selected) {
                            "المشاريع" -> {
                                Text("المشاريع المحلية", style = MaterialTheme.typography.titleLarge)
                                OutlinedTextField(
                                    value = newName, onValueChange = { newName = it },
                                    label = { Text("اسم المشروع") }, singleLine = true,
                                    modifier = Modifier.fillMaxWidth()
                                )
                                Button(onClick = {
                                    val name = newName.trim()
                                    if (name.isNotEmpty() && name !in projects) {
                                        projects = (projects + name).sorted()
                                        prefs.edit().putStringSet("projects", projects.toSet()).apply()
                                        newName = ""
                                    }
                                }, modifier = Modifier.fillMaxWidth()) { Text("إنشاء مشروع") }
                                LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                    items(projects) { project ->
                                        ElevatedCard(Modifier.fillMaxWidth()) {
                                            Row(Modifier.fillMaxWidth().padding(12.dp), horizontalArrangement = Arrangement.SpaceBetween) {
                                                Text(project)
                                                TextButton(onClick = {
                                                    projects = projects - project
                                                    prefs.edit().putStringSet("projects", projects.toSet()).apply()
                                                }) { Text("حذف") }
                                            }
                                        }
                                    }
                                }
                            }
                            "الملفات" -> {
                                Text("مساحة ملفات الجهاز", style = MaterialTheme.typography.titleLarge)
                                Button(onClick = { folderPicker.launch(null) }, modifier = Modifier.fillMaxWidth()) {
                                    Text(if (treeUri == null) "اختيار مجلد العمل" else "تغيير مجلد العمل")
                                }
                                OutlinedTextField(
                                    value = fileName, onValueChange = { fileName = it },
                                    label = { Text("اسم ملف جديد مثل notes.txt") },
                                    singleLine = true, modifier = Modifier.fillMaxWidth()
                                )
                                Button(onClick = {
                                    val root = treeUri?.let { DocumentFile.fromTreeUri(this@MainActivity, it) }
                                    val name = fileName.trim()
                                    if (root == null) status = "اختار مجلد العمل أولاً"
                                    else if (name.isBlank() || name.contains("/")) status = "اسم الملف غير صالح"
                                    else {
                                        val created = root.createFile("text/plain", name)
                                        if (created != null) {
                                            fileName = ""
                                            refreshWorkspace()
                                            status = "تم إنشاء $name"
                                        } else status = "تعذر إنشاء الملف"
                                    }
                                }, modifier = Modifier.fillMaxWidth()) { Text("إنشاء ملف نصي") }
                                Text("محتويات المجلد الرئيسي", style = MaterialTheme.typography.titleMedium)
                                LazyColumn(verticalArrangement = Arrangement.spacedBy(5.dp)) {
                                    items(entries) { item ->
                                        TextButton(onClick = {
                                            val uri = item.second
                                            try {
                                                val content = contentResolver.openInputStream(uri)?.use { input ->
                                                    BufferedReader(InputStreamReader(input)).readText()
                                                } ?: ""
                                                editorUri = uri
                                                editorTitle = item.first
                                                editorText = content
                                                selected = "المحرر"
                                                status = "تم فتح ${item.first}"
                                            } catch (e: Exception) {
                                                status = "تعذر فتح الملف كنص: ${e.message}"
                                            }
                                        }, modifier = Modifier.fillMaxWidth()) {
                                            Text(item.first, modifier = Modifier.fillMaxWidth())
                                        }
                                    }
                                }
                                if (treeUri == null) Text("لم يتم اختيار مجلد بعد.")
                            }
                            "المحرر" -> {
                                Text(if (editorTitle.isBlank()) "محرر النصوص" else "تحرير: $editorTitle",
                                    style = MaterialTheme.typography.titleLarge)
                                OutlinedTextField(
                                    value = editorText, onValueChange = { editorText = it },
                                    modifier = Modifier.fillMaxWidth().weight(1f),
                                    label = { Text("محتوى الملف النصي") }
                                )
                                Button(onClick = {
                                    val uri = editorUri
                                    if (uri == null) status = "افتح ملفاً من مساحة الملفات أولاً"
                                    else try {
                                        contentResolver.openOutputStream(uri, "wt")?.use {
                                            it.write(editorText.toByteArray(Charsets.UTF_8))
                                        } ?: throw IllegalStateException("تعذر فتح الملف للكتابة")
                                        status = "تم حفظ الملف"
                                    } catch (e: Exception) {
                                        status = "فشل الحفظ: ${e.message}"
                                    }
                                }, modifier = Modifier.fillMaxWidth()) { Text("حفظ الملف") }
                                Text("المحرر يدعم النصوص العادية حالياً.")
                            }
                            "حول" -> {
                                Text("PHOENIX Android Foundation", style = MaterialTheme.typography.titleLarge)
                                Text("إدارة مشاريع محلية، اختيار مجلد عبر Android Storage Access Framework، إنشاء ملفات نصية وفتحها وحفظها.")
                                Text("لا يوجد حتى الآن مترجم Android محلي أو بناء APK من داخل الهاتف أو تفكيك وإعادة توقيع APK.")
                            }
                            else -> {
                                ElevatedCard(Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text("أهلاً بك في PHOENIX", style = MaterialTheme.typography.titleLarge)
                                        Text("بيئة تطوير Android قيد البناء.")
                                        Text("المشاريع المسجلة: ${projects.size}")
                                        Text("ملفات مساحة العمل: ${entries.size}")
                                    }
                                }
                                Text("ابدأ بإنشاء مشروع أو اختر مجلد عمل من تبويب الملفات.")
                            }
                        }
                        Text(status, style = MaterialTheme.typography.bodySmall)
                    }
                }
            }
        }
    }
}
