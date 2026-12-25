//! The configuration tool also accepts the console's upgrade command.

use std::io::Write;
use std::path::Path;

use vtium_settings::batch::{Places, Upgrade};

/// What stands after "the upgrade to vtium" in the comment above the new
/// lines of batch.conf, where vtium's own command names its version. The
/// files come from the installed vtium, whose version this program does not
/// know, and vtium-config's own version is another number.
const INSTALLED: &str = "on this machine"; // not on screen: a comment in batch.conf

/// Use the same machine paths as the other batch commands.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    upgrade(
        &crate::places::system_batch_places(),
        &crate::places::system_shipped_record(),
    )
    .command(args.first().map(String::as_str), out, err)
}

/// The upgrade of the batch file at `places`, with its record at `record`.
fn upgrade<'a>(places: &'a Places, record: &'a Path) -> Upgrade<'a> {
    Upgrade {
        program: "vtium-config",
        version: INSTALLED,
        places,
        record,
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use vtium_settings::batch::{Places, with_added};

    /// Only root may run the command, so the test writes the comment as the
    /// command does, with the version that the command gives.
    #[test]
    fn the_comment_in_batch_conf_names_no_version() {
        let places = Places::system();
        let given = super::upgrade(&places, Path::new("/r/shipped.conf"));
        let text = with_added("", &[PathBuf::from("/r/glow.glsl")], given.version);
        assert_eq!(
            text,
            "# Added by the upgrade to vtium on this machine, which ships these files.\n/r/glow.glsl\n"
        );
    }
}
