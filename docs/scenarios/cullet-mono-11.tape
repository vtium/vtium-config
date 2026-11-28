# Change the configuration: "Cullet Mono at 11 pt". The look my-look, which
# the terminal console uses, gets the font set cullet-mono and the size
# 11 pt, and Save installs both lines. docs/change-the-configuration.md
# gives these steps in words; crates/vtium-config/tests/doc_scenarios.rs
# plays them.
Alt+L
Expect At looks
Enter
Expect At looks.look
Down
Enter
Expect At looks.look.list
Type "?"
Type "cullet"
Enter
Enter
Expect "cullet-mono"
Down
Enter
Down 7
Enter
Expect "11 pt"
Escape
Ctrl+S
Expect At any.save
Expect "+font-size = 11"
Expect "+font-name = cullet-mono"
Ctrl+S
Expect Saved
