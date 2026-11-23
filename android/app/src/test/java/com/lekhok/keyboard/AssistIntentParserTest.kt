package com.lekhok.keyboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AssistIntentParserTest {

    @Test
    fun processTextCanReplace() {
        val request = AssistIntentParser.parse(
            action = "android.intent.action.PROCESS_TEXT",
            processText = "selected text",
            sharedText = null,
        )

        assertEquals("selected text", request?.text)
        assertEquals(AssistSource.PROCESS_TEXT, request?.source)
        assertTrue(request?.canReplace == true)
    }

    @Test
    fun sharedTextIsCopyOnly() {
        val request = AssistIntentParser.parse(
            action = "android.intent.action.SEND",
            processText = null,
            sharedText = "incoming message",
        )

        assertEquals("incoming message", request?.text)
        assertEquals(AssistSource.SHARE, request?.source)
        assertFalse(request?.canReplace == true)
    }

    @Test
    fun blankOrMissingTextIsRejected() {
        assertNull(
            AssistIntentParser.parse(
                action = "android.intent.action.PROCESS_TEXT",
                processText = "   ",
                sharedText = null,
            ),
        )
        assertNull(
            AssistIntentParser.parse(
                action = "android.intent.action.SEND",
                processText = null,
                sharedText = "",
            ),
        )
    }

    @Test
    fun actionMustMatchTheExtra() {
        assertNull(
            AssistIntentParser.parse(
                action = "android.intent.action.SEND",
                processText = "selected text",
                sharedText = null,
            ),
        )
        assertNull(
            AssistIntentParser.parse(
                action = "android.intent.action.PROCESS_TEXT",
                processText = null,
                sharedText = "shared text",
            ),
        )
    }
}
