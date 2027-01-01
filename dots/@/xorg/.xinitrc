# Sets the initial delay and key repeat rate.
xset r rate 220 40

export XDG_CURRENT_DESKTOP=dwm

# Set environment variables so that xdg-desktop-portal can startup normally.
# Check status with
# ```
# systemctl --user status xdg-desktop-portal.service
# systemctl --user status xdg-desktop-portal-gtk
# ```
systemctl --user import-environment DISPLAY XAUTHORITY XDG_CURRENT_DESKTOP
if command -v dbus-update-activation-environment >/dev/null 2>&1; then
	dbus-update-activation-environment --systemd DISPLAY XAUTHORITY XDG_CURRENT_DESKTOP
fi

# picom 12.5 is sufficient, which can be found in Debian 13's APT as of time
# of writing.
picom --frame-opacity=1.0 --backend xrender &

feh --bg-fill ~/.local/share/wall.jpg &

# exec ~/.local/bin/kopiwm
exec /usr/local/bin/dwm
