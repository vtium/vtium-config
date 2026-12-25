# vtium-config's own make rules: its release build, what make install and make
# install-tree stage of it, its man page, its tests' extra builds and the
# tui-* targets. The Makefile at the root of the checkout includes this file
# when it exists, and says there what each name it reads from here means. make
# runs from the root, so every path here starts there.

CONFIG_RELEASE := $(RELEASE_DIR)/vtium-config
HELPER_GOAL := config-release
ADDED_PACKAGES := -p vtium-config
# vtium-config builds separately, without the console's features.
# Pass the minspec order on a build with no explicit font or features.
added_settings = $(build_settings)$(if $(strip $(DEFAULT_FONT) $(FEATURES)),,VTIUM_DEFAULT_FONT=terminus )
ifeq ($(origin VTIUM_CONFIG_BIN),undefined)
VTIUM_CONFIG_BIN := $(CONFIG_RELEASE)
endif
vt_config_build := $(if $(filter $(CONFIG_RELEASE),$(VTIUM_CONFIG_BIN)),config-release)
MENU_BUILD := '  make tui-demo                 Try vtium-config with a temporary home'
MENU_CHECK := '  make tui-test CASE=looks/     Test Looks locally without a VM'
MENU_CONSOLE := '  make tier3 CASE=looks/        Test Looks in the guest'
MENU_TOPIC := tui

.PHONY: config-release
config-release: ## Build vtium-config, the configuration tool, and vtium-font-helper, the font helper, for INSTALL_TARGET (default x86_64-unknown-linux-gnu) against its glibc 2.36 sysroot, target/INSTALL_TARGET/release/vtium-config and vtium-font-helper
	$(added_settings)cargo build --release -p vtium-config -p vtium-font-helper --target $(INSTALL_TARGET)
	$(call check-glibc,$(CONFIG_RELEASE))
	$(call check-glibc,$(FONT_HELPER_RELEASE))

# install-completions,SHARE installs vtium-config's completion scripts under
# SHARE, the data folder, /usr/share for a system, where zsh, bash and fish
# look for the completions packages ship. The scripts are committed under
# crates/vtium-config/completions/, because a cross-built package cannot
# run the binary it builds, and a test fails when one differs from what
# vtium-config completion SHELL prints. zsh reads every name a script
# lists on its #compdef line, while bash and fish load a command's
# completion from a file named after the command, so bash's and fish's
# script is linked under vtcfg too.
#
# References:
# - ADR-1407 D8, "Where the scripts go".
# - ADR-1407 D9: the second name vtcfg, whose completion the scripts give.
COMPLETIONS := crates/vtium-config/completions
define install-completions
install -Dm644 $(COMPLETIONS)/_vtium-config $(1)/zsh/site-functions/_vtium-config
install -Dm644 $(COMPLETIONS)/vtium-config.bash $(1)/bash-completion/completions/vtium-config
ln -sfn vtium-config $(1)/bash-completion/completions/vtcfg
install -Dm644 $(COMPLETIONS)/vtium-config.fish $(1)/fish/vendor_completions.d/vtium-config.fish
ln -sfn vtium-config.fish $(1)/fish/vendor_completions.d/vtcfg.fish
endef

# vtium-config, its short name vtcfg, a link to it, its completion scripts and
# its man page, with vtcfg.1 a link to it. The Makefile describes the
# arguments.
define install-added
install -Dm755 $(1)/vtium-config $(2)/bin/vtium-config
$(if $(3),$(call check-machine,$(2)/bin/vtium-config))
$(if $(3),$(call check-glibc,$(2)/bin/vtium-config))
ln -sfn vtium-config $(2)/bin/vtcfg
$(call install-completions,$(2)/share)
install -Dm644 -t $(2)/share/man/man1 $(CONFIG_MAN_DIR)/vtium-config.1
ln -sfn vtium-config.1 $(2)/share/man/man1/vtcfg.1
endef

# vtium-config(1), committed in CONFIG_MAN_DIR. crates/vtium-config-man
# writes it from vtium-config's own lists, with the roff writer of tools/man.
# make man and make man-check, which lints the page with the console's, run
# these two targets first.
CONFIG_MAN_DIR := crates/vtium-config/man
ADDED_MAN_PAGES := $(CONFIG_MAN_DIR)/vtium-config.1
.PHONY: config-man config-man-check
man: config-man
config-man:
	cargo run -q -p vtium-config-man -- write $(CONFIG_MAN_DIR)

man-check: config-man-check
config-man-check:
	cargo run -q -p vtium-config-man -- check $(CONFIG_MAN_DIR)

# The vtium-config that tools/vt/tests/test_locale.py runs the locale scripts
# with: a debug build that reads VTIUM_CONFIG_SYSTEM_ROOT.
.PHONY: config-test-build
test-tools: config-test-build
config-test-build:
	cargo build -q -p vtium-config --bin vtium-config --features vtium-config-core/test-hooks

# vtium-config's part of make test-build-settings: the package's defaults
# reach vtium-config get and the Settings tab.
.PHONY: config-build-settings
test-build-settings: config-build-settings
config-build-settings:
	VTIUM_HWACCEL=on VTIUM_DISPLAY_BUFFERS=3 $(call build-dir,$(BUILD_SETTINGS_TARGET)) \
		cargo test -q --target-dir $(BUILD_SETTINGS_TARGET) -p vtium-config-core --lib -- \
		--include-ignored --exact \
		commands::tests::package_defaults_hold_until_vtium_conf_overrides_them

# What the maintainer reviews vtium-config's TUI screen baselines and the
# design notes book on (tools/tui-review/README.md); none is a gate.
# tui-shots plays the bytes the baseline tests capture through vtium's
# renderer into PNGs; tui-demo opens the TUI on the baselines' fixtures or the
# book's laptop in a throwaway home that tools/tui-review/demo removes
# afterwards; tui-macro plays a macro with no terminal and writes each
# screenshot as text, as the book's screens were drawn.
TUI_SHOTS := $(or $(OUT),$(or $(CARGO_TARGET_DIR),target)/tui-shots)
TUI_MACRO_OUT := $(or $(OUT),$(or $(CARGO_TARGET_DIR),target)/tui-macro/$(basename $(notdir $(MACRO))))
.PHONY: tui-shots tui-demo tui-macro tui-test
tui-test: export VTIUM_USE_CASE := $(if $(filter command line,$(origin CASE)),$(value CASE))
tui-test: ## Run the vtium-config acceptance cases locally. Use CASE=looks/ or a full case name to narrow the run.
	cargo build -p vtium-font-helper
	cargo test -p vtium-config --test scenarios every_use_case -- --nocapture

tui-shots: ## Draw every TUI screen baseline as a PNG through vtium's renderer in unifont, into OUT=DIR (default target/tui-shots), the unapproved ones included and marked
	rm -rf $(TUI_SHOTS)/bytes
	VTIUM_CONFIG_SHOTS=$(abspath $(TUI_SHOTS))/bytes cargo test -p vtium-config --test screens
	cargo build --release -p vtium-tui-review --bin tui-shots
	$(or $(CARGO_TARGET_DIR),target)/release/tui-shots crates/vtium-config/tests/screens $(TUI_SHOTS)/bytes $(TUI_SHOTS)

tui-demo: ## Try vtium-config in a temporary home with sample data. Choose FIXTURE=draft (default), large or book.
	cargo build -p vtium-config -p vtium-tui-review --bins
	tools/tui-review/demo $(or $(FIXTURE),draft) $(or $(CARGO_TARGET_DIR),target)/debug/tui-demo $(or $(CARGO_TARGET_DIR),target)/debug/vtium-config

tui-macro: ## Play MACRO=FILE with no terminal on the design notes book's laptop (or MACHINE=screenmap, large or fresh) at SIZE=100x30, and write each screenshot as text into OUT=DIR, a folder that does not exist yet (default target/tui-macro/NAME, emptied first); CONSOLE=vtium answers as a vtium console, and ARGS='...' passes tui-macro's other options
	@[ -n "$(MACRO)" ] || { echo "make tui-macro takes MACRO=FILE" >&2; exit 2; }
	cargo build -p vtium-tui-review --bin tui-macro
	$(if $(OUT),,rm -rf '$(TUI_MACRO_OUT)')
	$(or $(CARGO_TARGET_DIR),target)/debug/tui-macro --macro '$(MACRO)' --out '$(TUI_MACRO_OUT)' $(if $(MACHINE),--machine $(MACHINE)) $(if $(SIZE),--size $(SIZE)) $(if $(CONSOLE),--console $(CONSOLE)) $(ARGS)
