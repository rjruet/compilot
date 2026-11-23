package com.lekhok.keyboard

/** Feedback signals used for local reranking. Raw text is never stored here. */
enum class AssistFeedback(val reward: Double) {
    ACCEPT(1.0),
    ACCEPT_FIRST_WORD(0.6),
    IGNORE(0.0),
    REJECT(-0.8),
    UNDO(-1.0),
}

/** Context that selects a personalization bucket. */
data class AssistContextKey(
    val appId: String,
    val language: String,
    val tone: String,
)

/**
 * Small local bandit over writing styles. It learns which style to rank first
 * in a given app/language/tone context from accept, reject, undo and ignore
 * signals. It never stores the text that produced the signal.
 */
class LocalPersonalization(
    private val learningRate: Double = 0.25,
    private val minWeight: Double = -5.0,
    private val maxWeight: Double = 5.0,
) {
    private val weights = linkedMapOf<AssistContextKey, MutableMap<String, Double>>()

    fun reward(context: AssistContextKey, style: String, feedback: AssistFeedback) {
        if (style.isBlank()) return
        val bucket = weights.getOrPut(context) { linkedMapOf() }
        val current = bucket[style] ?: 0.0
        val updated = current + learningRate * feedback.reward
        bucket[style] = updated.coerceIn(minWeight, maxWeight)
    }

    fun score(context: AssistContextKey, style: String): Double =
        weights[context]?.get(style) ?: 0.0

    fun rank(context: AssistContextKey, candidates: List<String>): List<String> {
        val bucket = weights[context] ?: return candidates
        // Stable sort keeps the caller's order for equal scores.
        return candidates.sortedByDescending { bucket[it] ?: 0.0 }
    }

    fun reset() {
        weights.clear()
    }

    fun snapshot(): Map<String, String> =
        weights.entries.associate { (context, bucket) ->
            val prefix = "${context.appId}|${context.language}|${context.tone}"
            val value = bucket.entries.joinToString(";") { "${it.key}=${it.value}" }
            prefix to "$prefix|$value"
        }
}
