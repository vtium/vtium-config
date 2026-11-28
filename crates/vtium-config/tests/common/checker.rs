//! The stand-in console that the tests check a draft with, in place of
//! `vtium check-config`.
//!
//! It reads its arguments the way `vtium check-config` does: `--configdir
//! DIR`, any number of `--with-frit FILE`, `--without-frit NAME`,
//! `--with-palette FILE` and `--without-palette NAME`, and `--no-devices`,
//! in any order, and the vtium.conf it checks as the one word that is no
//! option, or `DIR/vtium.conf` without one. It names each line that holds
//! `BAD`, in that file and in each `--with-frit` and `--with-palette`
//! file, as an error, and refuses a `--with-frit` that is not a regular
//! file named `NAME.vtfrit` and a `--with-palette` that is not a regular
//! file named `NAME.palette`. It exits 1 when it found an error, and notes
//! `FILE: checked` and exits 0 when it found none.
//!
//! References:
//! - ADR-1403 D8, "A draft's font set changes": the check reads the font set files and the color scheme files a draft adds or replaces through `--with-frit` and `--with-palette`.

/// The stand-in's script, which a test writes as an executable `vtium`.
pub const CHECKER: &str = r#"#!/bin/sh
[ "$1" = check-config ] || exit 9
shift
configdir=/etc/vtium
file=
failed=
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
while [ $# -gt 0 ]; do
  case "$1" in
    --configdir|--with-frit|--without-frit|--with-palette|--without-palette)
      [ $# -ge 2 ] || { echo "$1 needs a value" >&2; exit 1; }
      case "$1" in
        --configdir) configdir="$2" ;;
        --with-frit) frit "$2" ;;
        --with-palette) palette "$2" ;;
      esac
      shift 2 ;;
    --configdir=*) configdir="${1#*=}"; shift ;;
    --with-frit=*) frit "${1#*=}"; shift ;;
    --with-palette=*) palette "${1#*=}"; shift ;;
    --without-frit=*|--without-palette=*|--no-devices) shift ;;
    -*) echo "unknown option $1" >&2; exit 1 ;;
    *)
      [ -z "$file" ] || { echo "a second file $1" >&2; exit 1; }
      file="$1"; shift ;;
  esac
done
[ -n "$file" ] || file="$configdir/vtium.conf"
bad=$(grep -n BAD "$file" | cut -d: -f1)
if [ -n "$bad" ]; then
  for n in $bad; do
    echo "$file:$n: BAD is not a key vtium reads" >&2
  done
  exit 1
fi
[ -z "$failed" ] || exit 1
echo "$file: checked"
"#;
