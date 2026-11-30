//! Who may own a draft that `apply` reads: root, and the user a
//! privileged tool ran `apply` for, and each file of the draft read only
//! when one of them owns it, never through a link.
//!
//! References:
//! - ADR-1201 D5: `apply` as the privileged step that reads a directory the user owns.

use std::fs::File;
use std::io::Read;
use std::os::fd::OwnedFd;

use rustix::fs::{FileType, Mode, OFlags};

use super::words;

/// The owners a draft and its files may have: root, and the user `sudo`
/// ran `apply` for, by `SUDO_UID`, when `apply` runs as root; root and the
/// user `apply` runs as otherwise.
pub fn trusted_owners(euid: u32, sudo_uid: Option<u32>) -> Vec<u32> {
    match (euid, sudo_uid) {
        (0, Some(uid)) if uid != 0 => vec![0, uid],
        (0, _) => vec![0],
        (uid, _) => vec![0, uid],
    }
}

/// The variables the privileged tools set for the user they ran a
/// command for: sudo's, pkexec's and doas's.
const INVOKING_VARS: [&str; 3] = ["SUDO_UID", "PKEXEC_UID", "DOAS_USER"];

/// The user a privileged tool ran `apply` for: `SUDO_UID`, which sudo
/// sets, `PKEXEC_UID`, which pkexec sets, or `DOAS_USER`, the name doas
/// sets, resolved to its uid by `uid_of`. `var` reads the environment.
/// Each is only as trustworthy as the tool that sets it. Each tool sets
/// its own variable alone, so when more than one is set, one was kept
/// from the user's environment or forged, as doas's `keepenv` keeps a
/// `SUDO_UID` the user set, and the reason is returned.
pub fn invoking_user(
    var: impl Fn(&str) -> Option<String>,
    uid_of: impl Fn(&str) -> Option<u32>,
) -> Result<Option<u32>, String> {
    let set: Vec<(&str, String)> = INVOKING_VARS
        .iter()
        .filter_map(|&name| var(name).map(|value| (name, value)))
        .collect();
    match set.as_slice() {
        [] => Ok(None),
        [("DOAS_USER", name)] => Ok(uid_of(name)),
        [(_, uid)] => Ok(uid.parse::<u32>().ok()),
        more => Err(words::several_set(
            &more
                .iter()
                .map(|(name, _)| *name)
                .collect::<Vec<_>>()
                .join(" and "),
        )),
    }
}

/// The privileged tool that ran `apply` for a user, by the variable it
/// sets ([`invoking_user`]): `sudo`, `pkexec` or `doas`, which the
/// commands `apply` prints for the user to run later go through. `None`
/// when none is set, as when root ran `apply` itself, or when more than
/// one is.
pub fn invoking_tool(var: impl Fn(&str) -> Option<String>) -> Option<&'static str> {
    let set: Vec<&str> = INVOKING_VARS
        .iter()
        .copied()
        .filter(|name| var(name).is_some())
        .collect();
    match set.as_slice() {
        ["SUDO_UID"] => Some("sudo"),
        ["PKEXEC_UID"] => Some("pkexec"),
        ["DOAS_USER"] => Some("doas"),
        _ => None,
    }
}

/// The uid of the user named `name`, as the system's user database gives
/// it.
fn uid_of(name: &str) -> Option<u32> {
    nix::unistd::User::from_name(name)
        .ok()
        .flatten()
        .map(|u| u.uid.as_raw())
}

/// The owners of this process's drafts, from its effective uid and, as
/// root, the user a privileged tool ran it for.
pub(super) fn owners() -> Result<Vec<u32>, String> {
    let euid = rustix::process::geteuid().as_raw();
    let invoking = match euid {
        0 => invoking_user(|k| std::env::var(k).ok(), uid_of)?,
        _ => None,
    };
    Ok(trusted_owners(euid, invoking))
}

/// Whether a file owned by `uid` is one of `owners`'.
pub fn owner_trusted(uid: u32, owners: &[u32]) -> bool {
    owners.contains(&uid)
}

/// Refuses `fd`, named `name` in messages, when its owner is not one of
/// `owners`.
pub(super) fn owned(fd: &OwnedFd, name: &str, owners: &[u32]) -> Result<rustix::fs::Stat, String> {
    let stat = rustix::fs::fstat(fd).map_err(|e| format!("{name}: {e}"))?;
    if !owner_trusted(stat.st_uid, owners) {
        return Err(words::untrusted_owner(name, stat.st_uid));
    }
    Ok(stat)
}

/// A file of the draft read whole, at most `max` bytes, from the
/// directory `dir`: never through a symbolic link, only a regular file
/// with no second name, owned by one of `owners`, so that root reads no
/// file the user could not have written.
pub(super) fn read_at(
    dir: &OwnedFd,
    name: &str,
    max: u64,
    owners: &[u32],
) -> Result<Vec<u8>, String> {
    let fd = rustix::fs::openat(
        dir,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .map_err(|e| words::link_refused(name, e))?;
    let stat = owned(&fd, name, owners)?;
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(crate::commands::words::not_a_regular_file(name));
    }
    if stat.st_nlink != 1 {
        return Err(words::hard_link(name));
    }
    let mut bytes = Vec::new();
    File::from(fd)
        .take(max.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{name}: {e}"))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > max {
        return Err(words::larger_than(name, max));
    }
    Ok(bytes)
}
