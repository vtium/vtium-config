//! The keys whose value vtium cannot take, as `vtium check-config` found
//! them in the open configuration: the row of such a key shows the mark
//! `problem`, the foot says the check's words while the key is
//! highlighted, and `[f] Fix` plays the key's fix from vtium-config-core's
//! fixes table.
//!
//! The check names a key's bad value on the line of vtium.conf that sets
//! it. The tab shows the top-level keys, so a line inside a section, such
//! as a look's own `font-size`, marks no row here.
//!
//! References:
//! - ADR-1403 D11, "Problems and their fixes": a setting's row that shows
//!   a problem offers `[f] Fix`.

use vtium_config_core::fixes::{Fix, Kind};
use vtium_config_core::ui::Shared;

/// A top-level key whose value vtium cannot take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The key's name.
    pub key: String,
    /// The problem, in the check's words.
    pub text: String,
}

impl Problem {
    /// The problem's fix, which goes to the key.
    pub fn fix(&self) -> Fix {
        Fix::with(Kind::BadSetting, &self.key)
    }
}

/// Every top-level key whose value the check, run on the configuration as
/// it stands, says vtium cannot take. None until the check has judged the
/// configuration as it stands.
pub fn of(shared: &Shared) -> Vec<Problem> {
    let text = shared.document().text();
    shared
        .findings()
        .unwrap_or_default()
        .into_iter()
        .filter(|f| f.file.is_none() && f.line.is_some_and(|n| top_level(text, n)))
        .filter_map(|f| {
            let Fix {
                kind: Kind::BadSetting,
                item: Some(key),
            } = Fix::of_finding(&f)
            else {
                return None;
            };
            Some(Problem { key, text: f.text })
        })
        .collect()
}

/// The problem of the key named `key` among `problems`.
pub fn find<'a>(problems: &'a [Problem], key: &str) -> Option<&'a Problem> {
    problems.iter().find(|p| p.key == key)
}

/// Whether the line numbered `line` of `text`, from 1, lies before the
/// first section's heading, among the top-level keys.
fn top_level(text: &str, line: usize) -> bool {
    line > 0
        && !text
            .lines()
            .take(line)
            .any(|l| l.trim_start().starts_with('['))
}

#[cfg(test)]
mod tests {
    use super::top_level;

    #[test]
    fn a_line_before_the_first_section_is_top_level_and_one_after_it_is_not() {
        let text = "font-size = huge\n\n[look big]\nfont-size = huge\n";
        assert!(top_level(text, 1));
        assert!(top_level(text, 2));
        assert!(!top_level(text, 3));
        assert!(!top_level(text, 4));
        assert!(!top_level(text, 0));
    }
}
