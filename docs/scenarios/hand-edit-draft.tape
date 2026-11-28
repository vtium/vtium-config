# Change the configuration: "A hand edit while a draft is open". While the
# draft gives my-look the size 12 pt, someone adds dpms-timeout = 300 to
# /etc/vtium/vtium.conf with an editor (the test makes that edit before
# the first step). Save shows the file's change beside the draft's, and
# [u] Update merges the two before the review.
Alt+L
Enter
Down 2
Enter
Down 6
Enter
Expect "12 pt"
Escape
Ctrl+S
Expect At any.save.changed
Expect "The file changed on disk since you opened it."
Expect "+dpms-timeout = 300"
Expect "Your changes do not touch those lines."
u
Expect At any.save
Expect "+font-size = 12"
Ctrl+S
Expect Saved
