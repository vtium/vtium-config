# Change the configuration: "Activate a font family". The Fonts tab opens
# on the fonts for text, and its Show choice File types lists the fonts as
# a tree. There Outline › Monospace › JetBrains Mono is a family, and
# Space on it activates each of its styles' files as one change. Save
# writes them to /etc/vtium/batch.conf.
Alt+N
Expect At fonts
Enter
Down
Enter
Down 6
Right
Down 3
Space
Ctrl+S
Expect At any.save
Ctrl+S
Expect At fonts
