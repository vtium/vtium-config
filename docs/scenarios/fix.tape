# Change the configuration: "Fix a problem with [f] Fix". font-name names
# the font set jetbrains-mono, whose fonts are not active, so the Problems
# list shows one warning. [f] Fix plays that problem's fix on the open
# document, Ctrl+Z takes it back and Ctrl+Y makes it again, and Save makes
# it real.
Alt+S
Enter
Enter
Type "jetbrains-mono"
Enter
Escape
Alt+P
Expect At any.problems
f
Expect At fonts
Ctrl+Z
Ctrl+Y
Ctrl+S
Expect At any.save
Ctrl+S
Expect At any.save.done
