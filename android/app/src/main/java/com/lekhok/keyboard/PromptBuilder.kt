package com.lekhok.keyboard

/**
 * Prompt templates for the explicit AI actions.
 *
 * Qwen2.5 uses ChatML. The system prompt keeps answers in the input language
 * and forbids explanation; the caller strips any trailing control tokens.
 */
object PromptBuilder {
    private val instructions = mapOf(
        "reply" to "Write a concise reply to the following message.",
        "rewrite" to "Rewrite the following text clearly while preserving its meaning.",
        "shorten" to "Shorten the following text without losing key information.",
        "expand" to "Expand the following text with useful detail.",
        "formal" to "Rewrite the following text in a formal tone.",
        "friendly" to "Rewrite the following text in a friendly tone.",
    )

    private const val SYSTEM = "You are Lekhok, a bilingual Bengali and English " +
        "writing assistant. Always answer in the same language as the input. " +
        "If the input is Bengali, the answer must be Bengali. Return only the " +
        "rewritten text, with no explanation. " +
        "Example: input: আমি আজ খুব খুশি। output: আমি আজ অত্যন্ত আনন্দিত।"

    fun instruction(action: String): String =
        instructions[action] ?: instructions.getValue("rewrite")

    fun prompt(action: String, text: String): String {
        val instruction = instruction(action)
        return "<|im_start|>system\n$SYSTEM<|im_end|>\n" +
            "<|im_start|>user\n$instruction\n\n$text<|im_end|>\n" +
            "<|im_start|>assistant\n"
    }

    /** Remove the model's control tokens and surrounding whitespace. */
    fun clean(output: String): String =
        output
            .substringBefore("<|im_end|>")
            .substringBefore("<|endoftext|>")
            .trim()
}
