//! The detail that Enter opens on a vtlook, a color map, a shader or a
//! filter, which changes nothing. A vtlook's gives its file, whether it
//! reads or its error whole, its filters by layer in order with their
//! settings, the color maps it names and where each stands, and the looks
//! that use it. A color map's or a shader's gives its file, its state, its
//! trust check and the looks that use it, and a shader's also its header:
//! its line of help, its license, how many pixels it reads, and each
//! parameter with its kind, range and default, or the fault that keeps
//! its header from reading. A filter's gives its layer, what it does,
//! whether vtium draws it and on which paths, each setting with its kind,
//! range and default, and the vtlooks that name it. What vtium-config does
//! not show yet, the requirements and the displays a vtlook applies to,
//! says so. The title stays on the first row while the lines under it
//! scroll.
//!
//! References:
//! - ADR-1403 D10, the node `effects.effect`: a read-only detail, Up and
//!   Down scroll it, Esc goes back.
//! - ADR-1304 D6: a vtlook that does not read gives way to the built-in
//!   vtlook, and the report names the line, the layer, the filter and the
//!   range it needed.
//! - ADR-1304 D7 and D11: the requirements and the displays, slice 7.
//! - ADR-1304 D11, its note of 2026-11-30: a shader's detail shows its
//!   header, parameters and license.
//! - ADR-1304 D3, its note of 2026-11-28: a filter with no shader file
//!   reads in a vtlook, and vtium draws the vtlook without it.
//! - ADR-1305 D8, its note of 2026-12-01: an animated vtlook, shader or
//!   filter says what moves it and what that costs, and the picture shows
//!   its first frame.

use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use vtium_config_core::found::Resource;
use vtium_config_core::found::effects::{Built, From, Header, Known, Vtlook};
use vtium_config_core::ui::Shared;
use vtium_config_widgets::canvas;
use vtium_config_widgets::roles::Role;
use vtium_render::filter::{Declaration, Layer};
use vtium_settings::vtlook::Fault;

use crate::chain::{self, Spans};
use crate::list::{self, Item};
use crate::words;

/// The detail of `item`, each line as spans, the title first. A line
/// wider than `width` is wrapped onto the lines under it, so the detail
/// cuts nothing.
pub fn lines(shared: &Shared, item: Item, width: usize) -> Vec<Spans> {
    let effects = &shared.found.effects;
    let raw = match item {
        Item::Vtlook(i) => effects
            .vtlooks
            .get(i)
            .map_or_else(Vec::new, |v| vtlook(shared, v)),
        Item::Map(_) | Item::Shader(_) => {
            list::resource(effects, item).map_or_else(Vec::new, |r| resource(shared, item, r))
        }
        Item::Filter(_) => list::known(effects, item).map_or_else(Vec::new, |k| known(shared, k)),
    };
    let mut out = Vec::new();
    for line in raw {
        out.extend(wrap(line, width));
    }
    out
}

/// A line of the form label, value, where the label takes ten cells.
fn labelled(label: &str, value: String, role: Role) -> Spans {
    vec![(format!("   {label:<10}"), Role::Dim), (value, role)]
}

/// A vtlook's detail.
fn vtlook(shared: &Shared, v: &Vtlook) -> Vec<Spans> {
    let users = list::vtlook_users(shared, &v.name);
    let mut out = vec![
        vec![
            (
                format!(" {} {}", words::VTLOOK, chain::vtlook_name(v)),
                Role::Heading,
            ),
            (format!(" · {}", words::from_whole(v.from)), Role::Row),
            (format!(" · {}", words::used_by(&users)), Role::Dim),
        ],
        Vec::new(),
    ];
    let file = v.file.as_ref().map_or_else(
        || words::BUILT_IN_FILE.to_owned(),
        |f| canvas::printable(&f.display().to_string()),
    );
    out.push(labelled(words::D_FILE, file, Role::Row));
    let hides = v.from == From::Administrator
        && shared
            .found
            .effects
            .vtlooks
            .iter()
            .any(|p| p.from == From::Preset && p.hidden && p.name == v.name);
    if v.hidden {
        out.push(labelled("", words::HIDDEN_BY.to_owned(), Role::Dim));
    } else if hides {
        out.push(labelled("", words::HIDES.to_owned(), Role::Dim));
    }
    match &v.reads {
        Ok(()) => {
            out.push(labelled(
                words::D_READS,
                words::READS.to_owned(),
                Role::Active,
            ));
            let moving: Vec<String> = v
                .filters
                .iter()
                .filter(|f| f.motion.animated())
                .map(|f| canvas::printable(&f.name))
                .collect();
            if !moving.is_empty() {
                out.push(labelled(
                    words::D_MOTION,
                    words::vtlook_motion(&moving),
                    Role::Row,
                ));
            }
        }
        Err(error) => {
            out.push(labelled(
                words::D_READS,
                words::DOES_NOT_READ.to_owned(),
                Role::Warning,
            ));
            out.push(Vec::new());
            out.push(vec![(format!("   {error}"), Role::Warning)]);
            out.push(Vec::new());
            out.push(vec![(format!(" {}", words::FALLS_BACK), Role::Dim)]);
        }
    }
    out.push(Vec::new());
    for (layer, heading, none) in [
        (
            Layer::Spatial,
            words::SPATIAL_LAYER,
            words::SPATIAL_LAYER_NONE,
        ),
        (Layer::Color, words::COLOR_LAYER, words::COLOR_LAYER_NONE),
    ] {
        let filters: Vec<_> = v.filters.iter().filter(|f| f.layer == layer).collect();
        if filters.is_empty() {
            out.push(vec![(format!(" {none}"), Role::Row)]);
            continue;
        }
        out.push(vec![(format!(" {heading}"), Role::Row)]);
        for (n, f) in filters.iter().enumerate() {
            let head = format!(
                "   {}  {:<10} ",
                n.saturating_add(1),
                canvas::printable(&f.name)
            );
            let set = chain::settings(f);
            out.push(match f.built {
                Built::Drawn(_) => vec![(head, Role::Row), (chain::drawn_settings(f), Role::Row)],
                Built::Declared => vec![
                    (head, Role::Dim),
                    (
                        if set.is_empty() {
                            words::NO_SHADER_FILE.to_owned()
                        } else {
                            format!("{} · {set}", words::NO_SHADER_FILE)
                        },
                        Role::Dim,
                    ),
                ],
                Built::Unknown => vec![
                    (head, Role::Warning),
                    (words::UNKNOWN.to_owned(), Role::Warning),
                ],
            });
        }
    }
    if !v.files.is_empty() {
        out.push(Vec::new());
        out.push(vec![(format!(" {}", words::MAPS_NAMED), Role::Row)]);
        for f in &v.files {
            let path = canvas::printable(&f.display().to_string());
            let (mark, role) = shared
                .found
                .resource(f)
                .map_or((words::MAP_MISSING.to_owned(), Role::Missing), |r| {
                    list::resource_marks(shared, r)
                });
            out.push(vec![(format!("   {path}   "), Role::Row), (mark, role)]);
        }
    }
    if v.from != From::BuiltIn {
        out.push(Vec::new());
        out.push(vec![
            (format!(" {:<10} ", words::D_REQUIRES), Role::Dim),
            (words::REQUIRES_NOT_SHOWN.to_owned(), Role::Dim),
        ]);
        out.push(vec![
            (format!(" {:<10} ", words::D_DISPLAYS), Role::Dim),
            (words::DISPLAYS_NOT_SHOWN.to_owned(), Role::Dim),
        ]);
    }
    if v.from == From::Preset {
        out.push(Vec::new());
        out.push(vec![(format!(" {}", words::CHANGE_PRESET), Role::Dim)]);
    }
    out
}

/// A color map's or a shader's detail.
fn resource(shared: &Shared, item: Item, r: &Resource) -> Vec<Spans> {
    let kind = match item {
        Item::Shader(_) => words::SHADER,
        _ => words::COLOR_MAP,
    };
    let uses = list::uses(shared, r);
    let used: Vec<String> = uses
        .iter()
        .map(|(look, through)| match through {
            Some(v) => words::detail_used_through(look, &canvas::printable(v)),
            None => look.clone(),
        })
        .collect();
    let mut out = vec![
        vec![
            (
                format!(" {kind} {}", canvas::printable(&r.name())),
                Role::Heading,
            ),
            (format!(" · {}", words::used_by(&used)), Role::Dim),
        ],
        Vec::new(),
        labelled(
            words::D_FILE,
            canvas::printable(&r.path.display().to_string()),
            Role::Row,
        ),
    ];
    let (state, role) = chain::state(shared, r);
    out.push(labelled(words::D_STATE, state, role));
    if let Err(why) = &r.trust {
        out.push(labelled(words::D_TRUST, why.clone(), Role::Missing));
    }
    if r.hidden {
        out.push(labelled(
            "",
            words::HIDDEN_BY.replace("vtlook", kind),
            Role::Dim,
        ));
    }
    if let Item::Shader(i) = item
        && let Some(s) = shared.found.effects.shaders.get(i)
    {
        out.push(labelled(
            words::D_DIALECT,
            words::dialect(s.dialect).to_owned(),
            Role::Row,
        ));
        out.push(labelled(
            words::D_RUNS,
            list::shader_runs(shared, i),
            Role::Row,
        ));
        out.extend(header(s.header.as_ref()));
    }
    out
}

/// A shader's header in its detail: its line of help, its license, how
/// many pixels it reads and each parameter; or the fault that keeps it
/// from reading; or, for a shader in Ghostty's dialect, that it has none.
fn header(header: Option<&Result<Header, Fault>>) -> Vec<Spans> {
    let h = match header {
        None => {
            return vec![labelled(
                words::D_HEADER,
                words::NO_HEADER.to_owned(),
                Role::Dim,
            )];
        }
        Some(Err(fault)) => {
            let message = canvas::printable(&fault.message);
            let said = match fault.line {
                Some(line) => words::header_fault(line, &message),
                None => words::file_fault(&message),
            };
            return vec![labelled(words::D_HEADER, said, Role::Warning)];
        }
        Some(Ok(h)) => h,
    };
    let d = h.declaration;
    let mut out = vec![
        labelled(words::D_HELP, canvas::printable(d.help), Role::Row),
        labelled(words::D_LICENSE, chain::license(h), Role::Row),
        labelled(words::D_PIXELS, words::reads_pixels(h.reads), Role::Row),
    ];
    if h.motion.animated() {
        out.push(labelled(
            words::D_MOTION,
            words::shader_motion(h.motion),
            Role::Row,
        ));
    }
    out.push(Vec::new());
    out.extend(settings(d));
    out
}

/// A declaration's settings, under their heading, each with its default,
/// its kind and range, and its help.
fn settings(d: &Declaration) -> Vec<Spans> {
    let mut out = vec![vec![(format!(" {}", words::D_SETTINGS), Role::Row)]];
    if d.params.is_empty() {
        out.push(vec![(format!("   {}", words::NO_PARAMS), Role::Dim)]);
    }
    for p in d.params {
        out.push(vec![
            (
                format!(
                    "   {:<10} {:<8} ",
                    canvas::printable(p.name),
                    canvas::printable(&words::param_default(p.default))
                ),
                Role::Row,
            ),
            (
                canvas::printable(&format!("{}: {}", words::param_kind(p.kind), p.help)),
                Role::Dim,
            ),
        ]);
    }
    out
}

/// A filter's detail.
fn known(shared: &Shared, k: &Known) -> Vec<Spans> {
    let d = k.declaration;
    let drawn = matches!(k.built, Built::Drawn(_));
    let naming = list::naming(&shared.found.effects, k);
    let mut out = vec![
        vec![
            (
                format!(" {} {}", words::FILTER, canvas::printable(d.name)),
                Role::Heading,
            ),
            (
                format!(" · {}", words::filter_kind(d.layer, k.built)),
                Role::Row,
            ),
            (format!(" · {}", words::in_vtlooks(&naming)), Role::Dim),
        ],
        Vec::new(),
        labelled(
            words::D_LAYER,
            words::layer_runs(d.layer).to_owned(),
            Role::Row,
        ),
        labelled(words::D_DOES, canvas::printable(d.help), Role::Row),
        labelled(
            words::D_STATE,
            words::does(k.built).to_owned(),
            if drawn { Role::Active } else { Role::Dim },
        ),
    ];
    if k.motion.animated() {
        out.push(labelled(
            words::D_MOTION,
            words::shader_motion(k.motion),
            Role::Row,
        ));
    }
    if let Some(file) = &k.file {
        out.push(labelled(
            words::D_FILE,
            canvas::printable(&file.display().to_string()),
            Role::Row,
        ));
    }
    out.push(Vec::new());
    out.extend(settings(d));
    out.push(Vec::new());
    out.push(vec![(format!(" {}", words::D_NAMED), Role::Row)]);
    if naming.is_empty() {
        out.push(vec![(format!("   {}", words::D_NONE), Role::Dim)]);
    }
    for name in naming {
        out.push(vec![(format!("   {name}"), Role::Row)]);
    }
    out
}

/// `line` in lines of `width` cells: whole where it fits. A field, whose
/// first span is its label padded out to its value's column, wraps its
/// value inside that column, so no part of the value goes on under the
/// label. Any other line breaks between words, each line under the first
/// taking the first span's indent.
///
/// References:
/// - The UI spec's every-screen.md, rule 15: a text wraps inside its
///   column, and never runs under the next column.
pub(crate) fn wrap(line: Spans, width: usize) -> Vec<Spans> {
    let total: usize = line.iter().map(|(t, _)| canvas::cells(t)).sum();
    if total <= width {
        return vec![line];
    }
    if let Some(column) = value_column(&line).filter(|c| *c <= width / 2) {
        let mut value = line;
        let label = value.remove(0);
        let room = width.saturating_sub(column);
        let lines: Vec<Spans> = match value.as_slice() {
            // one span, such as a path, breaks inside a word that is
            // wider than the column
            [(text, role)] => canvas::wrap(text, room, usize::MAX)
                .into_iter()
                .map(|t| vec![(t, *role)])
                .collect(),
            _ => canvas::wrap_spans(value, room, 0),
        };
        return lines
            .into_iter()
            .enumerate()
            .map(|(i, mut l)| {
                let head = if i == 0 {
                    label.clone()
                } else {
                    (" ".repeat(column), label.1)
                };
                l.insert(0, head);
                l
            })
            .collect();
    }
    let indent = line
        .first()
        .map_or(0, |(t, _)| t.chars().take_while(|c| *c == ' ').count());
    canvas::wrap_spans(line, width, indent)
}

/// The column where a field's value starts: the width of its first span,
/// where that span is a label padded with spaces and a value follows it.
fn value_column(line: &Spans) -> Option<usize> {
    let (first, _) = line.first()?;
    (line.len() > 1 && first.ends_with(' ')).then(|| canvas::cells(first))
}

/// The most the detail scrolls: its lines under the title less those the
/// area shows.
pub fn last_top(lines: usize, area: Rect) -> usize {
    lines
        .saturating_sub(1)
        .saturating_sub(usize::from(area.height.saturating_sub(1)))
}

/// Draws the detail into `area`, its title on the first row and the
/// lines under it from `top`.
pub fn draw(lines: &[Spans], top: usize, buf: &mut Buffer, area: Rect, color: bool) {
    let rows = lines
        .iter()
        .take(1)
        .chain(lines.iter().skip(1).skip(top))
        .take(usize::from(area.height));
    for (y, line) in rows.enumerate() {
        put_spans(
            buf,
            area,
            u16::try_from(y).unwrap_or(u16::MAX),
            0,
            line,
            color,
        );
    }
}

/// Writes `line`'s spans from column `x` of row `y` of `area`, cut at its
/// right edge.
pub fn put_spans(buf: &mut Buffer, area: Rect, y: u16, x: usize, line: &Spans, color: bool) {
    let mut at = x;
    for (text, role) in line {
        at = list::put(buf, area, at, y, text, *role, color);
    }
}
