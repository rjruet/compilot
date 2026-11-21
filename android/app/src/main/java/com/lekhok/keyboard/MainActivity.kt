package com.lekhok.keyboard

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

/** Setup screen: enable Lekhok, pick it as the input method, and read the scope. */
class MainActivity : Activity() {

    private lateinit var status: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(26), dp(34), dp(26), dp(30))
            setBackgroundColor(Color.rgb(11, 13, 20))
        }

        root.addView(
            TextView(this).apply {
                text = "Lekhok  লেখক"
                textSize = 30f
                setTextColor(Color.WHITE)
                typeface = Typeface.DEFAULT_BOLD
            },
        )
        root.addView(
            TextView(this).apply {
                text = "Bilingual Bengali + English keyboard. On-device predictions, no telemetry."
                textSize = 14f
                setTextColor(Color.rgb(150, 156, 176))
                setPadding(0, dp(6), 0, dp(22))
            },
        )

        status = TextView(this).apply {
            textSize = 13f
            setTextColor(Color.rgb(240, 180, 41))
            setPadding(dp(14), dp(12), dp(14), dp(12))
            setBackgroundColor(Color.rgb(20, 23, 34))
        }
        root.addView(status, matchWidth())

        root.addView(
            stepText("1. Enable Lekhok in system settings."),
        )
        root.addView(
            primaryButton("Open keyboard settings") {
                startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS))
            },
        )

        root.addView(
            stepText("2. Choose Lekhok as the current keyboard."),
        )
        root.addView(
            primaryButton("Choose input method") {
                val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
                imm.showInputMethodPicker()
            },
        )

        root.addView(
            stepText("3. Switch বাংলা / EN with the key on the bottom row."),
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
        val imm = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        val enabled = imm.enabledInputMethodList.any { it.packageName == packageName }
        status.text = if (enabled) {
            "Lekhok is enabled. Choose it as the current keyboard."
        } else {
            "Lekhok is not enabled yet — open keyboard settings first."
        }
        status.setTextColor(
            if (enabled) Color.rgb(61, 220, 151) else Color.rgb(240, 180, 41),
        )
    }

    private fun stepText(text: String): TextView =
        TextView(this).apply {
            this.text = text
            textSize = 14f
            setTextColor(Color.rgb(223, 227, 255))
            setPadding(0, dp(20), 0, dp(8))
        }

    private fun primaryButton(label: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 14f
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.rgb(99, 102, 241))
            setOnClickListener { onClick() }
            layoutParams = matchWidth().apply { topMargin = dp(8) }
        }

    private fun matchWidth(): LinearLayout.LayoutParams =
        LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        )

    private fun dp(value: Int): Int =
        (value * resources.displayMetrics.density).toInt()
}
