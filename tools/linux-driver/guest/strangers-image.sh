set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
user=__USER__
home=$(getent passwd "$user" | cut -d: -f6)

need=()
for package in xdotool imagemagick speech-dispatcher espeak-ng shared-mime-info \
    desktop-file-utils; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi

if ! grep -q 'strangers: no website' /etc/hosts; then
    {
        echo '# strangers: no website and no repository of the app'
        for host in readwyn.com www.readwyn.com github.com www.github.com; do
            echo "0.0.0.0 $host"
            echo ":: $host"
        done
    } >>/etc/hosts
fi

install -m 755 __BIN_DIR__/readwyn /usr/bin/readwyn
install -D -m 644 __PACKAGE__/com.readwyn.Readwyn.desktop /usr/share/applications/com.readwyn.Readwyn.desktop
install -D -m 644 __PACKAGE__/com.readwyn.Readwyn.metainfo.xml /usr/share/metainfo/com.readwyn.Readwyn.metainfo.xml
install -D -m 644 __PACKAGE__/com.readwyn.Readwyn.xml /usr/share/mime/packages/com.readwyn.Readwyn.xml
install -D -m 644 __PACKAGE__/readwyn.svg /usr/share/icons/hicolor/scalable/apps/com.readwyn.Readwyn.svg
for size in 16 24 32 48 64 128 256 512; do
    install -D -m 644 "__PACKAGE__/readwyn-$size.png" \
        "/usr/share/icons/hicolor/${size}x${size}/apps/com.readwyn.Readwyn.png"
done
install -D -m 644 __PACKAGE__/libonnxruntime.so /usr/lib/readwyn/libonnxruntime.so
update-mime-database /usr/share/mime >/dev/null
update-desktop-database /usr/share/applications >/dev/null 2>&1 || true
gtk-update-icon-cache -q /usr/share/icons/hicolor 2>/dev/null || true

cat >/etc/dconf/db/local.d/01-strangers <<'EOF'
[org/gnome/desktop/media-handling]
automount=true
automount-open=false
EOF
dconf update

# The automatic login does not unlock the keyring, and the first use of the Secret Service would ask
# for a new password. A keyring with an empty password is a plain key file.
keyrings="$home/.local/share/keyrings"
mkdir -p "$keyrings"
if ! grep -qs '^display-name=Login$' "$keyrings/login.keyring"; then
    if [[ -e "$keyrings/login.keyring" ]]; then
        mv "$keyrings/login.keyring" "$keyrings/login.keyring.old"
    fi
    printf '%s\n' '[keyring]' 'display-name=Login' 'ctime=0' 'mtime=0' 'lock-on-idle=false' \
        'lock-after=false' >"$keyrings/login.keyring"
fi
printf 'login' >"$keyrings/default"
chown -R "$user:$user" "$home/.local"
chmod 700 "$keyrings"
chmod 600 "$keyrings/login.keyring" "$keyrings/default"

for folder in Books Downloads "Calibre Library"; do
    mkdir -p "$home/$folder"
done
chown -R "$user:$user" "$home/Books" "$home/Downloads" "$home/Calibre Library"

for path in "$home/.config/readwyn" "$home/.local/share/readwyn" "$home/.cache/readwyn"; do
    if [[ -e "$path" ]]; then
        echo "the VM has data of the app: $path" >&2
        exit 1
    fi
done
sync
echo "setup of the VM of the strangers: done"
