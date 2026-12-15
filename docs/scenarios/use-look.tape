# Change the configuration: "Use a look on the console". On a vtium
# console, [u] on a look applies it to the console at once and asks
# whether to keep it, for 10 seconds. [Esc] puts the console back and
# writes nothing. [Enter] keeps the look: the terminal console gets it as
# one change, and Save's review opens, so one Save makes the look saved
# and in use. The new look new-look has no font set of its own, so it
# draws in the font the console draws.
Alt+L
Expect At looks
n
Expect At looks.look.typing
Enter
Expect At looks.look
Escape
Expect At looks
u
Expect At any.use
Escape
Expect At looks
u
Expect At any.use
Enter
Expect At any.save
Ctrl+S
Expect At any.save.done
