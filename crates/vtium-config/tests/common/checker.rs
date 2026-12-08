//! The stand-in console that the tests check a draft with, in place of
//! `vtium check-config`.
//!
//! It reads its arguments the way `vtium check-config` does: `--configdir
//! DIR`, any number of `--with-frit FILE`, `--without-frit NAME`,
//! `--with-palette FILE`, `--without-palette NAME` and `--with-active
//! PATH`, and `--no-devices`, in any order, and the vtium.conf it checks
//! as the one word that is no option, or `DIR/vtium.conf` without one. It
//! names each line that holds `BAD`, in that file and in each
//! `--with-frit` and `--with-palette` file, as an error, and refuses a
//! `--with-frit` that is not a regular file named `NAME.vtfrit` and a
//! `--with-palette` that is not a regular file named `NAME.palette`.
//!
//! As the real check does, it reads each font set that the file names
//! with `font-name`: the `--with-frit` file of that name, or else the
//! installed one in the folder `font-frits` names, `DIR/fonts` without
//! it, unless `--without-frit` names the font set. Each font file that a
//! `source=` line of the kinds `bdf:`, `file:`, `hex:` and `outline:`
//! names by its path, that exists, and that neither `DIR/batch.conf`
//! lists nor `--with-active` names is not active, and the stand-in names
//! it. It exits 1 when it found an error, 6 when all it found are fonts
//! that are not active, and notes `FILE: checked` and exits 0 when it
//! found nothing.
//!
//! References:
//! - ADR-1403 D8, "A draft's font set changes": the check reads the font set files and the color scheme files a draft adds or replaces through `--with-frit` and `--with-palette`.
//! - ADR-1205 D4: a font draws only while the batch lists it, and the check of a draft counts each resource the draft activates as active through `--with-active`.
//! - ADR-1204 D7: the exit status of a check that found only missing fonts.

/// The stand-in's script, which a test writes as an executable `vtium`.
pub const CHECKER: &str = r#"#!/bin/sh
[ "$1" = check-config ] || exit 9
shift
configdir=/etc/vtium
file=
failed=
missing=
active=
with_frits=
without_frits=
bad() {
  for n in $(grep -n BAD "$1" | cut -d: -f1); do
    echo "$1:$n: BAD is not a key vtium reads" >&2
    failed=1
  done
}
frit() {
  case "${1##*/}" in
    ?*.vtfrit) [ -f "$1" ] ;;
    *) false ;;
  esac || {
    echo "--with-frit \"$1\" is not a font set file." >&2
    failed=1
    return
  }
  bad "$1"
}
palette() {
  case "${1##*/}" in
    ?*.palette) [ -f "$1" ] ;;
    *) false ;;
  esac || {
    echo "--with-palette \"$1\" is not a color scheme file." >&2
    failed=1
    return
  }
  bad "$1"
}
# the font files each font set that vtium.conf names reads by their
# paths, each named where neither batch.conf lists it nor --with-active
# names it; a font file that does not exist is the font helper's to judge
inactive() {
  frits=$(sed -n 's/^[[:space:]]*font-frits[[:space:]]*=[[:space:]]*//p' "$file" | tail -n 1)
  [ -n "$frits" ] || frits="$configdir/fonts"
  for name in $(sed -n 's/^[[:space:]]*font-name[[:space:]]*=[[:space:]]*\([^[:space:]#]*\).*/\1/p' "$file" | sort -u); do
    set_file=
    for f in $with_frits; do
      [ "${f##*/}" = "$name.vtfrit" ] && set_file="$f"
    done
    if [ -z "$set_file" ]; then
      printf '%s\n' "$without_frits" | grep -qxF "$name" && continue
      set_file="$frits/$name.vtfrit"
    fi
    [ -f "$set_file" ] || continue
    n=0
    while IFS= read -r line || [ -n "$line" ]; do
      n=$((n + 1))
      font=$(printf '%s\n' "${line%%#*}" | sed -n -E 's/^[[:space:]]*source[[:space:]]*=[[:space:]]*(bdf|file|hex|outline):(\/.*[^[:space:]])[[:space:]]*$/\2/p')
      [ -n "$font" ] && [ -e "$font" ] || continue
      grep -qxF "$font" "$configdir/batch.conf" 2>/dev/null && continue
      printf '%s\n' "$active" | grep -qxF "$font" && continue
      echo "$set_file:$n: The font $font is not active" >&2
      missing=1
    done < "$set_file"
  done
}
while [ $# -gt 0 ]; do
  case "$1" in
    --configdir|--with-frit|--without-frit|--with-palette|--without-palette|--with-active)
      [ $# -ge 2 ] || { echo "$1 needs a value" >&2; exit 1; }
      case "$1" in
        --configdir) configdir="$2" ;;
        --with-frit) frit "$2"; with_frits="$with_frits $2" ;;
        --without-frit) without_frits="$without_frits
$2" ;;
        --with-palette) palette "$2" ;;
        --with-active) active="$active
$2" ;;
      esac
      shift 2 ;;
    --configdir=*) configdir="${1#*=}"; shift ;;
    --with-frit=*) frit "${1#*=}"; with_frits="$with_frits ${1#*=}"; shift ;;
    --without-frit=*) without_frits="$without_frits
${1#*=}"; shift ;;
    --with-palette=*) palette "${1#*=}"; shift ;;
    --with-active=*) active="$active
${1#*=}"; shift ;;
    --without-palette=*|--no-devices) shift ;;
    -*) echo "unknown option $1" >&2; exit 1 ;;
    *)
      [ -z "$file" ] || { echo "a second file $1" >&2; exit 1; }
      file="$1"; shift ;;
  esac
done
[ -n "$file" ] || file="$configdir/vtium.conf"
inactive
bad=$(grep -n BAD "$file" | cut -d: -f1)
if [ -n "$bad" ]; then
  for n in $bad; do
    echo "$file:$n: BAD is not a key vtium reads" >&2
  done
  exit 1
fi
[ -z "$failed" ] || exit 1
[ -z "$missing" ] || exit 6
echo "$file: checked"
"#;
