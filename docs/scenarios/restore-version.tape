# Change the configuration: "Restore a snapshot". File › History lists
# the snapshots, the files that earlier saves replaced. Use this snapshot
# loads one as one change, Ctrl+Z would take it back, and Save installs it.
Alt+F
Expect At any.menu.file
h
Expect At any.menu.file.history
Enter
Expect At any.history.version
a
Ctrl+S
Expect At any.save
Ctrl+S
Expect At any.save.done
