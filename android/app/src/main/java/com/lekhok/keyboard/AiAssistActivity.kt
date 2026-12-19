package com.lekhok.keyboard

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.text.InputType
import android.util.Log
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Explicit assistant entry point.
 *
 * Text arrives only from the user's selection or share. The activity never
 * reads another keyboard, another app, or the clipboard without an explicit
 * tap. Model actions stay disabled until a verified on-device model pack is
 * installed; Copy and ACTION_PROCESS_TEXT replacement already work.
 */
class AiAssistActivity : Activity() {

    private lateinit var input: EditText
    private lateinit var status: TextView
    private lateinit var sourceLabel: TextView
    private lateinit var modelNote: TextView
    private lateinit var replaceButton: Button
    private lateinit var copyButton: Button

    private var request: AssistRequest? = null
    private val generating = AtomicBoolean(false)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        request = AssistIntentParser.parse(
            action = intent?.action,
            processText = intent?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT),
            sharedText = intent?.getCharSequenceExtra(Intent.EXTRA_TEXT),
        )

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(16), dp(20), dp(20))
            setBackgroundColor(Color.rgb(11, 13, 20))
        }

        root.addView(
            TextView(this).apply {
                text = getString(R.string.assist_title)
                textSize = 24f
                setTextColor(Color.WHITE)
                typeface = Typeface.DEFAULT_BOLD
            },
        )

        sourceLabel = TextView(this).apply {
            textSize = 12f
            setTextColor(Color.rgb(150, 156, 176))
            setPadding(0, dp(4), 0, dp(10))
            text = when (request?.source) {
                AssistSource.PROCESS_TEXT -> "From selected text. Replace returns the result to the editor."
                AssistSource.SHARE -> "From a shared message. Copy the result into the reply field."
                null -> "Open AI Assist from Select text → AI Assist or Share → AI Assist."
            }
        }
        root.addView(sourceLabel, matchWidth())

        input = EditText(this).apply {
            hint = "Selected text, shared message, or pasted draft"
            textSize = 15f
            setTextColor(Color.WHITE)
            setHintTextColor(Color.rgb(120, 126, 148))
            setBackgroundColor(Color.rgb(20, 23, 34))
            inputType = InputType.TYPE_CLASS_TEXT or
                InputType.TYPE_TEXT_FLAG_MULTI_LINE or
                InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
            minLines = 5
            maxLines = 10
            setPadding(dp(12), dp(10), dp(12), dp(10))
            setText(request?.text.orEmpty())
            setSelection(text.length)
        }
        root.addView(input, matchWidth().apply { topMargin = dp(4) })

        val actionRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(12), 0, dp(4))
        }
        listOf(
            "Reply" to "reply",
            "Rewrite" to "rewrite",
            "Shorten" to "shorten",
            "Expand" to "expand",
            "Formal" to "formal",
            "Friendly" to "friendly",
        ).forEach { (label, action) ->
            actionRow.addView(actionButton(label) { runModelAction(action) })
        }
        root.addView(
            HorizontalScrollView(this).apply {
                isHorizontalScrollBarEnabled = false
                addView(actionRow)
            },
            matchWidth(),
        )

        modelNote = TextView(this).apply {
            textSize = 12f
            setTextColor(Color.rgb(240, 180, 41))
            setPadding(0, dp(8), 0, dp(4))
        }
        root.addView(modelNote, matchWidth())

        status = TextView(this).apply {
            textSize = 12f
            setTextColor(Color.rgb(150, 156, 176))
            setPadding(0, dp(8), 0, dp(8))
            text = if (request == null) "No text was provided." else "Ready."
        }
        root.addView(status, matchWidth())

        val bottomRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(8), 0, 0)
        }
        bottomRow.addView(
            secondaryButton("Paste") { pasteFromClipboard() },
            LinearLayout.LayoutParams(0, dp(46), 1f).apply { marginEnd = dp(8) },
        )
        copyButton = secondaryButton("Copy") { copyResult() }
        bottomRow.addView(
            copyButton,
            LinearLayout.LayoutParams(0, dp(46), 1f).apply { marginEnd = dp(8) },
        )
        replaceButton = primaryButton("Replace") { replaceResult() }
        replaceButton.visibility = if (request?.canReplace == true) View.VISIBLE else View.GONE
        bottomRow.addView(
            replaceButton,
            LinearLayout.LayoutParams(0, dp(46), 1f),
        )
        root.addView(bottomRow, matchWidth())

        root.addView(
            TextView(this).apply {
                text = getString(R.string.assist_privacy)
                textSize = 11f
                setTextColor(Color.rgb(110, 116, 136))
                setPadding(0, dp(18), 0, 0)
            },
            matchWidth(),
        )

        setContentView(ScrollView(this).apply { addView(root) })
        refreshModelNote()
    }

    override fun onResume() {
        super.onResume()
        refreshModelNote()
    }

    private fun refreshModelNote() {
        if (!::modelNote.isInitialized) return
        val pack = ModelPackStore.active(this)
        modelNote.text = if (pack == null) {
            getString(R.string.assist_model_missing)
        } else {
            val runtime = if (LlamaBridge.available) {
                "Runtime ready."
            } else {
                "Runtime not built for this ABI (${LlamaBridge.error})."
            }
            "Active model pack: ${pack.manifest.id} ${pack.manifest.version}. $runtime"
        }
    }

    private fun runModelAction(action: String) {
        if (!generating.compareAndSet(false, true)) {
            status.text = "A generation is already running."
            return
        }
        val pack = ModelPackStore.active(this)
        if (pack == null) {
            generating.set(false)
            showModelMissing(action)
            return
        }
        if (!LlamaBridge.available) {
            generating.set(false)
            status.text = "The on-device runtime is not built for this ABI: " +
                (LlamaBridge.error ?: "unknown load error")
            return
        }
        val text = input.text?.toString()?.trim().orEmpty()
        if (text.isEmpty()) {
            generating.set(false)
            status.text = "Enter or select text first."
            return
        }
        if (pack.manifest.capabilities.isNotEmpty() &&
            action !in pack.manifest.capabilities
        ) {
            generating.set(false)
            status.text = "This model pack does not declare the \"$action\" action."
            return
        }

        status.text = "Generating with ${pack.manifest.id}…"
        val catalog = runCatching { ModelCatalog.load(this) }.getOrNull()
        val promptFormat = ModelCatalog.formatFor(pack.manifest.id, pack.manifest.promptFormat)
        Thread {
            if (catalog == null || promptFormat == null) {
                finishGeneration("The shared local model catalog is unavailable.")
                return@Thread
            }
            val model = ModelPackStore.ensureModelFile(this, pack)
            if (model == null) {
                finishGeneration("Could not extract the model from the pack.")
                return@Thread
            }
            val handle = LlamaBridge.load(model, contextSize = 2048, threads = 4)
            if (handle == 0L) {
                finishGeneration("Model failed to load. Nothing was changed.")
                return@Thread
            }
            val started = System.currentTimeMillis()
            val raw = try {
                LlamaBridge.generate(
                    handle,
                    PromptBuilder.prompt(action, text, catalog.systemPrompt, promptFormat),
                    96,
                )
            } finally {
                LlamaBridge.free(handle)
            }
            val elapsed = System.currentTimeMillis() - started
            val clean = PromptBuilder.clean(raw, promptFormat)
            Log.i("LekhokLlama", "action=$action ms=$elapsed chars=${clean.length}")
            runOnUiThread {
                generating.set(false)
                if (clean.isBlank()) {
                    status.text = "Generation produced no text in $elapsed ms. " +
                        "Nothing was changed."
                } else {
                    input.setText(clean)
                    input.setSelection(clean.length)
                    status.text = "Generated with ${pack.manifest.id} in $elapsed ms. " +
                        "Review, then Copy or Replace."
                }
            }
        }.start()
    }

    private fun finishGeneration(message: String) {
        runOnUiThread {
            generating.set(false)
            status.text = message
        }
    }

    private fun showModelMissing(action: String) {
        status.text = "Action \"$action\" needs a verified on-device model pack. " +
            "Nothing was sent or saved."
        Toast.makeText(this, "Model pack not installed", Toast.LENGTH_SHORT).show()
    }

    private fun pasteFromClipboard() {
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        val clip = clipboard.primaryClip
        val text = if (clip != null && clip.itemCount > 0) {
            clip.getItemAt(0).coerceToText(this)?.toString().orEmpty()
        } else {
            ""
        }
        if (text.isBlank()) {
            status.text = "Clipboard is empty."
            return
        }
        input.setText(text)
        input.setSelection(input.text.length)
        status.text = "Pasted from the clipboard. Used only for this request."
    }

    private fun copyResult() {
        val text = input.text?.toString().orEmpty()
        if (text.isBlank()) {
            status.text = "Nothing to copy."
            return
        }
        val clipboard = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        clipboard.setPrimaryClip(ClipData.newPlainText("Lekhok AI Assist", text))
        status.text = "Copied. Nothing was sent to a server."
        Toast.makeText(this, "Copied", Toast.LENGTH_SHORT).show()
    }

    private fun replaceResult() {
        if (request?.canReplace != true) {
            status.text = "Replace is available only for selected text. Use Copy for shared text."
            return
        }
        val text = input.text?.toString().orEmpty()
        if (text.isBlank()) {
            status.text = "Nothing to replace with."
            return
        }
        setResult(
            RESULT_OK,
            Intent().putExtra(Intent.EXTRA_PROCESS_TEXT, text),
        )
        finish()
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        setResult(RESULT_CANCELED)
        super.onBackPressed()
    }

    private fun actionButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 12f
            isAllCaps = false
            setTextColor(Color.WHITE)
            background = rounded(Color.rgb(32, 37, 54), dp(18).toFloat())
            setPadding(dp(14), 0, dp(14), 0)
            minHeight = dp(38)
            setOnClickListener { onClick() }
        }.also {
            val params = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                dp(38),
            )
            params.marginEnd = dp(8)
            it.layoutParams = params
        }

    private fun primaryButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 13f
            isAllCaps = false
            setTextColor(Color.rgb(11, 13, 20))
            background = rounded(Color.rgb(61, 220, 151), dp(12).toFloat())
            setOnClickListener { onClick() }
        }

    private fun secondaryButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 13f
            isAllCaps = false
            setTextColor(Color.WHITE)
            background = rounded(Color.rgb(32, 37, 54), dp(12).toFloat())
            setOnClickListener { onClick() }
        }

    private fun rounded(color: Int, radius: Float): GradientDrawable =
        GradientDrawable().apply {
            setColor(color)
            cornerRadius = radius
        }

    private fun matchWidth(): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        )

    private fun dp(value: Int): Int =
        (value * resources.displayMetrics.density).toInt()
}
