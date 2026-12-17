//! The words of a look's copy, which the Looks tab's `c` and
//! `vtium-config look copy` say alike, of a name a look cannot take, and
//! of a change to a look's key, which a line of the look's card and
//! `vtium-config look set` make alike.

/// The name of the change that copies the look `from` into the look
/// `name`, which the quit question and History list.
pub fn look_copied(from: &str, name: &str) -> String {
    format!("copy the look {from} into {name}")
}

/// What the message line and `look copy` say once the copy is made.
pub fn copied(from: &str, name: &str) -> String {
    format!("The look {name} is a copy of {from}.")
}

/// Why a look cannot be copied: the configuration has no look of that
/// name.
pub fn no_such_look(name: &str) -> String {
    format!("The configuration has no look {name}.")
}

/// Why a look cannot take the name `name`, which a built-in look has.
pub fn name_is_built_in(name: &str) -> String {
    format!("{name} is the name of a look built into vtium. Type another name.")
}

/// Why a new look cannot take the name `name`, which a look has already.
pub fn look_taken(name: &str) -> String {
    format!("A look named {name} exists already. Type another name.")
}

/// The name of the change that sets or unsets a look's key, which the
/// quit question and History list.
pub fn change_name(key: &str, value: Option<&str>, look: &str) -> String {
    match value {
        Some(v) => format!("{key} = {v} in {look}"),
        None => format!("{key} from vtium.conf in {look}"),
    }
}

/// Why `look set --unset` cannot clear the key `key`, which is no key of
/// a look.
pub fn not_a_look_key(key: &str) -> String {
    format!(
        "{key} is not a key of a look. Name a key that a look section sets, such as vtlook or palette."
    )
}
