package com.lekhok.keyboard

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.MessageDigest
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ModelPackStoreInstrumentedTest {

    @Test
    fun installsVerifiesAndRemovesAPack() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        ModelPackStore.remove(context)
        val model = ByteArray(4096) { (it % 251).toByte() }
        val pack = File(context.cacheDir, "test-only.lekhokmodel")
        writePack(pack, model)
        try {
            val result = ModelPackStore.installFromFile(context, pack, 4096)
            assertTrue("expected a valid pack, got $result", result is ModelPackCheck.Valid)

            val installed = ModelPackStore.installed(context)
            assertNotNull(installed)
            assertEquals("test-only", installed!!.manifest.id)
            assertEquals(model.size.toLong(), installed.manifest.bytes)
            assertEquals(listOf("en", "bn"), installed.manifest.languages)
            assertTrue(installed.archive.isFile)
        } finally {
            ModelPackStore.remove(context)
            pack.delete()
        }
        assertNull(ModelPackStore.installed(context))
    }

    private fun writePack(target: File, model: ByteArray) {
        val sha256 = MessageDigest.getInstance("SHA-256")
            .digest(model)
            .joinToString("") { "%02x".format(it) }
        val manifest = JSONObject().apply {
            put("schema", 1)
            put("id", "test-only")
            put("version", "0.0.1")
            put("sha256", sha256)
            put("bytes", model.size.toLong())
            put("minRamMb", 1)
            put("languages", JSONArray(listOf("en", "bn")))
            put("capabilities", JSONArray(emptyList<String>()))
        }
        ZipOutputStream(target.outputStream()).use { zip ->
            zip.putNextEntry(ZipEntry(ModelPackArchive.MANIFEST_ENTRY))
            zip.write(manifest.toString().toByteArray(Charsets.UTF_8))
            zip.closeEntry()
            zip.putNextEntry(ZipEntry(ModelPackArchive.MODEL_ENTRY))
            zip.write(model)
            zip.closeEntry()
        }
    }
}
