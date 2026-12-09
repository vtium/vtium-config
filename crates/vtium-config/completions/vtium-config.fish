# Completes vtium-config's commands, options and names in fish, under each
# name it runs as. `vtium-config completion fish` prints this script, and
# each Tab asks `vtium-config complete` for the words that can come next,
# each with what it means after a tab, so the script itself names no
# command and stays right as vtium-config changes. A line `:file` or `:dir`
# hands the word to fish's own completion of files or folders.

function __vtium_config_complete
    set -l typed (commandline -opc)
    set -l current (commandline -ct)
    set -l found ($typed[1] complete -- $typed[2..-1] $current 2>/dev/null)
    switch "$found[1]"
        case :file
            __fish_complete_path $current
        case :dir
            __fish_complete_directories $current ''
        case '*'
            printf '%s\n' $found
    end
end

complete -c vtium-config -f -a '(__vtium_config_complete)'
complete -c vtcfg -f -a '(__vtium_config_complete)'
