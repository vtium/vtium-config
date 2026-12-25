# VTium Spectrum

A beam of light crosses the glass and a page of ten voices. The diamond in each row stays still while the words on either side change. A page lasts 7.68 seconds. The four pages take about 31 seconds.

![Four pages of Many voices, one console in Cullet Mono and its fallback fonts](https://github.com/vtium/vtium/raw/main/tools/gallery/prism/spectrum/160.gif)

## Play on a vtium console

Run `vtium-config --help about` on the console’s main screen to play all four pages once. Press any key to stop. The command returns to the main screen and prints the banner. For plain text use `NO_COLOR=1 vtium-config --help about`. See [The About screen](../vtium-config/README.md#the-about-screen) for terminal requirements.

From the workspace root, build the standalone program. Play draws over the current screen. Use a spare shell with at least 80 columns and 25 rows. The player chooses 160×50 when it fits. It checks that the terminal sets `TERM_PROGRAM=vtium` and that `NO_COLOR` is unset.

```sh
cargo build --release -p vtium-spectrum
target/release/vtium-spectrum play
target/release/vtium-spectrum loop 80 turn
```

The first command after the build shows one cycle. The second turns the stone once per page and repeats until you press Ctrl+C. Leave out `turn` for a steady stone with a moving highlight.

## Save a still

```sh
target/release/vtium-spectrum ans 160 2 > spectrum-2.ans
target/release/vtium-spectrum cp437 80 > classic.ans
target/release/vtium-spectrum sample 160 2 > frame.vt
```

* `ans` saves a hybrid file. Its payload contains UTF-8 text, true color and DEC line sizes. The [SAUCE](https://www.acid.org/info/sauce/sauce.htm) record gives the byte count and grid size. Its comment identifies the encoding. Readers that assume CP437 will misread the text.
* `cp437` saves a single page for classic ANSI readers, including `vt art` of vtium-tools. It uses IBM VGA blocks, 16 colors, bright backgrounds and captions that fit the code page.
* `sample` writes just the terminal commands and text. Use this stream to compare terminals. Keep the binary metadata of the two .ans files out of the terminal.

Both `ans` and `sample` accept a page number from 1 to 4 after the size and optional `turn`. The default is page 1. The [gallery](https://github.com/vtium/vtium/tree/main/tools/gallery/prism/spectrum) has examples of both formats.

## Use the library

`Grid::Compact` and `Grid::Large` provide `size()`, `frame(tick, turn)`, `ansi(tick, turn)` and `cp437()`. A tick lasts 80 ms in the player. The caller owns timing and output. The library reads the widths of both captions from vtium-term. It sends right-to-left text in logical order. The large edition draws each caption twice as the upper and lower halves of a DEC double-height line.

## Check the font

```sh
cargo test -p vtium-spectrum
cargo test --release -p vtium-spectrum --example spectrum -- --include-ignored
cargo run --release -p vtium-spectrum --example spectrum -- png 160 > spectrum.png
```

The crate tests check alignment, reading direction and file contents. The last two need the pinned fonts that `make specimens-fonts` fetches in vtium's repository. The example's own test draws each page through the console renderer with the pinned Cullet Mono installation and its fallback fonts. It checks the font for each caption cell and looks for ink in that cell. These checks cannot judge a translation or a letter shape.

To record the large edition, replace `png 160` with `rgb 160` and read the output as 1280×950 RGB24 at 12.5 frames per second. The small edition uses 640×475. Append `turn` for the rotating version.
