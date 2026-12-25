# vtium-config-man

This crate holds the program that writes `vtium-config(1)` in roff. The page is committed in `crates/vtium-config/man/`, and `make install` installs it with the program.

The commands come from vtium-config's command tree, the options from `VALUE_OPTIONS`, the table its parser reads, and the exit statuses from `EXIT_STATUS`. All three are in vtium-config-core. The prose that no table holds is in `templates/vtium-config.1.in`, in the marks that [tools/man](https://github.com/vtium/vtium/blob/main/tools/man/README.md) describes. That crate also holds the roff writer this program uses.

The page carries vtium-config's own version and the day of that version's release, `DATE` in `src/main.rs`. Change `DATE` when you change the version.

Change the code or the template, then run `make man` and commit the page it writes. `make man-check` fails when the committed page is stale.
