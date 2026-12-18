//! The steps of a case, each a sentence in the person's words, such as
//! `Choose New.` or ``Run `vtium-config install`.``.

/// One step as the case words it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// `Go to the Looks tab.` or `Start on the Looks tab.`: the tab's name.
    Tab(String),
    /// `Choose New.`: a button or menu item with that label, else the
    /// line that begins with it, opened with Enter.
    Choose(String),
    /// `Highlight mono.`: the line or box that begins with the label.
    Highlight(String),
    /// `Pick HDMI-A-1.`: the box that begins with the label, reached as
    /// `Highlight` reaches it and then clicked with the mouse, as a person
    /// picks a part on the Flow tab in one click.
    Pick(String),
    /// `Set Font set to mono.`: the value picked among the field's choices.
    Set { field: String, value: String },
    /// `Erase the name.` or `Erase the text.`: Backspace until the text
    /// being typed is empty.
    Erase,
    /// `Type big.`: the text, typed one character at a time.
    Type(String),
    /// `Press y to save and quit.`, `Press y for yes.` or `Press Esc.`: the
    /// key as the case names it, and the label the screen must offer it
    /// with, if the sentence gives one.
    Press { key: String, label: Option<String> },
    /// `Press k on the console to keep the new configuration.` or `Press
    /// Esc on the console.`: a key pressed on the console's keyboard, which
    /// vtium reads itself, as it reads the answer to the trial of a new
    /// configuration that a Save or an Install started. The words after
    /// `to` say what the key does, for the person.
    Console { key: String, label: Option<String> },
    /// `Wait 5 seconds.`
    Wait(u8),
    /// ``Run `vtium-config install`.``: the command, run at the session's
    /// shell as the person.
    Run(String),
    /// `Restart vtium.`
    Restart,
    /// `Log out of the console and log in again.`: the session on the
    /// console ends and a new login starts there.
    Login,
    /// `A program asks for a grid of 100x40.`: a program on the console
    /// asks for a grid of that many columns and rows, with XTWINOPS 8,
    /// `CSI 8 ; ROWS ; COLS t`.
    Grid { cols: u16, rows: u16 },
    /// `Edit vtium.conf in another editor.`: another editor saves the
    /// installed vtium.conf with the text of the indented lines below the
    /// step, which [`Case::parse`] gives it, while vtium-config holds what
    /// it shows.
    ///
    /// [`Case::parse`]: crate::Case::parse
    Edit(String),
    /// `Press e to edit as text.`: the key that runs the person's editor
    /// on vtium.conf from vtium-config, with the label the screen offers
    /// it with, and the text the person leaves in the editor, from the
    /// indented lines below the step, which [`Case::parse`] gives it.
    ///
    /// [`Case::parse`]: crate::Case::parse
    EditAsText { key: String, text: String },
    /// `Play the macro refuse-builtin.`: the macro of that name, played
    /// line by line through the player as the plan's other macro lines
    /// are. The name is a file's name without `.vtmacro`, in lowercase
    /// letters, digits and hyphens; [`Case::read_macros`] finds the file.
    ///
    /// [`Case::read_macros`]: crate::Case::read_macros
    Play(String),
}

impl Step {
    /// The step a sentence says, without its number. The sentence ends
    /// with a period. A label, a value or a text may stand in double
    /// quotes, which lets it end with a period of its own.
    pub fn parse(sentence: &str) -> Result<Step, String> {
        let s = sentence
            .strip_suffix('.')
            .ok_or("a step ends with a period")?;
        let unquote = |t: &str| {
            t.strip_prefix('"')
                .and_then(|t| t.strip_suffix('"'))
                .unwrap_or(t)
                .to_owned()
        };
        let nonempty = |t: String, what: &str| {
            if t.trim().is_empty() {
                Err(format!("{what} is empty"))
            } else {
                Ok(t)
            }
        };
        if let Some(t) = s
            .strip_prefix("Go to ")
            .or_else(|| s.strip_prefix("Start on "))
        {
            let name = t
                .strip_prefix("the ")
                .and_then(|t| t.strip_suffix(" tab"))
                .ok_or("a tab reads: the NAME tab")?;
            return Ok(Step::Tab(nonempty(name.to_owned(), "the tab's name")?));
        }
        if let Some(rest) = s.strip_prefix("Set ") {
            let (field, value) = rest.split_once(" to ").ok_or("Set FIELD to VALUE")?;
            return Ok(Step::Set {
                field: nonempty(unquote(field), "the field")?,
                value: nonempty(unquote(value), "the value")?,
            });
        }
        if let Some(rest) = s.strip_prefix("Press ") {
            if let Some((key, after)) = rest
                .split_once(" on the console")
                .filter(|(key, _)| !key.is_empty())
            {
                let label = match after.strip_prefix(" to ") {
                    Some(l) => Some(nonempty(unquote(l), "what the key does")?),
                    None if after.is_empty() => None,
                    None => {
                        return Err("Press KEY on the console, then to and what it does".to_owned());
                    }
                };
                if key.contains(' ') {
                    return Err(format!("{key:?} is not one key: Press KEY on the console"));
                }
                return Ok(Step::Console {
                    key: key.to_owned(),
                    label,
                });
            }
            let (key, label) = match rest.split_once(" to ").or_else(|| rest.split_once(" for ")) {
                Some((k, l)) => (k, Some(nonempty(unquote(l), "the key's label")?)),
                None => (rest, None),
            };
            if key.is_empty() || key.contains(' ') {
                return Err(format!(
                    "{key:?} is not one key: Press KEY, then to or for and the label"
                ));
            }
            if rest.ends_with(" to edit as text") {
                return Ok(Step::EditAsText {
                    key: key.to_owned(),
                    text: String::new(),
                });
            }
            return Ok(Step::Press {
                key: key.to_owned(),
                label,
            });
        }
        if let Some(rest) = s.strip_prefix("Wait ") {
            let n = rest
                .strip_suffix(" seconds")
                .or_else(|| rest.strip_suffix(" second"))
                .and_then(|n| n.parse().ok())
                .ok_or("Wait N seconds")?;
            return Ok(Step::Wait(n));
        }
        if let Some(name) = s.strip_prefix("Play the macro ") {
            let plain = !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            if !plain {
                return Err(format!(
                    "{name:?} is not a macro's name: Play the macro NAME, the name in lowercase letters, digits and hyphens"
                ));
            }
            return Ok(Step::Play(name.to_owned()));
        }
        if let Some(size) = s.strip_prefix("A program asks for a grid of ") {
            let side = |n: &str| n.parse::<u16>().ok().filter(|&n| n > 0);
            let (cols, rows) = size
                .split_once('x')
                .and_then(|(c, r)| Some((side(c)?, side(r)?)))
                .ok_or("A program asks for a grid of COLSxROWS, each 1 or more")?;
            return Ok(Step::Grid { cols, rows });
        }
        if let Some(rest) = s.strip_prefix("Run ") {
            let command = rest
                .strip_prefix('`')
                .and_then(|c| c.strip_suffix('`'))
                .ok_or("Run `COMMAND`")?;
            return Ok(Step::Run(nonempty(command.to_owned(), "the command")?));
        }
        Ok(match s {
            "Erase the name" | "Erase the text" => Step::Erase,
            "Restart vtium" => Step::Restart,
            "Log out of the console and log in again" => Step::Login,
            "Edit vtium.conf in another editor" => Step::Edit(String::new()),
            _ => {
                if let Some(l) = s.strip_prefix("Choose ") {
                    Step::Choose(nonempty(unquote(l), "the label")?)
                } else if let Some(l) = s.strip_prefix("Highlight ") {
                    Step::Highlight(nonempty(unquote(l), "the label")?)
                } else if let Some(l) = s.strip_prefix("Pick ") {
                    Step::Pick(nonempty(unquote(l), "the label")?)
                } else if let Some(t) = s.strip_prefix("Type ") {
                    Step::Type(nonempty(unquote(t), "the text")?)
                } else {
                    return Err(format!("{sentence:?} is not a step"));
                }
            }
        })
    }
}
