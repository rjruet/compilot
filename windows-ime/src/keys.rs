//! US QWERTY character mapping for Windows virtual-key codes.
//!
//! A text service must decide what the typist meant by a key press without
//! trusting the active Windows layout: the user may have a Bengali layout
//! installed, or a hardware layout that differs from the one Lekhok expects.
//! The tables here are the standard US QWERTY positions, so `VK_OEM_1` is
//! always `;`/`:` and `VK_OEM_7` is always `'`/`"`.
//!
//! This module is pure: it only translates numbers and never touches Win32.

/// Pick the unshifted or shifted character of one physical key.
fn layer(shift: bool, normal: char, shifted: char) -> char {
    if shift {
        shifted
    } else {
        normal
    }
}

/// The character on a standard US QWERTY keyboard for a Windows virtual-key
/// code. `shift` selects the upper layer; CapsLock is deliberately not
/// applied here because the IME tracks it separately.
///
/// Returns `None` for keys the layout does not carry (space, arrows,
/// function keys, ...), leaving the caller free to pass them through.
pub fn us_char(vk: u16, shift: bool) -> Option<char> {
    Some(match vk {
        // Letters: the virtual-key code of `A` is 0x41 and of `Z` is 0x5A.
        0x41..=0x5A => {
            let letter = (b'a' + (vk as u8 - 0x41)) as char;
            if shift {
                letter.to_ascii_uppercase()
            } else {
                letter
            }
        }

        // Digit row. Shift carries the symbol printed above each digit.
        0x30 => layer(shift, '0', ')'),
        0x31 => layer(shift, '1', '!'),
        0x32 => layer(shift, '2', '@'),
        0x33 => layer(shift, '3', '#'),
        0x34 => layer(shift, '4', '$'),
        0x35 => layer(shift, '5', '%'),
        0x36 => layer(shift, '6', '^'),
        0x37 => layer(shift, '7', '&'),
        0x38 => layer(shift, '8', '*'),
        0x39 => layer(shift, '9', '('),

        // OEM punctuation keys.
        0xBA => layer(shift, ';', ':'),  // VK_OEM_1
        0xBB => layer(shift, '=', '+'),  // VK_OEM_PLUS
        0xBC => layer(shift, ',', '<'),  // VK_OEM_COMMA
        0xBD => layer(shift, '-', '_'),  // VK_OEM_MINUS
        0xBE => layer(shift, '.', '>'),  // VK_OEM_PERIOD
        0xBF => layer(shift, '/', '?'),  // VK_OEM_2
        0xC0 => layer(shift, '`', '~'),  // VK_OEM_3
        0xDB => layer(shift, '[', '{'),  // VK_OEM_4
        0xDC => layer(shift, '\\', '|'), // VK_OEM_5
        0xDD => layer(shift, ']', '}'),  // VK_OEM_6
        0xDE => layer(shift, '\'', '"'), // VK_OEM_7
        0xE2 => layer(shift, '\\', '|'), // VK_OEM_102

        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::us_char;

    #[test]
    fn letters_follow_the_shift_layer() {
        assert_eq!(us_char(0x41, false), Some('a'));
        assert_eq!(us_char(0x41, true), Some('A'));
        assert_eq!(us_char(0x5A, false), Some('z'));
    }

    #[test]
    fn digits_follow_the_shift_layer() {
        assert_eq!(us_char(0x31, false), Some('1'));
        assert_eq!(us_char(0x31, true), Some('!'));
        assert_eq!(us_char(0x30, true), Some(')'));
    }

    #[test]
    fn oem_punctuation_uses_the_us_positions() {
        assert_eq!(us_char(0xBE, false), Some('.'));
        assert_eq!(us_char(0xBE, true), Some('>'));
        assert_eq!(us_char(0xC0, false), Some('`'));
        assert_eq!(us_char(0xC0, true), Some('~'));
        assert_eq!(us_char(0xBA, false), Some(';'));
        assert_eq!(us_char(0xBA, true), Some(':'));
        assert_eq!(us_char(0xE2, false), Some('\\'));
        assert_eq!(us_char(0xE2, true), Some('|'));
    }

    #[test]
    fn unknown_keys_have_no_character() {
        assert_eq!(us_char(0x70, false), None); // F1
        assert_eq!(us_char(0x70, true), None);
    }
}
