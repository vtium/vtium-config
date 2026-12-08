//! The package that installs each font of vtium's catalog, so that a
//! screen that says a font set's font is missing can name the package
//! that puts it on this machine, as in "Install the package
//! ttf-jetbrains-mono."
//!
//! The table is a copy of the `source` and `package` columns of
//! `tools/fonts/packages.tsv`, the table that `make install-fonts` writes
//! the vtium-fonts package's list from, one row for each font. The copy is
//! generated in the private module `table` and compiled in, so vtium-config reads
//! no file for it. The test `the_table_matches_packages_tsv` fails when
//! the copy differs from the tool's table, and `VTIUM_CONFIG_BLESS=1 cargo
//! test -p vtium-config-core packages` writes the copy again. The packages
//! are Arch Linux's, as the tool's table names them.
//!
//! References:
//! - ADR-1204 D9: the vtium-fonts package and the fonts of its catalog.
//! - ADR-1403 D11, "Problems and their fixes": a missing font says what to
//!   do, and names its package where vtium knows it.

mod table;
pub mod words;

/// The package that installs the font `font`, named as a font set's
/// `source=` line names it, such as `font:JetBrains Mono`, or by its name
/// or path alone, as the check's words name it, such as `JetBrains Mono`.
/// `None` for a font the catalog does not name.
pub fn of(font: &str) -> Option<&'static str> {
    table::PACKAGES
        .iter()
        .find(|(source, _)| {
            *source == font || source.split_once(':').is_some_and(|(_, name)| name == font)
        })
        .map(|(_, package)| *package)
}

/// The advice on a font that a font set names and that this machine
/// lacks, in one or two sentences: to make the font files available, and
/// the package that installs them where the catalog names the font.
pub fn advice(font: &str) -> String {
    match of(font) {
        Some(package) => format!("{} {}", words::MAKE_AVAILABLE, words::install(package)),
        None => words::MAKE_AVAILABLE.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tool's table, relative to this crate.
    const TSV: &str = "../../tools/fonts/packages.tsv";

    /// The generated copy, relative to this crate.
    const TABLE: &str = "src/packages/table.rs";

    /// The generated copy of the `source` and `package` columns of `tsv`,
    /// each font once, in the table's order.
    fn generate(tsv: &str) -> String {
        let mut rows: Vec<(&str, &str)> = Vec::new();
        for line in tsv.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            let mut cols = line.split('\t');
            let (Some(source), Some(package)) = (cols.next(), cols.next()) else {
                continue;
            };
            if !rows.iter().any(|(s, _)| *s == source) {
                rows.push((source, package));
            }
        }
        let mut out = String::from(
            "//! Generated from `tools/fonts/packages.tsv` by the test\n\
             //! `the_table_matches_packages_tsv` in `src/packages/mod.rs`. Do not edit\n\
             //! it by hand.\n\n\
             /// Each font of the catalog, as a font set names it, and the package that\n\
             /// installs it.\n\
             #[rustfmt::skip]\n\
             pub(super) static PACKAGES: &[(&str, &str)] = &[\n",
        );
        for (source, package) in rows {
            out.push_str(&format!("    ({source:?}, {package:?}),\n"));
        }
        out.push_str("];\n");
        out
    }

    #[test]
    #[expect(clippy::expect_used, reason = "a test fails by panicking")]
    fn the_table_matches_packages_tsv() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let tsv = std::fs::read_to_string(root.join(TSV)).expect("the tool's table");
        let want = generate(&tsv);
        if std::env::var_os("VTIUM_CONFIG_BLESS").is_some() {
            std::fs::write(root.join(TABLE), &want).expect("the copy");
            return;
        }
        let have = std::fs::read_to_string(root.join(TABLE)).expect("the copy");
        assert!(
            have == want,
            "{TABLE} differs from {TSV}; rerun with VTIUM_CONFIG_BLESS=1 cargo test -p vtium-config-core packages to write it again"
        );
    }

    #[test]
    fn a_font_names_its_package_by_its_source_or_its_name_alone() {
        assert_eq!(of("font:JetBrains Mono"), Some("ttf-jetbrains-mono"));
        assert_eq!(of("JetBrains Mono"), Some("ttf-jetbrains-mono"));
        assert_eq!(of("kbd:ter-i32b"), Some("terminus-font"));
        assert_eq!(
            of("/usr/share/fonts/vtium/unscii-8.bdf"),
            Some("vtium-fonts")
        );
        assert_eq!(of("font:Nothing Like It"), None);
        assert_eq!(of("JetBrains"), None);
    }

    // The set dec-vt420 names the VT420 font, which no vtium package
    // carries: a package of its own installs both faces, and the advice on
    // the missing font names that package.
    //
    // References:
    // - ADR-1500 D8: the VT420 font is packaged apart from vtium.
    #[test]
    fn the_vt420_font_names_its_package_of_its_own() {
        assert_eq!(of("font:VT420"), Some("ttf-vt420"));
        assert_eq!(of("VT420"), Some("ttf-vt420"));
        assert_eq!(
            advice("VT420"),
            format!("{} {}", words::MAKE_AVAILABLE, words::install("ttf-vt420"))
        );
    }

    #[test]
    fn the_advice_names_the_package_where_the_catalog_names_the_font() {
        assert_eq!(
            advice("font:JetBrains Mono"),
            format!(
                "{} {}",
                words::MAKE_AVAILABLE,
                words::install("ttf-jetbrains-mono")
            )
        );
        assert_eq!(advice("font:Nothing Like It"), words::MAKE_AVAILABLE);
    }
}
