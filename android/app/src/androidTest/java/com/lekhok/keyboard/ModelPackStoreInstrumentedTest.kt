package com.lekhok.keyboard

import android.content.Context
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
    fun installsSelectsAndRemovesSeveralPacks() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        ModelPackStore.removeAll(context)
        val first = writePack(context, "test-a", "1.0.0", ByteArray(4096) { (it % 251).toByte() })
        val second = writePack(context, "test-b", "1.0.0", ByteArray(2048) { (it % 239).toByte() })
        try {
            assertTrue(ModelPackStore.installFromFile(context, first, 4096) is ModelPackCheck.Valid)
            assertTrue(ModelPackStore.installFromFile(context, second, 4096) is ModelPackCheck.Valid)

            val installed = ModelPackStore.packs(context)
            assertEquals(2, installed.size)
            assertEquals("test-b", ModelPackStore.active(context)?.manifest?.id)

            val firstPack = installed.first { it.manifest.id == "test-a" }
            ModelPackStore.select(context, firstPack)
            assertEquals("test-a", ModelPackStore.active(context)?.manifest?.id)

            val extracted = ModelPackStore.ensureModelFile(context, firstPack)
            assertNotNull(extracted)
            assertEquals(4096L, extracted!!.length())

            val secondPack = installed.first { it.manifest.id == "test-b" }
            ModelPackStore.remove(context, secondPack)
            assertEquals(1, ModelPackStore.packs(context).size)
            assertEquals("test-a", ModelPackStore.active(context)?.manifest?.id)
        } finally {
            ModelPackStore.removeAll(context)
            first.delete()
            second.delete()
        }
        assertNull(ModelPackStore.active(context))
    }

    @Test
    fun migratesTheTrackASinglePackSchema() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        ModelPackStore.removeAll(context)
        val model = ByteArray(1024) { 7 }
        val source = writePack(context, "legacy", "1.0.0", model)
        val dir = File(context.filesDir, "model-packs").apply { mkdirs() }
        val stored = File(dir, "legacy-1.0.0.lekhokmodel")
        try {
            source.copyTo(stored, overwrite = true)
            val legacy = manifestJson("legacy", "1.0.0", model).apply {
                put("path", stored.absolutePath)
                put("archiveBytes", stored.length())
                put("installedAt", System.currentTimeMillis())
            }
            context.getSharedPreferences("lekhok-model-pack", Context.MODE_PRIVATE)
                .edit()
                .putString("installed", legacy.toString())
                .remove("packs")
                .remove("active")
                .apply()

            val installed = ModelPackStore.packs(context)
            assertEquals(1, installed.size)
            assertEquals("legacy", ModelPackStore.active(context)?.manifest?.id)
        } finally {
            ModelPackStore.removeAll(context)
            source.delete()
        }
    }

    private fun writePack(
        context: Context,
        id: String,
        version: String,
        model: ByteArray,
    ): File {
        val target = File(context.cacheDir, "$id-$version.lekhokmodel")
        val manifest = manifestJson(id, version, model)
        ZipOutputStream(target.outputStream()).use { zip ->
            zip.putNextEntry(ZipEntry(ModelPackArchive.MANIFEST_ENTRY))
            zip.write(manifest.toString().toByteArray(Charsets.UTF_8))
            zip.closeEntry()
            zip.putNextEntry(ZipEntry(ModelPackArchive.MODEL_ENTRY))
            zip.write(model)
            zip.closeEntry()
        }
        return target
    }

    private fun manifestJson(id: String, version: String, model: ByteArray): JSONObject {
        val sha256 = MessageDigest.getInstance("SHA-256")
            .digest(model)
            .joinToString("") { "%02x".format(it) }
        return JSONObject().apply {
            put("schema", 1)
            put("id", id)
            put("version", version)
            put("sha256", sha256)
            put("bytes", model.size.toLong())
            put("minRamMb", 1)
            put("languages", JSONArray(listOf("en", "bn")))
            put("capabilities", JSONArray(listOf("rewrite", "shorten")))
        }
    }
}
