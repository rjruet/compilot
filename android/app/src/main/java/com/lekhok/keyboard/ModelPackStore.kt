package com.lekhok.keyboard

import android.app.ActivityManager
import android.content.Context
import android.net.Uri
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.FileInputStream
import java.io.InputStream
import java.io.OutputStream
import java.util.zip.ZipFile

/** One installed pack. One of several; one is active. */
data class InstalledModelPack(
    val manifest: ModelPackManifest,
    val archive: File,
    val installedAt: Long,
    val archiveBytes: Long = archive.length(),
)

/**
 * App-private storage for several model packs.
 *
 * Import copies the SAF-selected archive, verifies it, adds or replaces the
 * pack, and makes it active. Other packs stay installed so the user can switch
 * between models. No storage permission, no network.
 */
object ModelPackStore {
    private const val PREFS = "lekhok-model-pack"
    private const val KEY_PACKS = "packs"
    private const val KEY_ACTIVE = "active"
    private const val LEGACY_KEY = "installed"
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
            val head = ByteArray(4)
            FileInputStream(temp).use { stream ->
                if (stream.read(head) != head.size) {
                    return ModelPackCheck.Invalid("the selected file is incomplete")
                }
            }
            when {
                head[0] == 'P'.code.toByte() && head[1] == 'K'.code.toByte() ->
                    installFromFile(context, temp, deviceRamMb)
                head[0] == 'G'.code.toByte() && head[1] == 'G'.code.toByte() &&
                    head[2] == 'U'.code.toByte() && head[3] == 'F'.code.toByte() ->
                    installCatalogGguf(context, temp, deviceRamMb)
                else -> ModelPackCheck.Invalid(
                    "choose a verified .lekhokmodel pack or a catalog GGUF downloaded from the same source",
                )
            }
        } catch (error: Exception) {
            ModelPackCheck.Invalid(
                "import failed: ${error.message ?: error.javaClass.simpleName}",
            )
        } finally {
            temp.delete()
        }
    }

    /**
     * Import a raw GGUF downloaded outside the offline keyboard, only when its
     * exact size and SHA-256 match an entry in the shared catalog. No network
     * access happens here.
     */
    private fun installCatalogGguf(
        context: Context,
        source: File,
        deviceRamMb: Int,
    ): ModelPackCheck {
        val catalog = ModelCatalog.load(context)
        val bytes = source.length()
        val digest = ModelPackVerifier.sha256(source)
        val model = catalog.models.firstOrNull {
            it.bytes == bytes && it.sha256.equals(digest, ignoreCase = true)
        } ?: return ModelPackCheck.Invalid(
            "the GGUF does not match a verified catalog model size and SHA-256",
        )
        if (deviceRamMb < model.minRamMb) {
            return ModelPackCheck.Invalid(
                "device has $deviceRamMb MB RAM; this model needs ${model.minRamMb} MB",
            )
        }
        val manifest = ModelPackManifest(
            id = model.id,
            version = "1",
            sha256 = model.sha256,
            bytes = model.bytes,
            minRamMb = model.minRamMb,
            languages = model.languages,
            capabilities = model.capabilities,
            promptFormat = model.promptFormat,
        )
        val dir = File(context.filesDir, "model-packs").apply { mkdirs() }
        val target = File(dir, "${safeName(model.id)}-1.gguf")
        return try {
            source.copyTo(target, overwrite = true)
            val current = packs(context).toMutableList()
            val installed = InstalledModelPack(
                manifest = manifest,
                archive = target,
                installedAt = System.currentTimeMillis(),
                archiveBytes = target.length(),
            )
            val index = current.indexOfFirst {
                it.manifest.id == manifest.id && it.manifest.version == manifest.version
            }
            if (index >= 0) current[index] = installed else current += installed
            persist(context, current, target.absolutePath)
            ModelPackCheck.Valid(manifest)
        } catch (error: Exception) {
            target.delete()
            ModelPackCheck.Invalid(
                "could not store catalog model: ${error.message ?: error.javaClass.simpleName}",
            )
        }
    }

    /** Verify and store an archive; the new pack becomes active. */
    fun installFromFile(context: Context, source: File, deviceRamMb: Int): ModelPackCheck {
        val result = ModelPackArchive.verify(source, deviceRamMb)
        if (result !is ModelPackCheck.Valid) return result
        val manifest = result.manifest
        val dir = File(context.filesDir, "model-packs").apply { mkdirs() }
        val target = File(dir, "${safeName(manifest.id)}-${safeName(manifest.version)}.lekhokmodel")
        return try {
            source.copyTo(target, overwrite = true)
            val current = packs(context).toMutableList()
            val installed = InstalledModelPack(
                manifest = manifest,
                archive = target,
                installedAt = System.currentTimeMillis(),
                archiveBytes = target.length(),
            )
            val index = current.indexOfFirst {
                it.manifest.id == manifest.id && it.manifest.version == manifest.version
            }
            if (index >= 0) current[index] = installed else current += installed
            persist(context, current, target.absolutePath)
            result
        } catch (error: Exception) {
            target.delete()
            ModelPackCheck.Invalid(
                "could not store model pack: ${error.message ?: error.javaClass.simpleName}",
            )
        }
    }

    /** Every verified, still-present pack, in import order. */
    fun packs(context: Context): List<InstalledModelPack> {
        val loaded = loadPacks(context)
        val existing = loaded.filter { it.archive.isFile && it.archive.length() == it.archiveBytes }
        if (existing.size != loaded.size) {
            val active = activePath(context)
                ?.takeIf { path -> existing.any { it.archive.absolutePath == path } }
                ?: existing.firstOrNull()?.archive?.absolutePath
            persist(context, existing, active)
        }
        return existing
    }

    /** The selected pack, or the first installed one if the selection is gone. */
    fun active(context: Context): InstalledModelPack? {
        val installed = packs(context)
        if (installed.isEmpty()) return null
        val selectedPath = activePath(context)
        return installed.firstOrNull { it.archive.absolutePath == selectedPath }
            ?: installed.first()
    }

    /** Backwards-compatible name for the active pack. */
    fun installed(context: Context): InstalledModelPack? = active(context)

    fun select(context: Context, pack: InstalledModelPack) {
        if (!pack.archive.isFile) return
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_ACTIVE, pack.archive.absolutePath)
            .apply()
    }

    fun remove(context: Context, pack: InstalledModelPack) {
        modelFileFor(context, pack).delete()
        pack.archive.delete()
        val remaining = packs(context)
            .filterNot { it.archive.absolutePath == pack.archive.absolutePath }
            .toMutableList()
        val selectedPath = activePath(context)
        val nextActive = if (selectedPath == pack.archive.absolutePath) {
            remaining.firstOrNull()?.archive?.absolutePath
        } else {
            selectedPath
        }
        persist(context, remaining, nextActive)
    }

    fun removeAll(context: Context) {
        File(context.filesDir, "model-packs").listFiles()?.forEach { it.delete() }
        File(context.filesDir, "model-runtime").listFiles()?.forEach { it.delete() }
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .clear()
            .apply()
    }

    /**
     * Extract the GGUF payload to app-private storage for llama.cpp.
     *
     * The pack stays the source of truth; the extracted file is a cache keyed
     * by id/version and is deleted with the pack. The size is checked against
     * the verified manifest.
     */
    fun ensureModelFile(context: Context, pack: InstalledModelPack): File? {
        if (pack.archive.name.endsWith(".gguf")) {
            return if (pack.archive.isFile && pack.archive.length() == pack.manifest.bytes) {
                pack.archive
            } else {
                null
            }
        }
        val target = modelFileFor(context, pack)
        if (target.isFile && target.length() == pack.manifest.bytes) return target
        target.delete()
        return try {
            ZipFile(pack.archive).use { zip ->
                val entry = zip.getEntry(ModelPackArchive.MODEL_ENTRY) ?: return null
                if (entry.size != pack.manifest.bytes) return null
                zip.getInputStream(entry).use { input ->
                    target.outputStream().use { output -> input.copyTo(output) }
                }
            }
            if (target.length() == pack.manifest.bytes) {
                target
            } else {
                target.delete()
                null
            }
        } catch (_: Exception) {
            target.delete()
            null
        }
    }

    private fun modelFileFor(context: Context, pack: InstalledModelPack): File =
        File(
            File(context.filesDir, "model-runtime").apply { mkdirs() },
            "${safeName(pack.manifest.id)}-${safeName(pack.manifest.version)}.gguf",
        )

    fun deviceRamMb(context: Context): Int {
        val manager = context.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        val info = ActivityManager.MemoryInfo()
        manager.getMemoryInfo(info)
        return (info.totalMem / (1024L * 1024L)).toInt()
    }

    private fun activePath(context: Context): String? =
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .getString(KEY_ACTIVE, null)

    private fun loadPacks(context: Context): MutableList<InstalledModelPack> {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val raw = prefs.getString(KEY_PACKS, null)
        if (raw != null) {
            return try {
                parsePacks(JSONArray(raw))
            } catch (_: Exception) {
                mutableListOf()
            }
        }
        // Migrate the single-pack schema from the first Track A build.
        val legacy = prefs.getString(LEGACY_KEY, null) ?: return mutableListOf()
        val pack = try {
            packFromJson(JSONObject(legacy))
        } catch (_: Exception) {
            null
        } ?: return mutableListOf()
        val migrated = mutableListOf(pack)
        persist(context, migrated, pack.archive.absolutePath)
        prefs.edit().remove(LEGACY_KEY).apply()
        return migrated
    }

    private fun parsePacks(array: JSONArray): MutableList<InstalledModelPack> {
        val out = mutableListOf<InstalledModelPack>()
        for (index in 0 until array.length()) {
            val json = array.optJSONObject(index) ?: continue
            val pack = try {
                packFromJson(json)
            } catch (_: Exception) {
                null
            } ?: continue
            out += pack
        }
        return out
    }

    private fun packFromJson(json: JSONObject): InstalledModelPack {
        val archive = File(json.getString("path"))
        val manifest = ModelPackManifest(
            id = json.getString("id"),
            version = json.getString("version"),
            sha256 = json.getString("sha256"),
            bytes = json.getLong("bytes"),
            minRamMb = json.getInt("minRamMb"),
            languages = json.getJSONArray("languages").toStringList(),
            capabilities = json.getJSONArray("capabilities").toStringList(),
            promptFormat = run {
                val id = json.getString("id")
                val requested = json.optString("promptFormat", "")
                ModelCatalog.resolvePromptFormat(id, requested) ?: "chatml"
            },
        )
        return InstalledModelPack(
            manifest = manifest,
            archive = archive,
            installedAt = json.optLong("installedAt", 0L),
            archiveBytes = json.optLong("archiveBytes", archive.length()),
        )
    }

    private fun persist(
        context: Context,
        packs: List<InstalledModelPack>,
        activePath: String?,
    ) {
        val array = JSONArray()
        packs.forEach { array.put(packToJson(it)) }
        val editor = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_PACKS, array.toString())
        if (activePath != null) {
            editor.putString(KEY_ACTIVE, activePath)
        } else {
            editor.remove(KEY_ACTIVE)
        }
        editor.apply()
    }

    private fun packToJson(pack: InstalledModelPack): JSONObject = JSONObject().apply {
        put("id", pack.manifest.id)
        put("version", pack.manifest.version)
        put("sha256", pack.manifest.sha256)
        put("bytes", pack.manifest.bytes)
        put("minRamMb", pack.manifest.minRamMb)
        put("languages", JSONArray(pack.manifest.languages))
        put("capabilities", JSONArray(pack.manifest.capabilities))
        put("promptFormat", pack.manifest.promptFormat)
        put("path", pack.archive.absolutePath)
        put("archiveBytes", pack.archiveBytes)
        put("installedAt", pack.installedAt)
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
