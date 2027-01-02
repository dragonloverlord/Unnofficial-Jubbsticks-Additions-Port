ryujinx="${XDG_CONFIG_HOME:-$HOME/.config}/Ryujinx"
mkdir -p "$ryujinx/mods/contents" && ln -s "$ryujinx/mods/contents" "$ryujinx/sdcard/load"