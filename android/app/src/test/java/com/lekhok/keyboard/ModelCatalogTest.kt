package com.lekhok.keyboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelCatalogTest {

    @Test
    fun catalogCoversBengaliAndEnglish() {
        val data = ModelCatalog.currentOrNull()
        assertNotNull("shared local-models.json resource", data)
        data!!
        assertTrue(data.models.any { it.languages.contains("bn") })
        assertTrue(data.models.any { it.languages.contains("en") })
        assertTrue(data.promptFormats.containsKey("chatml"))
        assertTrue(data.promptFormats.containsKey("llama3"))
        assertTrue(data.promptFormats.containsKey("gemma3"))
    }

    @Test
    fun everyModelDeclaresLicenseSizeRamHashAndPromptFormat() {
        val data = ModelCatalog.currentOrNull()
        assertNotNull(data)
        assertFalse(data!!.models.isEmpty())
        val ids = mutableSetOf<String>()
        data.models.forEach { model ->
            assertTrue("${model.id} duplicate", ids.add(model.id))
            assertTrue("${model.id} id", model.id.isNotBlank())
            assertTrue("${model.id} license", model.license.isNotBlank())
            assertTrue("${model.id} license URL", model.licenseUrl.startsWith("https://"))
            assertTrue("${model.id} languages", model.languages.isNotEmpty())
            assertTrue("${model.id} size", model.quantizedMb > 0)
            assertTrue("${model.id} RAM", model.minRamMb > 0)
            assertTrue("${model.id} bytes", model.bytes > 0)
            assertTrue("${model.id} sha256", model.sha256.matches(Regex("[0-9a-f]{64}")))
            assertTrue("${model.id} url", model.url.startsWith("https://"))
            assertTrue(
                "${model.id} prompt format",
                data.promptFormats.containsKey(model.promptFormat),
            )
        }
    }

    @Test
    fun promptFormatResolvesCatalogAndLegacyIds() {
        assertEquals("gemma3", ModelCatalog.resolvePromptFormat("gemma-3-1b-it-q4_k_m", ""))
        assertEquals("gemma3", ModelCatalog.resolvePromptFormat("legacy-gemma-3-270m-it", ""))
        assertEquals("llama3", ModelCatalog.resolvePromptFormat("legacy-llama3.2:1b", ""))
        assertEquals("chatml", ModelCatalog.resolvePromptFormat("qwen3-0.6b-q8_0", ""))
        assertEquals("llama3", ModelCatalog.resolvePromptFormat("anything", "llama3"))
        assertEquals(null, ModelCatalog.resolvePromptFormat("anything", "bogus-format"))
    }
}
