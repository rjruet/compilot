package com.lekhok.keyboard

import android.content.Context
import android.util.Log
import com.lekhok.core.FfiRequest
import com.lekhok.core.LekhokEngine
import java.io.File
import java.util.Locale

/**
 * The Android IME's engine facade.
 *
 * The Rust core owns prediction, script ranking, spelling and learning through
 * the UniFFI bridge. There is no second Kotlin predictor: if the native library
 * cannot be loaded (unsupported ABI or a stripped build), suggestions are
 * disabled and the keyboard keeps typing. That keeps one implementation and one
 * set of accuracy numbers across desktop and Android.
 *
 * Every native call is still wrapped so a failure never propagates into the
 * input service.
 */
class BilingualEngine(context: Context) {

    private val appContext = context.applicationContext

    /** Null when the native library could not be loaded. */
    private val native: LekhokEngine? by lazy {
        runCatching {
            val profile = File(appContext.filesDir, "lekhok-profile.json")
            LekhokEngine(profile.absolutePath).also { engine ->
                // The IME shows up to three chips; the core default is one.
                runCatching { engine.setSuggestionsShown(3u) }
            }
        }
            .onFailure { error ->
                Log.w("LekhokEngine", "native core unavailable: ${error.message}", error)
            }
            .getOrNull()
            .also { engine ->
                Log.i(
                    "LekhokEngine",
                    if (engine != null) {
                        "native Rust core loaded"
                    } else {
                        "native Rust core unavailable; suggestions disabled"
                    },
                )
            }
    }

    private var pendingWrites = 0

    private val prefixRegex = Regex("[\\p{L}\\p{M}']+$")
    private val wordRegex = Regex("[\\p{L}\\p{M}']+")

    /** True when the Rust core is serving this process. */
    val usingNative: Boolean
        get() = native != null

    fun suggest(textBefore: String, limit: Int = 3): List<Suggestion> {
        val engine = native ?: return emptyList()
        return try {
            val prediction = engine.predict(
                FfiRequest(
                    textBefore = textBefore,
                    context = null,
                    appId = appContext.packageName,
                    fieldKind = "normal",
                    language = "auto",
                )
            )
            prediction.suggestions
                .asSequence()
                .take(limit)
                .map { Suggestion(it.text, it.replaceChars.toInt()) }
                .toList()
        } catch (error: Throwable) {
            Log.w("LekhokEngine", "prediction failed: ${error.message}")
            emptyList()
        }
    }

    fun observe(text: String) {
        val engine = native ?: return
        try {
            engine.observe(text)
            pendingWrites += 1
            if (pendingWrites >= 3) flush()
        } catch (error: Throwable) {
            Log.w("LekhokEngine", "observe failed: ${error.message}")
        }
    }

    /** Avro-style phonetic Bengali. Returns the input unchanged without the native core. */
    fun transliterate(text: String): String {
        val engine = native ?: return text
        return runCatching { engine.transliterate(text) }.getOrDefault(text)
    }

    fun flush() {
        pendingWrites = 0
        val engine = native ?: return
        runCatching { engine.save() }.onFailure { error ->
            Log.w("LekhokEngine", "profile save failed: ${error.message}")
        }
    }

    fun wordsOf(text: String): List<String> =
        wordRegex.findAll(text).map { it.value.lowercase(Locale.ROOT) }.toList()

    fun scriptOf(text: String): Script = when {
        text.any { it in '\u0980'..'\u09FF' } -> Script.BENGALI
        text.any { it.isLetter() } -> Script.LATIN
        else -> Script.OTHER
    }

    /** Kept for the IME's diagnostic line. */
    fun currentPrefix(textBefore: String): String =
        prefixRegex.find(textBefore)?.value.orEmpty()
}
