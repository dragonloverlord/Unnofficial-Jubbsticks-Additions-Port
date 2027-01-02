eden="${XDG_DATA_HOME:-$HOME/.local/share}/eden"
mkdir -p "$eden/load" && ln -s "$eden/load" "$eden/sdmc/load"