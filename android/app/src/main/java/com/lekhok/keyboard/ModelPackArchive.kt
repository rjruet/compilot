package com.lekhok.keyboard

import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.zip.ZipFile

/**
 * Reads and verifies a `.lekhokmodel` archive.
 *
 * The archive is a ZIP with exactly two entries: `manifest.json` and
 * `model.bin`. It carries data only, never executable code. Verification is
 * local: exact size, SHA-256, schema, id/version, languages, and minimum RAM.
 *
 * This is integrity checking, not publisher authentication. Signed packs are
 * the next step; the UI labels these packs as user-supplied and unsigned.
 */
object ModelPackArchive {
    const val MANIFEST_ENTRY = "manifest.json"
    const val MODEL_ENTRY = "model.bin"
    const val MAX_MANIFEST_BYTES = 64L * 1024L
    const val MAX_MODEL_BYTES = 4_500_000_000L

    fun verify(archive: File, deviceRamMb: Int): ModelPackCheck {
        if (!archive.isFile) return ModelPackCheck.Invalid("model pack is missing")
        if (archive.length() <= 0 || archive.length() > MAX_MODEL_BYTES + MAX_MANIFEST_BYTES + 1024L * 1024L) {
            return ModelPackCheck.Invalid("model pack size is invalid")
        }
        return try {
            ZipFile(archive).use { zip ->
                val entries = zip.entries().asSequence().toList()
                if (entries.size != 2) {
                    return ModelPackCheck.Invalid(
                        "model pack must contain exactly manifest.json and model.bin",
                    )
                }
                val manifestEntry = entries.firstOrNull { it.name == MANIFEST_ENTRY }
                    ?: return ModelPackCheck.Invalid("manifest.json is missing")
                val modelEntry = entries.firstOrNull { it.name == MODEL_ENTRY }
                    ?: return ModelPackCheck.Invalid("model.bin is missing")
                if (manifestEntry.size < 0 || manifestEntry.size > MAX_MANIFEST_BYTES) {
                    return ModelPackCheck.Invalid("manifest.json is too large")
                }
                if (modelEntry.size <= 0 || modelEntry.size > MAX_MODEL_BYTES) {
                    return ModelPackCheck.Invalid("model.bin size is invalid")
                }

                val manifestText = zip.getInputStream(manifestEntry)
                    .use { it.readBytes() }
                    .toString(Charsets.UTF_8)
                val manifest = parseManifest(manifestText)
                    ?: return ModelPackCheck.Invalid("manifest.json is invalid")

                if (modelEntry.size != manifest.bytes) {
                    return ModelPackCheck.Invalid(
                        "size mismatch: expected ${manifest.bytes}, got ${modelEntry.size}",
                    )
                }
                val actual = zip.getInputStream(modelEntry)
                    .use { ModelPackVerifier.sha256(it) }
                if (actual != manifest.sha256.lowercase()) {
                    return ModelPackCheck.Invalid("sha256 mismatch")
                }
                if (!manifest.compatibleWith(deviceRamMb)) {
                    return ModelPackCheck.Invalid(
                        "device has $deviceRamMb MB RAM; pack needs ${manifest.minRamMb} MB",
                    )
                }
                ModelPackCheck.Valid(manifest)
            }
        } catch (error: Exception) {
            ModelPackCheck.Invalid(
                "could not read model pack: ${error.message ?: error.javaClass.simpleName}",
            )
        }
    }

    /** Parse and validate a manifest. Returns `null` for any malformed field. */
    fun parseManifest(text: String): ModelPackManifest? {
        val json = try {
            JSONObject(text)
        } catch (_: Exception) {
            return null
        }
        if (json.optInt("schema", -1) != 1) return null
        val id = json.optString("id").trim()
        val version = json.optString("version").trim()
        val sha256 = json.optString("sha256").trim().lowercase()
        val bytes = json.optLong("bytes", -1)
        val minRamMb = json.optInt("minRamMb", -1)
        if (id.isEmpty() || version.isEmpty()) return null
        if (!sha256.matches(Regex("[0-9a-f]{64}"))) return null
        if (bytes <= 0 || minRamMb <= 0) return null
        val languages = stringList(json.optJSONArray("languages")) ?: return null
        if (languages.isEmpty()) return null
        val capabilities = stringList(json.optJSONArray("capabilities")) ?: return null
        val requestedFormat = json.optString("promptFormat", "").trim().lowercase()
        val promptFormat = ModelCatalog.resolvePromptFormat(id, requestedFormat) ?: return null
        return ModelPackManifest(
            id = id,
            version = version,
            sha256 = sha256,
            bytes = bytes,
            minRamMb = minRamMb,
            languages = languages,
            capabilities = capabilities,
            promptFormat = promptFormat,
        )
    }

    private fun stringList(array: JSONArray?): List<String>? {
        if (array == null) return null
        val out = mutableListOf<String>()
        for (index in 0 until array.length()) {
            val value = array.optString(index).trim()
            if (value.isEmpty()) return null
            out += value
        }
        return out
    }
}
