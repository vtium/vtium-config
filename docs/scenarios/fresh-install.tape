# Change the configuration: "A fresh install". No vtium.conf is installed,
# so vtium-config opens on Flow with a draft that holds only vtium.conf's
# header. font-name names the font set cullet-mono, [A] Activate needed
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
Alt+P
Escape
Ctrl+S
Expect At any.save
Ctrl+S
Expect At any.save.done
