package com.lekhok.keyboard

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

/**
 * Guards the two defects found on a real Android 9 device:
 *
 * - Bengali key labels were double-encoded (`à¦¬à¦¾à¦‚à¦²à¦¾` instead of
 *   `বাংলা`), so the labels rendered as Latin mojibake.
 * - The letter row had replaced the familiar Shift key with Tab.
 *
 * Both are source-shape regressions that a screenshot catches only by
 * accident. Reading the IME source keeps the gate deterministic.
 */
class KeyboardLayoutSourceTest {
    private val source: String = listOf(
        File("src/main/java/com/lekhok/keyboard/LekhokImeService.kt"),
        File("app/src/main/java/com/lekhok/keyboard/LekhokImeService.kt"),
    ).first { it.exists() }.readText(Charsets.UTF_8)

    @Test
    fun labelsAreNotDoubleEncoded() {
        for (marker in listOf("à¦", "à§", "â€", "âŒ", "â†", "\uFFFD")) {
            assertFalse("double-encoded text found: $marker", source.contains(marker))
        }
    }

    @Test
    fun letterRowKeepsTabAtShiftAndUsesSymbolKeys() {
        val rows = source
            .substringAfter("private fun englishRows()")
            .substringBefore("private fun bengaliRows()")
        assertTrue(
            "Tab must sit in the Shift position",
            rows.contains("KeyDef(\"Tab\", 1.4f, KeyAction.AcceptSuggestion)"),
        )
        assertTrue(
            "delete must use the cross sign",
            rows.contains("KeyDef(\"✕\", 1.5f, KeyAction.Backspace)"),
        )
        assertTrue(
            "enter must use the return sign",
            rows.contains("KeyDef(\"↵\", 1.3f, KeyAction.Enter)"),
        )
        assertFalse("no Shift key remains", rows.contains("KeyAction.Shift"))
    }

    @Test
    fun tabLongPressTogglesCapitals() {
        val keyBlock = source
            .substringAfter("private fun makeKey(")
            .substringBefore("private fun keyBackground(")
        assertTrue(keyBlock.contains("long-press for capitals"))
        assertTrue(keyBlock.contains("shift = !shift"))
    }
}
