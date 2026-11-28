//! A top-level key set back to the value it had when the configuration
//! was loaded, the installed file. The line editor writes a value where it
//! can and comments a line out to unset a key, so a key set and set back
//! can leave a line the loaded file did not have, such as
//! `#glyph-source=auto`. The values then agree, and Changed settings no
//! longer lists the key, but the text differs, so the count not saved
//! would still count it. Here the key's lines go back to the loaded
//! file's, and the count follows the values.
//!
//! References:
//! - Decision 152 of 2026-11-28: Changed settings compares each key's
//!   value with the configuration as it was loaded, and a key set back to
//!   its loaded value is no longer a change.
//! - ADR-1403 D11, "One flow for every change": the count not saved is
//!   Save's count, against what is installed now.

use crate::commands::{conf_key, value_text};
use crate::document::conf::ConfEdit;
use crate::versions::diff::regions;

/// `text`, the document's vtium.conf after `edits`, with the lines of each
/// top-level key the edits set back to its value in `loaded` as `loaded`
/// has them. A key whose value differs from its loaded value, and a key
/// whose lines meet another change, keep `text`'s lines.
pub fn restore(text: String, edits: &[ConfEdit], loaded: Option<&str>) -> String {
    edits.iter().fold(text, |text, edit| {
        let ConfEdit::Top { key, .. } = edit else {
            return text;
        };
        let Ok(found) = conf_key(key) else {
            return text;
        };
        if value_text(found, Some(&text)).0 != value_text(found, loaded).0 {
            return text;
        }
        as_loaded(&text, loaded.unwrap_or_default(), key)
    })
}

/// `text` with each place where it differs from `loaded` only in lines of
/// the top level that set `key`, or comment such a line out, made as
/// `loaded` has it.
fn as_loaded(text: &str, loaded: &str, key: &str) -> String {
    let old: Vec<&str> = loaded.split_inclusive('\n').collect();
    let new: Vec<&str> = text.split_inclusive('\n').collect();
    let old_top = vtium_settings::split(loaded.as_bytes()).top_lines().count();
    let new_top = vtium_settings::split(text.as_bytes()).top_lines().count();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for region in regions(&old, &new) {
        out.extend(
            new.get(at..region.new.start)
                .unwrap_or_default()
                .iter()
                .copied(),
        );
        let olds = old.get(region.old.clone()).unwrap_or_default();
        let news = new.get(region.new.clone()).unwrap_or_default();
        let keys = region.old.end <= old_top
            && region.new.end <= new_top
            && olds.iter().chain(news).all(|line| names(line, key));
        out.extend(if keys { olds } else { news }.iter().copied());
        at = region.new.end;
    }
    out.extend(new.get(at..).unwrap_or_default().iter().copied());
    out
}

/// Whether `line` sets `key`, turns its switch off with `no-KEY`, or is
/// such a line commented out.
fn names(line: &str, key: &str) -> bool {
    let line = line.trim_start_matches(['#', ' ', '\t']);
    let rest = line
        .strip_prefix(key)
        .or_else(|| line.strip_prefix("no-")?.strip_prefix(key));
    rest.is_some_and(|rest| {
        let rest = rest.trim_end_matches(['\n', '\r']);
        rest.is_empty() || rest.starts_with(['=', ' ', '\t'])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(key: &'static str, value: Option<&str>) -> Vec<ConfEdit> {
        vec![ConfEdit::Top {
            key,
            value: value.map(str::to_owned),
        }]
    }

    #[test]
    fn a_key_the_loaded_file_left_out_and_unset_again_leaves_no_line() {
        let loaded = "font-size=12\n[look a]\nfont-name = x\n";
        let text = "font-size=12\n#glyph-source=auto\n[look a]\nfont-name = x\n";
        assert_eq!(
            restore(text.to_owned(), &top("glyph-source", None), Some(loaded)),
            loaded
        );
    }

    #[test]
    fn a_key_set_back_gets_the_loaded_line_and_other_changes_stay() {
        let loaded = "# sizes\nfont-size = 12\n# the notices\nosd = full\n";
        let text = "# sizes\nfont-size=12\n# the notices\nosd = quiet\n";
        assert_eq!(
            restore(text.to_owned(), &top("font-size", Some("12")), Some(loaded)),
            "# sizes\nfont-size = 12\n# the notices\nosd = quiet\n"
        );
    }

    #[test]
    fn a_key_whose_value_differs_keeps_its_line() {
        let loaded = "font-size = 12\n";
        let text = "font-size = 13\n";
        assert_eq!(
            restore(text.to_owned(), &top("font-size", Some("13")), Some(loaded)),
            text
        );
    }

    #[test]
    fn only_the_key_s_own_lines_go_back() {
        assert!(names("#glyph-source=auto\n", "glyph-source"));
        assert!(names("no-allow-font-ops\n", "allow-font-ops"));
        assert!(names("# font-size = 12\n", "font-size"));
        assert!(!names("font-size-step = 2\n", "font-size"));
        assert!(!names("# the sizes\n", "font-size"));
    }
}
