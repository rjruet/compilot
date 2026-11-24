package com.lekhok.keyboard

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelCatalogTest {

    @Test
    fun catalogCoversBengaliAndEnglish() {
        assertTrue(ModelCatalog.models.any { it.languages.contains("Bengali") })
        assertTrue(ModelCatalog.models.any { it.languages.contains("English") })
    }

    @Test
    fun everyModelDeclaresLicenseSizeAndRam() {
        assertFalse(ModelCatalog.models.isEmpty())
        ModelCatalog.models.forEach { model ->
            assertTrue("${model.id} license", model.license.isNotBlank())
            assertTrue("${model.id} languages", model.languages.isNotEmpty())
            assertTrue("${model.id} size", model.quantizedMb > 0)
            assertTrue("${model.id} RAM", model.minRamMb > 0)
            assertTrue("${model.id} id", model.id.isNotBlank())
        }
    }
}
