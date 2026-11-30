//! Use: the console draws a look at once, its font set at its size, and
//! the message row asks "Keep this look?" while ten seconds count down.
//! Enter keeps it: the shell then makes the look the look of the
//! console's terminal and opens Save. Esc, any other key, a click, or the
//! countdown's end puts back the font and the size the console showed
//! before, and nothing is written.
//!
//! The countdown starts only once the console's answer shows that the
//! look's font runs, at the look's size where the look sets one
//! ([`heard`]). Until then the message row says that vtium-config asks
//! the console. Where the answer shows otherwise, the message line says
//! what happened instead: the console kept its font, which it names; the
//! console cannot draw the font at the look's size; the console runs a
//! vtium older than the forms Use sends, which leaves the trial's query
//! unanswered; or the console gave no answer within the first second,
//! where the switch back follows the answers once they come.
//!
//! The Looks tab answers `u` with the look its highlight is on, or the
//! look whose card is open ([`Change::Use`](vtium_config_core::ui::Change::Use)),
//! and update hands it here. Use always goes to the console, whatever the
//! console draws now. Two things stop it. One is a problem of the
//! configuration, judged as Save judges it ([`guard`]), which the message
//! line says in that problem's words. The other is the console's own
//! limits: this terminal is not a vtium console, the console has
//! `allow-font-ops` off, or a macro plays on a scratch copy, where the
//! message line says which look Use would apply. Use also needs to know
//! the console's terminal, which Keep gives the look ([`console_head`]).
//! During a live run, the switch goes as an effect of its own, which the
//! loop logs before the bytes go; where the run cannot log it, the bytes
//! do not go, and [`unlogged`] ends the countdown with the console as it
//! was.
//!
//! The switch names the font in the console's trial form of OSC 50,
//! `trial:SIZE:NAME`, so the console remembers the size it drew before,
//! and then asks `trial:?`, which the console answers with the trial that
//! runs. The console tries only fonts that are active on it, unless root
//! grants the trial: for a look whose fonts only the draft activates
//! ([`guard`]), Use first asks root through the step Save uses, `sudo
//! vtium-config apply`, to let the console try the font, and goes on once
//! root has ([`granted`]). Where root refuses or the person cancels sudo,
//! the message line says so and nothing changes. The console drops the
//! grant at the end of a trial that Enter does not keep, and keeps it for
//! a kept look until it switches to another font or its session ends.
//! Nothing under /etc changes until Save. Enter sends `keep:NAME`, and the
//! switch back `back:NAME`. A kept look whose Save does not go through
//! goes back with a plain switch ([`go_back`]), which gives back the size
//! from before.
//!
//! References:
//! - ADR-1201 D4, its note of 2026-11-29: Use, the question and its countdown of ten one-second waits, Enter that keeps the look and opens Save, and Esc or the countdown's end that puts the console back and writes nothing.
//! - ADR-1201 D4, its note of 2026-11-28: Use is refused only by a problem of the configuration or the console's own limits, and sends the font and the size.
//! - ADR-1205 D4, its note of 2026-11-30: Use asks root for the grant of a trial of a font that only the draft activates.
//! - ADR-1206 D2, "Every batch of queries ends with DA1": DA1's reply settles the trial's query as unanswered, which tells an older console.
//! - ADR-1208 D5, "A macro plays on a scratch copy by default": Use says the look it would apply, and does not act.
//! - ADR-1208 D5, "A live run says what it does": Use's switch is logged before it goes, and one that cannot be logged does not go.

use std::time::Duration;

use vtium_config_core::ui::{Asker, Effect, Shared};
use vtium_config_widgets::keys::{Code, Key};

use super::guard;
use super::{Pending, State, follow, keep, words};

/// How many one-second waits the countdown takes.
pub const TICKS: u8 = 10;

/// One second of the countdown.
pub const TICK: Duration = Duration::from_secs(1);

/// A look the console draws while the question whether to keep it counts
/// down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Using {
    /// The font the console draws the look in: a font set's name, a
    /// built-in font's, or a font file's path.
    pub font: String,
    /// The look's name.
    pub look: String,
    /// The console's terminal, which Keep gives the look.
    pub head: String,
    /// What the message row names: the look and its font set.
    pub what: String,
    /// The font the console showed before, which going back puts back.
    pub before: String,
    /// The seconds left.
    pub left: u8,
    /// Whether the console's answer showed that the look's font runs,
    /// which starts the countdown.
    pub answered: bool,
    /// Whether this Use's own switch went to the console. Until it has,
    /// the answers that come belong to an earlier switch, and say nothing
    /// of this look.
    pub sent: bool,
}

/// What the console's answers to the switch that starts Use showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// The font runs, at the size asked for.
    Taken,
    /// The font does not run: the console kept its font, the one it named.
    Kept(Option<String>),
    /// The font runs, but the console kept its size where Use asked for
    /// this size in points.
    SizeKept(u32),
    /// The console left the trial's query unanswered while it named its
    /// font: a vtium older than the forms Use sends.
    Older,
    /// The console named no font.
    Silent,
}

/// A look that Enter kept: what the shell needs to make it the look of
/// the console's terminal and to open Save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The look's name.
    pub look: String,
    /// The console's terminal.
    pub head: String,
    /// The font the console showed before Use, which going back puts back.
    pub before: String,
}

/// What a key does while the question counts down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keyed {
    /// Enter kept the look; the effects tell the console, and the shell
    /// makes it the configuration's look.
    Kept(Vec<Effect>, Kept),
    /// Enter before the console answered: the question waits.
    Waits,
    /// The key put the console back and does nothing else; the effects
    /// send the switch back.
    PutBack(Vec<Effect>),
    /// Ctrl+C quits, and leaving gives the console its start font back.
    Quit,
}

/// The console's terminal in the open document: the head that
/// `VTIUM_HEAD` names where the document has it, else the document's one
/// head where it runs one, `None` where neither says which.
pub fn console_head(shared: &Shared) -> Option<String> {
    let heads = vtium_config_core::ops::heads_run(shared.document().text());
    if let Some(named) = shared.machine.head.as_deref()
        && heads.iter().any(|h| h.name == named)
    {
        return Some(named.to_owned());
    }
    match heads.as_slice() {
        [one] => Some(one.name.clone()),
        _ => None,
    }
}

/// `u` on the look `look`: draws its font set, or the font vtium.conf
/// names where the look names none, or else the font the console draws,
/// at the look's size, or vtium.conf's where the look sets none, and asks
/// whether to keep it. The look's color scheme and vtlook take effect
/// when vtium starts with the saved look.
pub fn use_look(shared: &mut Shared, state: &mut State, look: &str) -> Vec<Effect> {
    if let Some(off) = words::off(shared.console.live) {
        shared.message = Some(off);
        return Vec::new();
    }
    let text = shared.document().text();
    let flow = vtium_config_core::flowmodel::build(text, &shared.present, None);
    let found = flow.looks.iter().find(|l| l.name == look);
    let font = found
        .map(|l| l.frit.clone())
        .filter(|f| !f.is_empty())
        .or_else(|| vtium_settings::setting(text, "font-name"))
        .or_else(|| shared.console.shown_font.clone());
    // a vtium console that switches its font always names the font it
    // draws, so this holds once the console is known
    let Some(font) = font else {
        return Vec::new();
    };
    // vtium.conf's top-level font-name is read from the text as it
    // stands, where a line that holds a control character, which vtium
    // ignores, still reads
    if font.chars().any(char::is_control) {
        shared.message = Some(words::font_name_control());
        return Vec::new();
    }
    let points = found
        .map(|l| l.points)
        .filter(|&p| p != 0)
        .or_else(|| vtium_settings::setting(text, "font-size").and_then(|v| v.trim().parse().ok()));
    let what = words::look_of(look, &font);
    if state.scratch {
        shared.message = Some(words::scratch_use(&what));
        return Vec::new();
    }
    let Some(head) = console_head(shared) else {
        shared.message = Some(words::no_head());
        return Vec::new();
    };
    // a font root granted already is one Use goes ahead with, once
    let granted = state.granted.take().is_some_and(|g| g == font);
    match guard::judge(shared, look, &font) {
        guard::Guard::Refused(why) => {
            shared.message = Some(why);
            return Vec::new();
        }
        guard::Guard::Grant { paths } if !granted => {
            shared.message = Some(words::asks_root(look, paths.len()));
            state.granting = Some(look.to_owned());
            return vec![Effect::Grant { font, paths }];
        }
        guard::Guard::Grant { .. } | guard::Guard::Go => {}
    }
    let console = &mut shared.console;
    let before = console
        .want
        .clone()
        .or_else(|| console.shown_font.clone())
        .unwrap_or_default();
    // Use asks the console again, which says afresh whether it takes the
    // font
    console.refused.remove(&font);
    // the question takes the message row
    shared.message = None;
    shared.console.want = Some(font.clone());
    state.pending = Some(Pending::Trial(Some(points.unwrap_or(0))));
    state.using = Some(Using {
        font,
        look: look.to_owned(),
        head,
        what,
        before,
        left: TICKS,
        answered: false,
        sent: false,
    });
    // the wait is the console's time to answer, and the countdown starts
    // once it does
    let mut out = follow(shared, state);
    out.push(Effect::Wait(TICK));
    out
}

/// What root's step answered when Use asked it to let the console try the
/// font `font`: `Ok` where root wrote the grant, and Use then goes on with
/// the look it was asked for; `Err` with why root did not, which the
/// message line says, and nothing changes.
///
/// References:
/// - ADR-1205 D4, its note of 2026-11-30: Use asks root for the grant, and a refusal or a cancel changes nothing.
pub fn granted(
    shared: &mut Shared,
    state: &mut State,
    font: &str,
    done: Result<(), String>,
) -> Vec<Effect> {
    let Some(look) = state.granting.take() else {
        return Vec::new();
    };
    match done {
        Ok(()) => {
            state.granted = Some(font.to_owned());
            use_look(shared, state, &look)
        }
        Err(why) => {
            shared.message = Some(words::not_granted(&look, &why));
            Vec::new()
        }
    }
}

/// What the console's answers to the switch that starts Use of `asked`
/// showed, `heard`. A font the console draws starts the countdown;
/// otherwise Use ends, and the message line says what happened. A look
/// put back while its switch was in flight is already over, and only the
/// console's state is kept.
pub fn heard(shared: &mut Shared, state: &mut State, asked: &str, heard: Heard) -> Vec<Effect> {
    let console = &mut shared.console;
    if let Heard::Kept(_) = heard {
        console.refused.insert(asked.to_owned());
    }
    let Some(u) = state.using.as_mut().filter(|u| u.sent && u.font == asked) else {
        return Vec::new();
    };
    if heard == Heard::Taken {
        u.answered = true;
        u.left = TICKS;
        return vec![Effect::Wait(TICK)];
    }
    let before = u.before.clone();
    state.using = None;
    let shown = console.shown_font.clone();
    let (message, want) = match heard {
        Heard::Kept(kept) => {
            let kept = kept.or_else(|| shown.clone()).unwrap_or_default();
            (words::kept_its_font(&kept, asked), shown)
        }
        Heard::SizeKept(points) => {
            // the console draws the font, and back: ends that trial
            state.pending = Some(Pending::Back);
            (words::size_kept(asked, points), Some(before))
        }
        Heard::Older => {
            state.pending = None;
            (words::older_console(), shown)
        }
        Heard::Silent | Heard::Taken => {
            state.pending = None;
            (words::no_answer(), shown)
        }
    };
    shared.message = Some(message);
    if want.is_some() {
        shared.console.want = want;
    }
    Vec::new()
}

/// A key while the question counts down: Enter keeps the look once the
/// console's answer showed it, Ctrl+C quits, and any other key puts the
/// console back.
pub fn key(shared: &mut Shared, state: &mut State, key: &Key) -> Keyed {
    if *key == Key::plain(Code::Enter) {
        // until the console's answer shows the look runs, there is
        // nothing to keep yet
        if state.using.as_ref().is_some_and(|u| !u.answered) {
            return Keyed::Waits;
        }
        let Some(u) = state.using.take() else {
            return Keyed::Waits;
        };
        state.kept = true;
        let mut out = Vec::new();
        // a switch that has not gone yet goes as a plain one
        if matches!(state.pending, Some(Pending::Trial(_))) {
            state.pending = None;
        } else {
            out.push(Effect::Write(keep(&u.font)));
        }
        return Keyed::Kept(
            out,
            Kept {
                look: u.look,
                head: u.head,
                before: u.before,
            },
        );
    }
    if *key == Key::ctrl('c') {
        return Keyed::Quit;
    }
    Keyed::PutBack(put_back(shared, state))
}

/// Ends the countdown and gives the console the font and the size it
/// showed before. While a switch that starts a trial is in flight, the
/// switch back goes once the console answers it, and a switch of Use's
/// that has not gone yet sends nothing.
pub fn put_back(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let Some(u) = state.using.take() else {
        return Vec::new();
    };
    shared.message = Some(words::put_back(&u.before));
    shared.console.want = Some(u.before);
    // a trial may run on the console unless Use's own switch still waits
    // to go and no switch that starts a trial is in flight
    let unsent = matches!(state.pending, Some(Pending::Trial(_)));
    state.pending = (state.confirming.is_some() || !unsent).then_some(Pending::Back);
    follow(shared, state)
}

/// A look that Enter kept was not saved: the console goes back to
/// `before`, the font it showed before Use, with a plain switch, which
/// gives back the size from before too. The switch goes even where the
/// look's font is `before`, since the size is what it gives back then.
/// Then no kept look is left for leaving to give back. The look's change
/// stays in the draft, and the message line says so.
pub fn go_back(shared: &mut Shared, state: &mut State, kept: &Kept) -> Vec<Effect> {
    shared.message = Some(words::not_kept(&kept.look, &kept.before));
    shared.console.want = Some(kept.before.clone());
    state.pending = Some(Pending::Plain);
    state.kept = false;
    follow(shared, state)
}

/// Use's switch did not go to the console: a macro's live run could not
/// log it, for the reason `why`. Use ends with the console as it was, and
/// the queries sent with the switch are forgotten, since no reply to them
/// will come.
pub fn unlogged(shared: &mut Shared, state: &mut State, why: String) {
    let console = &mut shared.console;
    if let Some(u) = state.using.take() {
        console.want = Some(u.before);
    }
    state.pending = None;
    state.confirming = None;
    console.in_flight = None;
    shared.askers.forget(Asker::Switch);
    shared.message = Some(vtium_config_core::ui::Message {
        line: why,
        more: None,
    });
}

/// One second of the countdown: the next wait, or at its end, the console
/// put back. Before the console's answer showed the look runs, it is the
/// end of the wait for that answer: Use ends, and the console is put back
/// as at the countdown's end, and the message line says no answer came.
/// The switch's queries stay awaited, because their bytes went: the
/// answers settle that switch when they come, and the switch back follows
/// them, which ends a trial the console started late.
pub fn tick(shared: &mut Shared, state: &mut State) -> Vec<Effect> {
    let Some(u) = state.using.as_mut() else {
        return Vec::new();
    };
    if !u.answered {
        let out = put_back(shared, state);
        shared.message = Some(words::no_answer());
        return out;
    }
    u.left = u.left.saturating_sub(1);
    if u.left == 0 {
        return put_back(shared, state);
    }
    vec![Effect::Wait(TICK)]
}

#[cfg(test)]
#[expect(clippy::expect_used, reason = "a test fails by panicking")]
mod tests {
    use super::*;
    use vtium_config_core::ui::Live;
    use vtium_config_widgets::keys::Reply;

    /// A vtium console that answered the questions at start with `font`,
    /// in a session of the terminal desk, as `VTIUM_HEAD` names it.
    fn showing(font: &str) -> (Shared, State) {
        let mut shared = vtium_config_core::fixture::padnoir::shared();
        shared.machine.head = Some("desk".to_owned());
        let mut state = State::default();
        super::super::start(&mut shared, &mut state, (80, 25));
        for answer in [
            Reply::Version("vtium(0.1.0)".into()),
            Reply::Font(font.into()),
            Reply::Attributes,
        ] {
            super::super::reply(&mut shared, &mut state, answer);
        }
        assert_eq!(shared.console.live, Live::On);
        (shared, state)
    }

    /// Use's switch to `pt`, then its two queries, with the line a
    /// macro's live run logs.
    fn use_switch(pt: &str, font: &str) -> Effect {
        Effect::Trial {
            command: words::use_command(font),
            bytes: format!("\x1b]50;{pt}\x1b\\\x1b]50;?\x1b\\\x1b]50;trial:?\x1b\\\x1b[c")
                .into_bytes(),
        }
    }

    /// The console's answers to Use of `font` at `size` that it draws.
    fn took(shared: &mut Shared, state: &mut State, font: &str, size: &str) -> Vec<Effect> {
        let mut out = super::super::reply(shared, state, Reply::Font(font.into()));
        out.extend(super::super::reply(
            shared,
            state,
            Reply::Font(format!("trial:{size}:{font}")),
        ));
        out.extend(super::super::reply(shared, state, Reply::Attributes));
        out
    }

    // Use of a look whose font set the console draws goes to the console
    // and counts down as any other: the look big, which draws proof at
    // 11 pt, while the console draws proof at the size it draws now.
    //
    // References:
    // - ADR-1201 D4, its note of 2026-11-28: Use always goes, whatever the console draws.
    #[test]
    fn use_of_what_the_console_draws_sends_and_counts_down() {
        let (mut shared, mut state) = showing("proof");
        assert_eq!(
            use_look(&mut shared, &mut state, "big"),
            [use_switch("trial:11:proof", "proof"), Effect::Wait(TICK)],
            "{:?}",
            shared.message
        );
        assert_eq!(state.using.as_ref().map(|u| u.answered), Some(false));
        assert_eq!(
            took(&mut shared, &mut state, "proof", "11"),
            [Effect::Wait(TICK)]
        );
        assert_eq!(state.using.as_ref().map(|u| u.left), Some(TICKS));
        assert_eq!(tick(&mut shared, &mut state), [Effect::Wait(TICK)]);
        assert_eq!(state.using.as_ref().map(|u| u.left), Some(TICKS - 1));
        // the switch back names proof, which the console draws again
        assert_eq!(
            put_back(&mut shared, &mut state),
            [Effect::Write(
                b"\x1b]50;back:proof\x1b\\\x1b]50;?\x1b\\\x1b[c".to_vec()
            )]
        );
    }

    // A look whose font the document does not activate is refused, worded
    // as that problem. A font the draft activates is not active on the
    // console until Save installs the activation, so Use first asks root
    // to let the console try it: a refusal changes nothing, and root's
    // grant lets Use go on. Once the installed batch lists the font, Use
    // goes with no grant.
    //
    // References:
    // - ADR-1201 D4, its note of 2026-11-28: Use is refused only by a problem of the configuration.
    // - ADR-1205 D4: a look uses only active fonts, and the console tries only those.
    // - ADR-1205 D4, its note of 2026-11-30: Use asks root for the grant of a font only the draft activates.
    #[test]
    fn a_look_whose_fonts_are_not_active_on_the_console_says_so_until_they_are() {
        use vtium_config_core::batch::{Folders, Start, View};
        use vtium_config_core::document::{Change, Edit};
        let (mut shared, mut state) = showing("unifont");
        let terminus = "/usr/share/fonts/misc/ter-u16n.otb";
        let text = format!(
            "{}[look strike]\nfont-name = {terminus}\nfont-size = 12\n",
            shared.document().text()
        );
        shared
            .change(Change::new("a look".to_owned(), Edit::Text(text)))
            .expect("the look");
        assert_eq!(use_look(&mut shared, &mut state, "strike"), []);
        assert_eq!(shared.message, Some(words::fonts_not_active("strike", 1)));
        assert_eq!(state.using, None);
        shared
            .change(Change::new(
                "activate".to_owned(),
                Edit::Active {
                    path: terminus.into(),
                    change: Some(vtium_config_core::batch::Change::Activate),
                },
            ))
            .expect("the activation");
        let ask = Effect::Grant {
            font: terminus.to_owned(),
            paths: vec![terminus.into()],
        };
        assert_eq!(
            use_look(&mut shared, &mut state, "strike"),
            std::slice::from_ref(&ask)
        );
        assert_eq!(shared.message, Some(words::asks_root("strike", 1)));
        assert_eq!(state.using, None, "nothing goes to the console yet");
        // root refused, or the person cancelled sudo: nothing changes
        assert_eq!(
            granted(&mut shared, &mut state, terminus, Err("no".to_owned())),
            []
        );
        assert_eq!(shared.message, Some(words::not_granted("strike", "no")));
        assert_eq!((&state.using, &shared.console.want), (&None, &None));

        // Save installed the activation: the batch the system holds lists
        // the font
        let mut reads = shared.fonts.reads().cloned().expect("the fixture's reads");
        let start = Start {
            fresh: vtium_settings::batch::Batch::default(),
            folders: Folders {
                package: "/nonexistent/vtium-test/package-lists".into(),
                admin: "/nonexistent/vtium-test/batch.d".into(),
            },
            trust: vtium_settings::Trust::running_as(0),
        };
        reads.view = View::new(Some(format!("{terminus}\n").as_bytes()), &start);
        shared.read_fonts(reads);
        assert_eq!(
            use_look(&mut shared, &mut state, "strike"),
            [
                use_switch(&format!("trial:12:{terminus}"), terminus),
                Effect::Wait(TICK)
            ],
            "{:?}",
            shared.message
        );
    }

    // Root's grant lets Use go on with the look it was asked for, once:
    // the next Use of the look asks root again, since the console may have
    // dropped the grant since.
    //
    // References:
    // - ADR-1205 D4, its note of 2026-11-30: the grant lasts as long as the trial, or for the session after keep:.
    #[test]
    fn root_s_grant_lets_use_go_on_once() {
        use vtium_config_core::document::{Change, Edit};
        let (mut shared, mut state) = showing("unifont");
        let terminus = "/usr/share/fonts/misc/ter-u16n.otb";
        let text = format!(
            "{}[look strike]\nfont-name = {terminus}\nfont-size = 12\n",
            shared.document().text()
        );
        shared
            .change(Change::new("a look".to_owned(), Edit::Text(text)))
            .expect("the look");
        shared
            .change(Change::new(
                "activate".to_owned(),
                Edit::Active {
                    path: terminus.into(),
                    change: Some(vtium_config_core::batch::Change::Activate),
                },
            ))
            .expect("the activation");
        let ask = Effect::Grant {
            font: terminus.to_owned(),
            paths: vec![terminus.into()],
        };
        assert_eq!(
            use_look(&mut shared, &mut state, "strike"),
            std::slice::from_ref(&ask)
        );
        assert_eq!(
            granted(&mut shared, &mut state, terminus, Ok(())),
            [
                use_switch(&format!("trial:12:{terminus}"), terminus),
                Effect::Wait(TICK)
            ]
        );
        assert_eq!(state.granted, None, "the grant is used once");
        assert_eq!(
            state.using.as_ref().map(|u| u.look.as_str()),
            Some("strike")
        );
        // an answer from root that nobody waits for does nothing
        assert_eq!(granted(&mut shared, &mut state, terminus, Ok(())), []);
        state = State::default();
        assert_eq!(use_look(&mut shared, &mut state, "strike"), [ask]);
    }

    // A look that names no font of its own takes vtium.conf's top-level
    // font-name, read from the text as it stands. A value that holds BEL or
    // ESC would end OSC 50 early and send the rest to the console as
    // sequences of its own, so Use refuses it and sends nothing.
    #[test]
    fn a_top_level_font_name_with_a_control_character_is_refused() {
        use vtium_config_core::document::{Change, Edit};
        let (mut shared, mut state) = showing("unifont");
        let text = format!(
            "font-name = x\x07\x1b]2;owned\x07\n{}[look bare]\nfont-size = 12\n",
            shared.document().text()
        );
        shared
            .change(Change::new("a look".to_owned(), Edit::Text(text)))
            .expect("the look");
        assert_eq!(use_look(&mut shared, &mut state, "bare"), []);
        assert_eq!(state.using, None);
        assert_eq!(shared.message, Some(words::font_name_control()));
    }

    /// While a macro plays on a scratch copy, `u` says what it would apply
    /// and sends nothing, so the console keeps its font.
    #[test]
    fn use_on_a_scratch_copy_says_what_it_would_apply_and_sends_nothing() {
        let (mut shared, mut state) = showing("unifont");
        state.scratch = true;
        let look =
            vtium_config_core::flowmodel::build(shared.document().text(), &shared.present, None)
                .looks
                .into_iter()
                .find(|l| !l.frit.is_empty())
                .expect("a look that names a font set");
        assert_eq!(use_look(&mut shared, &mut state, &look.name), []);
        assert_eq!(state.using, None);
        assert_eq!(shared.console.want, None);
        assert_eq!(
            shared.message.take(),
            Some(words::scratch_use(&words::look_of(&look.name, &look.frit)))
        );
        // off the scratch copy, the same key uses the look
        state.scratch = false;
        assert!(!use_look(&mut shared, &mut state, &look.name).is_empty());
        assert!(state.using.is_some());
    }

    /// A document that runs several terminals, none of which `VTIUM_HEAD`
    /// names, leaves Use no terminal to give the look, so Use says so and
    /// applies nothing. A document that runs one terminal names it.
    #[test]
    fn use_needs_to_know_the_console_s_terminal() {
        let (mut shared, mut state) = showing("unifont");
        assert_eq!(console_head(&shared).as_deref(), Some("desk"));
        shared.machine.head = None;
        assert_eq!(console_head(&shared), None, "desk and panel");
        assert_eq!(use_look(&mut shared, &mut state, "big"), []);
        assert_eq!(shared.message, Some(words::no_head()));
        assert_eq!(state.using, None);
        shared.machine.head = Some("elsewhere".to_owned());
        assert_eq!(console_head(&shared), None, "a terminal the document lacks");
        let one = vtium_config_core::fixture::fresh::shared();
        assert_eq!(console_head(&one).as_deref(), Some("console"));
    }
}
