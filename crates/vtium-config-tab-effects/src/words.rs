//! What the Effects tab says on screen. Each fact the old tab gave in a
//! paragraph is one line here, and the rest sits on the detail screen or
//! behind F1. Every key a line names is in brackets.
//!
//! References:
//! - ADR-1514 D2: each text is a constant, or a function whose arguments
//!   are named inside its text, with a comment that says what it is for
//!   and where it shows.
//! - ADR-1205 D2: the words effect, color map, shader, active, Activate
//!   and Deactivate.
//! - crates/AGENTS.md, strings on screen, rules 7 and 8: one line where
//!   a paragraph was, and each key in brackets.
//! - ADR-1305 D8, its note of 2026-12-01: an animated look is marked, and
//!   its picture shows time 0 while the console shows the motion.

use vtium_config_core::found::effects::{Built, Dialect, From, Motion, Paths};
use vtium_render::filter::{Given, Kind, Layer};

/// The tab's name on the top row.
pub const EFFECTS: &str = "Effects";

/// The heading of the vtlooks' group in the list, as the list of groups
/// names it too.
pub const VTLOOKS: &str = "vtlooks";

/// The heading of the color maps' group in the list.
pub const COLOR_MAPS: &str = "Color maps";

/// The heading of the shaders' group in the list.
pub const SHADERS: &str = "Shaders";

/// The heading of the filters' group in the list.
pub const FILTERS: &str = "Filters";

/// The choices of the list of groups, in the order of
/// `vtium_config_core::found::effects::Group::ALL`.
pub const GROUP_CHOICES: [&str; 5] = [
    "All effects",
    "vtlooks (look files)",
    "Color maps",
    "Shaders",
    "Filters vtium knows",
];

/// The groups as the filter line names them, in the order of
/// `vtium_config_core::found::effects::Group::ALL`.
pub const GROUP_SHORT: [&str; 5] = ["All", "vtlooks", "Color maps", "Shaders", "Filters"];

/// The filter line, which names the groups the list shows.
pub fn show(groups: &str) -> String {
    format!("Show: {groups} ▾")
}

/// What the filter line adds while the `?` search filters the list.
pub fn matching(entry: &str) -> String {
    format!(" · matching {entry}")
}

/// Where the list stands, at the filter line's right, while the list is
/// longer than the rows that show it: `first`–`last` of `of`.
pub fn window(first: usize, last: usize, of: usize) -> String {
    format!("{first}–{last} of {of}")
}

/// A group with nothing in it.
pub const NONE_INSTALLED: &str = "none installed";

/// The name the list gives the built-in vtlook.
pub const NO_FILTER: &str = "No filter";

/// Where a vtlook comes from, short for its row and its chain's heading.
pub const fn from_short(from: From) -> &'static str {
    match from {
        From::BuiltIn => "built in",
        From::Preset => "preset",
        From::Administrator => "admin's",
    }
}

/// Where a vtlook comes from, whole, for its detail.
pub const fn from_whole(from: From) -> &'static str {
    match from {
        From::BuiltIn => "built into vtium",
        From::Preset => "preset",
        From::Administrator => "administrator's",
    }
}

/// The mark a vtlook's row adds after where it comes from while the
/// vtlook is hidden, and a resource's row while it is hidden.
pub const HIDDEN: &str = "hidden";

/// The mark a vtlook's row adds after where it comes from while the
/// vtlook does not read.
pub const ERROR: &str = "error";

/// The mark a vtlook's row adds after where it comes from while it names
/// a filter vtium declares and finds no shader file for, and that
/// filter's mark in the vtlook's chain and in its detail.
pub const NO_SHADER_FILE: &str = "no shader file";

/// An active color map's or shader's mark in its row and on the state
/// line beside the list.
pub const ACTIVE: &str = "● active";

/// The mark in its row, and on the state line beside the list, of a
/// color map or shader that is not active.
pub const NOT_ACTIVE: &str = "○ not active";

/// An active resource's mark in its row where more marks follow it, so
/// the row keeps its words and drops the circle.
pub const ACTIVE_WORD: &str = "active";

/// The mark in its row of a resource that is not active where more marks
/// follow it, so the row keeps its words and drops the circle.
pub const NOT_ACTIVE_WORD: &str = "not active";

/// A resource's mark in its row while it is in the person's own folder.
pub const OWN: &str = "your own";

/// The mark a resource's row adds while it fails the trust rule.
pub const TRUST: &str = "trust";

/// The state line beside the list of a resource that passes the trust
/// rule, after its mark.
pub const TRUSTED: &str = "trusted";

/// The state line beside the list of a resource that fails the trust
/// rule, after its mark.
pub const FAILS_TRUST: &str = "fails trust";

/// The first step of a vtlook's chain beside the list: the frame the
/// filters start from, in the order vtium runs a vtlook.
pub const FRAME: &str = "frame";

/// The step of a vtlook's chain beside the list between the spatial layer
/// and the color layer.
pub const TURN: &str = "turn";

/// The last step of a vtlook's chain beside the list: the screen the
/// filters end on.
pub const SCREEN: &str = "screen";

/// The step of a vtlook's chain beside the list where the vtlook names no
/// spatial filter.
pub const SPATIAL_NONE: &str = "spatial: none";

/// What joins each step of a vtlook's chain beside the list to the next.
pub const ARROW: &str = " → ";

/// The name in the chain of a filter vtium declares and finds no shader
/// file for.
pub fn chain_declared(name: &str) -> String {
    format!("{name} (no shader file)")
}

/// A filter vtium neither builds nor plans, in the chain.
pub fn chain_unknown(name: &str) -> String {
    format!("{name} (unknown)")
}

/// What an unknown filter's line says.
pub const UNKNOWN: &str = "not a filter vtium knows";

/// The line of a vtlook with no filter.
pub const NO_FILTERS: &str = "no filters: changes no color";

/// The one line a vtlook that does not read gets beside the list; F1 and
/// the detail give the error whole.
pub fn does_not_read(error: &str) -> String {
    format!("has an error, draws No filter: {error}")
}

/// The color maps a vtlook names, in one line beside the list.
pub fn maps(names: &[String]) -> String {
    let names = names.join(", ");
    format!("maps       {names}")
}

/// The looks that use an effect, after its name.
pub fn used_by(looks: &[String]) -> String {
    if looks.is_empty() {
        "used by no look".to_owned()
    } else {
        let looks = looks.join(", ");
        format!("used by {looks}")
    }
}

/// A look that uses a color map or a shader through a vtlook, on the
/// line of looks in the resource's facts beside the list.
pub fn used_through(look: &str, vtlook: &str) -> String {
    format!("{look}, through the vtlook {vtlook}")
}

/// A look that uses a color map or a shader through a vtlook, in the
/// line of looks after the title of the resource's detail.
pub fn detail_used_through(look: &str, vtlook: &str) -> String {
    format!("{look} through vtlook {vtlook}")
}

/// What a resource's line of looks says when no look uses it.
pub const NO_LOOK: &str = "no look";

/// The name of a look, `None` for the default look, the settings at the
/// top of vtium.conf, which the Flow tab calls the same.
pub fn look_name(look: Option<&str>) -> String {
    look.map_or_else(|| "the default look".to_owned(), str::to_owned)
}

/// The picture's frame title for an effect.
pub fn on_sample(name: &str) -> String {
    format!("{name}, on the sample screen")
}

/// The picture's frame title for an animated vtlook, whose picture is
/// still: it shows the first frame, at time 0.
pub fn on_sample_first_frame(name: &str) -> String {
    format!("{name}, first frame, on the sample screen")
}

/// The mark of an animated vtlook, shader or filter in its row of the
/// list, after its other marks, and on an animated filter's line in a
/// vtlook's chain and detail, before the filter's settings.
pub const ANIMATED: &str = "animated";

/// What an animated vtlook, shader or filter costs, in one line beside
/// the list: under an animated vtlook's filters, and under the line that
/// says what an animated shader or filter reads.
pub const ANIMATED_COST: &str = "animated: redraws the screen at each refresh while shown";

/// What a shader reads besides the picture, which makes it animated, on
/// the motion line of a shader's or a filter's facts beside the list.
pub const fn reads_motion(motion: Motion) -> &'static str {
    match (motion.time, motion.feedback) {
        (true, true) => "reads the time and its previous frame",
        (true, false) => "reads the time",
        (false, true) => "reads its previous frame",
        (false, false) => "reads only the picture",
    }
}

/// The motion line of an animated shader's or filter's detail: what it
/// reads, then what it costs.
pub fn shader_motion(motion: Motion) -> String {
    let reads = reads_motion(motion);
    format!(
        "{reads}. While a look uses this effect, the console redraws the screen at each refresh."
    )
}

/// The motion line of an animated vtlook's detail: the filters that move
/// it, what it costs, and that the picture beside the list is still.
pub fn vtlook_motion(filters: &[String]) -> String {
    let filters = filters.join(", ");
    format!(
        "animated by {filters}. The console shows the motion. While the console shows this vtlook, it redraws the screen at each refresh. The picture beside the list shows the first frame."
    )
}

/// The label of the motion line in a shader's or a filter's facts beside
/// the list.
pub const MOTION: &str = "motion";

/// The label of the motion line in a vtlook's, a shader's or a filter's
/// detail.
pub const D_MOTION: &str = "Motion";

/// The picture's frame title on the filter line.
pub const SAMPLE_PLAIN: &str = "the sample screen, with no filter";

/// The kind a vtlook's detail names in its title.
pub const VTLOOK: &str = "vtlook";

/// The kind a color map's detail names in its title, and its heading
/// beside the list.
pub const COLOR_MAP: &str = "Color map";

/// The kind a shader's detail names in its title, and its heading beside
/// the list.
pub const SHADER: &str = "Shader";

/// The kind a filter's detail names in its title.
pub const FILTER: &str = "Filter";

/// The paths that draw a filter, short: as "CPU+GPU".
const fn paths(paths: Paths) -> &'static str {
    match (paths.cpu, paths.gpu) {
        (true, true) => "CPU+GPU",
        (false, true) => "GPU",
        (true, false) => "CPU",
        (false, false) => "neither path",
    }
}

/// Whether vtium draws a filter, short, for Find: as "drawn: GPU" or
/// "declared, no shader file".
fn built_short(built: Built) -> String {
    match built {
        Built::Drawn(p) => {
            let paths = paths(p);
            format!("drawn: {paths}")
        }
        Built::Declared => "declared, no shader file".to_owned(),
        Built::Unknown => UNKNOWN.to_owned(),
    }
}

/// A filter's marks in its row of the list, short so the row keeps them:
/// its layer, and the paths that draw it or that it has no shader file,
/// as "spatial: CPU+GPU" or "spatial: no file".
pub fn filter_marks(layer: Layer, built: Built) -> String {
    let layer = layer.word();
    match built {
        Built::Drawn(p) => {
            let paths = paths(p);
            format!("{layer}: {paths}")
        }
        Built::Declared => format!("{layer}: no file"),
        Built::Unknown => format!("{layer}: unknown"),
    }
}

/// A filter's kind and the paths that draw it, after its name beside the
/// list and in its detail: as "spatial filter · CPU+GPU" or "spatial
/// filter · no shader file".
pub fn filter_kind(layer: Layer, built: Built) -> String {
    let layer = layer.word();
    match built {
        Built::Drawn(p) => {
            let paths = paths(p);
            format!("{layer} filter · {paths}")
        }
        Built::Declared => format!("{layer} filter · no shader file"),
        Built::Unknown => format!("{layer} filter · unknown"),
    }
}

/// What vtium does with a filter, in one line beside the list and in its
/// detail.
pub const fn does(built: Built) -> &'static str {
    match built {
        Built::Drawn(Paths {
            cpu: true,
            gpu: true,
        }) => "drawn on the CPU path and the GPU path",
        Built::Drawn(Paths { cpu: false, .. }) => "drawn on the GPU path",
        Built::Drawn(Paths { cpu: true, .. }) => "drawn on the CPU path",
        Built::Declared => "left out: no shader file",
        Built::Unknown => UNKNOWN,
    }
}

/// Where a filter's layer runs, in its detail.
pub const fn layer_runs(layer: Layer) -> &'static str {
    match layer {
        Layer::Color => "color: runs on both paths, after the turn",
        Layer::Spatial => "spatial: runs before the turn. CPU path: only scanlines and mask.",
    }
}

/// The vtlooks that name a filter.
pub fn in_vtlooks(names: &[String]) -> String {
    if names.is_empty() {
        "in no vtlook".to_owned()
    } else {
        let names = names.join(", ");
        format!("in vtlooks {names}")
    }
}

/// A filter's parameter: its kind and range, as in "integer, 2 to 8".
pub fn param_kind(kind: Kind) -> String {
    match kind {
        Kind::Number { min, max } => format!("number, {min} to {max}"),
        Kind::Integer { min, max } => format!("integer, {min} to {max}"),
        Kind::Color => "color, r,g,b".to_owned(),
        Kind::Choice(words) => words.join(", "),
        Kind::Switch => "yes or no".to_owned(),
        Kind::File(suffixes) => {
            let suffixes = suffixes.join(" or ");
            format!("a {suffixes} file")
        }
    }
}

/// A parameter's default as a vtlook writes it, or "none" where it has
/// none and a vtlook that names the filter must set it.
pub fn param_default(default: Option<Given>) -> String {
    match default {
        None => "none".to_owned(),
        Some(Given::Number(n)) => n.to_string(),
        Some(Given::Integer(n)) => n.to_string(),
        Some(Given::Color([r, g, b])) => format!("{r},{g},{b}"),
        Some(Given::Choice(w)) => w.to_owned(),
        Some(Given::Switch(b)) => if b { "yes" } else { "no" }.to_owned(),
    }
}

/// A filter with no parameter.
pub const NO_PARAMS: &str = "no settings";

/// The label in a filter's detail of the layer the filter runs in.
pub const D_LAYER: &str = "Layer";

/// The label in a filter's detail of what vtium does with the filter.
pub const D_DOES: &str = "Does";

/// The heading in a filter's detail over its parameters.
pub const D_SETTINGS: &str = "Settings, with their defaults";

/// The heading in a filter's detail over the vtlooks that name it.
pub const D_NAMED: &str = "vtlooks that name this filter";

/// What a filter's detail says under the heading of the vtlooks that name
/// it while none does.
pub const D_NONE: &str = "none";

/// A shader's dialect, beside it and in its detail.
pub const fn dialect(dialect: Dialect) -> &'static str {
    match dialect {
        Dialect::Vtium => "vtium's own format",
        Dialect::Ghostty => "Ghostty's, which vtium translates",
    }
}

/// Where a shader runs that vtium reads for its filter: on these paths,
/// and, while the shader is not active, once it is.
pub const fn shader_runs(p: Paths, active: bool) -> &'static str {
    match (p.cpu, p.gpu, active) {
        (true, true, true) => "on the CPU and GPU paths",
        (true, true, false) => "on the CPU and GPU paths, once active",
        (false, true, true) => "on the GPU path",
        (false, true, false) => "on the GPU path, once active",
        (true, false, true) => "on the CPU path",
        (true, false, false) => "on the CPU path, once active",
        (false, false, _) => RUNS_NOWHERE,
    }
}

/// Where a shader runs that vtium does not read: one whose header does not
/// read, hidden by another of its name, in the person's own folder or
/// failing the trust rule.
pub const RUNS_NOWHERE: &str = "nowhere: vtium does not read this shader";

/// Where a shader in Ghostty's dialect runs, once it is active: on the GPU
/// path, on a GPU that offers desktop OpenGL. The CPU path leaves it out.
pub const GHOSTTY_RUNS: &str = "on desktop OpenGL GPUs";

/// Where a shader in Ghostty's dialect runs while it is not active.
pub const GHOSTTY_RUNS_INACTIVE: &str = "on desktop OpenGL GPUs, once active";

/// The label in a shader's detail of its line of help.
pub const D_HELP: &str = "Does";

/// The label in a shader's detail of its license.
pub const D_LICENSE: &str = "License";

/// A shader's license where its header names none.
pub const NO_LICENSE: &str = "none named";

/// The label in a shader's detail of how many pixels it reads.
pub const D_PIXELS: &str = "Reads";

/// How many pixels a shader reads for each pixel it writes, in its
/// detail.
pub fn reads_pixels(n: u32) -> String {
    if n == 1 {
        "1 pixel for each pixel that the shader writes".to_owned()
    } else {
        format!("{n} pixels for each pixel that the shader writes")
    }
}

/// The label in a shader's detail of a header that does not read.
pub const D_HEADER: &str = "Header";

/// The first fault of a shader's header that does not read, at `line`.
pub fn header_fault(line: usize, message: &str) -> String {
    format!("error at line {line}: {message}")
}

/// The first fault of a shader file that does not read, at no line.
pub fn file_fault(message: &str) -> String {
    format!("error: {message}")
}

/// What a Ghostty shader's detail says of its header.
pub const NO_HEADER: &str = "none: a shader in Ghostty's dialect has no header";

/// The label of a shader's license in its facts beside the list.
pub const LICENSE: &str = "license";

/// The label of a resource's file in its facts beside the list.
pub const FILE: &str = "file";

/// The label of a resource's state in its facts beside the list.
pub const STATE: &str = "state";

/// The label in a resource's facts beside the list of the looks that use
/// it.
pub const USED_BY: &str = "used by";

/// The label of a shader's dialect in its facts beside the list.
pub const DIALECT: &str = "dialect";

/// The label in a shader's facts beside the list of when the shader runs.
pub const RUNS: &str = "runs";

/// The label of the file in a vtlook's or a resource's detail, capitalized
/// as a detail writes its labels.
pub const D_FILE: &str = "File";

/// The label in a vtlook's detail of whether the vtlook reads.
pub const D_READS: &str = "Reads";

/// The label of the state in a resource's or a filter's detail.
pub const D_STATE: &str = "State";

/// The label of the trust rule's result in a resource's detail.
pub const D_TRUST: &str = "Trust";

/// The label of the dialect in a shader's detail.
pub const D_DIALECT: &str = "Dialect";

/// The label in a shader's detail of when the shader runs.
pub const D_RUNS: &str = "Runs";

/// The label in a vtlook's detail of the requirements the vtlook applies
/// to.
pub const D_REQUIRES: &str = "Requires";

/// The label in a vtlook's detail of the displays the vtlook applies to.
pub const D_DISPLAYS: &str = "Displays";

/// A built-in vtlook's file.
pub const BUILT_IN_FILE: &str = "none: built into vtium";

/// A vtlook that reads.
pub const READS: &str = "without errors";

/// A vtlook that does not read, before its error whole.
pub const DOES_NOT_READ: &str = "with 1 error";

/// What the detail of a vtlook that does not read says it does.
pub const FALLS_BACK: &str = "A display group that names this vtlook draws the built-in vtlook instead. vtium's log says where the error is.";

/// What a hidden preset's file line adds in its detail.
pub const HIDDEN_BY: &str = "overridden by the administrator's vtlook with the same name";

/// What the file line adds in the detail of an administrator's vtlook
/// that hides a preset.
pub const HIDES: &str = "overrides the preset with the same name";

/// The heading in a vtlook's detail over the filters of its color layer.
pub const COLOR_LAYER: &str = "Color layer, in order";

/// The heading in a vtlook's detail over the filters of its spatial
/// layer.
pub const SPATIAL_LAYER: &str = "Spatial layer, in order";

/// The line in a vtlook's detail where the vtlook names no spatial filter.
pub const SPATIAL_LAYER_NONE: &str = "Spatial layer   none";

/// The line in a vtlook's detail where the vtlook names no color filter.
pub const COLOR_LAYER_NONE: &str = "Color layer     none";

/// The heading of the color maps a vtlook names.
pub const MAPS_NAMED: &str = "Color maps used by this vtlook";

/// Where a color map a vtlook names stands.
pub const MAP_MISSING: &str = "✗ not installed";

/// What a vtlook's detail says beside Requires: vtium-config does not
/// show the requirements of the file's `[requires]` section yet.
pub const REQUIRES_NOT_SHOWN: &str = "in the file's [requires] section, not shown here yet";

/// What a vtlook's detail says beside Displays: vtium-config does not
/// show yet which displays meet the vtlook's requirements.
pub const DISPLAYS_NOT_SHOWN: &str = "not shown here yet";

/// What a preset's detail says about changing it.
pub const CHANGE_PRESET: &str = "To change a preset, copy the preset to /etc/vtium/looks with the same name. vtium then reads the copy.";

/// A resource in the person's own folder, in its detail.
pub fn own_detail(kind: &str) -> String {
    let folder = system_folder(kind);
    format!("in your own folder. vtium uses this {kind} only after root copies it into {folder}")
}

/// Where root installs a resource of `kind`.
fn system_folder(kind: &str) -> &'static str {
    if kind == "shader" {
        "/etc/vtium/shaders"
    } else {
        "/etc/vtium/looks"
    }
}

/// Space on the filter line.
pub const SPACE_ON_FILTER: &str =
    "[Space] activates a color map or a shader. Move down to one first.";

/// Space on a vtlook, which is no file to activate.
pub const SPACE_ON_VTLOOK: &str =
    "To use a vtlook, select it on the look's card. No activation is required.";

/// Space on a filter, which is part of vtium.
pub const SPACE_ON_KNOWN: &str =
    "You do not activate a filter. A vtlook names each filter in a section.";

/// Space on a resource in the person's own folder: the line, and what
/// `[F1]` opens behind it, with the file's `path`.
pub fn space_own(kind: &str, path: &str) -> (String, String) {
    let folder = system_folder(kind);
    (
        format!("This {kind} is in your own folder. [F1] says how vtium can use the {kind}."),
        format!(
            "{path} is in your own folder. vtium uses this {kind} only after root copies it into {folder}. Then activate the copy here."
        ),
    )
}

/// Space on a resource that fails the trust rule.
pub fn space_untrusted(kind: &str, why: &str) -> (String, String) {
    (
        format!("Cannot activate this {kind}: the {kind} failed the trust check. [F1] Details"),
        format!(
            "vtium cannot activate this {kind}. The {kind} fails the trust rule. The trust rule: root owns the file and each folder above it, and nobody else can write them. {why}"
        ),
    )
}

/// The question before a resource that looks use is deactivated: what it
/// names, then what each look draws once the change is saved.
pub fn deactivate_question(kind: &str, name: &str, uses: &[(String, Option<String>)]) -> String {
    let mut said = Vec::new();
    for (look, through) in uses {
        match through {
            Some(vtlook) => said.push(format!(
                "{look} uses the {kind} through the vtlook {vtlook}"
            )),
            None => said.push(format!("{look} uses the {kind}")),
        }
    }
    let said = said.join("; ");
    format!(
        "Deactivate the {kind} {name}? {said}. After you save, these looks draw with no filter."
    )
}

/// The name of the change that activates a resource, as Undo and the
/// message line name it.
pub fn activate(name: &str) -> String {
    format!("activate {name}")
}

/// The name of the change that deactivates a resource, as Undo and the
/// message line name it.
pub fn deactivate(name: &str) -> String {
    format!("deactivate {name}")
}

/// What Find says a vtlook is: as "vtlook, preset".
pub fn find_vtlook(from: From) -> String {
    let from = from_whole(from);
    format!("vtlook, {from}")
}

/// What Find says a color map is.
pub const FIND_MAP: &str = "color map";

/// What Find says a shader is, and that it is animated where its header
/// says it reads the time or its previous frame.
pub const fn find_shader(animated: bool) -> &'static str {
    if animated {
        "animated shader"
    } else {
        "shader"
    }
}

/// What Find says a filter is: as "spatial filter, drawn: GPU", or
/// "animated spatial filter, drawn: GPU" for one whose shader reads the
/// time or its previous frame.
pub fn find_filter(layer: Layer, built: Built, animated: bool) -> String {
    let layer = layer.word();
    let state = built_short(built);
    if animated {
        format!("animated {layer} filter, {state}")
    } else {
        format!("{layer} filter, {state}")
    }
}
