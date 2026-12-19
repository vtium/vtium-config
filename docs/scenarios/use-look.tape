# Change the configuration: "Use a look on the console". On a vtium
# console, [u] on a look asks vtium to try it on the console at once, and
# vtium's banner asks whether to keep it. A key other than [k] in the
# banner puts the console back, and vtium-config takes its change back.
# [k] keeps the look: the display group console gets it as one change,
# which Save installs. The new look new-look has no font set of its own,
# so it draws in the font the console draws. The test answers the
# banner for the person: Esc the first time, and k the second.
Alt+L
Expect At looks
n
Expect At looks.look.typing
Enter
Expect At looks.look
Escape
Expect At looks
u
Expect At looks
u
Expect At looks
Ctrl+S
Expect At any.save
Ctrl+S
Expect At looks
