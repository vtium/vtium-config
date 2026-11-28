# Change the configuration: "Restore an earlier version". File › History
# lists the files that earlier saves replaced. Use this version loads one
# as one change, Ctrl+Z would take it back, and Save installs it.
Alt+F
Expect At any.menu.file
h
Expect At any.menu.file.history
Enter
Expect At any.history.version
Expect "[a] Use this version"
a
Expect "Using the version of 2026-11-27 09:00"
Ctrl+S
Expect At any.save
Ctrl+S
Expect Saved
