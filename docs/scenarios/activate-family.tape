# Change the configuration: "Activate a font family". In the Fonts tab's
# tree, Outline › Monospace › JetBrains Mono is a family, and Space on it
# activates each of its styles' files as one change. Save writes them to
# /etc/vtium/batch.conf.
Alt+N
Expect At fonts
Down 6
Right
Down 3
Space
Ctrl+S
Expect At any.save
Ctrl+S
Expect At any.save.done
