# Change the configuration: "A fresh install". No vtium.conf is installed,
# so vtium-config opens on Flow with a draft that holds only vtium.conf's
# header. font-name names the font set cullet-mono, [A] Activate needed fonts
# on the Fonts tab activates the font its emoji layer needs, the Problems
# list is empty, and the first Save writes vtium.conf and batch.conf.
Expect At flow
Alt+S
Expect At settings
Enter
Expect At settings.section
Enter
Expect At settings.section.typing
Type "cullet-mono"
Enter
Escape
Alt+N
Expect At fonts
A
Expect "Activated 1 font the configuration uses."
Alt+P
Expect "No problems"
Escape
Ctrl+S
Expect At any.save
Expect "+font-name=cullet-mono"
Expect "+/usr/share/fonts/noto/NotoColorEmoji.ttf"
Ctrl+S
Expect Saved
