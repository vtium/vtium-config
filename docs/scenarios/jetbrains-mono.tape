# Change the configuration: "JetBrains Mono, whose fonts are not active".
# The look my-look gets the font set jetbrains-mono. Its fonts are
# installed but not active, so the look's card offers [f] Fix, which
# activates them as one change, and Save installs the look's line and the
# fonts' lines.
Alt+L
Expect At looks
Enter
Down 5
Enter
Down
Enter
Ctrl+F
Type "^jetbrains-mono"
Enter
f
Escape
Ctrl+S
Expect At any.save
Ctrl+S
Expect At looks
