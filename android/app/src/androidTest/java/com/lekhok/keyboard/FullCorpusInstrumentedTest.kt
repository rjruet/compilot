package com.lekhok.keyboard

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.lekhok.core.FfiRequest
import com.lekhok.core.LekhokEngine
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File

/**
 * Full Phase 1 parity gate: the 137 next-word + 38 typo + 50 grammar corpus is
 * replayed through the same UniFFI surface Android ships. The snapshot is
 * generated from desktop and must match exactly, not statistically.
 */
@RunWith(AndroidJUnit4::class)
class FullCorpusInstrumentedTest {

    @Test
    fun fullDesktopCorpusMatches() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val text = instrumentation.context.assets
            .open("core_full.json")
            .bufferedReader(Charsets.UTF_8)
            .use { it.readText() }
        val snapshot = JSONObject(text)
        assertEquals("snapshot schema", 2, snapshot.getInt("schema"))
        val counts = snapshot.getJSONObject("counts")
        assertEquals("prediction cases", 175, counts.getInt("predictions"))
        assertEquals("grammar cases", 50, counts.getInt("grammar"))

        val profile = File(
            instrumentation.targetContext.filesDir,
            "full-corpus-${System.nanoTime()}.json",
        )
        val engine = LekhokEngine(profile.absolutePath)
        try {
            val predictions = snapshot.getJSONArray("predictions")
            for (index in 0 until predictions.length()) {
                val case = predictions.getJSONObject(index)
                val prediction = engine.predict(
                    FfiRequest(
                        textBefore = case.getString("textBefore"),
                        context = if (case.isNull("context")) null else case.getString("context"),
                        appId = "instrumented-test",
                        fieldKind = case.getString("fieldKind"),
                        language = case.getString("language"),
                    )
                )
                val expectedBlocked =
                    if (case.isNull("blocked")) null else case.getString("blocked")
                assertEquals("blocked @ $index", expectedBlocked, prediction.blocked)
                assertEquals("delay @ $index", case.getInt("delayMs"), prediction.delayMs.toInt())
                assertEquals("maxWords @ $index", case.getInt("maxWords"), prediction.maxWords.toInt())

                val expected = case.getJSONArray("suggestions")
                assertEquals("count @ $index", expected.length(), prediction.suggestions.size)
                for (suggestionIndex in 0 until expected.length()) {
                    val want = expected.getJSONObject(suggestionIndex)
                    val actual = prediction.suggestions[suggestionIndex]
                    assertEquals(
                        "text @ $index/$suggestionIndex",
                        want.getString("text"),
                        actual.text,
                    )
                    assertEquals(
                        "kind @ $index/$suggestionIndex",
                        want.getString("kind"),
                        actual.kind,
                    )
                    assertEquals(
                        "replaceChars @ $index/$suggestionIndex",
                        want.getInt("replaceChars"),
                        actual.replaceChars.toInt(),
                    )
                    assertEquals(
                        "confidence @ $index/$suggestionIndex",
                        want.getDouble("confidence"),
                        actual.confidence,
                        1e-9,
                    )
                }
            }

            val grammar = snapshot.getJSONArray("grammar")
            for (index in 0 until grammar.length()) {
                val case = grammar.getJSONObject(index)
                val actual = engine.reviewLine(
                    case.getString("text"),
                    if (case.isNull("context")) null else case.getString("context"),
                )
                val expected = if (case.isNull("result")) null else case.getString("result")
                assertEquals("grammar @ $index", expected, actual)
            }
        } finally {
            profile.delete()
        }
    }
}
