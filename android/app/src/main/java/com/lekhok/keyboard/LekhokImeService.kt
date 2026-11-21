package com.lekhok.keyboard

import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.inputmethodservice.InputMethodService
import android.text.InputType
import android.text.TextUtils
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.LinearLayout
import android.widget.TextView
import java.util.Locale

/**
 * Lekhok's bilingual Android keyboard.
 *
 * Bengali and English share one suggestion model; predictive text is filtered
 * by the script being typed. Everything runs on device. Password, email, URL,
 * number and no-suggestion fields get no predictions and are never learned.
 */
class LekhokImeService : InputMethodService() {

    private enum class Mode { EN, BN, SYMBOLS }

    private sealed class KeyAction {
        data class Text(val text: String) : KeyAction()
        object Shift : KeyAction()
        object Backspace : KeyAction()
        object Enter : KeyAction()
        object Space : KeyAction()
        object SwitchLanguage : KeyAction()
        object Symbols : KeyAction()
        object Letters : KeyAction()
    }

    private data class KeyDef(
        val label: String,
        val weight: Float,
        val action: KeyAction,
    )

    private lateinit var engine: BilingualEngine
    private lateinit var suggestionsBar: LinearLayout
    private lateinit var keyboard: LinearLayout

    private var mode = Mode.EN
    private var lastAlphaMode = Mode.EN
    private var shift = false
    private var sensitive = false
    private var noLearning = false
    private var suggestions: List<Suggestion> = emptyList()
    private var suggestionsDismissed = false

    private val bgColor = Color.rgb(11, 13, 20)
    private val keyColor = Color.rgb(27, 33, 48)
    private val specialKeyColor = Color.rgb(17, 20, 29)
    private val pressedColor = Color.rgb(42, 51, 80)
    private val suggestionColor = Color.rgb(223, 227, 255)

    // ------------------------------------------------------------ lifecycle

    override fun onCreate() {
        super.onCreate()
        engine = BilingualEngine(this)
    }

    override fun onCreateInputView(): View {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bgColor)
            setPadding(dp(3), dp(2), dp(3), dp(6))
        }

        suggestionsBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(3), dp(4), 0)
            visibility = View.GONE
        }
        keyboard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }

        root.addView(
            suggestionsBar,
            LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                dp(46),
            ),
        )
        root.addView(
            keyboard,
            LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            ),
        )

        renderKeyboard()
        refreshSuggestions()
        return root
    }

    override fun onStartInput(attribute: EditorInfo?, restarting: Boolean) {
        super.onStartInput(attribute, restarting)
        sensitive = isSensitive(attribute)
        noLearning = attribute != null &&
            (attribute.imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING) != 0
        shift = false
        suggestionsDismissed = false
        suggestions = emptyList()
        if (::suggestionsBar.isInitialized) refreshSuggestions()
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        val tag = getSystemService(InputMethodManager::class.java)
            ?.currentInputMethodSubtype
            ?.languageTag
            .orEmpty()
        if (tag.startsWith("bn")) {
            mode = Mode.BN
        } else if (tag.startsWith("en") && mode == Mode.BN) {
            mode = Mode.EN
        }
        lastAlphaMode = if (mode == Mode.BN) Mode.BN else Mode.EN
        shift = false
        suggestionsDismissed = false
        if (::keyboard.isInitialized) renderKeyboard()
        refreshSuggestions()
    }

    override fun onFinishInput() {
        learnLine()
        engine.flush()
        super.onFinishInput()
    }

    override fun onDestroy() {
        engine.flush()
        super.onDestroy()
    }

    // ------------------------------------------------------------- keyboard

    private fun renderKeyboard() {
        if (!::keyboard.isInitialized) return
        keyboard.removeAllViews()

        val rows = when (mode) {
            Mode.EN -> englishRows()
            Mode.BN -> bengaliRows()
            Mode.SYMBOLS -> symbolRows()
        }

        for (row in rows) {
            val rowView = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER
            }
            for (key in row) rowView.addView(makeKey(key))
            keyboard.addView(
                rowView,
                LinearLayout.LayoutParams(
                    LinearLayout.LayoutParams.MATCH_PARENT,
                    LinearLayout.LayoutParams.WRAP_CONTENT,
                ),
            )
        }
    }

    private fun englishRows(): List<List<KeyDef>> {
        fun letter(ch: Char) = KeyDef(
            label = if (shift) ch.uppercaseChar().toString() else ch.toString(),
            weight = 1f,
            action = KeyAction.Text(ch.toString()),
        )

        return listOf(
            "qwertyuiop".map(::letter),
            "asdfghjkl".map(::letter),
            listOf(KeyDef("⇧", 1.3f, KeyAction.Shift)) +
                "zxcvbnm".map(::letter) +
                KeyDef("⌫", 1.5f, KeyAction.Backspace),
            listOf(
                KeyDef("বাংলা", 1.4f, KeyAction.SwitchLanguage),
                KeyDef("?123", 1.2f, KeyAction.Symbols),
                KeyDef(",", 0.8f, KeyAction.Text(",")),
                KeyDef("space", 4f, KeyAction.Space),
                KeyDef(".", 0.8f, KeyAction.Text(".")),
                KeyDef("↵", 1.4f, KeyAction.Enter),
            ),
        )
    }

    private fun bengaliRows(): List<List<KeyDef>> {
        // Two direct-input pages, toggled by ⇧: letters, then matras and the
        // consonants/signs that do not fit on page one.
        val pages = listOf(
            listOf(
                "অআইঈউঊঋএঐও",
                "কখগঘঙচছজঝঞ",
                "টঠডঢণতথদধন",
                "পফবভমযরলশষ",
            ),
            listOf(
                "সহড়ঢ়য়ৎংঃঁ্",
                "ািীুূৃেৈোৌ",
                "১২৩৪৫৬৭৮৯০",
                "ঔ।,?!()-'\"",
            ),
        )
        val rows = pages[if (shift) 1 else 0]
        return rows.map { row ->
            row.map { ch -> KeyDef(ch.toString(), 1f, KeyAction.Text(ch.toString())) }
        } + listOf(
            listOf(
                KeyDef("⇧", 1.1f, KeyAction.Shift),
                KeyDef("EN", 1.1f, KeyAction.SwitchLanguage),
                KeyDef("?123", 1.1f, KeyAction.Symbols),
                KeyDef("space", 3.2f, KeyAction.Space),
                KeyDef(".", 0.8f, KeyAction.Text(".")),
                KeyDef("↵", 1.2f, KeyAction.Enter),
            ),
        )
    }

    private fun symbolRows(): List<List<KeyDef>> {
        val rows = listOf(
            "1234567890",
            "@#\$%&*()-+",
            "/:;\"'?!",
        )
        return rows.map { row ->
            row.map { ch -> KeyDef(ch.toString(), 1f, KeyAction.Text(ch.toString())) }
        } + listOf(
            listOf(
                KeyDef("abc", 1.4f, KeyAction.Letters),
                KeyDef(",", 0.8f, KeyAction.Text(",")),
                KeyDef("space", 4f, KeyAction.Space),
                KeyDef(".", 0.8f, KeyAction.Text(".")),
                KeyDef("↵", 1.4f, KeyAction.Enter),
            ),
        )
    }

    private fun makeKey(def: KeyDef): TextView {
        val key = TextView(this).apply {
            text = def.label
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
            textSize = if (def.label.length > 2) 13f else 20f
            typeface = Typeface.DEFAULT
            isClickable = true
            isFocusable = true
            background = keyBackground(def.action !is KeyAction.Text)
            layoutParams = LinearLayout.LayoutParams(0, dp(52), def.weight).apply {
                setMargins(dp(2), dp(3), dp(2), dp(3))
            }
        }
        key.setOnClickListener {
            it.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
            handle(def.action)
        }
        if (def.action is KeyAction.Backspace) {
            key.setOnLongClickListener {
                it.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
                deleteWord()
                true
            }
        }
        return key
    }

    private fun keyBackground(special: Boolean): StateListDrawable {
        val normal = GradientDrawable().apply {
            setColor(if (special) specialKeyColor else keyColor)
            cornerRadius = dp(8).toFloat()
        }
        val pressed = GradientDrawable().apply {
            setColor(pressedColor)
            cornerRadius = dp(8).toFloat()
        }
        return StateListDrawable().apply {
            addState(intArrayOf(android.R.attr.state_pressed), pressed)
            addState(intArrayOf(), normal)
        }
    }

    private fun handle(action: KeyAction) {
        when (action) {
            is KeyAction.Text -> typeText(action.text)
            KeyAction.Shift -> {
                shift = !shift
                renderKeyboard()
            }
            KeyAction.Backspace -> backspace()
            KeyAction.Enter -> enter()
            KeyAction.Space -> typeSpace()
            KeyAction.SwitchLanguage -> {
                mode = if (mode == Mode.BN) Mode.EN else Mode.BN
                lastAlphaMode = mode
                shift = false
                renderKeyboard()
                refreshSuggestions()
            }
            KeyAction.Symbols -> {
                if (mode == Mode.SYMBOLS) {
                    mode = lastAlphaMode
                } else {
                    lastAlphaMode = mode
                    mode = Mode.SYMBOLS
                }
                renderKeyboard()
            }
            KeyAction.Letters -> {
                mode = lastAlphaMode
                renderKeyboard()
            }
        }
    }

    private fun typeText(text: String) {
        val ic = currentInputConnection ?: return
        val output = if (shift && mode == Mode.EN) text.uppercase(Locale.ROOT) else text
        ic.commitText(output, 1)
        // In Bengali, shift locks the matra/sign page; in English it is caps-once.
        if (shift && mode == Mode.EN) {
            shift = false
            renderKeyboard()
        }
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun typeSpace() {
        val ic = currentInputConnection ?: return
        val before = ic.getTextBeforeCursor(2, 0)?.toString()
        ic.commitText(" ", 1)
        if (before?.endsWith(" ") != true) learnLine()
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun backspace() {
        currentInputConnection?.deleteSurroundingText(1, 0)
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun deleteWord() {
        val ic = currentInputConnection ?: return
        val before = ic.getTextBeforeCursor(40, 0)?.toString().orEmpty()
        val count = before.takeLastWhile { it.isLetterOrDigit() || it == '\'' }
            .length
            .coerceAtLeast(1)
        ic.deleteSurroundingText(count, 0)
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun enter() {
        val ic = currentInputConnection ?: return
        learnLine()
        val info = currentInputEditorInfo
        val action = info?.imeOptions?.and(EditorInfo.IME_MASK_ACTION) ?: EditorInfo.IME_ACTION_NONE
        val hasAction = action != EditorInfo.IME_ACTION_NONE &&
            action != EditorInfo.IME_ACTION_UNSPECIFIED
        if (info != null && hasAction) {
            ic.performEditorAction(action)
        } else {
            ic.commitText("\n", 1)
        }
        suggestionsDismissed = false
        refreshSuggestions()
    }

    // ---------------------------------------------------------- suggestions

    private fun refreshSuggestions() {
        if (!::suggestionsBar.isInitialized) return
        suggestionsBar.removeAllViews()

        if (sensitive || suggestionsDismissed) {
            suggestionsBar.visibility = View.GONE
            suggestions = emptyList()
            return
        }

        val before = currentInputConnection
            ?.getTextBeforeCursor(240, 0)
            ?.toString()
            .orEmpty()
        suggestions = try {
            engine.suggest(before)
        } catch (_: Exception) {
            emptyList()
        }

        if (suggestions.isEmpty()) {
            suggestionsBar.visibility = View.GONE
            return
        }

        suggestionsBar.visibility = View.VISIBLE
        for (suggestion in suggestions.take(3)) {
            val chip = TextView(this).apply {
                text = suggestion.text
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
                gravity = Gravity.CENTER
                setTextColor(suggestionColor)
                textSize = 14f
                setPadding(dp(9), 0, dp(9), 0)
                background = keyBackground(true)
                isClickable = true
                setOnClickListener {
                    it.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    accept(suggestion)
                }
            }
            suggestionsBar.addView(
                chip,
                LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.MATCH_PARENT, 1f).apply {
                    setMargins(dp(3), 0, dp(3), dp(3))
                },
            )
        }

        val dismiss = TextView(this).apply {
            text = "✕"
            gravity = Gravity.CENTER
            setTextColor(Color.rgb(139, 144, 164))
            textSize = 12f
            background = null
            isClickable = true
            setOnClickListener {
                suggestionsDismissed = true
                suggestionsBar.removeAllViews()
                suggestionsBar.visibility = View.GONE
            }
        }
        suggestionsBar.addView(
            dismiss,
            LinearLayout.LayoutParams(dp(30), LinearLayout.LayoutParams.MATCH_PARENT),
        )
    }

    private fun accept(suggestion: Suggestion) {
        val ic = currentInputConnection ?: return
        if (suggestion.replaceChars > 0) {
            ic.deleteSurroundingText(suggestion.replaceChars, 0)
        }
        val text = capitalizeIfNeeded(suggestion.text)
        val last = text.lastOrNull()
        val needsSpace = last != null &&
            !last.isWhitespace() &&
            !".!?;:।,".contains(last)
        ic.commitText(text + if (needsSpace) " " else "", 1)
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun capitalizeIfNeeded(text: String): String {
        if (text.isEmpty()) return text
        val before = currentInputConnection
            ?.getTextBeforeCursor(3, 0)
            ?.toString()
            ?.trimEnd()
            .orEmpty()
        val atStart = before.isEmpty() ||
            before.endsWith(".") ||
            before.endsWith("!") ||
            before.endsWith("?") ||
            before.endsWith("।") ||
            before.endsWith("\n")
        if (!atStart) return text
        return text.replaceFirstChar {
            if (it.isLowerCase()) it.titlecase(Locale.ROOT) else it.toString()
        }
    }

    // --------------------------------------------------------------- privacy

    private fun learnLine() {
        if (sensitive || noLearning) return
        val text = currentInputConnection
            ?.getTextBeforeCursor(240, 0)
            ?.toString()
            ?: return
        val line = text.substringAfterLast('\n')
        val words = engine.wordsOf(line).takeLast(2)
        if (words.isNotEmpty()) engine.observe(words.joinToString(" "))
    }

    private fun isSensitive(info: EditorInfo?): Boolean {
        if (info == null) return true
        val type = info.inputType and InputType.TYPE_MASK_CLASS
        val variation = info.inputType and InputType.TYPE_MASK_VARIATION
        if (info.inputType and InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS != 0) return true
        return when (type) {
            InputType.TYPE_CLASS_TEXT ->
                variation == InputType.TYPE_TEXT_VARIATION_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD ||
                    variation == InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS ||
                    variation == InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS ||
                    variation == InputType.TYPE_TEXT_VARIATION_URI
            InputType.TYPE_CLASS_NUMBER,
            InputType.TYPE_CLASS_PHONE,
            InputType.TYPE_CLASS_DATETIME,
            -> true
            else -> false
        }
    }

    private fun dp(value: Int): Int =
        (value * resources.displayMetrics.density).toInt()
}
