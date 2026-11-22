package com.lekhok.keyboard

/** One row in the suggestion bar. `replaceChars` is the prefix being replaced. */
data class Suggestion(val text: String, val replaceChars: Int)

/** Script of the current prefix or context token. */
enum class Script { BENGALI, LATIN, OTHER }
