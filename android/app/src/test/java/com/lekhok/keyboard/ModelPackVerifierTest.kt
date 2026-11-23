package com.lekhok.keyboard

import java.io.File
import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ModelPackVerifierTest {

    @Test
    fun verifiesMatchingSizeAndHash() {
        val file = Files.createTempFile("lekhok-model", ".bin").toFile()
        try {
            file.writeBytes(byteArrayOf(1, 2, 3, 4, 5))
            val manifest = ModelPackManifest(
                id = "compact-en-bn",
                version = "1",
                sha256 = ModelPackVerifier.sha256(file),
                bytes = file.length(),
                minRamMb = 2048,
                languages = listOf("en", "bn"),
                capabilities = listOf("suggest", "rewrite"),
            )

            assertTrue(ModelPackVerifier.verify(file, manifest) is ModelPackCheck.Valid)
            assertTrue(manifest.compatibleWith(4096))
            assertFalse(manifest.compatibleWith(1024))
        } finally {
            file.delete()
        }
    }

    @Test
    fun rejectsWrongHash() {
        val file = Files.createTempFile("lekhok-model", ".bin").toFile()
        try {
            file.writeBytes(byteArrayOf(9, 9, 9))
            val manifest = ModelPackManifest(
                id = "compact-en-bn",
                version = "1",
                sha256 = "00".repeat(32),
                bytes = file.length(),
                minRamMb = 2048,
                languages = listOf("en"),
                capabilities = listOf("suggest"),
            )

            val result = ModelPackVerifier.verify(file, manifest)
            assertTrue(result is ModelPackCheck.Invalid)
            assertEquals("sha256 mismatch", (result as ModelPackCheck.Invalid).reason)
        } finally {
            file.delete()
        }
    }

    @Test
    fun rejectsSizeMismatch() {
        val file = Files.createTempFile("lekhok-model", ".bin").toFile()
        try {
            file.writeBytes(byteArrayOf(1, 2))
            val manifest = ModelPackManifest(
                id = "compact-en-bn",
                version = "1",
                sha256 = ModelPackVerifier.sha256(file),
                bytes = 999,
                minRamMb = 2048,
                languages = listOf("en"),
                capabilities = listOf("suggest"),
            )

            assertTrue(ModelPackVerifier.verify(file, manifest) is ModelPackCheck.Invalid)
        } finally {
            file.delete()
        }
    }

    @Test
    fun rejectsMissingFile() {
        val file = File("definitely-not-a-model-pack.bin")
        val manifest = ModelPackManifest(
            id = "compact-en-bn",
            version = "1",
            sha256 = "00".repeat(32),
            bytes = 1,
            minRamMb = 2048,
            languages = listOf("en"),
            capabilities = listOf("suggest"),
        )

        assertTrue(ModelPackVerifier.verify(file, manifest) is ModelPackCheck.Invalid)
    }
}
