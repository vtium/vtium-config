//! Text on the four cards and in the exported metadata.

/// Each consecutive pair appears on either side of a diamond.
pub(super) const VOICES: &[&str] = &[
    "Many voices, one console",
    "多种声音，一个控制台",
    "أصوات كثيرة، طرفية واحدة",
    "Много голосов, одна консоль",
    "多くの声、ひとつの端末",
    "Πολλές φωνές, μία κονσόλα",
    "여러 목소리, 하나의 콘솔",
    "קולות רבים, מסוף אחד",
    "Muchas voces, una consola",
    "Բազում ձայներ, մեկ վահանակ",
    "ბევრი ხმა, ერთი კონსოლი",
    "Multe voci, o singură consolă",
    "Çox səs, bir konsol",
    "Muitas vozes, um console",
    "صداهای بسیار، یک پایانه",
    "Sok hang, egy konzol",
    "Nhiều tiếng nói, một bảng điều khiển",
    "Багато голосів, одна консоль",
    "Sauti nyingi, konsoli moja",
    "Viele Stimmen, eine Konsole",
    "ብዙ ድምፆች፣ አንድ ኮንሶል",
    "Beaucoup de voix, une console",
    "Llawer o leisiau, un consol",
    "Бројни гласови, једна конзола",
    "Molte voci, una console",
    "Margar raddir, ein stjórnstöð",
    "Banyak suara, satu konsol",
    "Multaj voĉoj, unu konzolo",
    "Wiele głosów, jedna konsola",
    "Ahots asko, kontsola bat",
    "Birçok ses, tek konsol",
    "Daudz balsu, viena konsole",
    "Олон дуу хоолой, нэг консол",
    "Daug balsų, viena konsolė",
    "Många röster, en konsol",
    "Veel stemmen, één console",
    "Moitas voces, unha consola",
    "Monia ääniä, yksi konsoli",
    "Moltes veus, una consola",
    "Mnoho hlasů, jedna konzole",
];

/// The source of the first two letters, underlined in the footer.
pub(super) const VIDEO: &str = "video terminal";
/// The reference to glass in the footer.
pub(super) const GLASS: &str = "vitrify";
/// Title of the artwork in the SAUCE record.
pub(super) const TITLE: &[u8] = b"VTium Spectrum";
/// Hybrid SAUCE comment for readers that assume CP437.
pub(super) const COMMENT: &[u8] = b"UTF-8 / VTium / Cullet Mono / truecolor / DEC line sizes";
