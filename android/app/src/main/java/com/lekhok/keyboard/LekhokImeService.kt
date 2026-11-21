package com.lekhok.keyboard

import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.inputmethodservice.InputMethodService
import android.os.SystemClock
import android.text.InputType
import android.text.SpannableString
import android.text.Spanned
import android.text.TextUtils
import android.text.style.ForegroundColorSpan
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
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

    private enum class Mode { EN, BN, BN_PHONETIC, SYMBOLS }

    private sealed class KeyAction {
        data class Text(val text: String) : KeyAction()
        object Shift : KeyAction()
        object Backspace : KeyAction()
        object Enter : KeyAction()
        object Space : KeyAction()
        object SwitchLanguage : KeyAction()
        object ToggleScheme : KeyAction()
        object AcceptSuggestion : KeyAction()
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
    private var bengaliScheme = "phonetic"
    private val prefs by lazy { getSharedPreferences("lekhok-ime", MODE_PRIVATE) }
    private var shift = false
    private var sensitive = false
    private var noLearning = false
    private var suggestions: List<Suggestion> = emptyList()
    private var suggestionsDismissed = false
    private val phoneticBuffer = StringBuilder()
    private var phoneticComposing = false
    private var inlineWord = ""
    private var inlineGhost = ""
    private var inlineFull = ""
    private var acceptingInline = false
    private var ghostComposing = false
    private var ghostText = ""
    private var refreshing = false
    private var lastAcceptAt = 0L
    private var suppressGhostUntil = 0L

    private val bgColor = Color.rgb(11, 13, 20)
    private val keyColor = Color.rgb(27, 33, 48)
    private val specialKeyColor = Color.rgb(17, 20, 29)
    private val pressedColor = Color.rgb(42, 51, 80)

    // ------------------------------------------------------------ lifecycle

    override fun onCreate() {
        super.onCreate()
        bengaliScheme = prefs.getString("bengali_scheme", "phonetic") ?: "phonetic"
        mode = if (prefs.getString("last_mode", "en") == "bn") bengaliMode() else Mode.EN
        lastAlphaMode = mode
        engine = BilingualEngine(this)
    }

    override fun onCreateInputView(): View {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(bgColor)
            setPadding(dp(3), 0, dp(3), dp(6))
        }

        suggestionsBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(3), dp(4), 0)
            setBackgroundColor(Color.WHITE)
            visibility = View.GONE
        }
        keyboard = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }

        // Suggestions are rendered inline in the text field. There is no
        // suggestion strip between the field and the keys.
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
        phoneticBuffer.setLength(0)
        phoneticComposing = false
        acceptingInline = false
        ghostComposing = false
        ghostText = ""
        clearInlineGhost()
        if (::suggestionsBar.isInitialized) refreshSuggestions()
    }

    override fun onStartInputView(info: EditorInfo?, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        val tag = getSystemService(InputMethodManager::class.java)
            ?.currentInputMethodSubtype
            ?.languageTag
            .orEmpty()
        if (tag.startsWith("bn")) {
            mode = bengaliMode()
        } else if (tag.startsWith("en") && prefs.getString("last_mode", "en") != "bn") {
            // A writer who chose Bengali on the keyboard keeps it when moving
            // between fields; the English subtype only sets the initial mode.
            mode = Mode.EN
        }
        lastAlphaMode = if (mode == Mode.EN) Mode.EN else mode
        shift = false
        suggestionsDismissed = false
        if (::keyboard.isInitialized) renderKeyboard()
        refreshSuggestions()
    }

    override fun onFinishInput() {
        dismissGhost()
        finishPhoneticWord()
        learnLine()
        engine.flush()
        super.onFinishInput()
    }

    /**
     * A physical keyboard (common on an emulator or a tablet) sends keys
     * straight to the app, bypassing the on-screen keys. While phonetic Bengali
     * is active, route printable keys through the same buffer so the field keeps
     * showing Bengali, not Latin.
     */
    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode == KeyEvent.KEYCODE_TAB && (ghostComposing || phoneticComposing)) {
            // A held Tab must accept once, not walk through every suggestion.
            if (event.repeatCount == 0) acceptCurrentSuggestion()
            return true
        }
        if (sensitive || event.isCtrlPressed || event.isAltPressed || event.isMetaPressed) {
            dismissGhost()
            return super.onKeyDown(keyCode, event)
        }

        // Physical keyboards are common on an emulator, tablet or DeX setup.
        // Never let an inline ghost sit in front of the app's own text input:
        // dismiss it, then let the app handle the key. Only phonetic Bengali is
        // translated by the IME.
        if (mode == Mode.BN_PHONETIC) {
            when (keyCode) {
                KeyEvent.KEYCODE_DEL -> {
                    backspace()
                    return true
                }
                KeyEvent.KEYCODE_ENTER, KeyEvent.KEYCODE_NUMPAD_ENTER -> {
                    enter()
                    return true
                }
                KeyEvent.KEYCODE_SPACE -> {
                    typeSpace()
                    return true
                }
            }
            val ch = event.unicodeChar
            if (ch != 0) {
                val character = ch.toChar()
                if (!character.isISOControl()) {
                    typeText(character.toString())
                    return true
                }
            }
        }

        dismissGhost()
        return super.onKeyDown(keyCode, event)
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
            Mode.BN_PHONETIC -> englishRows()
            Mode.BN -> bengaliRows()
            Mode.SYMBOLS -> symbolRows()
        }

        for ((rowIndex, row) in rows.withIndex()) {
            val rowView = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER
            }
            for (key in row) {
                rowView.addView(makeKey(key, topMargin = if (rowIndex == 0) 0 else dp(3)))
            }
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
            listOf(KeyDef("Tab", 1.3f, KeyAction.AcceptSuggestion)) +
                "zxcvbnm".map(::letter) +
                KeyDef("âŒ«", 1.5f, KeyAction.Backspace),
            latinBottomRow(),
        )
    }

    /**
     * English keys serve both English and phonetic Bengali. In phonetic mode the
     * `à¦¸` key switches to the direct Bengali board; the direct board shows `à¦«`
     * to come back. The bar also names the active scheme.
     */
    private fun latinBottomRow(): List<KeyDef> {
        val phonetic = mode == Mode.BN_PHONETIC
        val keys = mutableListOf(
            KeyDef(if (phonetic) "EN" else "à¦¬à¦¾à¦‚à¦²à¦¾", 1.4f, KeyAction.SwitchLanguage),
            KeyDef("?123", 1.2f, KeyAction.Symbols),
        )
        if (phonetic) {
            keys += KeyDef("à¦¸", 0.9f, KeyAction.ToggleScheme)
        }
        keys += KeyDef(",", 0.8f, KeyAction.Text(","))
        keys += KeyDef("space", if (phonetic) 3.2f else 4f, KeyAction.Space)
        keys += KeyDef(".", 0.8f, KeyAction.Text("."))
        keys += KeyDef("â†µ", 1.4f, KeyAction.Enter)
        return keys
    }

    private fun bengaliRows(): List<List<KeyDef>> {
        // Two direct-input pages, toggled by â‡§: letters, then matras and the
        // consonants/signs that do not fit on page one.
        val pages = listOf(
            listOf(
                "à¦…à¦†à¦‡à¦ˆà¦‰à¦Šà¦‹à¦à¦à¦“",
                "à¦•à¦–à¦—à¦˜à¦™à¦šà¦›à¦œà¦à¦ž",
                "à¦Ÿà¦ à¦¡à¦¢à¦£à¦¤à¦¥à¦¦à¦§à¦¨",
                "à¦ªà¦«à¦¬à¦­à¦®à¦¯à¦°à¦²à¦¶à¦·",
            ),
            listOf(
                "à¦¸à¦¹à¦¡à¦¼à¦¢à¦¼à¦¯à¦¼à§Žà¦‚à¦ƒà¦à§",
                "à¦¾à¦¿à§€à§à§‚à§ƒà§‡à§ˆà§‹à§Œ",
                "à§§à§¨à§©à§ªà§«à§¬à§­à§®à§¯à§¦",
                "à¦”à¥¤,?!()-'\"",
            ),
        )
        val rows = pages[if (shift) 1 else 0]
        return rows.map { row ->
            row.map { ch -> KeyDef(ch.toString(), 1f, KeyAction.Text(ch.toString())) }
        } + listOf(
            listOf(
                KeyDef("Tab", 1.1f, KeyAction.AcceptSuggestion),
                KeyDef("EN", 1.1f, KeyAction.SwitchLanguage),
                KeyDef("?123", 1.1f, KeyAction.Symbols),
                KeyDef("à¦«", 0.9f, KeyAction.ToggleScheme),
                KeyDef("space", 2.6f, KeyAction.Space),
                KeyDef(".", 0.8f, KeyAction.Text(".")),
                KeyDef("â†µ", 1.2f, KeyAction.Enter),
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
                KeyDef("Tab", 1.2f, KeyAction.AcceptSuggestion),
                KeyDef("space", 3.0f, KeyAction.Space),
                KeyDef(".", 0.8f, KeyAction.Text(".")),
                KeyDef("â†µ", 1.4f, KeyAction.Enter),
            ),
        )
    }

    private fun makeKey(def: KeyDef, topMargin: Int = dp(3)): TextView {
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
                setMargins(dp(2), topMargin, dp(2), dp(3))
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
        if (def.action is KeyAction.AcceptSuggestion) {
            key.contentDescription = "Tab: accept the suggestion; long-press for shift"
            key.setOnLongClickListener {
                it.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
                shift = !shift
                renderKeyboard()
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
                dismissGhost()
                if (phoneticComposing) finishPhoneticWord()
                mode = if (mode == Mode.EN) bengaliMode() else Mode.EN
                prefs.edit().putString("last_mode", if (mode == Mode.EN) "en" else "bn").apply()
                lastAlphaMode = mode
                shift = false
                renderKeyboard()
                refreshSuggestions()
            }
            KeyAction.ToggleScheme -> toggleBengaliScheme()
            KeyAction.AcceptSuggestion -> acceptCurrentSuggestion()
            KeyAction.Symbols -> {
                dismissGhost()
                if (mode == Mode.BN_PHONETIC) finishPhoneticWord()
                if (mode == Mode.SYMBOLS) {
                    mode = lastAlphaMode
                } else {
                    lastAlphaMode = mode
                    mode = Mode.SYMBOLS
                }
                renderKeyboard()
            }
            KeyAction.Letters -> {
                dismissGhost()
                mode = lastAlphaMode
                renderKeyboard()
            }
        }
    }

    private fun typeText(text: String) {
        dismissGhost()
        val ic = currentInputConnection ?: return
        val latin = mode == Mode.EN || mode == Mode.BN_PHONETIC
        val output = if (shift && latin) text.uppercase(Locale.ROOT) else text

        if (mode == Mode.BN_PHONETIC) {
            val isWordChar =
                output.length == 1 && (output[0].isLetter() || output[0] == '+')
            if (isWordChar) {
                // The field must show Bengali at the caret, never the Latin
                // keystrokes that produced it.
                phoneticBuffer.append(output.lowercase(Locale.ROOT))
                updatePhoneticComposing(ic)
                if (shift) {
                    shift = false
                    renderKeyboard()
                }
                suggestionsDismissed = false
                refreshSuggestions()
                return
            }
            finishPhoneticWord()
        }

        ic.commitText(output, 1)
        // In Bengali, shift locks the matra/sign page; on Latin keys it is caps-once.
        if (shift && latin) {
            shift = false
            renderKeyboard()
        }
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun typeSpace() {
        dismissGhost()
        if (mode == Mode.BN_PHONETIC) finishPhoneticWord()
        val ic = currentInputConnection ?: return
        val before = ic.getTextBeforeCursor(2, 0)?.toString()
        ic.commitText(" ", 1)
        if (before?.endsWith(" ") != true) learnLine()
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun backspace() {
        dismissGhost()
        val ic = currentInputConnection ?: return
        if (mode == Mode.BN_PHONETIC && phoneticComposing && phoneticBuffer.isNotEmpty()) {
            phoneticBuffer.deleteCharAt(phoneticBuffer.length - 1)
            if (phoneticBuffer.isEmpty()) {
                ic.setComposingText("", 1)
                phoneticComposing = false
                clearInlineGhost()
            } else {
                updatePhoneticComposing(ic)
            }
            suggestionsDismissed = false
            refreshSuggestions()
            return
        }
        ic.deleteSurroundingText(1, 0)
        suggestionsDismissed = false
        refreshSuggestions()
    }

    private fun deleteWord() {
        dismissGhost()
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
        dismissGhost()
        val ic = currentInputConnection ?: return
        if (mode == Mode.BN_PHONETIC) finishPhoneticWord()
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

    private fun bengaliMode(): Mode =
        if (bengaliScheme == "direct") Mode.BN else Mode.BN_PHONETIC

    private fun toggleBengaliScheme() {
        dismissGhost()
        if (phoneticComposing) finishPhoneticWord()
        bengaliScheme = if (bengaliScheme == "phonetic") "direct" else "phonetic"
        prefs.edit()
            .putString("bengali_scheme", bengaliScheme)
            .putString("last_mode", "bn")
            .apply()
        mode = bengaliMode()
        lastAlphaMode = mode
        shift = false
        renderKeyboard()
        refreshSuggestions()
    }

    /**
     * Render the Latin buffer as Bengali composing text plus a faded inline
     * continuation. The cursor stays at the end of the real word, before the
     * gray ghost, so typing replaces the suggestion rather than appending to it.
     */
    private fun updatePhoneticComposing(ic: InputConnection) {
        val latin = phoneticBuffer.toString()
        if (latin.isEmpty()) {
            ic.setComposingText("", 1)
            phoneticComposing = false
            clearInlineGhost()
            return
        }
        val word = engine.transliterate(latin)
        if (word.isEmpty()) return
        val next = engine.suggest("$word ")
            .firstOrNull()
            ?.text
            .orEmpty()
        val ghost = next
            .split(' ')
            .take(5)
            .joinToString(" ")
            .takeIf { candidate ->
                candidate.isNotBlank() &&
                    candidate.any { it in '\u0980'..'\u09FF' } &&
                    !word.endsWith(candidate)
            }
            .orEmpty()
        inlineWord = word
        inlineGhost = ghost
        inlineFull = if (ghost.isEmpty()) word else "$word $ghost"
        val text = SpannableString(inlineFull)
        if (ghost.isNotEmpty()) {
            text.setSpan(
                ForegroundColorSpan(Color.argb(170, 130, 136, 158)),
                word.length + 1,
                inlineFull.length,
                Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
            )
        }
        val cursor = 1
        // Set the flag before the call so a synchronous selection callback
        // cannot start a second inline pass.
        phoneticComposing = true
        ic.setComposingText(text, cursor)
    }

    private fun inlineGhostFor(top: Suggestion?): String {
        if (top == null) return ""
        val text = if (top.replaceChars == 0) {
            top.text
        } else if (top.text.length > top.replaceChars) {
            top.text.substring(top.replaceChars)
        } else {
            ""
        }
        return text.take(80).trim()
    }

    private fun clearInlineGhost() {
        inlineWord = ""
        inlineGhost = ""
        inlineFull = ""
    }

    /** Remove a general inline ghost without accepting it. */
    private fun dismissGhost() {
        if (!ghostComposing) return
        val ic = currentInputConnection
        val text = ghostText
        ghostComposing = false
        ghostText = ""
        if (ic != null && text.isNotEmpty()) {
            // Only delete when the caret is still immediately after the ghost;
            // the writer may have moved it.
            val before = ic.getTextBeforeCursor(text.length, 0)?.toString()
            if (before == text) {
                ic.deleteSurroundingText(text.length, 0)
            }
        }
    }

    /** Show a completion or next-word suggestion on the current line. */
    private fun setGhost(text: String) {
        if (text.isEmpty()) return
        val ic = currentInputConnection ?: return
        // Set the state before the call: the input connection can synchronously
        // report a selection change, and a nested refresh must not add a second
        // copy of the ghost.
        ghostComposing = true
        ghostText = text
        val span = SpannableString(text)
        span.setSpan(
            ForegroundColorSpan(Color.argb(170, 130, 136, 158)),
            0,
            text.length,
            Spanned.SPAN_EXCLUSIVE_EXCLUSIVE,
        )
        ic.commitText(span, 1)
    }

    /** Commit the general inline ghost in normal color. */
    private fun acceptGhost(): Boolean {
        if (!ghostComposing) return false
        val ic = currentInputConnection ?: return false
        val text = ghostText
        ghostComposing = false
        ghostText = ""
        val before = ic.getTextBeforeCursor(text.length, 0)?.toString()
        if (before == text) {
            ic.deleteSurroundingText(text.length, 0)
        }
        ic.commitText(text, 1)
        val last = text.lastOrNull()
        if (last != null && !last.isWhitespace() && !".!?;:à¥¤,".contains(last)) {
            ic.commitText(" ", 1)
        }
        suggestionsDismissed = true
        refreshSuggestions()
        return true
    }

    /** Commit the current Bengali word, dropping the gray continuation. */
    private fun finishPhoneticWord() {
        val ic = currentInputConnection
        val word = inlineWord
        val hadGhost = inlineGhost.isNotEmpty()
        phoneticComposing = false
        phoneticBuffer.setLength(0)
        clearInlineGhost()
        if (ic != null && hadGhost && word.isNotEmpty()) {
            ic.setComposingText(word, 1)
        }
        if (ic != null && (hadGhost || word.isNotEmpty())) {
            ic.finishComposingText()
        }
    }

    /** Commit the word and the faded continuation that is already on screen. */
    private fun acceptInlineGhost() {
        if (!phoneticComposing || inlineGhost.isEmpty() || acceptingInline) return
        val ic = currentInputConnection ?: return
        val full = inlineFull
        phoneticComposing = false
        phoneticBuffer.setLength(0)
        clearInlineGhost()
        acceptingInline = true
        try {
            // Strip the gray span before committing; accepted text is normal.
            ic.setComposingText(full, 1)
            ic.finishComposingText()
            ic.commitText(" ", 1)
        } finally {
            acceptingInline = false
        }
        suggestionsDismissed = true
        refreshSuggestions()
    }

    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(
            oldSelStart,
            oldSelEnd,
            newSelStart,
            newSelEnd,
            candidatesStart,
            candidatesEnd,
        )
        // The composing region owns the ghost. A tap inside it is a cursor
        // move, not an implicit commit; Tab or the white strip accepts it.
    }

    private fun refreshSuggestions() {
        if (refreshing) return
        refreshing = true
        try {
            refreshSuggestionsInner()
        } finally {
            refreshing = false
        }
    }

    private fun refreshSuggestionsInner() {
        if (!::suggestionsBar.isInitialized) return
        suggestionsBar.removeAllViews()

        if (sensitive || suggestionsDismissed) {
            dismissGhost()
            suggestionsBar.visibility = View.GONE
            suggestions = emptyList()
            return
        }

        if (mode == Mode.BN_PHONETIC && phoneticComposing) {
            // The continuation is rendered inside the field as composing text.
            suggestionsBar.visibility = View.GONE
            suggestions = emptyList()
            return
        }
        if (ghostComposing) {
            suggestionsBar.visibility = View.GONE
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

        val inline = inlineGhostFor(suggestions.firstOrNull())
        if (inline.isNotEmpty() && SystemClock.elapsedRealtime() >= suppressGhostUntil) {
            setGhost(inline)
            suggestionsBar.visibility = View.GONE
            return
        }

        if (suggestions.isEmpty()) {
            showSchemeLabel()
            return
        }

        suggestionsBar.visibility = View.VISIBLE
        val top = suggestions.first()
        suggestionsBar.setOnClickListener {
            it.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
            accept(top)
        }

        // One full-width ghost line, styled like a continuation rather than a
        // chip. Tapping the text, the hint, or the empty space accepts it.
        val ghost = TextView(this).apply {
            text = top.text
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            gravity = Gravity.CENTER_VERTICAL or Gravity.START
            setTextColor(Color.rgb(120, 126, 146))
            textSize = 16f
            setPadding(dp(14), 0, dp(8), 0)
            background = null
            isClickable = true
            contentDescription = "Suggestion ${top.text}. Tap to accept."
            setOnClickListener {
                it.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                accept(top)
            }
        }
        suggestionsBar.addView(
            ghost,
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.MATCH_PARENT, 1f),
        )

        val hint = TextView(this).apply {
            text = "tap or Tab"
            setTextColor(Color.rgb(120, 126, 146))
            textSize = 11f
            gravity = Gravity.CENTER
            setPadding(dp(6), 0, dp(6), 0)
            isClickable = true
            setOnClickListener {
                it.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                accept(top)
            }
        }
        suggestionsBar.addView(
            hint,
            LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.MATCH_PARENT,
            ),
        )

        val dismiss = TextView(this).apply {
            text = "âœ•"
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

    /** Keeps the active Bengali scheme visible when there is nothing to offer. */
    private fun showSchemeLabel() {
        if (mode != Mode.BN && mode != Mode.BN_PHONETIC) {
            suggestionsBar.visibility = View.GONE
            return
        }
        suggestionsBar.visibility = View.VISIBLE
        val label = TextView(this).apply {
            text = if (mode == Mode.BN_PHONETIC) "à¦«à§‹à¦¨à§‡à¦Ÿà¦¿à¦•" else "à¦¸à¦°à¦¾à¦¸à¦°à¦¿"
            setTextColor(Color.rgb(139, 144, 164))
            textSize = 12f
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(10), 0, 0, 0)
        }
        suggestionsBar.addView(
            label,
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.MATCH_PARENT, 1f),
        )
    }

    private fun acceptCurrentSuggestion() {
        val now = SystemClock.elapsedRealtime()
        if (now - lastAcceptAt < 350) return
        lastAcceptAt = now
        suppressGhostUntil = now + 350
        suggestionsDismissed = true
        if (mode == Mode.BN_PHONETIC && phoneticComposing) {
            if (inlineGhost.isNotEmpty()) {
                acceptInlineGhost()
            } else {
                val ic = currentInputConnection
                finishPhoneticWord()
                ic?.commitText(" ", 1)
                suggestionsDismissed = true
                refreshSuggestions()
            }
            return
        }
        if (ghostComposing) {
            acceptGhost()
            return
        }
        val top = suggestions.firstOrNull() ?: return
        accept(top)
    }

    private fun accept(suggestion: Suggestion) {
        dismissGhost()
        val ic = currentInputConnection ?: return
        if (phoneticComposing) finishPhoneticWord()
        if (suggestion.replaceChars > 0) {
            ic.deleteSurroundingText(suggestion.replaceChars, 0)
        }
        val text = capitalizeIfNeeded(suggestion.text)
        val last = text.lastOrNull()
        val needsSpace = last != null &&
            !last.isWhitespace() &&
            !".!?;:à¥¤,".contains(last)
        ic.commitText(text + if (needsSpace) " " else "", 1)
        suggestionsDismissed = true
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
            before.endsWith("à¥¤") ||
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
