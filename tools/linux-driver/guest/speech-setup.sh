set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
seats=__SEATS__

for _ in $(seq 240); do
    [[ -S /run/dbus/system_bus_socket ]] && loginctl list-sessions >/dev/null 2>&1 && break
    sleep 0.5
done

mkdir -p /etc/needrestart/conf.d
echo '$nrconf{restart} = "l";' >/etc/needrestart/conf.d/readwyn.conf

# GPUI draws no second frame in an X server without a window manager.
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

# The desktop session of the image mounts each new USB disk for itself, so that a seat cannot mount
# it.
for unit in gdm3 gdm readwyn-vnc; do
    systemctl disable --now "$unit" >/dev/null 2>&1 || true
done
echo 'SUBSYSTEM=="block", ENV{ID_BUS}=="usb", ENV{UDISKS_AUTO}="0"' \
    >/etc/udev/rules.d/90-readwyn-robots.rules
udevadm control --reload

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
# Orca opens its debug file with a block buffer: a speech reaches the file some kilobytes later,
# after the step.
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

# While robot-keyring is down, a call of the secret service must not start a locked keyring, which
# asks for its password in a dialog that no one sees. The session bus searches /usr/local/share
# before /usr/share.
mkdir -p /usr/local/share/dbus-1/services
printf '%s\n' '[D-BUS Service]' 'Name=org.freedesktop.secrets' 'Exec=/bin/false' \
    'SystemdService=robot-keyring.service' \
    >/usr/local/share/dbus-1/services/org.freedesktop.secrets.service

# A seat has no browser: without this handler, a web link opens the "Open With" dialog of the
# portal.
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

# Users N+1 to 2N are the other computers of the seats.
users=$((2 * seats))

for n in $(seq 1 "$users"); do
    user=robot$n
    if ! id "$user" >/dev/null 2>&1; then
        useradd --create-home --uid $((2000 + n)) --shell /bin/bash "$user"
    fi
    home=/home/$user
    mkdir -p "$home/.config/robot" "$home/.config/speech-dispatcher" "$home/.config/xdg-desktop-portal"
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

# The default keyring daemon starts locked and asks for a password in a dialog that no one sees.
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
