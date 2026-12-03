# GOTO
function initialize-goto {
  # Comment in the following line to enable goto to set environment variables from the goto table.
  # eval "$(goto-rs --environment-variables bash)"
  # TODO: Create shell completions.
}

function goto {
  goto-rs $@
  ret=$?
  if [ $ret == 0 ]; then
    result=$(cat /tmp/goto.output)
    if [ -n "$result" ]; then
      cd $result
    else
      initialize-goto
    fi
  fi
}

function gt {
  goto $@
}

function pushto {
  goto-rs $@
  ret=$?
  if [ $ret == 0 ]; then
    result=$(cat /tmp/goto.output)
    if [ -n "$result" ]; then
      pushd $result
    else
      initialize-goto
    fi
  fi
}

function pt {
  pushto $@
}

initialize-goto