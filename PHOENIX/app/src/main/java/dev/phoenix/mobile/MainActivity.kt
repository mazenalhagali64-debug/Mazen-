package dev.phoenix.mobile

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

class MainActivity : ComponentActivity() {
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
                Scaffold(
                    topBar = {
                        TopAppBar(
                            title = { Text("PHOENIX") },
                            colors = TopAppBarDefaults.topAppBarColors()
                        )
                    }
                ) { padding ->
                    Column(
                        Modifier.fillMaxSize().padding(padding).padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(12.dp)
                    ) {
                        Text("بيئة تطوير Android — الإصدار 0.1.0", style = MaterialTheme.typography.titleMedium)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            listOf("الرئيسية", "المشاريع", "حول").forEach { tab ->
                                FilterChip(
                                    selected = selected == tab,
                                    onClick = { selected = tab },
                                    label = { Text(tab) }
                                )
                            }
                        }
                        when (selected) {
                            "المشاريع" -> {
                                Text("مشاريعك المحلية", style = MaterialTheme.typography.titleLarge)
                                OutlinedTextField(
                                    value = newName,
                                    onValueChange = { newName = it },
                                    label = { Text("اسم المشروع") },
                                    singleLine = true,
                                    modifier = Modifier.fillMaxWidth()
                                )
                                Button(
                                    onClick = {
                                        val name = newName.trim()
                                        if (name.isNotEmpty() && name !in projects) {
                                            projects = (projects + name).sorted()
                                            prefs.edit().putStringSet("projects", projects.toSet()).apply()
                                            newName = ""
                                        }
                                    },
                                    modifier = Modifier.fillMaxWidth()
                                ) { Text("إنشاء مشروع") }
                                LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                    items(projects) { project ->
                                        ElevatedCard(Modifier.fillMaxWidth()) {
                                            Row(
                                                Modifier.fillMaxWidth().padding(14.dp),
                                                horizontalArrangement = Arrangement.SpaceBetween
                                            ) {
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
                            "حول" -> {
                                Text("PHOENIX Mobile Foundation", style = MaterialTheme.typography.titleLarge)
                                Text("هذه نسخة تأسيسية لإدارة أسماء المشاريع محلياً. لا تحتوي بعد على محرر ملفات أو مترجم أو فاحص APK متقدم.")
                            }
                            else -> {
                                ElevatedCard(Modifier.fillMaxWidth()) {
                                    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                        Text("أهلاً بك في PHOENIX", style = MaterialTheme.typography.titleLarge)
                                        Text("تم تجهيز هيكل Android أصلي باستخدام Kotlin وJetpack Compose.")
                                        Text("عدد المشاريع المسجلة: ${projects.size}")
                                    }
                                }
                                Text("الخطوة التالية: ربط مساحة ملفات الجهاز ومحرر المصدر، ثم مختبر APK.")
                            }
                        }
                    }
                }
            }
        }
    }
}
