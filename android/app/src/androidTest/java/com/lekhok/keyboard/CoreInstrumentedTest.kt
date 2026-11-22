package com.lekhok.keyboard

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.lekhok.core.FfiRequest
import com.lekhok.core.LekhokEngine
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * Phase 1 device conformance: the Android APK must load the same Rust core that
 * desktop uses, and produce the same Bengali/English results through UniFFI.
 */
@RunWith(AndroidJUnit4::class)
class CoreInstrumentedTest {

    private fun engine(): LekhokEngine {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        return LekhokEngine(File(context.filesDir, "instrumented-profile.json").absolutePath)
    }

    @Test
    fun nativeCoreCompletesEnglish() {
        val engine = engine()
        val prediction = engine.predict(
            FfiRequest(
                textBefore = "I will get ba",
                context = null,
                appId = "instrumented-test",
                fieldKind = "normal",
                language = "auto",
            )
        )
        assertTrue(
            "expected a 'back' completion, got ${prediction.suggestions.map { it.text }}",
            prediction.suggestions.any { it.text == "back" },
        )
    }

    @Test
    fun nativeCoreTransliteratesAvro() {
        val engine = engine()
        assertEquals("আমি", engine.transliterate("ami"))
        assertEquals("বাংলা", engine.transliterate("bangla"))
        assertEquals("ভালো", engine.transliterate("bhalo"))
        assertEquals("ক্", engine.transliterate("k,,"))
    }

    @Test
    fun sensitiveFieldsRemainBlocked() {
        val engine = engine()
        val prediction = engine.predict(
            FfiRequest(
                textBefore = "secret",
                context = null,
                appId = "instrumented-test",
                fieldKind = "password",
                language = "auto",
            )
        )
        assertEquals("sensitive_field", prediction.blocked)
        assertTrue(prediction.suggestions.isEmpty())
    }
}
