package com.lekhok.keyboard

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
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

    @Test
    fun everySharedPromptFormatRendersAndStripsItsOwnStops() {
        val data = ModelCatalog.currentOrNull()
        assertNotNull(data)
        data!!
        for ((key, format) in data.promptFormats) {
            val prompt = PromptBuilder.prompt("rewrite", "hello", data.systemPrompt, format)
            assertTrue("$key system", prompt.contains("Rewrite the following text"))
            assertTrue("$key text", prompt.contains("hello"))
            assertTrue("$key format", prompt.contains("Example"))
            val stop = format.stopTokens.first()
            assertEquals(key, "Answer", PromptBuilder.clean(" Answer$stop trailing", format))
        }
    }

    @Test
    fun llamaAndGemmaUseDistinctTemplates() {
        val data = ModelCatalog.currentOrNull()!!
        val llama = data.promptFormats.getValue("llama3")
        val gemma = data.promptFormats.getValue("gemma3")
        assertTrue(
            PromptBuilder.prompt("rewrite", "hi", data.systemPrompt, llama)
                .contains("<|start_header_id|>user<|end_header_id|>"),
        )
        assertTrue(
            PromptBuilder.prompt("rewrite", "hi", data.systemPrompt, gemma)
                .contains("<start_of_turn>model"),
        )
    }
}
