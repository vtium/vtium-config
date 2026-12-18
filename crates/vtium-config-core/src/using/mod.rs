//! Use of a look: the request that asks vtium for the trial of the look in
//! the person's own session, the change that gives the look to the
//! console's display group, and the outcome that vtium reports. The TUI's
//! `u` runs this code and says these words.
//!
//! The request is OSC 50's trial form, `OSC 50 ; trial:look:TEXT ST`,
//! written to the terminal vtium-config runs in, as the user who runs it,
//! so Use needs no sudo. TEXT is base64 of vtium.conf text that holds the
//! look's `[look NAME]` section as the open configuration writes it, with
//! a `version` line before it, at most [`vtium_term::LOOK_TRIAL_MAX`]
//! bytes. A built-in look that no section adjusts goes as an empty
//! section of its name, which vtium draws as that built-in look. The
//! request carries the look whole, because the look may exist only in the
//! draft: a look's keys sit over the top level's, so the section also
//! carries each look key that the draft's top level sets and the look
//! leaves unset, and the trial draws what Save installs. The look's font
//! set may exist only in the draft too, such as the set a pick of a font
//! makes, which the console cannot read from root's folders: the request
//! then carries that set after the section ([`guard`]). The section
//! leaves out the login picture's keys: the picture shows only at a login
//! prompt, which a trial does not reach, and vtium refuses the trial of a
//! look that sets `login-image`. vtium then shows its banner and counts down, and a person at
//! the machine keeps the look or lets it go back.
//!
//! vtium-config makes its change when it asks: the console's display
//! group gets the look, as one change that is not saved ([`change`]).
//! vtium reports how the trial went only when asked, with `OSC 50 ;
//! trial:? ST`, whose answer `trial:OUTCOME:NAME` [`outcome`] reads. When
//! vtium reports that the trial went back, timed out or was refused, the
//! client takes its change back.
//!
//! The TUI's `u` and `vtium-config look use NAME` ([`command`]) run Use
//! through the same three steps on the shared state. [`ask`] judges
//! whether the console can draw the look ([`guard`]), makes the request
//! and the change, and gives the [`Trying`] that stands for the trial.
//! [`Trying::hear`] reads each answer to the trial's query, and says
//! whether to ask again after [`POLL`]. [`end`] takes the change back
//! unless the person kept the look, and puts on the message line what
//! vtium reported. Each caller writes the bytes to its terminal itself:
//! the TUI through its loop, the command on its controlling terminal.
//!
//! References:
//! - The UI spec's rules on every screen, rule 4 (docs/design-notes/vtium-config/ui-spec/every-screen.md): Use asks through the terminal with OSC 50's trial form and needs no sudo, vtium's banner confirms it, and the configuration gives the look to the console's display group as one change that is not saved.
//! - The UI spec's rules on every screen, rule 5: vtium reports the outcome only when asked, and the client takes its change back when the trial goes back or times out.
//! - The UI spec's rules on every screen, rule 9: the TUI and the command line run the same code and say the same words, so Use's code and words live in the core.
//! - The UI spec's fonts and looks page, the task "How do I switch my console to a font I name?", step 4 (docs/design-notes/vtium-config/ui-spec/fonts-and-looks.md): the console draws the look at once when the person presses u, though the pick made the look's font set in the draft.
//! - ADR-1403 D5: a look's keys sit over the top level's.
//! - ADR-1204 D16: `vt-console` and `builtin` name a font of their own, which wins over the top level's `font-name`.

pub mod command;
pub mod guard;
pub mod words;

use std::time::Duration;

use vtium_term::TrialOutcome;

use crate::document::{Change, ConfEdit, Done, Edit};
use crate::ui::{Message, Shared};

/// What OSC 50's query of a trial asks: `trial:?`.
pub const QUERY: &[u8] = b"\x1b]50;trial:?\x1b\\";

/// The vtium.conf text that the request for the trial of the look `look`
/// carries: a `version` line, then the look's section as the
/// configuration `text` writes it, its comments and blank lines included
/// and the lines of the login picture's keys left out, or an empty section where `look` is a built-in look that no section
/// adjusts, then each look key that the top level sets and the look
/// leaves unset, with the top level's value. Why not: the configuration
/// has no such look, or the text passes [`vtium_term::LOOK_TRIAL_MAX`]
/// bytes.
pub fn section(text: &str, look: &str) -> Result<String, String> {
    let written = vtium_settings::sections(text.as_bytes()).and_then(|reading| {
        reading
            .parsed
            .config
            .looks
            .into_iter()
            .find(|l| l.name == look)
    });
    let builtin = crate::look::builtin(look);
    let mut out = String::from("version = 1\n");
    let mut own: Vec<&str> = Vec::new();
    match &written {
        Some(l) => {
            own.extend(l.settings.iter().map(|s| s.key.name));
            let lines: Vec<&str> = text.lines().collect();
            let rest = lines.get(l.line.saturating_sub(1)..).unwrap_or_default();
            for (n, line) in rest.iter().enumerate() {
                if n > 0 && line.trim_start().starts_with('[') {
                    break;
                }
                let key = vtium_settings::key_line(line.as_bytes()).map(|k| k.key);
                if key.is_some_and(|k| std::str::from_utf8(k).is_ok_and(login)) {
                    continue;
                }
                out.push_str(line);
                out.push('\n');
            }
        }
        None if builtin.is_some() => {
            out.push_str(&format!("[look {look}]\n")); // not on screen: vtium.conf's header of a look
        }
        None => return Err(crate::look::words::no_such_look(look)),
    }
    // `vt-console` and `builtin` name a font of their own, which wins over
    // the top level's
    let own_font = matches!(
        builtin,
        Some(
            vtium_settings::looks::BuiltinLook::VtConsole
                | vtium_settings::looks::BuiltinLook::Builtin
        )
    );
    for key in vtium_settings::keys::at(vtium_settings::keys::Level::Look) {
        let skip = own.contains(&key.name)
            || login(key.name)
            || (own_font && key.name == vtium_settings::keys::FONT_NAME.name);
        if skip {
            continue;
        }
        if let Some(value) = vtium_settings::setting(text, key.name) {
            let value = vtium_settings::escape_label(&value);
            out.push_str(&format!("{} = {value}\n", key.name)); // not on screen: a vtium.conf line
        }
    }
    if out.len() > vtium_term::LOOK_TRIAL_MAX {
        return Err(words::too_long(look, vtium_term::LOOK_TRIAL_MAX));
    }
    Ok(out)
}

/// Whether `key` is a key of the login picture, which shows only at a
/// login prompt, where no trial runs: the request leaves its lines out,
/// since vtium refuses the trial of a look that sets `login-image`.
fn login(key: &str) -> bool {
    key == "login-image" || key.starts_with("login-image-") // not on screen: vtium.conf's keys
}

/// The bytes that ask vtium for the trial of the look `look` of the
/// configuration `text`, `OSC 50 ; trial:look:TEXT ST`, carrying the font
/// set `carried`, its name and lines, where the look's set exists only in
/// the draft ([`guard`]); or why not, as [`section`] says it. The set
/// goes after the look's section under its own heading
/// ([`vtium_settings::trial`]), and the two together fit in
/// [`vtium_term::LOOK_TRIAL_MAX`] bytes. Only this copy of the look
/// takes the display group's density.
pub fn request(
    text: &str,
    look: &str,
    carried: Option<(&str, &str)>,
    dpi: Option<&str>,
) -> Result<Vec<u8>, String> {
    let mut section = section(text, look)?;
    if let Some(dpi) = dpi {
        section = vtium_settings::set_key(
            &section,
            vtium_settings::Of::Look(look),
            "display-dpi",
            Some(dpi),
        )
        .map_err(|e| e.to_string())?;
        if section.len() > vtium_term::LOOK_TRIAL_MAX {
            return Err(words::too_long(look, vtium_term::LOOK_TRIAL_MAX));
        }
    }
    let body = match carried {
        None => section,
        Some((name, lines)) => vtium_settings::trial::with_set(&section, name, lines)
            .filter(|body| body.len() <= vtium_term::LOOK_TRIAL_MAX)
            .ok_or_else(|| words::too_long(look, vtium_term::LOOK_TRIAL_MAX))?,
    };
    let encoded = crate::preview::kitty::base64(body.as_bytes());
    Ok(format!("\x1b]50;trial:look:{encoded}\x1b\\").into_bytes())
}

/// The change that gives the look `look` to the display group `head` of
/// the configuration `text`, as one change that is not saved, named as
/// [`words::changed`] says it; `None` where the display group has the
/// look already.
pub fn change(text: &str, look: &str, head: &str) -> Option<Change> {
    let has = crate::ops::heads_run(text)
        .iter()
        .any(|h| h.name == head && h.look == look);
    (!has).then(|| {
        Change::new(
            words::changed(look, head),
            Edit::Conf(vec![ConfEdit::HeadKey {
                name: head.to_owned(),
                key: "look", // not on screen: vtium.conf's key for a display group's look
                value: Some(look.to_owned()),
            }]),
        )
    })
}

/// What vtium reports of a trial in the answer to [`QUERY`], `trial:`
/// and then `reply`: the outcome and the look it names, or `None` where
/// `reply` names no outcome of the trial of a look, as from a vtium older
/// than the request, which answers with no trial or with a trial of a
/// font's size.
pub fn outcome(reply: &str) -> Option<(TrialOutcome, &str)> {
    let (word, name) = reply.split_once(':')?;
    let outcome = [
        TrialOutcome::Running,
        TrialOutcome::Kept,
        TrialOutcome::Reverted,
        TrialOutcome::TimedOut,
        TrialOutcome::Inactive,
        TrialOutcome::Invalid,
        TrialOutcome::Busy,
    ]
    .into_iter()
    .find(|o| o.word() == word)?;
    Some((outcome, name))
}

/// What the message line says once vtium reported
/// `outcome` for the trial of the look `look` on the display group
/// `head`; `changed` where Use's request made a change to the
/// configuration. `None` while the trial runs.
pub fn said(outcome: TrialOutcome, look: &str, head: &str, changed: bool) -> Option<String> {
    Some(match outcome {
        TrialOutcome::Running => return None,
        TrialOutcome::Kept if changed => words::changed(look, head),
        TrialOutcome::Kept => words::kept_as_is(look, head),
        TrialOutcome::Reverted => words::reverted(head),
        TrialOutcome::TimedOut => words::TIMED_OUT.to_owned(),
        TrialOutcome::Inactive => words::inactive(look),
        TrialOutcome::Invalid => words::invalid(look),
        TrialOutcome::Busy => words::busy(),
    })
}

/// How long a client of Use waits before it asks vtium again how a trial
/// that runs goes.
pub const POLL: Duration = Duration::from_millis(500);

/// How many answers in a row may name another trial than Use's before
/// the client stops asking: the answers to queries that vtium read
/// before it took Use's request.
const STALE_MAX: u8 = 20;

/// A trial of a look that vtium-config asked vtium for, while vtium has
/// not reported how it went.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trying {
    /// The look's name.
    pub look: String,
    /// The console's display group, which the change gives the look.
    pub head: String,
    /// The configuration's text just after Use's change, `None` where Use
    /// made no change: taking the change back undoes it while the text is
    /// still this.
    pub after: Option<String>,
    /// Whether vtium has answered for this trial yet: the first answer
    /// says that it runs or why vtium refused it.
    heard: bool,
    /// The answers in a row that named another trial.
    stale: u8,
}

/// What an answer to the trial's query leaves a client of Use to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The trial runs, or the answer was for another trial: ask again
    /// after [`POLL`].
    Again,
    /// Use is over, as [`Ended`] says; [`end`] ends it.
    Ended(Ended),
}

/// How Use ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    /// vtium reported this outcome of the trial.
    Reported(TrialOutcome),
    /// The console names no outcome: it runs a vtium older than the
    /// request.
    Older,
    /// The console kept answering for another trial than Use's.
    NoAnswer,
}

/// The console's display group in the open document: the one that
/// `VTIUM_HEAD` names where the document has it, else the document's one
/// display group where it runs one, `None` where neither says which.
pub fn console_head(shared: &Shared) -> Option<String> {
    console_head_in(shared.document().text(), shared.machine.head.as_deref())
}

/// The console's display group in the configuration `text`: the one that
/// `named`, the session's `VTIUM_HEAD`, names where `text` has it, else
/// the configuration's one display group where it runs one, `None` where
/// neither says which.
pub fn console_head_in(text: &str, named: Option<&str>) -> Option<String> {
    let heads = crate::ops::heads_run(text);
    if let Some(named) = named
        && heads.iter().any(|h| h.name == named)
    {
        return Some(named.to_owned());
    }
    match heads.as_slice() {
        [one] => Some(one.name.clone()),
        _ => None,
    }
}

/// The display group that `VTIUM_HEAD` names for a command run in a
/// session that vtium gave a display group, `None` in any other.
pub fn named_head() -> Option<String> {
    std::env::var("VTIUM_HEAD").ok().filter(|h| !h.is_empty())
}

/// Use of the look `look` of the open document, on a console that tries
/// looks: judges whether the console can draw the look as the document
/// configures it ([`guard`]), gives the look to the console's display
/// group as one change, and gives the trial and the bytes of the request,
/// which the caller writes to its terminal and follows with [`QUERY`].
/// Why not, as the message line says it: the console's display group is
/// not known, a problem of the configuration or a resource that only Save
/// installs stops it, or the request or the change is refused.
pub fn ask(shared: &mut Shared, look: &str) -> Result<(Trying, Vec<u8>), Message> {
    let said = |line: String| Message { line, more: None };
    let head = console_head(shared).ok_or_else(words::no_head)?;
    let text = shared.document().text();
    let flow = crate::flowmodel::build(text, &shared.present, None);
    let set = flow
        .looks
        .iter()
        .find(|l| l.name == look)
        .map(|l| l.frit.clone())
        .filter(|f| !f.is_empty())
        .or_else(|| vtium_settings::setting(text, "font-name"))
        .unwrap_or_default();
    let dpi = flow
        .heads
        .iter()
        .find(|h| h.name == head)
        .and_then(|h| h.keys.iter().find(|(k, _)| k == "display-dpi"))
        .map(|(_, v)| v.as_str());
    let request = guard::prepare(shared, look, &set, dpi)?;
    let after = match change(text, look, &head) {
        Some(change) => match shared.change(change) {
            Ok(Done::Made) => Some(shared.document().text().to_owned()),
            Ok(Done::Same) => None,
            Err(why) => return Err(said(why)),
        },
        None => None,
    };
    let trying = Trying {
        look: look.to_owned(),
        head,
        after,
        heard: false,
        stale: 0,
    };
    Ok((trying, request))
}

impl Trying {
    /// What vtium answered to the trial's query: `ran`, the text after
    /// `trial:`, or `None` where the console left the query unanswered.
    /// vtium answers for Use's trial first that it runs or why it
    /// refused it; any other answer, or one that names another look, is
    /// one vtium gave before it took Use's request, and after
    /// `STALE_MAX` of those in a row Use stops asking. An answer that
    /// names no outcome comes from a vtium older than the request.
    pub fn hear(&mut self, ran: Option<&str>) -> Heard {
        let Some((outcome, name)) = ran.and_then(outcome) else {
            return Heard::Ended(Ended::Older);
        };
        let first = matches!(
            outcome,
            TrialOutcome::Running
                | TrialOutcome::Inactive
                | TrialOutcome::Invalid
                | TrialOutcome::Busy
        );
        let ours = name == self.look || (outcome == TrialOutcome::Invalid && name.is_empty());
        if !ours || (!self.heard && !first) {
            self.stale = self.stale.saturating_add(1);
            if self.stale > STALE_MAX {
                return Heard::Ended(Ended::NoAnswer);
            }
            return Heard::Again;
        }
        self.heard = true;
        self.stale = 0;
        if outcome == TrialOutcome::Running {
            return Heard::Again;
        }
        Heard::Ended(Ended::Reported(outcome))
    }
}

/// Ends Use of `trying` as `ended` says: the change goes back unless the
/// person kept the look, and the message line says how the trial went.
pub fn end(shared: &mut Shared, trying: &Trying, ended: Ended) {
    if ended != Ended::Reported(TrialOutcome::Kept) {
        take_back(shared, trying);
    }
    let said = match ended {
        Ended::Reported(o) => said(o, &trying.look, &trying.head, trying.after.is_some())
            .map(|line| Message { line, more: None }),
        Ended::Older => Some(words::older_console()),
        Ended::NoAnswer => Some(words::no_answer()),
    };
    if let Some(said) = said {
        shared.message = Some(said);
    }
}

/// Takes Use's change back, where it made one and the configuration
/// still reads as the change left it.
pub fn take_back(shared: &mut Shared, trying: &Trying) {
    if trying.after.as_deref() == Some(shared.document().text()) {
        if let Err(why) = shared.documents.undo() {
            shared.say(why);
        }
        shared.refresh_fonts();
    }
}

#[cfg(test)]
#[expect(clippy::unwrap_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;

    const TEXT: &str = "version = 1\nmouse = on\n# the big look\n[look big]\nfont-name = mono\n# its size\nfont-size = 24\n\n[look small]\nfont-size = 8\n[display-group console]\nvt = 5\nlook = small\n";

    // The file of a font picked by family need not be named for it. The
    // trial carries its path and leaves the family's name in the draft.
    #[cfg(feature = "fixture")]
    #[test]
    fn a_trial_carries_the_picked_file_when_its_name_differs_from_the_family() {
        use crate::document::FontSetEdit;
        let mut shared = crate::fixture::padnoir::shared();
        shared.machine.head = Some("desk".to_owned());
        let path = "/usr/share/fonts/misc/ter-u16n.otb";
        let bold = "/usr/share/fonts/misc/Terminus-Bold.otb";
        let mut file = shared.found.fonts.file(path.as_ref()).unwrap().clone();
        file.resource.path = bold.into();
        if let Some(crate::discover::Described::Font(description)) = &mut file.described {
            description.faces.first_mut().unwrap().style = "Bold".into();
        }
        let mut files = shared.found.fonts.files().to_vec();
        files.insert(0, file);
        shared.found.fonts = crate::found::Fonts::new(files);
        let text = format!(
            "{}[look strike]\nfont-name = strike\n",
            shared.document().text()
        );
        let set = "# strike: made by vtium-config for the font Terminus\nname=strike\nsource=font:Terminus\n";
        shared
            .change(Change::new(
                "pick",
                Edit::All(vec![
                    Edit::Text(text.clone()),
                    Edit::FontSet {
                        frit: "strike".into(),
                        edit: FontSetEdit::Keep(set.into()),
                    },
                    Edit::Active {
                        path: bold.into(),
                        change: Some(crate::batch::Change::Activate),
                    },
                    Edit::Active {
                        path: path.into(),
                        change: Some(crate::batch::Change::Activate),
                    },
                ]),
            ))
            .unwrap();
        let (_, bytes) = ask(&mut shared, "strike").unwrap();
        let trial = set.replace("font:Terminus", &format!("outline:{path}"));
        assert_eq!(
            bytes,
            request(&text, "strike", Some(("strike", &trial)), None).unwrap()
        );
        assert_eq!(
            shared
                .document()
                .content()
                .font_sets
                .kept
                .get("strike")
                .unwrap(),
            set
        );
    }

    #[cfg(feature = "fixture")]
    #[test]
    fn a_trial_uses_the_groups_density_without_editing_the_look() {
        let mut shared = crate::fixture::padnoir::shared();
        shared.machine.head = Some("desk".to_owned());
        let text = TEXT
            .replace("console", "desk")
            .replace("vt = 5", "display-dpi = 142");
        shared
            .change(Change::new("density", Edit::Text(text.clone())))
            .unwrap();
        let (_, bytes) = ask(&mut shared, "small").unwrap();
        let expected = text.replace("[look small]", "[look small]\ndisplay-dpi = 142");
        assert_eq!(bytes, request(&expected, "small", None, None).unwrap());
        assert_eq!(shared.document().text(), text);
    }

    /// The request carries the look's section as the configuration
    /// writes it, its comments included, and no other section.
    #[test]
    fn the_request_carries_the_look_s_section_alone() {
        assert_eq!(
            section(TEXT, "big").unwrap(),
            "version = 1\n[look big]\nfont-name = mono\n# its size\nfont-size = 24\n\n"
        );
        assert_eq!(
            section(TEXT, "small").unwrap(),
            "version = 1\n[look small]\nfont-size = 8\n"
        );
        let bytes = request(TEXT, "small", None, None).unwrap();
        let encoded = crate::preview::kitty::base64(b"version = 1\n[look small]\nfont-size = 8\n");
        assert_eq!(
            bytes,
            format!("\x1b]50;trial:look:{encoded}\x1b\\").into_bytes()
        );
    }

    /// A font set that only the draft holds goes after the look's section
    /// under its own heading, and a set that would take the request past
    /// the bound vtium takes is refused before anything goes to the
    /// console.
    ///
    /// References:
    /// - The UI spec's fonts and looks page, the task "How do I switch my console to a font I name?", step 4: the console draws the look at once, though the pick made its font set in the draft.
    #[test]
    fn the_request_carries_a_draft_s_font_set_after_the_look() {
        let bytes = request(TEXT, "small", Some(("made", "source=font:Wide\n")), None).unwrap();
        let encoded = crate::preview::kitty::base64(
            b"version = 1\n[look small]\nfont-size = 8\n[font-set made]\nsource=font:Wide\n",
        );
        assert_eq!(
            bytes,
            format!("\x1b]50;trial:look:{encoded}\x1b\\").into_bytes()
        );
        let long = format!("# {}\n", "x".repeat(vtium_term::LOOK_TRIAL_MAX - 48));
        assert_eq!(
            request(TEXT, "small", Some(("made", &long)), None).unwrap_err(),
            words::too_long("small", vtium_term::LOOK_TRIAL_MAX)
        );
    }

    /// A look's keys sit over the top level's, so the request carries each
    /// look key the top level sets and the look leaves unset, and the
    /// trial draws what Save installs. `vt-console` and `builtin` name a
    /// font of their own, which wins over the top level's `font-name`.
    #[test]
    fn the_request_carries_the_top_level_s_look_keys_the_look_leaves_unset() {
        let text = "version = 1\nfont-name = mono\npalette = dusk\nfont-size = 9\nmouse = on\n[look small]\nfont-size = 8\n";
        assert_eq!(
            section(text, "small").unwrap(),
            "version = 1\n[look small]\nfont-size = 8\npalette = dusk\nfont-name = mono\n"
        );
        assert_eq!(
            section(text, "default").unwrap(),
            "version = 1\n[look default]\npalette = dusk\nfont-name = mono\nfont-size = 9\n"
        );
        assert_eq!(
            section(text, "vt-console").unwrap(),
            "version = 1\n[look vt-console]\npalette = dusk\nfont-size = 9\n"
        );
    }

    /// The login picture shows only at a login prompt, which a trial does
    /// not reach, and vtium refuses the trial of a look that sets
    /// `login-image`, so the request leaves out the lines of the login
    /// picture's keys, the look's own and the top level's.
    #[test]
    fn the_request_leaves_out_the_login_picture() {
        let text = "version = 1\nlogin-image-fit = cover\n[look big]\nfont-size = 24\nlogin-image = /etc/vtium/login.png\nlogin-image-rows = 4\n# the end\n";
        assert_eq!(
            section(text, "big").unwrap(),
            "version = 1\n[look big]\nfont-size = 24\n# the end\n"
        );
    }

    /// A built-in look that no section adjusts goes as an empty section,
    /// and a look the configuration lacks is refused.
    #[test]
    fn a_built_in_look_goes_as_an_empty_section_and_a_missing_look_is_refused() {
        assert_eq!(
            section(TEXT, "vt-console").unwrap(),
            "version = 1\n[look vt-console]\n"
        );
        assert_eq!(
            section(TEXT, "huge").unwrap_err(),
            crate::look::words::no_such_look("huge")
        );
    }

    /// A section past the bound vtium takes is refused before anything
    /// goes to the console.
    #[test]
    fn a_section_past_the_bound_is_refused() {
        let comment = format!("# {}\n", "x".repeat(vtium_term::LOOK_TRIAL_MAX));
        let text = format!("version = 1\n[look big]\n{comment}font-size = 24\n");
        assert_eq!(
            section(&text, "big").unwrap_err(),
            words::too_long("big", vtium_term::LOOK_TRIAL_MAX)
        );
    }

    /// The change gives the look to the display group once, and names
    /// itself as the message line does.
    #[test]
    fn the_change_gives_the_look_to_the_display_group_once() {
        let made = change(TEXT, "big", "console").unwrap();
        assert_eq!(made.name, words::changed("big", "console"));
        assert!(change(TEXT, "small", "console").is_none());
    }

    #[test]
    fn the_outcome_reads_each_word_vtium_reports() {
        assert_eq!(outcome("kept:big"), Some((TrialOutcome::Kept, "big")));
        assert_eq!(
            outcome("timed-out:big"),
            Some((TrialOutcome::TimedOut, "big"))
        );
        assert_eq!(outcome("invalid:"), Some((TrialOutcome::Invalid, "")));
        // an older vtium's answers name no outcome
        assert_eq!(outcome(""), None);
        assert_eq!(outcome("16:mono"), None);
    }
}
