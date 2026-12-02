# GOTO
function initialize-goto
  # Comment in the following line to enable goto to set environment variables from the goto table.
  # eval "$(goto-rs --environment-variables fish)"
  complete -c goto -a $(goto-rs --completions fish)
  complete -c gt -a $(goto-rs --completions fish)
  complete -c pushto -a $(goto-rs --completions fish)
  complete -c pt -a $(goto-rs --completions fish)
end

function goto
  goto-rs $argv
  if test $status -eq 0
    set result $(cat /tmp/goto.output)
    if test -n "$result"
      cd $result
    else
      initialize-goto
    end
  end
end

function gt
  goto $argv
end

function pushto
  goto-rs $argv
  if test $status -eq 0
    set result $(cat /tmp/goto.output)
    if test -n "$result"
      pushd $result
    else
      initialize-goto
    end
  end
end

function pt
  pushto $argv
end

initialize-goto
