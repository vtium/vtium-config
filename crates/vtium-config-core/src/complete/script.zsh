#compdef @NAMES@
# Completes vtium-config's commands, options and names in zsh, under each
# name it runs as. `vtium-config completion zsh` prints this script, and
# each Tab asks `vtium-config @COMPLETE@` for the words that can come next,
# so the script itself names no command and stays right as vtium-config
# changes. A line `:file` or `:dir` hands the word to zsh's own completion
# of files or folders.

_vtium-config() {
  local -a found offered
  local line
  found=("${(@f)$("${words[1]}" @COMPLETE@ -- "${(@Q)words[2,CURRENT]}" 2>/dev/null)}")
  case ${found[1]} in
    (:file) _files; return ;;
    (:dir) _files -/; return ;;
  esac
  for line in "${found[@]}"; do
    [[ -n $line ]] || continue
    if [[ $line == *$'\t'* ]]; then
      offered+=("${${line%%$'\t'*}//:/\\:}:${line#*$'\t'}")
    else
      offered+=("${line//:/\\:}")
    fi
  done
  _describe -t words word offered
}

if [[ $funcstack[1] == _vtium-config ]]; then
  _vtium-config "$@"
else
  compdef _vtium-config @NAMES@
fi
