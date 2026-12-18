# Change the configuration: "Cullet Mono at 11 pt". The look my-look, which
# the terminal console uses, gets the font set cullet-mono and the size
# 11 pt, and Save installs both lines. docs/change-the-configuration.md
# gives these steps in words; crates/vtium-config/tests/doc_scenarios.rs
# plays them.
Alt+L
Expect At looks
Enter
Expect At looks.look
Down 5
Enter
Down
Enter
Expect At looks.look.list
Ctrl+F
Type "cullet"
Enter
Up 4
Enter
Down 7
Enter
Escape
Ctrl+S
Expect At any.save
Ctrl+S
Expect At looks
