# Change the configuration: "JetBrains Mono, whose fonts are not active".
# The look my-look gets the font set jetbrains-mono. Its fonts are
# installed but not active, so the look's card offers [f] Fix, which
# activates them as one change, and Save installs the look's line and the
# fonts' lines.
Alt+L
Expect At looks
Enter
Down
Enter
Type "?"
Type "^jetbrains-mono"
Enter
Enter
Expect "jetbrains-mono"
Expect "3 fonts not active"
f
Expect "Activated 3 fonts the configuration uses."
Escape
Ctrl+S
Expect At any.save
Expect "+font-name = jetbrains-mono"
Expect "+/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf"
Expect "+/usr/share/fonts/noto/NotoColorEmoji.ttf"
Ctrl+S
Expect Saved
