# Build and run vtium-config

Run every command on this page from the top of your checkout, as yourself. None of them needs root.

## Build it

Building needs Rust, and the headers of libudev and libxkbcommon. The file `rust-toolchain.toml` names the Rust toolchain, and rustup installs it the first time you run cargo in the checkout.

```sh
make programs
cargo build --workspace
```

`make programs` builds two programs of [vtium](https://github.com/vtium/vtium), at the commit that `Cargo.toml` pins: the console `vtium` and the font helper `vtium-font-helper`. vtium-config starts the font helper that stands beside its own binary, so the previews need it there. The debug binaries land in `target/debug/`, or in `$CARGO_TARGET_DIR/debug/` when you set that variable.

## Look at the screens with sample data

```sh
make tui-demo
```

This opens the full-screen editor, the TUI, on a stand-in machine in a throwaway home directory, and removes the directory when you quit. `FIXTURE=large` opens a machine with many displays and fonts, and `FIXTURE=book` opens the laptop of the design notes. The demo has no font helper, so its previews show text in place of pictures. See [tools/tui-review/README.md](../../tools/tui-review/README.md) for details.

## Run it against a throwaway configuration

vtium-config reads `/etc/vtium/vtium.conf`, and it keeps your drafts under `~/.config/vtium/` and `~/.local/state/vtium/`. To try a change without touching either, point it at a scratch directory. The option `--configdir` takes the place of `/etc/vtium`, and the XDG variables move the drafts:

```sh
scratch=$(mktemp -d)
mkdir "$scratch/etc"
export XDG_CONFIG_HOME=$scratch/config XDG_STATE_HOME=$scratch/state XDG_DATA_HOME=$scratch/data XDG_CACHE_HOME=$scratch/cache
cargo run -q -p vtium-config -- --configdir "$scratch/etc" tui
```

Leave `HOME` as it is, because rustup finds its toolchains under `HOME`. With a new `HOME`, the first `cargo run` downloads the whole toolchain again.

The commands of the command line take the same option. For example, this writes a draft in the scratch directory and reads the setting back:

```sh
cargo run -q -p vtium-config -- --configdir "$scratch/etc" --vtium target/debug/vtium set font-size 20
cargo run -q -p vtium-config -- --configdir "$scratch/etc" get font-size
```

`--vtium` names the console that checks the draft. Without the option, vtium-config runs the installed `/usr/bin/vtium`, and says so when there is none.

`cargo run -q -p vtium-config -- --help` lists every command. Save in the TUI and the command `install` both run `sudo vtium-config apply` to write the configuration as root, so leave them out of a throwaway run. A draft is enough to see every screen. Remove the scratch directory with `rm -rf "$scratch"` when you are done.

## Play the acceptance cases

An acceptance case is a file under `crates/vtium-config/tests/acceptance/` that states a task in a person's words, with the machine it starts on and the results it expects. `make tui-test` plays the cases with the real binary, on a stand-in machine and a stand-in console:

```sh
make tui-test
make tui-test CASE=looks/
make tui-test CASE=looks/try-a-size-of-a-look-on-the-console
```

`CASE` takes the start of a path under that folder, without the `.case` suffix. See [tools/use-cases/README.md](../../tools/use-cases/README.md) for the format of a case. The runs that play the cases on a real console in a virtual machine are not in this repository yet, and [issue 11](https://github.com/vtium/vtium-config/issues/11) tracks them.

## Stage an installation

```sh
make build
make install DESTDIR=DIR PREFIX=/usr
```

`make build` builds the release binary and collects the notices of its crates. `make install` then puts the files that a package ships under `DIR`: the program and its short name `vtcfg`, the man page, the completion scripts and the notices.

Next: [Find a string and edit it](find-a-string.md).
