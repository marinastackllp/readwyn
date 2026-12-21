# The setup of the desktop VM (docs/platforms/vm-linux.md, "The VM on the build server"). The
# driver runs it as root with bash. Each part checks its result first, so a second run
# continues. __USER__ is the user of the desktop session, __PORT__ the port of x11vnc.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
user=__USER__
uid=$(id -u "$user")
home=$(getent passwd "$user" | cut -d: -f6)

# The first boot of the image runs cloud-init, which installs and configures the system.
cloud-init status --wait >/dev/null 2>&1 || true

# needrestart restarts the services after an install, also the Incus agent: that ends
# the exec that runs this script. It lists them only.
mkdir -p /etc/needrestart/conf.d
echo '$nrconf{restart} = "l";' >/etc/needrestart/conf.d/readwyn.conf

# The VNC server of the X11 session, the screen modes, the locales, and what the app
# needs at run time (the Vulkan driver of the CPU for the 3D library).
need=()
for package in x11vnc x11-xserver-utils locales fontconfig mesa-vulkan-drivers libvulkan1 \
    libxkbcommon-x11-0 gnome-keyring libsecret-tools; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi

# The X11 session with auto-login: Wayland gives a window no position, so the crop of a
# capture needs X11 (docs/platforms/vm-linux.md, "Wayland and the captures").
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

# No lock screen, no blank screen, no suspend, no auto-maximize, no banners, and a dock
# that hides: the settings of the system database of dconf.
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

# No welcome window at the first login, and no window of the updates.
mkdir -p "$home/.config/autostart"
for entry in gnome-initial-setup-first-login update-notifier; do
    printf '%s\n' '[Desktop Entry]' 'Type=Application' "Name=$entry" 'Hidden=true' \
        >"$home/.config/autostart/$entry.desktop"
done
echo yes >"$home/.config/gnome-initial-setup-done"
chown -R "$user:$user" "$home/.config"

# The VNC server of the desktop session. The password is random, made once, and stays in
# the VM: the driver reads it (as root) for each connection. x11vnc runs as the user: as
# root, its attach of the shared memory of the X server of the user fails (BadAccess).
mkdir -p /etc/readwyn
chmod 755 /etc/readwyn
if [[ ! -s /etc/readwyn/vnc.txt ]]; then
    # A finite input: with `set -o pipefail`, `tr ... </dev/urandom | head -c 8` ends with
    # status 141, because `tr` gets SIGPIPE.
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

# Speech (docs/platforms/linux.md, "The Linux VMs"): speech-dispatcher with espeak-ng, and the ALSA
# dummy sound card, so that a speech sounds in real time without a sound device. The
# kernel of the image can keep snd-dummy in the package of its extra modules. Mode 0666
# gives the devices of the card to every user. speech-dispatcher plays through ALSA.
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

# The folder of the binaries of `build`.
mkdir -p __BIN_DIR__
chown "$user:$user" __BIN_DIR__

sync
systemctl restart gdm3
systemctl restart readwyn-vnc.service
echo "setup of the VM: done"
