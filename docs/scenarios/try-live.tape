# Change the configuration: "Try a look live". On a vtium console, [t] on
# a look or a font set shows it on the console for 10 seconds, and [k]
# keeps it until vtium-config quits. Nothing is saved. The search finds
# the font set, and Esc closes the search with the font set highlighted.
Alt+L
Expect At looks
Type "?"
Type "cullet"
Enter
Escape
Expect At looks
Expect "cullet-mono"
t
Expect At any.trial
Expect "Trying cullet-mono on this console: 10 s left."
k
Expect At looks
Expect "The console keeps cullet-mono until you quit."
