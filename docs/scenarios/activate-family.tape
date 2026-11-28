# Change the configuration: "Activate a font family". In the Fonts tab's
# tree, Outline › Monospace › JetBrains Mono is a family, and Space on it
# activates each of its styles' files as one change. Save writes them to
# /etc/vtium/batch.conf.
Alt+N
Expect At fonts
Down 6
Expect "Monospace"
Right
Down 3
Expect "JetBrains Mono"
Space
Expect "● active"
Ctrl+S
Expect At any.save
Expect "+/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf"
Expect "+/usr/share/fonts/TTF/JetBrainsMono-Bold.ttf"
Ctrl+S
Expect Saved
