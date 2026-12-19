package com.lekhok.keyboard

import java.io.File
import java.nio.file.Files
import java.security.MessageDigest
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.json.JSONArray
import org.json.JSONObject
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelPackArchiveTest {
    private val files = mutableListOf<File>()

    @After
    fun cleanup() {
        files.forEach { it.delete() }
    }

    @Test
    fun acceptsAValidPack() {
        val file = pack()
        val result = ModelPackArchive.verify(file, deviceRamMb = 4096)
        assertTrue(result is ModelPackCheck.Valid)
        assertEquals("test-only", (result as ModelPackCheck.Valid).manifest.id)
    }

    @Test
    fun rejectsMissingModelEntry() {
        val result = ModelPackArchive.verify(pack(includeModel = false), 4096)
        assertTrue(result is ModelPackCheck.Invalid)
    }

    @Test
    fun rejectsExtraEntries() {
        val result = ModelPackArchive.verify(pack(extraEntry = "payload.bin"), 4096)
        assertTrue(result is ModelPackCheck.Invalid)
        assertTrue((result as ModelPackCheck.Invalid).reason.contains("exactly"))
    }

    @Test
    fun rejectsSizeMismatch() {
        val model = byteArrayOf(1, 2, 3, 4)
        val result = ModelPackArchive.verify(pack(model = model, bytes = model.size + 1L), 4096)
        assertTrue(result is ModelPackCheck.Invalid)
        assertTrue((result as ModelPackCheck.Invalid).reason.startsWith("size mismatch"))
    }

    @Test
    fun rejectsHashMismatch() {
        val result = ModelPackArchive.verify(pack(sha256 = "00".repeat(32)), 4096)
        assertTrue(result is ModelPackCheck.Invalid)
        assertEquals("sha256 mismatch", (result as ModelPackCheck.Invalid).reason)
    }

    @Test
    fun rejectsInsufficientRam() {
        val result = ModelPackArchive.verify(pack(minRamMb = 8192), 2048)
        assertTrue(result is ModelPackCheck.Invalid)
        assertTrue((result as ModelPackCheck.Invalid).reason.contains("RAM"))
    }

    @Test
    fun rejectsWrongSchema() {
        assertTrue(ModelPackArchive.verify(pack(schema = 2), 4096) is ModelPackCheck.Invalid)
    }

    @Test
    fun acceptsAndValidatesPromptFormat() {
        val explicit = ModelPackArchive.verify(pack(manifestPromptFormat = "gemma3"), 4096)
        assertTrue(explicit is ModelPackCheck.Valid)
        assertEquals("gemma3", (explicit as ModelPackCheck.Valid).manifest.promptFormat)

        val invalid = ModelPackArchive.verify(pack(manifestPromptFormat = "bogus"), 4096)
        assertTrue(invalid is ModelPackCheck.Invalid)

        val legacy = ModelPackArchive.verify(pack(id = "gemma-3-270m-it"), 4096)
        assertTrue(legacy is ModelPackCheck.Valid)
        assertEquals("gemma3", (legacy as ModelPackCheck.Valid).manifest.promptFormat)
    }

    @Test
    fun rejectsMalformedManifest() {
        assertTrue(
            ModelPackArchive.verify(pack(manifestText = "{"), 4096) is ModelPackCheck.Invalid,
        )
    }

    @Test
    fun rejectsEmptyLanguages() {
        assertTrue(
            ModelPackArchive.verify(pack(languages = emptyList()), 4096) is ModelPackCheck.Invalid,
        )
    }

    private fun pack(
        model: ByteArray = byteArrayOf(1, 2, 3, 4),
        schema: Int = 1,
        id: String = "test-only",
        version: String = "0.0.1",
        sha256: String = sha256(model),
        bytes: Long = model.size.toLong(),
        minRamMb: Int = 1,
        languages: List<String> = listOf("en"),
        capabilities: List<String> = emptyList(),
        includeManifest: Boolean = true,
        includeModel: Boolean = true,
        extraEntry: String? = null,
        manifestText: String? = null,
        manifestPromptFormat: String? = null,
    ): File {
        val file = Files.createTempFile("lekhok-pack", ".lekhokmodel").toFile()
        files += file
        ZipOutputStream(file.outputStream()).use { zip ->
            if (includeManifest) {
                val text = manifestText ?: JSONObject().apply {
                    put("schema", schema)
                    put("id", id)
                    put("version", version)
                    put("sha256", sha256)
                    put("bytes", bytes)
                    put("minRamMb", minRamMb)
                    put("languages", JSONArray(languages))
                    put("capabilities", JSONArray(capabilities))
                    if (manifestPromptFormat != null) put("promptFormat", manifestPromptFormat)
                }.toString()
                zip.putNextEntry(ZipEntry(ModelPackArchive.MANIFEST_ENTRY))
                zip.write(text.toByteArray(Charsets.UTF_8))
                zip.closeEntry()
            }
            if (includeModel) {
                zip.putNextEntry(ZipEntry(ModelPackArchive.MODEL_ENTRY))
                zip.write(model)
                zip.closeEntry()
            }
            if (extraEntry != null) {
                zip.putNextEntry(ZipEntry(extraEntry))
                zip.write(byteArrayOf(9))
                zip.closeEntry()
            }
        }
        return file
    }

    private fun sha256(bytes: ByteArray): String =
        MessageDigest.getInstance("SHA-256")
            .digest(bytes)
            .joinToString("") { "%02x".format(it) }
}
