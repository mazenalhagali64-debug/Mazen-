package ai.phoenix.car

import android.app.ActivityManager
import android.content.Context
import android.os.Build

/**
 * Read-only, privacy-conscious device capability snapshot.
 * Does not collect serial numbers, accounts, location, or network identifiers.
 */
data class DeviceProfile(
    val androidVersion: String,
    val apiLevel: Int,
    val supportedAbis: List<String>,
    val totalRamMiB: Long,
    val hardware: String,
    val socModel: String
) {
    fun toDisplayText(): String = buildString {
        appendLine("إصدار Android: $androidVersion (API $apiLevel)")
        appendLine("معماريات المعالج: ${supportedAbis.joinToString()}")
        appendLine("الذاكرة الكلية: $totalRamMiB MiB")
        appendLine("Hardware: $hardware")
        if (socModel.isNotBlank()) appendLine("SoC: $socModel")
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

        return DeviceProfile(
            androidVersion = Build.VERSION.RELEASE.orEmpty(),
            apiLevel = Build.VERSION.SDK_INT,
            supportedAbis = Build.SUPPORTED_ABIS.toList(),
            totalRamMiB = memory.totalMem / (1024L * 1024L),
            hardware = Build.HARDWARE.orEmpty(),
            socModel = soc
        )
    }
}
