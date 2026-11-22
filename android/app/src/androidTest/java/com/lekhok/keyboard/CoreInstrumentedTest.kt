package com.lekhok.keyboard

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.lekhok.core.FfiRequest
import com.lekhok.core.LekhokEngine
import org.json.JSONObject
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

    @Test
    fun desktopGoldenCorpusMatches() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val text = instrumentation.context.assets
            .open("core_golden.json")
            .bufferedReader(Charsets.UTF_8)
            .use { it.readText() }
        val snapshot = JSONObject(text)
        assertEquals("snapshot schema", 1, snapshot.getInt("schema"))
        val cases = snapshot.getJSONArray("cases")

        val profile = File(instrumentation.targetContext.filesDir, "golden-${System.nanoTime()}.json")
        val engine = LekhokEngine(profile.absolutePath)
        try {
            for (index in 0 until cases.length()) {
                val case = cases.getJSONObject(index)
                val prediction = engine.predict(
                    FfiRequest(
                        textBefore = case.getString("textBefore"),
                        context = null,
                        appId = if (case.isNull("appId")) null else case.getString("appId"),
                        fieldKind = case.getString("fieldKind"),
                        language = case.getString("language"),
                    )
                )
                val expectedBlocked = if (case.isNull("blocked")) null else case.getString("blocked")
                assertEquals("blocked @ $index", expectedBlocked, prediction.blocked)
                assertEquals("delay @ $index", case.getInt("delayMs"), prediction.delayMs.toInt())
                assertEquals("maxWords @ $index", case.getInt("maxWords"), prediction.maxWords.toInt())

                val expected = case.getJSONArray("suggestions")
                assertEquals("count @ $index", expected.length(), prediction.suggestions.size)
                for (suggestionIndex in 0 until expected.length()) {
                    val expectedSuggestion = expected.getJSONObject(suggestionIndex)
                    val actual = prediction.suggestions[suggestionIndex]
                    assertEquals(
                        "text @ $index/$suggestionIndex",
                        expectedSuggestion.getString("text"),
                        actual.text,
                    )
                    assertEquals(
                        "kind @ $index/$suggestionIndex",
                        expectedSuggestion.getString("kind"),
                        actual.kind,
                    )
                    assertEquals(
                        "replaceChars @ $index/$suggestionIndex",
                        expectedSuggestion.getInt("replaceChars"),
                        actual.replaceChars.toInt(),
                    )
                    assertEquals(
                        "confidence @ $index/$suggestionIndex",
                        expectedSuggestion.getDouble("confidence"),
                        actual.confidence,
                        1e-9,
                    )
                }
            }
        } finally {
            profile.delete()
        }
    }
}
