//! Direction detection and conversion for text selected by the user.

use crate::LayoutMap;

fn is_persian_char(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06FF)
}

/// Cleans Persian text before it is converted to the English layout:
///
/// * Arabic yeh/kaf/alef maksura (`ي`, `ك`, `ى`) become the Persian `ی` and `ک`, which are
///   the letters the Persian layout types; text copied from other applications often uses
///   the Arabic forms and they would otherwise map to the wrong (shifted) keys.
/// * Arabic-Indic digits (`٠`–`٩`) become the Persian digits (`۰`–`۹`) of the layout.
/// * Invisible direction marks (LRM/RLM and embedding/isolate controls) are dropped.
fn normalize_persian(text: &str) -> String {
    text.chars()
        .filter(|c| !matches!(*c as u32, 0x200E | 0x200F | 0x202A..=0x202E | 0x2066..=0x2069))
        .map(|c| match c {
            '\u{064A}' | '\u{0649}' => '\u{06CC}',
            '\u{0643}' => '\u{06A9}',
            '\u{0660}'..='\u{0669}' => char::from_u32(c as u32 - 0x0660 + 0x06F0).unwrap_or(c),
            other => other,
        })
        .collect()
}

/// Converts selected text between the English and Persian keyboard layouts.
///
/// The direction is detected from the text itself: mostly Persian letters are
/// converted to the English layout, anything else to the Persian layout.
/// Characters without a mapping are kept. Returns `None` when the text has no
/// letters or conversion would not change it.
pub fn convert_selection(text: &str, en_to_fa: &LayoutMap, fa_to_en: &LayoutMap) -> Option<String> {
    let persian = text.chars().filter(|c| is_persian_char(*c)).count();
    let latin = text.chars().filter(char::is_ascii_alphabetic).count();
    if persian == 0 && latin == 0 {
        return None;
    }
    let converted = if persian > latin {
        fa_to_en.convert(&normalize_persian(text))
    } else {
        en_to_fa.convert(text)
    };
    (converted != text).then_some(converted)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn maps() -> (LayoutMap, LayoutMap) {
        let pairs = [('s', "س"), ('g', "ل"), ('h', "ا"), ('l', "م")];
        let mut en_to_fa = LayoutMap::default();
        let mut fa_to_en = LayoutMap::default();
        for (en, fa) in pairs {
            en_to_fa.insert(en, fa);
            fa_to_en.insert(fa.chars().next().unwrap(), en.to_string());
        }
        (en_to_fa, fa_to_en)
    }

    #[test]
    fn converts_english_typed_text_to_persian() {
        let (en_to_fa, fa_to_en) = maps();
        assert_eq!(convert_selection("sghl", &en_to_fa, &fa_to_en).as_deref(), Some("سلام"));
    }

    #[test]
    fn converts_persian_text_back_to_english_layout() {
        let (en_to_fa, fa_to_en) = maps();
        assert_eq!(convert_selection("سلام", &en_to_fa, &fa_to_en).as_deref(), Some("sghl"));
    }

    #[test]
    fn keeps_unmapped_characters_and_whitespace() {
        let (en_to_fa, fa_to_en) = maps();
        assert_eq!(convert_selection("sg\nhl 1", &en_to_fa, &fa_to_en).as_deref(), Some("سل\nام 1"));
    }

    #[test]
    fn arabic_variants_and_marks_are_normalized_before_converting_to_english() {
        let mut en_to_fa = LayoutMap::default();
        let mut fa_to_en = LayoutMap::default();
        for (en, fa) in [('d', "ی"), (';', "ک"), ('1', "۱")] {
            en_to_fa.insert(en, fa);
            fa_to_en.insert(fa.chars().next().unwrap(), en.to_string());
        }
        // Arabic yeh, Arabic kaf, Arabic-Indic digit one and a right-to-left mark.
        assert_eq!(
            convert_selection("\u{064A}\u{0643}\u{0661}\u{200F}", &en_to_fa, &fa_to_en).as_deref(),
            Some("d;1")
        );
    }

    #[test]
    fn returns_none_without_letters_or_changes() {
        let (en_to_fa, fa_to_en) = maps();
        assert_eq!(convert_selection("123 !?", &en_to_fa, &fa_to_en), None);
        assert_eq!(convert_selection("xyz", &en_to_fa, &fa_to_en), None);
    }
}
