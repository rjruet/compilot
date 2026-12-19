package com.lekhok.keyboard

/**
 * Prompt templates for the explicit AI actions.
 *
 * The system prompt, format templates and stop tokens come from the shared
 * canonical catalog (`core/catalog/local-models.json`). Qwen/SmolLM use ChatML,
 * Llama 3.2 uses its header format and Gemma 3 uses turn markers.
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

    fun instruction(action: String): String =
        instructions[action] ?: instructions.getValue("rewrite")

    fun prompt(action: String, text: String): String {
        val data = ModelCatalog.currentOrNull()
        val format = data?.promptFormats?.get("chatml") ?: CatalogPromptFormat(
            "<|im_start|>system\n{system}<|im_end|>\n<|im_start|>user\n{instruction}\n\n{text}<|im_end|>\n<|im_start|>assistant\n",
            listOf("<|im_end|>", "<|endoftext|>"),
        )
        val system = data?.systemPrompt ?: "You are Lekhok, a private writing assistant inside a keyboard. Always answer in the same language(s) as the input. Return only the requested text, with no explanation."
        return prompt(action, text, system, format)
    }

    fun prompt(
        action: String,
        text: String,
        systemPrompt: String,
        format: CatalogPromptFormat,
    ): String {
        val instruction = instruction(action)
        return format.template
            .replace("{system}", systemPrompt)
            .replace("{instruction}", instruction)
            .replace("{text}", text)
    }

    /** Remove the active format's control/stop tokens and surrounding whitespace. */
    fun clean(output: String, format: CatalogPromptFormat? = null): String {
        var cleaned = output
        val stops = buildList {
            format?.stopTokens?.let { addAll(it) }
            add("<|im_end|>")
            add("<|endoftext|>")
        }
        for (stop in stops) {
            val index = cleaned.indexOf(stop)
            if (index >= 0) {
                cleaned = cleaned.substring(0, index)
            }
        }
        return cleaned.trim()
    }
}
