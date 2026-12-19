# Change the configuration: "A hand edit while a draft is open". While the
# draft gives my-look the size 12 pt, someone adds dpms-timeout = 300 to
# /etc/vtium/vtium.conf with an editor (the test makes that edit before
# the first step). Save's review counts the draft against the edited file,
# and Save installs the draft over it, asking nothing about the edit.
Alt+L
Enter
Down 3
Enter
Down 6
Enter
Escape
Ctrl+S
Expect At any.save
Ctrl+S
Expect At looks
