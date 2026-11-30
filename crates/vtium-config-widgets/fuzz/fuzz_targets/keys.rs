//! Any bytes as what the terminal sends, read by the rebuilt TUI's key
//! decoder in the reads the input picks.
//!
//! The terminal's bytes are untrusted, so the decoder must never panic,
//! whatever the reads cut and whether a reply is awaited. The first byte
//! picks the reads: each later byte whose low bit the first byte's bits
//! mark ends a read, and the read's last byte says whether a reply is
//! awaited. Every key the decoder gives writes its action bar form. Bytes
//! that hold no ESC mean the same however the reads cut them, so for those
//! the events of one read equal the events of one read per byte.
//!
//! References:
//! - ADR-1206 D2: the decoder tells the Esc key from Alt and a key and
//!   from the start of a reply, and treats the terminal's bytes as
//!   untrusted.
#![no_main]

use libfuzzer_sys::fuzz_target;
use vtium_config_widgets::keys::{Decoder, Event};

/// Every event in `bytes`, read in the reads `cut` picks.
fn read(bytes: &[u8], cut: u8) -> Vec<Event> {
    let mut decoder = Decoder::new();
    let mut events = Vec::new();
    let mut start = 0;
    for (i, b) in bytes.iter().enumerate() {
        let ends = i + 1 == bytes.len() || (b & 1 == 1 && cut & (1 << (i % 8)) != 0);
        if ends {
            decoder.push(&bytes[start..=i]);
            let awaiting = b & 2 == 2;
            events.extend(std::iter::from_fn(|| decoder.next(awaiting)));
            start = i + 1;
        }
    }
    events.extend(std::iter::from_fn(|| decoder.next(false)));
    events
}

fuzz_target!(|data: &[u8]| {
    let Some((&cut, bytes)) = data.split_first() else {
        return;
    };
    for event in read(bytes, cut) {
        if let Event::Key(key) = event {
            let _ = key.bar_form();
        }
    }
    if !bytes.contains(&0x1b) {
        let whole = Decoder::new().feed(bytes);
        let mut decoder = Decoder::new();
        let mut each = Vec::new();
        for b in bytes {
            each.extend(decoder.feed(std::slice::from_ref(b)));
        }
        assert_eq!(whole, each, "{bytes:?}");
    }
});
