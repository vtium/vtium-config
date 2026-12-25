//! The configuration tool also accepts the console's upgrade command.

use std::io::Write;

use vtium_settings::batch::Upgrade;

/// Use the same machine paths as the other batch commands.
pub fn command(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    Upgrade {
        program: "vtium-config",
        version: env!("CARGO_PKG_VERSION"),
        places: &crate::places::system_batch_places(),
        record: &crate::places::system_shipped_record(),
    }
    .command(args.first().map(String::as_str), out, err)
}
