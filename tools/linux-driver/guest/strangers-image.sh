# The setup of a VM of the pool of the strangers (docs/platforms/vm-linux.md, "The strangers"). The
# driver runs it as root with bash after setup-vm.sh. Each part checks its result first,
# so a second run continues. __USER__ is the user of the desktop session, __BIN_DIR__ the
# folder of the binaries of the build, __PACKAGE__ the folder of the files of the package.
set -euo pipefail
export DEBIAN_FRONTEND=noninteractive
user=__USER__
home=$(getent passwd "$user" | cut -d: -f6)

# The input and the screenshots of the harness, and the speech service that the package
# recommends.
need=()
for package in xdotool imagemagick speech-dispatcher espeak-ng shared-mime-info \
    desktop-file-utils; do
    dpkg -s "$package" >/dev/null 2>&1 || need+=("$package")
done
if ((${#need[@]})); then
    apt-get update -qq
    apt-get install -y -qq "${need[@]}" >/dev/null
fi

# A stranger never reads the website or the repository of the app. The downloads of the
# app (voices, dictionaries) have other hosts.
if ! grep -q 'strangers: no website' /etc/hosts; then
    {
        echo '# strangers: no website and no repository of the app'
        for host in readwyn.com www.readwyn.com github.com www.github.com; do
            echo "0.0.0.0 $host"
            echo ":: $host"
        done
    } >>/etc/hosts
fi

# The app as the deb package installs it (crates/ryn-app/Cargo.toml,
# [package.metadata.deb]).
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

# A drive that the stranger plugs in mounts without a window of Files.
cat >/etc/dconf/db/local.d/01-strangers <<'EOF'
[org/gnome/desktop/media-handling]
automount=true
automount-open=false
EOF
dconf update

# The login keyring opens without a dialog, as after a login with a password. The session
# logs in by itself, so PAM does not unlock the keyring, and the first use of the Secret
# Service would ask for a new password (docs/platforms/vm-linux.md, "The keyring"). A keyring with an
# empty password is a plain key file.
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

# The books of the stranger: the folders of the home that a user has.
for folder in Books Downloads "Calibre Library"; do
    mkdir -p "$home/$folder"
done
chown -R "$user:$user" "$home/Books" "$home/Downloads" "$home/Calibre Library"

# The first run of the app is the stranger's: no data of the app in the home.
for path in "$home/.config/readwyn" "$home/.local/share/readwyn" "$home/.cache/readwyn"; do
    if [[ -e "$path" ]]; then
        echo "the VM has data of the app: $path" >&2
        exit 1
    fi
done
sync
echo "setup of the VM of the strangers: done"
