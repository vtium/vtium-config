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
Expect "3 fonts the configuration uses are not active"
f
Expect At fonts
Expect "Activated 3 fonts the configuration uses."
Ctrl+Z
Expect "Undid Activate missing, 3 fonts."
Ctrl+Y
Expect "Redid Activate missing, 3 fonts."
Ctrl+S
Expect At any.save
Expect "+font-name=jetbrains-mono"
Ctrl+S
Expect Saved
