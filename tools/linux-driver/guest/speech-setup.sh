# The setup of the seats of the speech checks in their VM (docs/platforms/vm-linux.md, "The speech
# checks"). The names in the VM (the users robotN, the units robot-*, the files
# robots-open-link, /var/lib/robots, and /opt/robots) keep the names of the robot users, for
# which the VM was made.
# The driver runs it as root with bash. Each part checks its result first, so a second run
# continues. __SEATS__ is the number of seats. Seat N is the user robotN with the X display
# :(10+N), its own systemd user manager and D-Bus session, its own keyring, its own Orca,
# and its own app.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
seats=__SEATS__

# Right after a boot, the agent of Incus answers before systemd and the system bus: wait for
# them, at most 120 s.
for _ in $(seq 240); do
    [[ -S /run/dbus/system_bus_socket ]] && loginctl list-sessions >/dev/null 2>&1 && break
    sleep 0.5
done

mkdir -p /etc/needrestart/conf.d
echo '$nrconf{restart} = "l";' >/etc/needrestart/conf.d/readwyn.conf

# Xvfb and openbox: a seat has no GNOME. GPUI draws no second frame in an X server without
# a window manager (the comment of `3d-runs` of tools/readwyn-linux). xdotool sends the keys of
# a check through XTEST. Orca, the accessibility bus, the speech service, the keyring, udisks, jq,
# and sqlite3.
need=()
for package in xvfb x11-utils x11-xserver-utils openbox xdotool orca at-spi2-core speech-dispatcher \
    speech-dispatcher-espeak-ng espeak-ng gnome-keyring dbus-user-session udisks2 jq sqlite3 \
    mesa-vulkan-drivers libvulkan1 libxkbcommon-x11-0 rsync zstd xdg-desktop-portal \
    xdg-desktop-portal-gtk; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi

# The desktop session of the image (gdm and the user ubuntu) mounts each new USB disk for
# itself, so that a seat cannot mount it. The seats need no such session: it stops. udisks
# mounts a USB disk only when a seat asks.
# The VNC unit of the desktop VM of `box setup` needs that session too.
for unit in gdm3 gdm readwyn-vnc; do
    systemctl disable --now "$unit" >/dev/null 2>&1 || true
done
echo 'SUBSYSTEM=="block", ENV{ID_BUS}=="usb", ENV{UDISKS_AUTO}="0"' \
    >/etc/udev/rules.d/90-readwyn-robots.rules
udevadm control --reload

# A seat user mounts a disk of a Kobo or a Kindle through udisks, as the desktop does for
# a USB drive, without a password.
cat >/etc/polkit-1/rules.d/50-readwyn-robots.rules <<'EOF'
polkit.addRule(function(action, subject) {
    if (subject.user.indexOf("robot") == 0 &&
        (action.id.indexOf("org.freedesktop.udisks2.filesystem-mount") == 0 ||
         action.id.indexOf("org.freedesktop.udisks2.filesystem-unmount") == 0 ||
         action.id.indexOf("org.freedesktop.udisks2.power-off-drive") == 0 ||
         action.id.indexOf("org.freedesktop.udisks2.eject-media") == 0)) {
        return polkit.Result.YES;
    }
});
EOF

# The units of a seat, for every user. Only the driver starts them, for a seat user.
mkdir -p /etc/systemd/user
cat >/etc/systemd/user/robot-x.service <<'EOF'
[Unit]
Description=The X server of a seat of the speech checks

[Service]
EnvironmentFile=%h/.config/robot/seat.env
ExecStart=/bin/sh -c 'exec /usr/bin/Xvfb "$DISPLAY" -screen 0 1600x1200x24 -nolisten tcp -dpi 96'
ExecStartPost=/bin/sh -c 'for i in $(seq 100); do xdpyinfo -display "$DISPLAY" >/dev/null 2>&1 && break; sleep 0.1; done; systemctl --user set-environment DISPLAY="$DISPLAY" XDG_SESSION_TYPE=x11 GTK_A11Y=atspi NO_AT_BRIDGE=0; dbus-update-activation-environment --systemd DISPLAY XDG_SESSION_TYPE'
EOF
cat >/etc/systemd/user/robot-wm.service <<'EOF'
[Unit]
Description=The window manager of a seat of the speech checks
Requires=robot-x.service
After=robot-x.service

[Service]
ExecStart=/usr/bin/openbox
EOF
cat >/etc/systemd/user/robot-keyring.service <<'EOF'
[Unit]
Description=The unlocked keyring of a seat of the speech checks
After=robot-x.service

[Service]
ExecStart=/bin/sh -c 'printf robot | exec /usr/bin/gnome-keyring-daemon --unlock --components=secrets,pkcs11 --control-directory=%t/keyring --foreground'
EOF
# Orca opens its debug file with the block buffer of Python: a text that Orca said reaches
# the file only some kilobytes later, after the step. The copy of the launcher
# opens it with a line buffer.
sed "s/debug.debugFile = open(args.debug_file, 'w')/debug.debugFile = open(args.debug_file, 'w', buffering=1)/" \
    /usr/bin/orca >/usr/local/bin/orca-robot
grep -q "buffering=1" /usr/local/bin/orca-robot || {
    echo "the launcher of Orca has no known open of the debug file" >&2
    exit 1
}
chmod 755 /usr/local/bin/orca-robot
cat >/etc/systemd/user/robot-orca.service <<'EOF'
[Unit]
Description=Orca in a seat of the speech checks
Requires=robot-wm.service
After=robot-wm.service robot-keyring.service

[Service]
ExecStart=/usr/local/bin/orca-robot --replace --debug-file=%h/orca-debug.txt
EOF

# A call of the secret service while robot-keyring is down (a reset of a home) must start
# robot-keyring, not a locked keyring that asks for its password in a dialog that no one
# sees. /usr/local/share comes before /usr/share in the search of the session bus.
mkdir -p /usr/local/share/dbus-1/services
printf '%s\n' '[D-BUS Service]' 'Name=org.freedesktop.secrets' 'Exec=/bin/false' \
    'SystemdService=robot-keyring.service' \
    >/usr/local/share/dbus-1/services/org.freedesktop.secrets.service

# A seat has no browser. A web link that the app opens goes to the file opened-links.txt of
# the home, not to the "Open With" dialog of the portal, which no one asked for (run 4
# of the robot users, notes-06).
cat >/usr/local/bin/robots-open-link <<'EOF'
#!/bin/sh
printf '%s\n' "$*" >>"$HOME/opened-links.txt"
EOF
chmod 755 /usr/local/bin/robots-open-link
mkdir -p /usr/local/share/applications /etc/xdg
printf '%s\n' '[Desktop Entry]' 'Type=Application' 'Name=Links of the seats' \
    'Exec=/usr/local/bin/robots-open-link %u' 'NoDisplay=true' \
    'MimeType=x-scheme-handler/http;x-scheme-handler/https;' \
    >/usr/local/share/applications/robots-open-link.desktop
printf '%s\n' '[Default Applications]' \
    'x-scheme-handler/http=robots-open-link.desktop' \
    'x-scheme-handler/https=robots-open-link.desktop' >/etc/xdg/mimeapps.list
update-desktop-database /usr/local/share/applications >/dev/null 2>&1 || true

# Seats 1 to N run the checks. Users N+1 to 2N are the other computers of the seats
# (the start states with another device): a headless server, no display of their own.
users=$((2 * seats))

# Orca with the desktop layout: Insert is the Orca key, and the keys of the number pad
# give the flat review and Say All. The speech goes to the ALSA null device: the VM has no
# sound, and nothing reaches a speaker. The text of each speech is in the debug file of Orca.
for n in $(seq 1 "$users"); do
    user=robot$n
    if ! id "$user" >/dev/null 2>&1; then
        useradd --create-home --uid $((2000 + n)) --shell /bin/bash "$user"
    fi
    home=/home/$user
    mkdir -p "$home/.config/robot" "$home/.config/speech-dispatcher" "$home/.config/xdg-desktop-portal"
    # A seat has no GNOME Shell: the dialogs of the portal (open a file) come from GTK.
    printf '%s\n' '[preferred]' 'default=gtk' >"$home/.config/xdg-desktop-portal/portals.conf"
    echo "DISPLAY=:$((10 + n))" >"$home/.config/robot/seat.env"
    cat >"$home/.config/speech-dispatcher/speechd.conf" <<'EOF'
AudioOutputMethod "alsa"
AudioALSADevice "null"
DefaultModule espeak-ng
AddModule "espeak-ng" "sd_espeak-ng" "espeak-ng.conf"
EOF
    chown -R "$user:$user" "$home/.config"
    loginctl enable-linger "$user"
done

# The default keyring daemon of the user units would start locked and ask for a password
# in a dialog that no one sees: the seats use robot-keyring instead.
for n in $(seq 1 "$users"); do
    uid=$((2000 + n))
    for i in $(seq 50); do [[ -S /run/user/$uid/bus ]] && break; sleep 0.2; done
    runuser -u "robot$n" -- env XDG_RUNTIME_DIR=/run/user/$uid \
        DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus \
        systemctl --user mask gnome-keyring-daemon.service gnome-keyring-daemon.socket \
        pipewire.service pipewire.socket pipewire-pulse.service pipewire-pulse.socket \
        wireplumber.service >/dev/null 2>&1 || true
done

mkdir -p /var/lib/robots /opt/robots
sync
echo "setup of the seats: done"
