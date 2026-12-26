# The checks of vtium-config, and the tools that show its screens.
CARGO_DIR := $(or $(CARGO_TARGET_DIR),target)

# The commit of vtium that Cargo.toml pins, and cargo's checkout of it.
VTIUM_REVISION = $(shell sed -n 's/^vtium-term = .*rev = "\([0-9a-f]*\)".*/\1/p' Cargo.toml)
VTIUM_SOURCE = $(shell cargo metadata --locked --format-version 1 | sed -n 's|.*"manifest_path":"\([^"]*\)/crates/vtium-term/Cargo.toml".*|\1|p')

NEXTEST_VERSION = 0.9.151
NEXTEST_ARGS ?=

.PHONY: help
help: ## List the targets
	@sed -n 's/^\([a-z-]*\):.*## \(.*\)/  \1\t\2/p' $(MAKEFILE_LIST) | expand -t 22

# A program of the pinned vtium, which runs on this tree. VTIUM_SOURCE=DIR
# takes it from another checkout of vtium.
vtium-tool = cargo run -q --locked --release --manifest-path $(VTIUM_SOURCE)/Cargo.toml --target-dir $(CARGO_DIR)/vtium-tools -p $(1) --

.PHONY: check fmt clippy deny test test-default tui-review strings-check claims layout-check man man-check test-build-settings
check: fmt clippy deny test strings-check claims layout-check man-check release-test ## Run every check a pull request needs

fmt: ## Check the format
	cargo fmt --all --check

clippy: ## Check the lints
	cargo clippy --locked --workspace --all-features --all-targets -- -D warnings

# cargo-deny at one version, so that the check judges the same way on every
# machine.
DENY_VERSION = 0.20.2
deny: ## Check the license and the source of every crate in Cargo.lock against deny.toml (needs cargo-deny)
	@v=$$(cargo deny --version 2>/dev/null) || v=; [ "$$v" = "cargo-deny $(DENY_VERSION)" ] || { echo "make deny needs cargo-deny $(DENY_VERSION), and this machine has $${v:-no cargo-deny}. Install it with: cargo install --locked cargo-deny@$(DENY_VERSION)" >&2; exit 1; }
	cargo deny --locked --workspace check bans licenses sources

# The console and the font helper that the tests run, built from the pinned
# vtium. The font helper has to stand beside vtium-config's own binary. Name
# others by their absolute paths in VTIUM_TEST_CONSOLE and
# VTIUM_TEST_FONT_HELPER.
.PHONY: programs
programs:
	cargo build --locked -p vtium --bin vtium -p vtium-font-helper --bin vtium-font-helper

VTIUM_TEST_CONSOLE ?= $(abspath $(CARGO_DIR))/debug/vtium
export VTIUM_TEST_CONSOLE

run-tests = status=0; cargo nextest run --locked --workspace $(1) --no-fail-fast $(NEXTEST_ARGS) || status=1; cargo test --locked --doc --workspace $(1) || status=1; exit $$status

define nextest-version
@cargo nextest --version 2>/dev/null | grep -q '^cargo-nextest $(NEXTEST_VERSION)' || { echo "The tests need cargo-nextest $(NEXTEST_VERSION): cargo install --locked cargo-nextest@$(NEXTEST_VERSION)" >&2; exit 1; }
endef

test: programs ## Run every test and doctest with every feature, tools/tui-review's included (needs cargo-nextest)
	$(nextest-version)
	$(call run-tests,--all-features)

test-default: programs ## Run the same tests in the default build
	$(nextest-version)
	$(call run-tests,)

tui-review: ## Run only the tests of tools/tui-review, which play the design notes' screens again
	cargo test --locked -p vtium-tui-review

test-build-settings: ## Check that a package's defaults reach vtium-config, in a build of their own
	VTIUM_HWACCEL=on VTIUM_DISPLAY_BUFFERS=3 cargo test --locked --target-dir $(CARGO_DIR)/build-settings -p vtium-config-core --lib -- \
		--include-ignored --exact commands::tests::package_defaults_hold_until_vtium_conf_overrides_them

# vtium's words check, run from the pinned vtium on this tree. The dictionary
# and the words to avoid are vtium's. tools/strings here holds only the lists
# of what the check covers.
WORDS := $(CARGO_DIR)/strings-check
strings-check: ## Check the words that vtium-config shows, with vtium's own check
	rm -rf $(WORDS) && mkdir -p $(WORDS)/tools/strings
	ln -s $(CURDIR)/crates $(CURDIR)/docs $(WORDS)/
	ln -s $(CURDIR)/tools/strings/*.tsv $(VTIUM_SOURCE)/tools/strings/dictionary.tsv $(VTIUM_SOURCE)/tools/strings/forbidden.tsv $(WORDS)/tools/strings/
	$(call vtium-tool,vtium-strings) check --root $(WORDS)

# vtium's check of the claim files, run from the pinned vtium on this tree. A
# claim file beside a page, docs/NAME.claims.tsv for docs/NAME.md, lists the
# code that the page rests on. The script's own header says what a row holds.
claims: ## Check that the code which the pages under docs/ rest on is still there, with vtium's own check
	$(VTIUM_SOURCE)/docs/scripts/claims --root $(CURDIR)

# The rules that every screen's layout keeps (docs/design-notes/vtium-config/
# ui-spec/every-screen.md, rules 15 to 18), checked by vtium's own program.
layout-check: ## Check every screen baseline against the layout rules
	$(call vtium-tool,vtium-picture-sheet) --layout-rules --root $(CURDIR)

# The screen baselines, which only the maintainer approves. vtium's own
# programs write them again and make the page to approve them on. The files
# named baseline-stores.conf in this tree say where the baselines are.
.PHONY: bless picture-sheet
bless: export BLESS_REASON = $(value REASON)
bless: programs ## Write the screen baselines again, and list each one that moved as unapproved. STORES='tab-looks screens' names a few, REASON=TEXT gives the reason
	$(nextest-version)
	$(call vtium-tool,vtium-unapproved --bin bless) --date $$(date +%F) --reason "$$BLESS_REASON" $(STORES)

picture-sheet: export SHEET_BASE = $(value BASE)
picture-sheet: export SHEET_HEAD = $(or $(value HEAD),HEAD)
picture-sheet: export SHEET_OUT = $(or $(value OUT),$(CARGO_DIR)/picture-sheet)
picture-sheet: export SHEET_NOTES = $(value NOTES)
picture-sheet: export SHEET_ONLY = $(value ONLY)
picture-sheet: export SHEET_CHANGED = $(value CHANGED)
picture-sheet: export SHEET_APPLY = $(value APPLY)
picture-sheet: ## Write a page of the unapproved baselines and of those that moved after BASE, with a form to approve them (BASE=COMMIT, HEAD=COMMIT, OUT=DIR, NOTES=TSV, ONLY=screens or snapshots, CHANGED=1 for only the moved ones). APPLY=FILE takes the approved rows off the lists
	@if [ -n "$$SHEET_APPLY" ]; then set -- --apply "$$SHEET_APPLY"; \
	elif [ -n "$$SHEET_BASE" ]; then set -- --base "$$SHEET_BASE" --head "$$SHEET_HEAD" --out "$$SHEET_OUT" $${SHEET_NOTES:+--notes "$$SHEET_NOTES"} $${SHEET_ONLY:+--only "$$SHEET_ONLY"} $${SHEET_CHANGED:+--changed}; \
	else echo "make picture-sheet needs BASE=<commit>, or APPLY=<file>" >&2; exit 2; fi; \
	$(call vtium-tool,vtium-picture-sheet) "$$@"

# vtium-config(1), which crates/vtium-config-man writes from vtium-config's
# own lists.
MAN_DIR := crates/vtium-config/man
man: ## Write the man page again
	cargo run -q --locked -p vtium-config-man -- write $(MAN_DIR)

man-check: ## Check that the man page is current, and lint it where mandoc is installed
	cargo run -q --locked -p vtium-config-man -- check $(MAN_DIR)
	@if command -v mandoc >/dev/null; then mandoc -T lint -W warning $(MAN_DIR)/vtium-config.1; \
	else echo "man-check: mandoc is not installed, so the page is not linted"; fi

.PHONY: pin
pin: ## Build with another vtium: REVISION=<the full hash of a commit>
	@echo '$(REVISION)' | grep -qxE '[0-9a-f]{40}' || { echo "make pin takes REVISION=<the full hash of a commit of vtium>" >&2; exit 2; }
	sed -i 's/$(VTIUM_REVISION)/$(REVISION)/' Cargo.toml
	cargo metadata --format-version 1 >/dev/null

# vtium-config, its short name vtcfg, its completion scripts and its man page.
# The scripts are committed, because a cross-built package cannot run the
# binary it builds. zsh reads every name on a script's #compdef line, and bash
# and fish look for a file named after the command, so theirs have a second
# name. vtium-config starts the font helper beside it, which vtium installs.
PREFIX ?= /usr/local
# The copyright notices of the crates that the program links, vtium's own
# among them, whose licenses ask that they go with each copy. vtium's
# tools/vendor/notices writes them, and its docstring says what the file
# holds. A package build has no checkout of vtium, so the vendor archive
# carries the tool. A recipe that unpacks the archive beside this tree names
# the tool in NOTICES_TOOL. cargo fetch gets the crates that a build alone
# leaves out, and downloads nothing in a package build, which has them all.
NOTICES_TOOL = $(or $(wildcard vendor/vtium-notices/notices),$(VTIUM_SOURCE)/tools/vendor/notices)
CRATE_NOTICES = $(CARGO_DIR)/release/crate-notices.txt
.PHONY: build install
build: ## Build vtium-config for release, with the notices of its crates (needs python3)
	cargo build --locked --release -p vtium-config
	cargo fetch --quiet --locked --target "$$(rustc --print host-tuple)"
	$(NOTICES_TOOL) write . $(CRATE_NOTICES) vtium-config

install: ## Install the built vtium-config under PREFIX, within DESTDIR
	@[ -s '$(CRATE_NOTICES)' ] || { echo "make install: no $(CRATE_NOTICES), the notices of the crates that vtium-config links. make build writes it" >&2; exit 1; }
	install -Dm644 $(CRATE_NOTICES) $(DESTDIR)$(PREFIX)/share/licenses/vtium-config/crate-notices.txt
	install -Dm755 $(CARGO_DIR)/release/vtium-config $(DESTDIR)$(PREFIX)/bin/vtium-config
	ln -sfn vtium-config $(DESTDIR)$(PREFIX)/bin/vtcfg
	install -Dm644 crates/vtium-config/completions/_vtium-config $(DESTDIR)$(PREFIX)/share/zsh/site-functions/_vtium-config
	install -Dm644 crates/vtium-config/completions/vtium-config.bash $(DESTDIR)$(PREFIX)/share/bash-completion/completions/vtium-config
	ln -sfn vtium-config $(DESTDIR)$(PREFIX)/share/bash-completion/completions/vtcfg
	install -Dm644 crates/vtium-config/completions/vtium-config.fish $(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/vtium-config.fish
	ln -sfn vtium-config.fish $(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/vtcfg.fish
	install -Dm644 $(MAN_DIR)/vtium-config.1 $(DESTDIR)$(PREFIX)/share/man/man1/vtium-config.1
	ln -sfn vtium-config.1 $(DESTDIR)$(PREFIX)/share/man/man1/vtcfg.1

# The files of a release, and what has to hold before one
# (docs/releasing.md). A name that VERSION does not give holds the commit, so
# that nobody takes a rehearsal's files for a release's.
RELEASE_DIR ?= $(CARGO_DIR)/release-files
.PHONY: release-files release-files-check release-pin release-test
release-files release-files-check: export VTIUM_VENDOR_NAME = vtium-config
release-files release-files-check: export VTIUM_VENDOR_VERSION = $(VERSION)
release-files release-files-check: VERSION ?= $(shell sed -n 's/^version = "\(.*\)"$$/\1/p' Cargo.toml)+$(shell git rev-parse --short=12 HEAD)
# vtium's own script, which reads tools/vendor/recipe.
release-archive = export VTIUM_SOURCE='$(VTIUM_SOURCE)'; "$$VTIUM_SOURCE/tools/vendor/archive" $(1) '$(RELEASE_DIR)'
release-files: ## Write a release's files for the commit HEAD names into RELEASE_DIR=DIR: the source, the crates it builds with, their list and SHA256SUMS
	$(call release-archive,pack)

release-files-check: release-files ## Write a release's files, check them, and build vtium-config from them with no network
	$(call release-archive,check)

release-pin: ## Check that Cargo.toml pins the commit of a released vtium
	tools/release/check pin

release-test: ## Test the checks of a release's tag and pin
	tools/release/test

# What people review the TUI's screens on (tools/tui-review/README.md). None
# is a check.
TUI_SHOTS := $(or $(OUT),$(CARGO_DIR)/tui-shots)
TUI_MACRO_OUT := $(or $(OUT),$(CARGO_DIR)/tui-macro/$(basename $(notdir $(MACRO))))
.PHONY: tui-shots tui-demo tui-macro tui-test
tui-test: export VTIUM_USE_CASE := $(if $(filter command line,$(origin CASE)),$(value CASE))
tui-test: programs ## Run the acceptance cases. CASE=looks/ or a full case name narrows the run
	cargo test --locked -p vtium-config --test scenarios every_use_case -- --nocapture

tui-shots: ## Draw every screen baseline as a PNG, into OUT=DIR (default target/tui-shots)
	rm -rf $(TUI_SHOTS)/bytes
	VTIUM_CONFIG_SHOTS=$(abspath $(TUI_SHOTS))/bytes cargo test --locked -p vtium-config --test screens
	cargo build --locked --release -p vtium-tui-review --bin tui-shots
	$(CARGO_DIR)/release/tui-shots crates/vtium-config/tests/screens $(TUI_SHOTS)/bytes $(TUI_SHOTS)

tui-demo: ## Try vtium-config in a temporary home with sample data. FIXTURE=draft (default), large or book
	cargo build --locked -p vtium-config -p vtium-tui-review --bins
	tools/tui-review/demo $(or $(FIXTURE),draft) $(CARGO_DIR)/debug/tui-demo $(CARGO_DIR)/debug/vtium-config

tui-macro: ## Play MACRO=FILE with no terminal and write each screenshot as text into OUT=DIR (tools/tui-review/README.md)
	@[ -n "$(MACRO)" ] || { echo "make tui-macro takes MACRO=FILE" >&2; exit 2; }
	cargo build --locked -p vtium-tui-review --bin tui-macro
	$(if $(OUT),,rm -rf '$(TUI_MACRO_OUT)')
	$(CARGO_DIR)/debug/tui-macro --macro '$(MACRO)' --out '$(TUI_MACRO_OUT)' $(if $(MACHINE),--machine $(MACHINE)) $(if $(SIZE),--size $(SIZE)) $(if $(CONSOLE),--console $(CONSOLE)) $(ARGS)
