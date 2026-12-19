# Change the configuration: "Activate a font family". The Fonts tab opens
# on the family groups. Under File types, the tree lists
# Outline › Monospace › JetBrains Mono as a family, and
# Space on it activates each of its styles' files as one change. Save
# writes them to /etc/vtium/batch.conf.
Alt+N
Expect At fonts
End
Up
Enter
Down 6
Right
Down 3
Space
Ctrl+S
Expect At any.save
Ctrl+S
Expect At fonts
