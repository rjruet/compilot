package com.lekhok.keyboard

import java.io.File

/**
 * Thin JNI bridge to llama.cpp.
 *
 * `liblekhok_llama.so` is built per ABI by `scripts/build-android-llama.ps1`
 * and packaged from `src/main/jniLibs`. If the library is missing for an ABI,
 * [available] is false and the app keeps Tier 0 working; no fake output is
 * produced.
 */
object LlamaBridge {
    private var loaded = false
    private var loadError: String? = null

    val available: Boolean
        get() = ensureLoaded()

    val error: String?
        get() {
            ensureLoaded()
            return loadError
        }

    @Synchronized
    fun ensureLoaded(): Boolean {
        if (loaded) return true
        if (loadError != null) return false
        return try {
            System.loadLibrary("lekhok_llama")
            loaded = true
            true
        } catch (error: Throwable) {
            loadError = error.message ?: error.javaClass.simpleName
            false
        }
    }

    private external fun nativeLoad(modelPath: String, contextSize: Int, threads: Int): Long

    private external fun nativeGenerate(handle: Long, prompt: String, maxTokens: Int): String

    private external fun nativeFree(handle: Long)

    @Synchronized
    fun load(model: File, contextSize: Int = 2048, threads: Int = 4): Long {
        if (!ensureLoaded()) return 0L
        return try {
            nativeLoad(model.absolutePath, contextSize, threads)
        } catch (_: Throwable) {
            0L
        }
    }

    @Synchronized
    fun generate(handle: Long, prompt: String, maxTokens: Int): String {
        if (handle == 0L) return ""
        return try {
            nativeGenerate(handle, prompt, maxTokens)
        } catch (_: Throwable) {
            ""
        }
    }

    @Synchronized
    fun free(handle: Long) {
        if (handle == 0L) return
        try {
            nativeFree(handle)
        } catch (_: Throwable) {
            // The process is going away; nothing safe to do.
        }
    }
}
