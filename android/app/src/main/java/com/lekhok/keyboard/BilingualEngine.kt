package com.lekhok.keyboard

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

/** One row in the suggestion bar. `replaceChars` is the prefix being replaced. */
data class Suggestion(val text: String, val replaceChars: Int)

enum class Script { BENGALI, LATIN, OTHER }

/**
 * On-device Bengali + English prediction for the Android IME.
 *
 * This mirrors the Rust core's Layer A behaviour (word completion, next word,
 * short phrase, spelling fix, script separation, local learning) and keeps its
 * data in SharedPreferences. It never performs network I/O.
 */
class KotlinBilingualEngine(context: Context) {

    private val prefs = context.getSharedPreferences("lekhok-engine", Context.MODE_PRIVATE)
    private val wordCounts = HashMap<String, Int>()
    private val bigrams = HashMap<String, Int>()
    private val trigrams = HashMap<String, Int>()
    private var pendingWrites = 0

    private val prefixRegex = Regex("[\\p{L}\\p{M}']+$")
    private val wordRegex = Regex("[\\p{L}\\p{M}']+")

    init {
        load()
        if (wordCounts.isEmpty()) {
            seed()
        }
    }

    // ------------------------------------------------------------------ public

    fun suggest(textBefore: String, limit: Int = 3): List<Suggestion> {
        val prefix = prefixRegex.find(textBefore)?.value?.lowercase(Locale.ROOT).orEmpty()
        val contextText = if (prefix.isNotEmpty()) textBefore.dropLast(prefix.length) else textBefore
        val context = wordsOf(contextText).takeLast(3)
        val target = when {
            prefix.isNotEmpty() -> scriptOf(prefix)
            context.isNotEmpty() -> scriptOf(context.last())
            else -> Script.OTHER
        }

        if (prefix.length >= 2) {
            val completions = wordCounts.entries.asSequence()
                .filter {
                    it.value >= 2 &&
                        it.key.startsWith(prefix) &&
                        it.key != prefix &&
                        compatible(it.key, target)
                }
                .map { it.key to (it.value + bigramBoost(context.lastOrNull(), it.key)) }
                .sortedByDescending { it.second }
                .map { Suggestion(it.first, prefix.length) }
                .take(limit)
                .toList()
            if (completions.isNotEmpty()) return completions
            if (prefix.length >= 4) {
                correct(prefix, target)?.let { return listOf(Suggestion(it, prefix.length)) }
            }
            // Mid-word with nothing to complete: next-word suggestions would be
            // appended after the partial word, so offer nothing instead.
            return emptyList()
        }

        val results = ArrayList<Suggestion>()
        grammarFix(textBefore)?.let(results::add)
        val chain = chain(context, target)
        if (chain.isNotEmpty()) {
            results.add(Suggestion(chain.joinToString(" "), 0))
        }
        for ((word, _) in nextWords(context, target).take(limit)) {
            if (results.none { it.text == word }) {
                results.add(Suggestion(word, 0))
            }
        }
        if (results.isEmpty() && target != Script.OTHER) {
            val other = if (target == Script.BENGALI) Script.LATIN else Script.BENGALI
            for ((word, _) in nextWords(context, other).take(limit)) {
                results.add(Suggestion(word, 0))
            }
        }
        return results.take(limit)
    }

    private data class LocalEdit(
        val start: Int,
        val end: Int,
        val replacement: String,
    )

    /**
     * High-confidence English/Bengali grammar fixes. The offer starts at the
     * nearest edit and replaces the tail, so accepting it preserves the text
     * before the mistake and does not rewrite the whole field.
     */
    private fun grammarFix(text: String): Suggestion? {
        val edits = ArrayList<LocalEdit>()
        val lower = text.lowercase(Locale.ROOT)

        Regex("\\b(i)\\b").findAll(lower).forEach { match ->
            val original = text.substring(match.range)
            if (original != "I") {
                edits.add(LocalEdit(match.range.first, match.range.last + 1, "I"))
            }
        }

        val contractions = mapOf(
            "cant" to "can't",
            "wont" to "won't",
            "dont" to "don't",
            "doesnt" to "doesn't",
            "isnt" to "isn't",
            "arent" to "aren't",
            "didnt" to "didn't",
            "youre" to "you're",
            "theyre" to "they're",
            "thats" to "that's",
        )
        Regex("\\b[a-z]+\\b").findAll(lower).forEach { match ->
            contractions[match.value]?.let { fixed ->
                val original = text.substring(match.range)
                if (original != fixed) {
                    edits.add(LocalEdit(match.range.first, match.range.last + 1, fixed))
                }
            }
        }

        val patterns = listOf(
            Regex("\\b(he|she|it)\\s+dont\\b", RegexOption.IGNORE_CASE) to "$1 doesn't",
            Regex("\\b(i)\\s+has\\b", RegexOption.IGNORE_CASE) to "$1 have",
            Regex("\\b(they|we|you)\\s+was\\b", RegexOption.IGNORE_CASE) to "$1 were",
            Regex("\\b(they|we|you)\\s+is\\b", RegexOption.IGNORE_CASE) to "$1 are",
            Regex("\\b(he|she|it)\\s+are\\b", RegexOption.IGNORE_CASE) to "$1 is",
            Regex("\\b(your)\\s+welcome\\b", RegexOption.IGNORE_CASE) to "you're welcome",
            Regex("\\b(their)\\s+is\\b", RegexOption.IGNORE_CASE) to "there is",
            Regex("\\b(should|could|would|must|might)\\s+of\\b", RegexOption.IGNORE_CASE) to "$1 have",
            Regex("\\balot\\b", RegexOption.IGNORE_CASE) to "a lot",
        )
        for ((pattern, replacement) in patterns) {
            pattern.findAll(text).forEach { match ->
                var expanded = replacement
                for (index in 1..match.groupValues.lastIndex) {
                    expanded = expanded.replace("\$$index", match.groupValues[index])
                }
                edits.add(LocalEdit(match.range.first, match.range.last + 1, expanded))
            }
        }

        val bengaliFixes = mapOf(
            "আমারকে" to "আমাকে",
            "তোমারকে" to "তোমাকে",
            "আপনারকে" to "আপনাকে",
            "তারকে" to "তাকে",
            "এখানকে" to "এখানে",
            "ওখানকে" to "ওখানে",
        )
        for ((bad, good) in bengaliFixes) {
            var from = text.indexOf(bad)
            while (from >= 0) {
                edits.add(LocalEdit(from, from + bad.length, good))
                from = text.indexOf(bad, from + bad.length)
            }
        }

        val repeated = Regex("\\b([a-z']+)\\s+\\1\\b", RegexOption.IGNORE_CASE)
            .find(text)
            ?.let { match ->
                val firstEnd = match.groups[1]!!.range.last + 1
                LocalEdit(firstEnd, match.range.last + 1, "")
            }
        if (repeated != null) edits.add(repeated)

        val nonOverlapping = ArrayList<LocalEdit>()
        for (edit in edits.sortedBy { it.start }) {
            val previous = nonOverlapping.lastOrNull()
            if (previous == null || edit.start >= previous.end) {
                nonOverlapping.add(edit)
            } else if (edit.end - edit.start > previous.end - previous.start) {
                nonOverlapping[nonOverlapping.lastIndex] = edit
            }
        }
        val nearest = nonOverlapping.maxByOrNull { it.start } ?: return null
        val tail = text.substring(nearest.start)
        val fixedTail = if (nearest.replacement.isEmpty()) {
            text.substring(nearest.end)
        } else {
            nearest.replacement + text.substring(nearest.end)
        }
        if (fixedTail == tail) return null
        return Suggestion(fixedTail, text.length - nearest.start)
    }

    /** Learn a committed fragment. The caller never passes sensitive text. */
    fun observe(text: String) {
        val words = wordsOf(text)
        if (words.isEmpty()) return
        for (word in words) bump(wordCounts, word)
        for (i in 1 until words.size) bump(bigrams, key2(words[i - 1], words[i]))
        for (i in 2 until words.size) bump(trigrams, key3(words[i - 2], words[i - 1], words[i]))
        pendingWrites++
        if (pendingWrites >= 3) persist()
    }

    fun wordsOf(text: String): List<String> =
        wordRegex.findAll(text.lowercase(Locale.ROOT)).map { it.value }.toList()

    fun scriptOf(text: String): Script {
        var latin = false
        for (ch in text) {
            if (ch in 'ঀ'..'৿') return Script.BENGALI
            if (ch in 'a'..'z' || ch in 'A'..'Z') latin = true
        }
        return if (latin) Script.LATIN else Script.OTHER
    }

    fun flush() {
        if (pendingWrites > 0) persist()
    }

    // ---------------------------------------------------------------- predict

    private fun compatible(word: String, target: Script): Boolean =
        target == Script.OTHER || scriptOf(word) == target

    private fun bigramBoost(previous: String?, word: String): Int {
        if (previous == null) return 0
        return (bigrams["$previous$SEP$word"] ?: 0) * 8
    }

    private fun chain(context: List<String>, target: Script): List<String> {
        if (context.isEmpty()) return emptyList()
        val chain = ArrayList<String>()
        var ctx = context
        for (step in 0 until 3) {
            val (word, count) = nextWord(ctx, target) ?: break
            if (step > 0 && count < 2) break
            if (chain.isNotEmpty() && scriptOf(word) != target && target != Script.OTHER) break
            chain.add(word)
            ctx = (ctx + word).takeLast(3)
        }
        return chain
    }

    private fun nextWord(context: List<String>, target: Script): Pair<String, Int>? {
        val scores = scoreNext(context, target)
        return scores.maxByOrNull { it.value }?.toPair()
    }

    private fun nextWords(context: List<String>, target: Script): List<Pair<String, Int>> =
        scoreNext(context, target).entries.sortedByDescending { it.value }.map { it.key to it.value }

    private fun scoreNext(context: List<String>, target: Script): HashMap<String, Int> {
        val scores = HashMap<String, Int>()
        if (context.isEmpty()) return scores

        if (context.size >= 2) {
            val pairPrefix = "${context[context.size - 2]}$SEP${context.last()}$SEP"
            for ((key, value) in trigrams) {
                if (key.startsWith(pairPrefix)) {
                    val word = key.substring(pairPrefix.length)
                    if (compatible(word, target)) {
                        scores[word] = (scores[word] ?: 0) + value * 2
                    }
                }
            }
        }
        val lastPrefix = "${context.last()}$SEP"
        for ((key, value) in bigrams) {
            if (key.startsWith(lastPrefix)) {
                val word = key.substring(lastPrefix.length)
                if (compatible(word, target)) {
                    scores[word] = (scores[word] ?: 0) + value
                }
            }
        }
        return scores
    }

    private fun correct(prefix: String, target: Script): String? {
        var best: String? = null
        var bestDistance = 2
        for ((word, count) in wordCounts) {
            if (count < 10 || !compatible(word, target)) continue
            if (kotlin.math.abs(word.length - prefix.length) > 1) continue
            val distance = editDistance(prefix, word, bestDistance)
            if (distance in 1 until bestDistance) {
                bestDistance = distance
                best = word
            }
        }
        return best
    }

    private fun editDistance(a: String, b: String, limit: Int): Int {
        if (a == b) return 0
        if (kotlin.math.abs(a.length - b.length) > limit) return limit + 1
        var previous = IntArray(b.length + 1) { it }
        var current = IntArray(b.length + 1)
        for (i in 1..a.length) {
            current[0] = i
            var rowMin = current[0]
            for (j in 1..b.length) {
                val cost = if (a[i - 1] == b[j - 1]) 0 else 1
                current[j] = minOf(
                    previous[j] + 1,
                    current[j - 1] + 1,
                    previous[j - 1] + cost,
                )
                if (current[j] < rowMin) rowMin = current[j]
            }
            if (rowMin > limit) return limit + 1
            val swap = previous
            previous = current
            current = swap
        }
        return previous[b.length]
    }

    // ------------------------------------------------------------- persistence

    private fun load() {
        decode("words", wordCounts)
        decode("bigrams", bigrams)
        decode("trigrams", trigrams)
    }

    private fun decode(name: String, target: HashMap<String, Int>) {
        val raw = prefs.getString(name, null) ?: return
        try {
            val array = JSONArray(raw)
            for (i in 0 until array.length()) {
                val row = array.getJSONObject(i)
                target[row.getString("k")] = row.getInt("c")
            }
        } catch (_: Exception) {
            // A corrupt profile should never break the keyboard.
        }
    }

    private fun persist() {
        pendingWrites = 0
        trim(wordCounts, 900)
        trim(bigrams, 1500)
        trim(trigrams, 900)
        prefs.edit()
            .putString("words", encode(wordCounts, 900))
            .putString("bigrams", encode(bigrams, 1500))
            .putString("trigrams", encode(trigrams, 900))
            .apply()
    }

    private fun encode(source: HashMap<String, Int>, limit: Int): String {
        val array = JSONArray()
        source.entries.sortedByDescending { it.value }.take(limit).forEach { (key, count) ->
            array.put(JSONObject().put("k", key).put("c", count))
        }
        return array.toString()
    }

    private fun trim(source: HashMap<String, Int>, limit: Int) {
        if (source.size <= limit) return
        val keep = source.entries.sortedByDescending { it.value }.take(limit)
        source.clear()
        keep.forEach { source[it.key] = it.value }
    }

    private fun bump(map: HashMap<String, Int>, key: String) {
        map[key] = (map[key] ?: 0) + 1
    }

    private fun key2(a: String, b: String): String = "$a$SEP$b"
    private fun key3(a: String, b: String, c: String): String = "$a$SEP$b$SEP$c"

    private fun seed() {
        for (word in EN_WORDS) wordCounts[word] = (wordCounts[word] ?: 0) + 50
        for (word in BN_WORDS) wordCounts[word] = (wordCounts[word] ?: 0) + 40
        for (line in SEED_LINES) observe(line)
        persist()
    }

    private companion object {
        const val SEP = "\u0000"

        val EN_WORDS = listOf(
            "the", "of", "and", "to", "in", "is", "you", "that", "it", "he", "was", "for",
            "on", "are", "as", "with", "his", "they", "i", "at", "be", "this", "have",
            "from", "or", "one", "had", "by", "but", "not", "what", "all", "were", "we",
            "when", "your", "can", "said", "there", "use", "an", "each", "which", "she",
            "do", "how", "their", "if", "will", "up", "other", "about", "out", "many",
            "then", "them", "these", "so", "some", "her", "would", "make", "like", "him",
            "into", "time", "has", "look", "two", "more", "write", "go", "see", "number",
            "no", "way", "could", "people", "my", "than", "first", "water", "been", "call",
            "who", "its", "now", "find", "long", "down", "day", "did", "get", "come",
            "made", "may", "part", "please", "receive", "package", "thank", "thanks",
            "morning", "afternoon", "tomorrow", "today", "message", "meeting", "report",
            "document", "questions", "help", "regards", "hello", "dear", "team", "week",
            "friday", "back", "shortly", "attached", "schedule", "office",
        )

        val BN_WORDS = listOf(
            "আমি", "তুমি", "আপনি", "সে", "আমরা", "তোমরা", "তারা", "এবং", "কিন্তু", "অথবা",
            "যদি", "তাহলে", "কেন", "কী", "কি", "কোথায়", "কখন", "আজ", "কাল", "এখন", "পরে",
            "আগে", "ভালো", "খারাপ", "কাজ", "বাড়ি", "অফিস", "সময়", "মানুষ", "কথা", "বলে",
            "বলি", "করছি", "করব", "করেছি", "যাই", "যাব", "যাচ্ছি", "আসি", "আসব", "আসছি",
            "দেখি", "দেখব", "দেখছি", "খাই", "খাব", "পড়ি", "পড়ব", "লিখি", "লিখব", "শুনি",
            "শুনব", "জানি", "দরকার", "সাহায্য", "ধন্যবাদ", "ভালোবাসা", "সমস্যা", "প্রশ্ন",
            "উত্তর", "ইমেইল", "মেসেজ", "মিটিং", "রিপোর্ট", "ডকুমেন্ট", "সকাল", "দুপুর",
            "বিকেল", "রাত", "সপ্তাহ", "মাস", "বছর", "টাকা", "পরশু", "শুভেচ্ছা", "স্বাগতম",
            "বিদায়", "দেখা", "হবে", "হয়", "হয়েছে", "করছে", "বলছে", "যাচ্ছে", "আসছে",
            "খুব", "একটু", "অনেক", "আরও", "সব", "কিছু", "কোনো", "প্রথম", "শেষ", "নতুন",
            "পুরনো", "বড়", "ছোট", "সুন্দর", "সহজ", "কঠিন", "দয়া", "করে", "পাঠান", "পাঠিয়ে",
            "দিচ্ছি", "পেয়েছি", "বুঝেছি", "ঠিক", "আছে", "আছেন", "আছ", "ছিলাম", "হয়েছিল",
        )

        val SEED_LINES = listOf(
            "Thank you for your message.",
            "I will get back to you shortly.",
            "I will get back to you this afternoon.",
            "Please find the attached document.",
            "Looking forward to hearing from you.",
            "Let me know if you have any questions.",
            "See you tomorrow at 10.",
            "See you Friday at 8.",
            "Yes, see you Friday at 8.",
            "The report is due on Friday.",
            "Could we schedule a meeting next week?",
            "Thanks again for your help.",
            "Best regards,",
            "Kind regards,",
            "Dear team,",
            "Please receive the package.",
            "SpaceX will launch an unmanned spacecraft to Mars.",
            "The quick brown fox jumps over the lazy dog.",
            "Let's meet at the office at 4.",
            "I am working on the report right now.",
            "আমি ভালো আছি।",
            "আমি আজ ব্যস্ত আছি।",
            "আপনাকে ধন্যবাদ।",
            "কাল দেখা হবে।",
            "আমি কাজ করছি।",
            "আপনি কেমন আছেন?",
            "আমি আজ অফিসে যাব।",
            "আমি কাল দেখা করব।",
            "আপনাকে অনেক ধন্যবাদ।",
            "দয়া করে একটা ইমেইল পাঠান।",
            "আমি এখন ব্যস্ত আছি।",
            "আমরা কাল মিটিং করব।",
            "আমি ভালো আছি, ধন্যবাদ।",
            "কাজটা কাল শেষ হবে।",
            "রিপোর্টটা পাঠিয়ে দিচ্ছি।",
            "কোনো সমস্যা নেই।",
            "ঠিক আছে, দেখা হবে।",
            "আমি বুঝেছি।",
            "একটু অপেক্ষা করুন।",
            "শুভ সকাল।",
            "শুভ রাত্রি।",
            "আমি সাহায্য করতে পারি।",
            "আপনার কী দরকার?",
            "আজ আবহাওয়া খুব ভালো।",
            "আমি অফিসে আছি।",
            "আপনি কখন আসবেন?",
            "আমরা দেখা করব।",
        )
    }
}
