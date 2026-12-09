# Completes vtium-config's commands, options and names in bash, under each
# name it runs as. `vtium-config completion bash` prints this script, and
# each Tab asks `vtium-config complete` for the words that can come next,
# so the script itself names no command and stays right as vtium-config
# changes. A line `:file` or `:dir` hands the word to bash's own completion
# of files or folders. The words are matched here, and never expanded by
# the shell.

_vtium_config() {
    local current=${COMP_WORDS[COMP_CWORD]}
    local IFS=$'\n'
    local -a found
    local word
    found=($("${COMP_WORDS[0]}" complete -- "${COMP_WORDS[@]:1:COMP_CWORD}" 2>/dev/null))
    COMPREPLY=()
    case ${found[0]-} in
        :file)
            compopt -o filenames 2>/dev/null
            COMPREPLY=($(compgen -f -- "$current"))
            return
            ;;
        :dir)
            compopt -o filenames 2>/dev/null
            COMPREPLY=($(compgen -d -- "$current"))
            return
            ;;
    esac
    for word in "${found[@]}"; do
        word=${word%%$'\t'*}
        if [[ $word == "$current"* ]]; then
            COMPREPLY+=("$word")
        fi
    done
}

complete -F _vtium_config vtium-config vtcfg
