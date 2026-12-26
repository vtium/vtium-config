# vtium-config

The configuration tool of [vtium](https://github.com/vtium/vtium), a terminal for the Linux console. You can choose fonts, colors and effects, place terminals on displays, and check a change before it is installed, in a full-screen editor or with commands.

You can run it as `vtium config`, `vtium-config` or `vtcfg`. [Configure VTium](https://github.com/vtium/vtium/blob/main/docs/configure.md) is the guide for people who use it.

```sh
make build                      # build it for release
make tui-demo                   # try it in a temporary home, with sample data
make check                      # run every check
```

Building needs libudev and libxkbcommon, with their headers, and the checks need [cargo-nextest](https://nexte.st) and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny). There is no release here yet. vtium's own releases carry vtium-config until there is one, and [Releasing](docs/releasing.md) says how one is made and how to check its files.

## What is here

| Folder | What it holds |
|---|---|
| [`crates/vtium-config`](crates/vtium-config/README.md) | The program, and the tests that run all of it |
| `crates/vtium-config-core` | The drafts, the checks, the installs and the commands |
| `crates/vtium-config-tui`, `-widgets`, `-tab-*` | The full-screen editor: its shell, its frame and keys, and its six tabs |
| `crates/vtium-config-macro` | The short scripts that drive the editor |
| `crates/vtium-config-man` | The program that writes the man page |
| [`crates/vtium-spectrum`](crates/vtium-spectrum/README.md) | The animation of the About screen |
| [`tools/use-cases`](tools/use-cases/README.md) | The reader of the acceptance test cases |
| [`tools/tui-review`](tools/tui-review/README.md) | Pictures and demonstrations of the editor, for the people who review it |
| [`docs/contributing`](docs/contributing/index.md) | How to build and run it, find a string, and check a change |
| [`docs/design-notes/vtium-config`](docs/design-notes/vtium-config/index.md) | How the editor should look and behave, screen by screen |

## How it depends on vtium

vtium-config reads and writes the files that vtium reads, so it is built with vtium's own crates for settings, fonts, devices and drawing. The root `Cargo.toml` names one commit of vtium for all of them. `make pin REVISION=<commit>` moves every one to another commit.

At run time, vtium-config starts two programs that vtium installs: the font helper, which stands beside it, and the console, which checks a configuration.

## History

The history before 25 December 2026 comes from vtium's repository, where these files lived. Moving it left the commits' signatures behind and gave each commit a new hash. A number such as #586 in an old commit names [an issue or pull request of vtium](https://github.com/vtium/vtium/issues), and a comment that names an ADR below 2200 means [vtium's decision records](https://github.com/vtium/vtium/tree/main/docs/architecture).

## License

vtium-config is under the [MIT license](LICENSE). [NOTICES](NOTICES) covers what comes from others.
