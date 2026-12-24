#[cfg(target_family = "wasm")]
use gpui::PlatformKeyboardLayout;

#[cfg(target_family = "wasm")]
pub struct WebKeyboardLayout;

#[cfg(target_family = "wasm")]
impl PlatformKeyboardLayout for WebKeyboardLayout {
    fn id(&self) -> &str {
        "us"
    }

    fn name(&self) -> &str {
        "US"
    }
}

/// The key a shortcut is matched on, from the `key` and `code` of a DOM event.
///
/// `key` is what the layout types: `с` for the C key of a Russian layout, `ß`
/// or `Dead` for Option-S and Option-N on a Mac. No shortcut names those, so
/// the letter or digit printed on a US keyboard at that place stands in, as
/// the native backends do for layouts without Latin letters. A layout that
/// types ASCII keeps its own letters, so AZERTY and Dvorak are untouched,
/// except under Option, where the browser does not tell the plain letter.
#[cfg(any(target_family = "wasm", test))]
pub(crate) fn shortcut_key(key: &str, code: &str, typed_by_option: bool) -> String {
    let is_character = key.chars().count() == 1;
    let named = if typed_by_option && (is_character || key == "Dead") {
        us_letter_or_digit(code).or_else(|| us_symbol(code))
    } else if is_character && !key.is_ascii() {
        us_letter_or_digit(code)
    } else {
        None
    };
    named.unwrap_or_else(|| key.to_lowercase())
}

#[cfg(any(target_family = "wasm", test))]
fn us_letter_or_digit(code: &str) -> Option<String> {
    let name = code
        .strip_prefix("Key")
        .or_else(|| code.strip_prefix("Digit"))?;
    (name.len() == 1).then(|| name.to_ascii_lowercase())
}

#[cfg(any(target_family = "wasm", test))]
fn us_symbol(code: &str) -> Option<String> {
    let symbol = match code {
        "Backquote" => "`",
        "Minus" => "-",
        "Equal" => "=",
        "BracketLeft" => "[",
        "BracketRight" => "]",
        "Backslash" => "\\",
        "Semicolon" => ";",
        "Quote" => "'",
        "Comma" => ",",
        "Period" => ".",
        "Slash" => "/",
        _ => return None,
    };
    Some(symbol.to_string())
}

#[cfg(test)]
mod tests {
    use super::shortcut_key;

    #[test]
    fn a_layout_without_latin_letters_keeps_its_shortcuts() {
        assert_eq!(shortcut_key("с", "KeyC", false), "c");
        assert_eq!(shortcut_key("Я", "KeyZ", false), "z");
        assert_eq!(shortcut_key("é", "Digit2", false), "2");
    }

    #[test]
    fn a_latin_layout_keeps_its_own_letters() {
        // The A key of AZERTY sits where a US keyboard has Q.
        assert_eq!(shortcut_key("A", "KeyQ", false), "a");
        assert_eq!(shortcut_key("!", "Digit1", false), "!");
        // No letter there on a US keyboard: the character itself.
        assert_eq!(shortcut_key("ö", "Semicolon", false), "ö");
    }

    #[test]
    fn option_on_a_mac_does_not_hide_the_key() {
        assert_eq!(shortcut_key("ß", "KeyS", true), "s");
        assert_eq!(shortcut_key("Dead", "KeyN", true), "n");
        assert_eq!(shortcut_key("Dead", "Backquote", true), "`");
        assert_eq!(shortcut_key("@", "KeyL", true), "l");
    }

    #[test]
    fn a_dead_key_and_named_keys_stay_what_they_are() {
        assert_eq!(shortcut_key("Dead", "BracketLeft", false), "dead");
        assert_eq!(
            shortcut_key("MediaPlayPause", "KeyP", true),
            "mediaplaypause"
        );
    }
}
