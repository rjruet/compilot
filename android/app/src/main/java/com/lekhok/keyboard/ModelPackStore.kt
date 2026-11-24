package com.lekhok.keyboard

import android.app.ActivityManager
import android.content.Context
import android.net.Uri
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.InputStream
import java.io.OutputStream

/** One selected pack, stored in app-private storage. */
data class InstalledModelPack(
    val manifest: ModelPackManifest,
    val archive: File,
    val installedAt: Long,
)

/**
 * Local storage for one selected model pack.
 *
 * Import copies the user-selected archive into app-private storage, verifies
 * it, and records the manifest. The Storage Access Framework grants read
 * access only for the selected URI; no storage permission or network is used.
 */
object ModelPackStore {
    private const val PREFS = "lekhok-model-pack"
    private const val KEY_JSON = "installed"
    private const val COPY_BUFFER = 64 * 1024
    private const val IMPORT_LIMIT = ModelPackArchive.MAX_MODEL_BYTES + 2L * 1024 * 1024

    fun install(context: Context, uri: Uri, deviceRamMb: Int): ModelPackCheck {
        val temp = File(context.cacheDir, "model-pack-import.tmp")
        return try {
            val input = context.contentResolver.openInputStream(uri)
                ?: return ModelPackCheck.Invalid("could not open the selected file")
            input.use { source ->
                temp.outputStream().use { target ->
                    copyLimited(source, target, IMPORT_LIMIT)
                }
            }
            installFromFile(context, temp, deviceRamMb)
        } catch (error: Exception) {
            ModelPackCheck.Invalid(
                "import failed: ${error.message ?: error.javaClass.simpleName}",
            )
        } finally {
            temp.delete()
        }
    }

    /**
     * Verify and store an already-local archive. Used by the import path and
     * by the instrumented test; never trusts the file name or caller.
     */
    fun installFromFile(context: Context, source: File, deviceRamMb: Int): ModelPackCheck {
        val result = ModelPackArchive.verify(source, deviceRamMb)
        if (result !is ModelPackCheck.Valid) return result
        val manifest = result.manifest
        val dir = File(context.filesDir, "model-packs").apply { mkdirs() }
        val target = File(dir, "${safeName(manifest.id)}-${safeName(manifest.version)}.lekhokmodel")
        return try {
            source.copyTo(target, overwrite = true)
            writeSelection(context, manifest, target)
            dir.listFiles()
                ?.filter { it != target }
                ?.forEach { it.delete() }
            result
        } catch (error: Exception) {
            target.delete()
            ModelPackCheck.Invalid(
                "could not store model pack: ${error.message ?: error.javaClass.simpleName}",
            )
        }
    }

    fun installed(context: Context): InstalledModelPack? {
        val text = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .getString(KEY_JSON, null) ?: return null
        return try {
            val json = JSONObject(text)
            val archive = File(json.getString("path"))
            if (!archive.isFile || archive.length() != json.getLong("archiveBytes")) {
                return null
            }
            InstalledModelPack(
                manifest = ModelPackManifest(
                    id = json.getString("id"),
                    version = json.getString("version"),
                    sha256 = json.getString("sha256"),
                    bytes = json.getLong("bytes"),
                    minRamMb = json.getInt("minRamMb"),
                    languages = json.getJSONArray("languages").toStringList(),
                    capabilities = json.getJSONArray("capabilities").toStringList(),
                ),
                archive = archive,
                installedAt = json.optLong("installedAt", 0L),
            )
        } catch (_: Exception) {
            null
        }
    }

    fun remove(context: Context) {
        val installed = installed(context)
        installed?.archive?.delete()
        File(context.filesDir, "model-packs").listFiles()?.forEach { it.delete() }
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .remove(KEY_JSON)
            .apply()
    }

    fun deviceRamMb(context: Context): Int {
        val manager = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val info = ActivityManager.MemoryInfo()
        manager.getMemoryInfo(info)
        return (info.totalMem / (1024L * 1024L)).toInt()
    }

    private fun writeSelection(context: Context, manifest: ModelPackManifest, archive: File) {
        val json = JSONObject().apply {
            put("id", manifest.id)
            put("version", manifest.version)
            put("sha256", manifest.sha256)
            put("bytes", manifest.bytes)
            put("minRamMb", manifest.minRamMb)
            put("languages", JSONArray(manifest.languages))
            put("capabilities", JSONArray(manifest.capabilities))
            put("path", archive.absolutePath)
            put("archiveBytes", archive.length())
            put("installedAt", System.currentTimeMillis())
        }
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_JSON, json.toString())
            .apply()
    }

    private fun copyLimited(input: InputStream, output: OutputStream, limit: Long) {
        val buffer = ByteArray(COPY_BUFFER)
        var total = 0L
        while (true) {
            val read = input.read(buffer)
            if (read < 0) break
            total += read
            if (total > limit) throw IllegalArgumentException("model pack is too large")
            output.write(buffer, 0, read)
        }
    }

    private fun safeName(value: String): String =
        value.replace(Regex("[^A-Za-z0-9._-]"), "_").take(48).ifEmpty { "pack" }

    private fun JSONArray.toStringList(): List<String> =
        (0 until length()).map { optString(it) }
}
