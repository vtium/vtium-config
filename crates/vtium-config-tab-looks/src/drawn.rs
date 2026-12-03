//! What the Looks tab's picture draws the sample screen with, beside the
//! font set and the size: the colors of the color scheme and the vtlook
//! it is drawn through, each the look's own, else vtium.conf's top
//! level's, as the console draws the look. A font set is drawn with the
//! top level's. The colors come from the scheme as the document holds
//! it, so a scheme the document adds or edits shows before Save.
//!
//! References:
//! - ADR-1403 D11, "The tabs' layouts", the Looks bullet's note of 2026-12-02: the preview is a picture drawn with the look, its font set, size and colors, on the look's own background.
//! - ADR-1205 D10: a look picks its own color scheme, a built-in one or an active scheme file.
//! - ADR-1304 D5: the look's vtlook wins, then the top level's, then the built-in one, which `vtlook = default` names.

use vtium_config_core::preview::{Applied, SchemeColors};
use vtium_config_core::ui::Shared;

use crate::list::Look;
use crate::{card, schemes};

/// The colors of the scheme that `look` names, else vtium.conf's.
/// A scheme vtium would not draw, as one that does not read, is not
/// active or goes at the next save, gives way to vtium's default
/// colors, as the console draws them in its place; so does `custom`,
/// whose colors are vtium.conf's `palette-*` keys, which vtium-config
/// does not draw.
pub fn colors(shared: &Shared, look: Option<&Look>) -> SchemeColors {
    let name = look
        .and_then(|l| l.palette.clone())
        .or_else(|| card::top(shared, "palette"));
    let palette = name
        .and_then(|n| schemes::by_name(shared, &n).filter(|_| !schemes::removed(shared, &n)))
        .filter(|s| schemes::active(shared, s))
        .and_then(|s| schemes::colors(shared, &s))
        .and_then(Result::ok)
        .unwrap_or_default();
    SchemeColors::of(&palette)
}

/// The vtlook that `look` names, else vtium.conf's, as the picture
/// applies it: No filter where neither names one, or where the one named
/// is not found.
pub fn effect<'a>(shared: &'a Shared, look: Option<&Look>) -> Applied<'a> {
    let name = look
        .and_then(|l| l.vtlook.clone())
        .or_else(|| vtium_settings::setting(shared.document().text(), "vtlook"))
        .filter(|n| !n.is_empty());
    name.and_then(|n| shared.found.effects.vtlook(&n))
        .map_or(Applied::Nothing, Applied::Vtlook)
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use vtium_term::Palette;

    /// A look that names a built-in scheme is drawn in its colors, and a
    /// look that names none in vtium.conf's; a scheme vtium does not have
    /// gives way to the default colors.
    #[test]
    fn a_look_is_drawn_in_its_scheme_s_colors_else_vtium_conf_s() {
        let shared = vtium_config_core::fixture::padnoir::shared();
        let look = |palette: Option<&str>| Look {
            name: "l".to_owned(),
            font_set: None,
            size: None,
            palette: palette.map(str::to_owned),
            vtlook: None,
            pointer: None,
        };
        let named = |n: &str| SchemeColors::of(&Palette::named(n).expect("a built-in scheme"));
        assert_eq!(colors(&shared, Some(&look(Some("vga")))), named("vga"));
        assert_eq!(
            colors(&shared, Some(&look(Some("solarized")))),
            named("solarized")
        );
        assert_eq!(colors(&shared, Some(&look(None))), colors(&shared, None));
        assert_eq!(
            colors(&shared, Some(&look(Some("no-such")))),
            SchemeColors::of(&Palette::default())
        );
    }
}
