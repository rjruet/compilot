package com.lekhok.keyboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class PromptBuilderTest {

    @Test
    fun usesTheRequestedInstructionAndText() {
        val prompt = PromptBuilder.prompt("shorten", "This is a long sentence.")
        assertTrue(prompt.contains("Shorten the following text"))
        assertTrue(prompt.contains("This is a long sentence."))
        assertTrue(prompt.startsWith("<|im_start|>system"))
        assertTrue(prompt.endsWith("<|im_start|>assistant\n"))
    }

    @Test
    fun unknownActionFallsBackToRewrite() {
        assertEquals(
            PromptBuilder.instruction("rewrite"),
            PromptBuilder.instruction("not-a-real-action"),
        )
    }

    @Test
    fun cleanStripsControlTokensAndWhitespace() {
        assertEquals("নমস্কার", PromptBuilder.clean("  নমস্কার\n<|im_end|>"))
        assertEquals("Hello", PromptBuilder.clean("Hello<|endoftext|>"))
    }
}
