set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
user=__USER__
uid=$(id -u "$user")
home=$(getent passwd "$user" | cut -d: -f6)

cloud-init status --wait >/dev/null 2>&1 || true

# needrestart restarts the services after an install, also the Incus agent, and that ends the exec
# of this script. "l" only lists them.
mkdir -p /etc/needrestart/conf.d
echo '$nrconf{restart} = "l";' >/etc/needrestart/conf.d/readwyn.conf

need=()
for package in x11vnc x11-xserver-utils locales fontconfig mesa-vulkan-drivers libvulkan1 \
    libxkbcommon-x11-0 gnome-keyring libsecret-tools; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi

# Wayland gives a window no position, and the crop of a capture needs it.
cat >/etc/gdm3/custom.conf <<EOF
[daemon]
AutomaticLoginEnable=true
AutomaticLogin=$user
WaylandEnable=false

[security]

[xdmcp]

[chooser]

[debug]
EOF

mkdir -p /etc/dconf/profile /etc/dconf/db/local.d
printf '%s\n' 'user-db:user' 'system-db:local' >/etc/dconf/profile/user
cat >/etc/dconf/db/local.d/00-readwyn <<'EOF'
[org/gnome/desktop/session]
idle-delay=uint32 0

[org/gnome/desktop/screensaver]
lock-enabled=false
idle-activation-enabled=false

[org/gnome/desktop/lockdown]
disable-lock-screen=true

[org/gnome/settings-daemon/plugins/power]
sleep-inactive-ac-type='nothing'
sleep-inactive-battery-type='nothing'
idle-dim=false

[org/gnome/mutter]
auto-maximize=false

[org/gnome/desktop/notifications]
show-banners=false

[org/gnome/shell/extensions/dash-to-dock]
dock-fixed=false
autohide=true
intellihide=true
EOF
dconf update

mkdir -p "$home/.config/autostart"
for entry in gnome-initial-setup-first-login update-notifier; do
    printf '%s\n' '[Desktop Entry]' 'Type=Application' "Name=$entry" 'Hidden=true' \
        >"$home/.config/autostart/$entry.desktop"
done
echo yes >"$home/.config/gnome-initial-setup-done"
chown -R "$user:$user" "$home/.config"

# x11vnc runs as the user: as root, its attach of the shared memory of the X server fails
# (BadAccess).
mkdir -p /etc/readwyn
chmod 755 /etc/readwyn
if [[ ! -s /etc/readwyn/vnc.txt ]]; then
    # A finite input: with `pipefail`, `tr ... </dev/urandom | head -c 8` ends with status 141
    # (SIGPIPE).
    head -c 48 /dev/urandom | base64 | tr -dc 'A-Za-z0-9' | cut -c1-8 >/etc/readwyn/vnc.txt
fi
x11vnc -storepasswd "$(cat /etc/readwyn/vnc.txt)" /etc/readwyn/vnc.pass >/dev/null 2>&1
chmod 600 /etc/readwyn/vnc.txt
chown "$user:$user" /etc/readwyn/vnc.pass
chmod 600 /etc/readwyn/vnc.pass
cat >/etc/systemd/system/readwyn-vnc.service <<EOF
[Unit]
Description=The VNC server of the desktop session of $user (Readwyn)
After=display-manager.service

[Service]
User=$user
ExecStart=/usr/bin/x11vnc -display :0 -auth /run/user/$uid/gdm/Xauthority -rfbport __PORT__ -rfbauth /etc/readwyn/vnc.pass -forever -shared -xrandr -noxdamage -quiet
Restart=always
RestartSec=3

[Install]
WantedBy=graphical.target
EOF
systemctl daemon-reload
systemctl enable readwyn-vnc.service >/dev/null 2>&1

# The ALSA dummy card plays a speech in real time without a sound device.
need=()
for package in speech-dispatcher speech-dispatcher-espeak-ng espeak-ng alsa-utils; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ! modinfo snd-dummy >/dev/null 2>&1; then
    need+=("linux-modules-extra-$(uname -r)")
fi
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi
echo snd-dummy >/etc/modules-load.d/readwyn-sound.conf
echo 'SUBSYSTEM=="sound", KERNEL=="controlC*|pcmC*", ATTRS{id}=="Dummy", MODE="0666"' >/etc/udev/rules.d/70-readwyn-dummy-sound.rules
printf '%s\n' 'pcm.!default { type plug slave.pcm "hw:Dummy" }' 'ctl.!default { type hw card Dummy }' >/etc/asound.conf
sed -i 's/^#* *AudioOutputMethod .*/AudioOutputMethod "alsa"/' /etc/speech-dispatcher/speechd.conf
modprobe snd-dummy
udevadm trigger --subsystem-match=sound
grep -q Dummy /proc/asound/cards

mkdir -p __BIN_DIR__
chown "$user:$user" __BIN_DIR__

sync
systemctl restart gdm3
systemctl restart readwyn-vnc.service
echo "setup of the VM: done"
