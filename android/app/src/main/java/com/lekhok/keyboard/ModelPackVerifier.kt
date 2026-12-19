package com.lekhok.keyboard

import java.io.File
import java.io.InputStream
import java.security.MessageDigest

/**
 * A verified, separately delivered model pack.
 *
 * The pack file never carries executable code. The manifest names the model,
 * its exact size and SHA-256, its minimum RAM, and the languages/capabilities
 * it is allowed to serve.
 */
data class ModelPackManifest(
    val id: String,
    val version: String,
    val sha256: String,
    val bytes: Long,
    val minRamMb: Int,
    val languages: List<String>,
    val capabilities: List<String>,
    val promptFormat: String = "chatml",
) {
    fun compatibleWith(deviceRamMb: Int): Boolean = deviceRamMb >= minRamMb
}

sealed class ModelPackCheck {
    data class Valid(val manifest: ModelPackManifest) : ModelPackCheck()
    data class Invalid(val reason: String) : ModelPackCheck()
}

object ModelPackVerifier {
    private const val BUFFER_BYTES = 64 * 1024

    fun verify(file: File, manifest: ModelPackManifest): ModelPackCheck {
        if (!file.isFile) return ModelPackCheck.Invalid("model pack is missing")
        if (file.length() != manifest.bytes) {
            return ModelPackCheck.Invalid(
                "size mismatch: expected ${manifest.bytes}, got ${file.length()}",
            )
        }
        val actual = sha256(file)
        val expected = manifest.sha256.trim().lowercase()
        if (actual != expected) {
            return ModelPackCheck.Invalid("sha256 mismatch")
        }
        if (manifest.id.isBlank() || manifest.version.isBlank()) {
            return ModelPackCheck.Invalid("manifest id/version is empty")
        }
        if (manifest.minRamMb <= 0) {
            return ModelPackCheck.Invalid("minRamMb must be positive")
        }
        return ModelPackCheck.Valid(manifest)
    }

    fun sha256(file: File): String = file.inputStream().use { sha256(it) }

    /** Hash an already-open stream. The caller owns and closes the stream. */
    fun sha256(input: InputStream): String {
        val digest = MessageDigest.getInstance("SHA-256")
        val buffer = ByteArray(BUFFER_BYTES)
        while (true) {
            val read = input.read(buffer)
            if (read < 0) break
            if (read > 0) digest.update(buffer, 0, read)
        }
        return digest.digest().joinToString("") { "%02x".format(it) }
    }
}
