package ai.phoenix.car

import android.app.ActivityManager
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Build
import android.os.StatFs

/**
 * Read-only, privacy-conscious device capability snapshot.
 * Does not collect serial numbers, accounts, location, or network identifiers.
 * Audio devices are enumerated only; no microphone recording or permission is requested.
 */
data class DeviceProfile(
    val androidVersion: String,
    val apiLevel: Int,
    val supportedAbis: List<String>,
    val totalRamMiB: Long,
    val availableRamMiB: Long,
    val cpuCores: Int,
    val hardware: String,
    val socModel: String,
    val screenWidthPx: Int,
    val screenHeightPx: Int,
    val screenDensityDpi: Int,
    val appStorageAvailableMiB: Long,
    val hasMicrophoneFeature: Boolean,
    val audioInputTypes: List<String>
) {
    fun toDisplayText(): String = buildString {
        appendLine("إصدار Android: $androidVersion (API $apiLevel)")
        appendLine("معماريات المعالج: ${supportedAbis.joinToString()}")
        appendLine("الذاكرة الكلية: $totalRamMiB MiB")
        appendLine("الذاكرة المتاحة وقت الفحص: $availableRamMiB MiB")
        appendLine("أنوية المعالج المتاحة: $cpuCores")
        appendLine("دقة الشاشة: $screenWidthPx × $screenHeightPx")
        appendLine("كثافة الشاشة: $screenDensityDpi dpi")
        appendLine("مساحة تخزين التطبيق المتاحة: $appStorageAvailableMiB MiB")
        appendLine("ميزة الميكروفون بالنظام: ${if (hasMicrophoneFeature) "متوفرة" else "غير معلنة"}")
        appendLine("مداخل الصوت المكتشفة: ${audioInputTypes.ifEmpty { listOf("لم يُكتشف مدخل") }.joinToString()}")
        appendLine("Hardware: $hardware")
        if (socModel.isNotBlank()) appendLine("SoC: $socModel")
        appendLine()
        appendLine("ملاحظة: الفحص للقراءة فقط؛ لم يتم تشغيل الميكروفون أو تسجيل الصوت.")
    }
}

object DeviceProfileReader {
    fun read(context: Context): DeviceProfile {
        val memory = ActivityManager.MemoryInfo()
        val manager = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        manager.getMemoryInfo(memory)

        val soc = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            Build.SOC_MODEL.orEmpty()
        } else {
            ""
        }

        val metrics = context.resources.displayMetrics
        val storage = StatFs(context.filesDir.absolutePath)
        val audioManager = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager
        val audioInputs = audioManager.getDevices(AudioManager.GET_DEVICES_INPUTS)
            .mapNotNull { it.readableInputType() }
            .distinct()

        return DeviceProfile(
            androidVersion = Build.VERSION.RELEASE.orEmpty(),
            apiLevel = Build.VERSION.SDK_INT,
            supportedAbis = Build.SUPPORTED_ABIS.toList(),
            totalRamMiB = memory.totalMem / MIB,
            availableRamMiB = memory.availMem / MIB,
            cpuCores = Runtime.getRuntime().availableProcessors(),
            hardware = Build.HARDWARE.orEmpty(),
            socModel = soc,
            screenWidthPx = metrics.widthPixels,
            screenHeightPx = metrics.heightPixels,
            screenDensityDpi = metrics.densityDpi,
            appStorageAvailableMiB = storage.availableBytes / MIB,
            hasMicrophoneFeature = context.packageManager
                .hasSystemFeature(PackageManager.FEATURE_MICROPHONE),
            audioInputTypes = audioInputs
        )
    }

    private fun AudioDeviceInfo.readableInputType(): String? = when (type) {
        AudioDeviceInfo.TYPE_BUILTIN_MIC -> "ميكروفون داخلي"
        AudioDeviceInfo.TYPE_BLUETOOTH_SCO -> "ميكروفون Bluetooth"
        AudioDeviceInfo.TYPE_USB_DEVICE -> "مدخل صوت USB"
        AudioDeviceInfo.TYPE_USB_HEADSET -> "سماعة USB بميكروفون"
        AudioDeviceInfo.TYPE_WIRED_HEADSET -> "سماعة سلكية بميكروفون"
        AudioDeviceInfo.TYPE_TELEPHONY -> "مدخل صوت الهاتف"
        AudioDeviceInfo.TYPE_UNKNOWN -> "مدخل صوت غير معروف"
        else -> null
    }

    private const val MIB = 1024L * 1024L
}
