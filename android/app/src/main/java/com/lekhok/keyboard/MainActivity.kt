package com.lekhok.keyboard

import android.Manifest
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.text.InputType
import android.view.Gravity
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast

/** Setup screen: enable Lekhok, pick it as the input method, and read the scope. */
class MainActivity : Activity() {

    private lateinit var status: TextView
    private lateinit var testField: EditText
    private lateinit var chooseButton: Button
    private lateinit var overlayStatus: TextView
    private lateinit var modelPackStatus: TextView
    private lateinit var modelPackList: LinearLayout

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(18), dp(24), dp(18))
            setBackgroundColor(Color.rgb(11, 13, 20))
        }

        root.addView(
            TextView(this).apply {
                text = "Lekhok  লেখক"
                textSize = 26f
                setTextColor(Color.WHITE)
                typeface = Typeface.DEFAULT_BOLD
            },
        )
        root.addView(
            TextView(this).apply {
                text = "Bilingual Bengali + English keyboard. On-device predictions, no telemetry."
                textSize = 13f
                setTextColor(Color.rgb(150, 156, 176))
                setPadding(0, dp(4), 0, dp(12))
            },
        )

        status = TextView(this).apply {
            textSize = 13f
            setTextColor(Color.rgb(240, 180, 41))
            setPadding(dp(12), dp(8), dp(12), dp(8))
            setBackgroundColor(Color.rgb(20, 23, 34))
        }
        root.addView(status, matchWidth())

        testField = EditText(this).apply {
            hint = "Tap here, then choose Lekhok from the keyboard picker."
            textSize = 14f
            setTextColor(Color.WHITE)
            setHintTextColor(Color.rgb(120, 126, 148))
            setBackgroundColor(Color.rgb(20, 23, 34))
            inputType = InputType.TYPE_CLASS_TEXT or
                InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or
                InputType.TYPE_TEXT_FLAG_MULTI_LINE
            isHorizontalScrollBarEnabled = false
            isVerticalScrollBarEnabled = false
            minLines = 1
            maxLines = 2
            setPadding(dp(12), dp(8), dp(12), dp(8))
        }
        root.addView(
            testField,
            matchWidth().apply { topMargin = dp(10) },
        )

        root.addView(
            stepText("1. Enable Lekhok in system settings."),
        )
        root.addView(
            primaryButton("Open keyboard settings") {
                openKeyboardSettings()
            },
        )

        root.addView(
            stepText("2. Choose Lekhok as the current keyboard."),
        )
        chooseButton = primaryButton("Choose input method") {
            showKeyboardPicker()
        }
        root.addView(chooseButton)
        root.addView(
            stepText("3. Switch বাংলা / EN with the key on the bottom row."),
        )

        root.addView(
            stepText("4. Optional: floating AI Assist button for use with another keyboard."),
        )
        overlayStatus = TextView(this).apply {
            textSize = 12f
            setTextColor(Color.rgb(240, 180, 41))
            setPadding(0, 0, 0, dp(6))
        }
        root.addView(overlayStatus, matchWidth())
        root.addView(
            primaryButton("Enable floating AI button") {
                enableFloatingAssist()
            },
        )
        root.addView(
            secondaryButton("Stop floating AI button") {
                stopService(Intent(this, FloatingAssistService::class.java))
                refreshOverlayStatus()
            },
        )
        root.addView(
            TextView(this).apply {
                text = "Uses Android's overlay permission. The button only opens the " +
                    "assistant; it cannot read another keyboard or other apps."
                textSize = 12f
                setTextColor(Color.rgb(150, 156, 176))
                setPadding(0, dp(6), 0, 0)
            },
        )

        root.addView(
            stepText("5. Model packs: install several, then choose the active one."),
        )
        modelPackStatus = TextView(this).apply {
            textSize = 12f
            setTextColor(Color.rgb(150, 156, 176))
            setPadding(0, 0, 0, dp(6))
        }
        root.addView(modelPackStatus, matchWidth())
        root.addView(
            primaryButton("Install model pack") {
                pickModelPack()
            },
        )
        modelPackList = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
        }
        root.addView(modelPackList, matchWidth())
        root.addView(
            TextView(this).apply {
                val runtime = if (LlamaBridge.available) {
                    "The on-device llama.cpp runtime is ready."
                } else {
                    "The runtime is not built for this ABI yet."
                }
                text = "The pack is data only and is verified locally (size, SHA-256, " +
                    "minimum RAM). $runtime The app has no INTERNET permission; build " +
                    "a pack with scripts/build-model-pack.ps1 and import it."
                textSize = 12f
                setTextColor(Color.rgb(150, 156, 176))
                setPadding(0, dp(4), 0, 0)
            },
        )
        root.addView(
            stepText("Open-source models for Bengali + English (import a pack built from the GGUF):"),
        )
        ModelCatalog.models.forEach { model ->
            root.addView(catalogView(model))
        }

        root.addView(
            TextView(this).apply {
                text = "If the picker does not open, tap the text box above and use the " +
                    "keyboard button in the navigation bar."
                textSize = 12f
                setTextColor(Color.rgb(150, 156, 176))
                setPadding(0, dp(10), 0, 0)
            },
        )

        root.addView(
            TextView(this).apply {
                text = "Privacy: password, email, URL and number fields never get " +
                    "suggestions and are never learned. Text you type stays on this phone."
                textSize = 12f
                setTextColor(Color.rgb(110, 116, 136))
                setPadding(0, dp(24), 0, 0)
            },
        )

        setContentView(ScrollView(this).apply { addView(root) })
    }

    override fun onResume() {
        super.onResume()
        updateStatus()
        refreshOverlayStatus()
        refreshModelPackStatus()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) updateStatus()
    }

    private fun updateStatus() {
        if (!::status.isInitialized) return
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        val enabled = imm.enabledInputMethodList.any { it.packageName == packageName }
        val current = Settings.Secure.getString(
            contentResolver,
            Settings.Secure.DEFAULT_INPUT_METHOD,
        ).orEmpty().startsWith("$packageName/")
        when {
            current -> {
                status.text = "Lekhok is the current keyboard. Tap the text box to try it."
                status.setTextColor(Color.rgb(61, 220, 151))
                if (::chooseButton.isInitialized) {
                    chooseButton.text = "Lekhok is active"
                }
            }
            enabled -> {
                status.text =
                    "Lekhok is enabled but not selected. Tap the text box above, then choose Lekhok."
                status.setTextColor(Color.rgb(240, 180, 41))
                if (::chooseButton.isInitialized) {
                    chooseButton.text = "Choose input method"
                }
            }
            else -> {
                status.text = "Lekhok is not enabled yet — open keyboard settings first."
                status.setTextColor(Color.rgb(240, 180, 41))
                if (::chooseButton.isInitialized) {
                    chooseButton.text = "Choose input method"
                }
            }
        }
    }

    private fun showKeyboardPicker() {
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        // Android 14 ignores the picker when the calling window has no active
        // input connection. Focus the test field first, then open the picker.
        testField.requestFocus()
        testField.setSelection(testField.text.length)
        imm.showSoftInput(testField, InputMethodManager.SHOW_IMPLICIT)
        testField.postDelayed({
            try {
                imm.showInputMethodPicker()
            } catch (_: Exception) {
                openKeyboardSettings()
            }
            testField.postDelayed({ updateStatus() }, 900)
        }, 450)
    }

    private fun openKeyboardSettings() {
        try {
            startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
        } catch (_: Exception) {
            startActivity(Intent(Settings.ACTION_SETTINGS))
        }
    }

    private fun refreshOverlayStatus() {
        if (!::overlayStatus.isInitialized) return
        overlayStatus.text = if (Settings.canDrawOverlays(this)) {
            "Overlay permission granted. The button opens the explicit AI Assist screen."
        } else {
            "Overlay permission not granted. Select text → AI Assist or Share → AI Assist still works."
        }
    }

    private fun enableFloatingAssist() {
        if (!Settings.canDrawOverlays(this)) {
            val intent = Intent(
                Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                Uri.parse("package:$packageName"),
            )
            try {
                startActivity(intent)
            } catch (_: Exception) {
                startActivity(Intent(Settings.ACTION_SETTINGS))
            }
            return
        }

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) !=
            PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 41)
        }

        val service = Intent(this, FloatingAssistService::class.java)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(service)
        } else {
            startService(service)
        }
        overlayStatus.text = "Floating AI button started."
    }

    private fun pickModelPack() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        try {
            startActivityForResult(intent, REQUEST_PICK_PACK)
        } catch (_: Exception) {
            Toast.makeText(this, "No file picker is available.", Toast.LENGTH_SHORT).show()
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQUEST_PICK_PACK || resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        if (!::modelPackStatus.isInitialized) return
        modelPackStatus.text = "Verifying model pack…"
        Thread {
            val result = ModelPackStore.install(
                this,
                uri,
                ModelPackStore.deviceRamMb(this),
            )
            runOnUiThread {
                when (result) {
                    is ModelPackCheck.Valid -> {
                        refreshModelPackStatus()
                        Toast.makeText(this, "Model pack installed.", Toast.LENGTH_SHORT).show()
                    }
                    is ModelPackCheck.Invalid -> {
                        refreshModelPackStatus()
                        modelPackStatus.text = "Model pack rejected: ${result.reason}"
                        Toast.makeText(this, "Model pack rejected.", Toast.LENGTH_SHORT).show()
                    }
                }
            }
        }.start()
    }

    private fun refreshModelPackStatus() {
        if (!::modelPackStatus.isInitialized) return
        val installed = ModelPackStore.packs(this)
        val active = ModelPackStore.active(this)
        if (installed.isEmpty()) {
            modelPackStatus.text = "No model pack installed. AI actions stay disabled."
            modelPackStatus.setTextColor(Color.rgb(150, 156, 176))
            if (::modelPackList.isInitialized) {
                modelPackList.removeAllViews()
            }
            return
        }
        val activeManifest = active?.manifest
        modelPackStatus.text = if (activeManifest == null) {
            "No active model pack. Choose one below."
        } else {
            "Active: ${activeManifest.id} ${activeManifest.version} · " +
                "${sizeText(activeManifest.bytes)} · " +
                activeManifest.languages.joinToString("/")
        }
        modelPackStatus.setTextColor(Color.rgb(61, 220, 151))
        if (!::modelPackList.isInitialized) return
        modelPackList.removeAllViews()
        for (pack in installed) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(0, dp(4), 0, dp(4))
            }
            val isActive = active?.archive?.absolutePath == pack.archive.absolutePath
            row.addView(
                TextView(this).apply {
                    text = "${pack.manifest.id} ${pack.manifest.version}\n" +
                        "${sizeText(pack.manifest.bytes)} · " +
                        "${pack.manifest.languages.joinToString("/")} · " +
                        pack.manifest.capabilities.joinToString(", ")
                            .ifEmpty { "no actions declared" }
                    textSize = 12f
                    setTextColor(Color.rgb(223, 227, 255))
                    layoutParams = LinearLayout.LayoutParams(
                        0,
                        LinearLayout.LayoutParams.WRAP_CONTENT,
                        1f,
                    )
                },
            )
            if (isActive) {
                row.addView(
                    TextView(this).apply {
                        text = "Active"
                        textSize = 12f
                        setTextColor(Color.rgb(61, 220, 151))
                        setPadding(dp(8), 0, dp(8), 0)
                    },
                )
            } else {
                row.addView(
                    smallButton("Use") {
                        ModelPackStore.select(this, pack)
                        refreshModelPackStatus()
                    },
                )
            }
            row.addView(
                smallButton("Remove") {
                    ModelPackStore.remove(this, pack)
                    refreshModelPackStatus()
                    Toast.makeText(this, "Model pack removed.", Toast.LENGTH_SHORT).show()
                },
            )
            modelPackList.addView(row)
        }
    }

    private fun sizeText(bytes: Long): String = when {
        bytes >= 1024L * 1024L -> "${bytes / (1024L * 1024L)} MB"
        bytes >= 1024L -> "${bytes / 1024L} KB"
        else -> "$bytes bytes"
    }

    private fun smallButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 11f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(32, 37, 54))
            minWidth = 0
            setPadding(dp(8), 0, dp(8), 0)
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                dp(36),
            ).apply { marginStart = dp(4) }
            setOnClickListener { onClick() }
        }

    private fun catalogView(model: CatalogModel): TextView =
        TextView(this).apply {
            text = "${model.name} · ${model.parameters} · ${model.license}\n" +
                "${model.languages.joinToString(" / ")} · ~${model.quantizedMb} MB · " +
                "min RAM ${model.minRamMb} MB\n${model.notes}"
            textSize = 12f
            setTextColor(Color.rgb(190, 196, 216))
            setPadding(0, dp(6), 0, dp(6))
        }

    private companion object {
        const val REQUEST_PICK_PACK = 42
    }

    private fun stepText(text: String): TextView =
        TextView(this).apply {
            this.text = text
            textSize = 13.5f
            setTextColor(Color.rgb(223, 227, 255))
            setPadding(0, dp(12), 0, dp(6))
        }

    private fun primaryButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 13.5f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(99, 102, 241))
            setOnClickListener { onClick() }
            minHeight = dp(46)
            layoutParams = matchWidth().apply { topMargin = dp(5) }
        }

    private fun secondaryButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 13.5f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(32, 37, 54))
            setOnClickListener { onClick() }
            minHeight = dp(46)
            layoutParams = matchWidth().apply { topMargin = dp(5) }
        }

    private fun matchWidth(): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        )

    private fun dp(value: Int): Int =
        (value * resources.displayMetrics.density).toInt()
}
