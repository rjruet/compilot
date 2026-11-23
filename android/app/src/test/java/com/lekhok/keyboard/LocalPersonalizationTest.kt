package com.lekhok.keyboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class LocalPersonalizationTest {

    private val office = AssistContextKey(
        appId = "com.google.android.gm",
        language = "english",
        tone = "work",
    )
    private val personal = AssistContextKey(
        appId = "com.whatsapp",
        language = "bengali",
        tone = "friendly",
    )

    @Test
    fun acceptRaisesStyleScore() {
        val model = LocalPersonalization()
        model.reward(office, "concise", AssistFeedback.ACCEPT)
        model.reward(office, "concise", AssistFeedback.ACCEPT)

        assertTrue(model.score(office, "concise") > 0.0)
        assertEquals(listOf("concise", "friendly"), model.rank(office, listOf("friendly", "concise")))
    }

    @Test
    fun undoLowersStyleScore() {
        val model = LocalPersonalization()
        model.reward(office, "friendly", AssistFeedback.UNDO)

        assertTrue(model.score(office, "friendly") < 0.0)
    }

    @Test
    fun contextsAreIsolated() {
        val model = LocalPersonalization()
        model.reward(office, "concise", AssistFeedback.ACCEPT)

        assertEquals(0.0, model.score(personal, "concise"), 0.0)
        assertEquals(listOf("concise", "friendly"), model.rank(personal, listOf("concise", "friendly")))
    }

    @Test
    fun resetClearsEverything() {
        val model = LocalPersonalization()
        model.reward(office, "concise", AssistFeedback.ACCEPT)
        model.reset()

        assertEquals(0.0, model.score(office, "concise"), 0.0)
        assertTrue(model.snapshot().isEmpty())
    }
}
