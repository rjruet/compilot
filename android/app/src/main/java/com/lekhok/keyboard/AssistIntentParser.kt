package com.lekhok.keyboard

/** Where the assistant text came from. */
enum class AssistSource {
    PROCESS_TEXT,
    SHARE,
}

/**
 * A request to the assistant.
 *
 * [canReplace] is true only for ACTION_PROCESS_TEXT, where Android gives the
 * caller a supported way to return replacement text to the editor. Shared text
 * is copy-only; the assistant must never inject into another app.
 */
data class AssistRequest(
    val text: String,
    val source: AssistSource,
    val canReplace: Boolean,
)

object AssistIntentParser {
    private const val ACTION_PROCESS_TEXT = "android.intent.action.PROCESS_TEXT"
    private const val ACTION_SEND = "android.intent.action.SEND"

    fun parse(
        action: String?,
        processText: CharSequence?,
        sharedText: CharSequence?,
    ): AssistRequest? {
        val selected = processText?.toString()
        if (action == ACTION_PROCESS_TEXT && !selected.isNullOrBlank()) {
            return AssistRequest(selected, AssistSource.PROCESS_TEXT, canReplace = true)
        }

        val shared = sharedText?.toString()
        if (action == ACTION_SEND && !shared.isNullOrBlank()) {
            return AssistRequest(shared, AssistSource.SHARE, canReplace = false)
        }

        return null
    }
}
