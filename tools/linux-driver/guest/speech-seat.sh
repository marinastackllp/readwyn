set -euo pipefail
seat=$1
command=$2
shift 2
user=robot$seat
uid=$((2000 + seat))
home=/home/$user
display=:$((10 + seat))
debug=$home/orca-debug.txt
# A binary on virtiofs can fail to start ("Bad address") after the build replaced it, so this is a
# local copy.
bin=/var/lib/robots/bin
homes=/var/lib/robots/homes

as_user() {
    runuser -u "$user" -- env HOME="$home" USER="$user" LOGNAME="$user" \
        XDG_RUNTIME_DIR=/run/user/$uid DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus \
        DISPLAY="$display" "$@"
}

if [[ ! -S /run/user/$uid/bus ]]; then
    systemctl start "user@$uid.service" >/dev/null 2>&1 || true
    for _ in $(seq 240); do
        [[ -S /run/user/$uid/bus ]] && break
        sleep 0.25
    done
fi

speech_count() {
    grep -c -a -e 'SPEECH OUTPUT:' -e 'DEFAULT: SAY ALL:' "$debug" 2>/dev/null || true
}

# Without an active window, Orca keeps no key grabs, and a key of Orca (KP_Enter) also reaches the
# app. openbox in Xvfb does not always focus a window.
focus_app() {
    local focused
    focused=$(as_user xdotool getwindowfocus 2>/dev/null) || focused=
    if [[ -z $focused ]] || ! as_user xdotool getwindowname "$focused" >/dev/null 2>&1; then
        echo "$(date +%H:%M:%S.%N) - SEAT: focus_app activates the app (focus was '$focused')" >>"$debug"
        as_user timeout 10 xdotool search --limit 1 --class com.readwyn.Readwyn \
            windowactivate --sync >/dev/null 2>&1 || true
        sleep 1
    fi
}

# The number pad keys are keys of Orca only while NumLock is off.
numlock_off() {
    if as_user xset q 2>/dev/null | grep -q "Num Lock: *on"; then
        as_user xdotool key Num_Lock
    fi
}

settle() {
    local settle_ms=${1:-1500} limit_ms=${2:-12000}
    local last count quiet=0 waited=0
    last=$(speech_count)
    while ((waited < limit_ms)); do
        sleep 0.25
        waited=$((waited + 250))
        count=$(speech_count)
        if [[ $count != "$last" ]]; then
            last=$count
            quiet=0
        else
            quiet=$((quiet + 250))
            if ((quiet >= settle_ms && waited >= 600)); then
                break
            fi
        fi
    done
}

orca_spoke() {
    for _ in $(seq 120); do
        grep -q -a "SPEECH OUTPUT: 'Screen reader on" "$debug" 2>/dev/null && return 0
        sleep 0.25
    done
    return 1
}

speech_from() {
    grep -a -e 'SPEECH OUTPUT:' -e 'DEFAULT: SAY ALL:' "$debug" 2>/dev/null | tail -n +$(($1 + 1)) || true
    echo "SEAT: end of the speech"
}

first_time() {
    local file=/var/lib/robots/steps/$user
    mkdir -p /var/lib/robots/steps
    [[ $(cat "$file" 2>/dev/null) != "$1" ]] || return 1
    echo "$1" >"$file"
}

stop_all() {
    mkdir -p /var/lib/robots/steps
    : >"/var/lib/robots/steps/$user"
    as_user systemctl --user stop robot-app.service robot-orca.service >/dev/null 2>&1 || true
    as_user systemctl --user reset-failed robot-app.service >/dev/null 2>&1 || true
    pkill -u "$user" -x readwyn >/dev/null 2>&1 || true
    pkill -u "$user" -x ryn-check >/dev/null 2>&1 || true
    as_user systemctl --user stop robot-peer.service >/dev/null 2>&1 || true
    pkill -u "$user" -x ryn-server >/dev/null 2>&1 || true
    # A speech-dispatcher whose module died stays and takes the speech of each later Orca, which
    # then says nothing.
    pkill -u "$user" -f speech-dispatcher >/dev/null 2>&1 || true
    for mount in /media/"$user"/*; do
        [[ -d $mount ]] || continue
        mountpoint -q "$mount" && umount "$mount" >/dev/null 2>&1 || true
    done
}

case "$command" in
up)
    as_user systemctl --user daemon-reload
    as_user systemctl --user start robot-x.service robot-wm.service robot-keyring.service
    ;;
reset)
    name=$1
    stop_all
    if [[ ! -d $homes/$name/$user ]]; then
        echo "no saved home $name for $user" >&2
        exit 1
    fi
    as_user systemctl --user stop robot-keyring.service >/dev/null 2>&1 || true
    # A keyring that D-Bus started besides robot-keyring is locked: it goes too.
    pkill -u "$user" -x gnome-keyring-d >/dev/null 2>&1 || true
    rsync -a --delete "$homes/$name/$user/" "$home/"
    as_user systemctl --user start robot-x.service robot-wm.service robot-keyring.service
    ;;
save)
    name=$1
    stop_all
    mkdir -p "$homes/$name/$user"
    : >"$debug"
    rsync -a --delete "$home/" "$homes/$name/$user/"
    ;;
check)
    if [[ ${1:-} == state || ${1:-} == books ]]; then
        as_user timeout 45 "$bin/ryn-check" "$@"
    else
        as_user "$bin/ryn-check" "$@"
    fi
    ;;
as)
    cd "$home"
    as_user "$@"
    ;;
start)
    as_user systemctl --user start robot-x.service robot-wm.service robot-keyring.service
    : >"$debug"
    chown "$user:$user" "$debug"
    as_user systemctl --user start robot-orca.service
    if ! orca_spoke; then
        as_user systemctl --user stop robot-orca.service >/dev/null 2>&1 || true
        pkill -u "$user" -f speech-dispatcher >/dev/null 2>&1 || true
        : >"$debug"
        as_user systemctl --user start robot-orca.service
        if ! orca_spoke; then
            echo "Orca of $user said nothing at its start" >&2
            exit 1
        fi
    fi
    settle 1000 6000
    from=$(speech_count)
    as_user systemd-run --user --quiet --unit=robot-app --collect \
        --setenv=DISPLAY="$display" --setenv=XDG_SESSION_TYPE=x11 \
        --working-directory="$home" "$bin/readwyn" "$@"
    for _ in $(seq 120); do
        (($(speech_count) > from)) && break
        sleep 0.5
    done
    as_user timeout 20 xdotool search --sync --limit 1 --class com.readwyn.Readwyn \
        windowactivate --sync >/dev/null 2>&1 || true
    numlock_off
    # Orca sets its key grabs again for the active window. A key of Orca before that also reaches
    # the app.
    sleep 5
    settle 2500 20000
    echo "$from"
    ;;
key)
    # The driver tries again after a cut connection: a second call with the same TOKEN sends no key.
    token=$1
    from=$2
    shift 2
    if first_time "$token"; then
        focus_app
        for key in "$@"; do
            # Insert is no modifier of X: xdotool sends "insert+t" as a plain "t", so Insert stays
            # down during the rest.
            if [[ ${key,,} == insert+* ]]; then
                as_user xdotool keydown --clearmodifiers Insert
                sleep 0.05
                as_user xdotool key --delay 60 "${key#*+}"
                as_user xdotool keyup Insert
            else
                as_user xdotool key --clearmodifiers --delay 60 "$key"
            fi
            sleep 0.15
        done
    fi
    settle
    speech_from "$from"
    ;;
type)
    if first_time "$1"; then
        as_user xdotool type --clearmodifiers --delay 70 -- "$3"
    fi
    settle
    speech_from "$2"
    ;;
wait)
    sleep "$2"
    settle 1000 4000
    speech_from "$1"
    ;;
speech)
    speech_from "$1"
    ;;
serve)
    as_user systemctl --user start robot-keyring.service
    as_user systemd-run --user --quiet --unit=robot-peer --collect \
        --working-directory="$home" "$bin/ryn-server" run
    for _ in $(seq 120); do
        (cd "$home" && as_user "$bin/ryn-server" status >/dev/null 2>&1) && break
        sleep 0.5
    done
    ;;
running)
    if pgrep -u "$user" -x readwyn >/dev/null; then echo yes; else echo no; fi
    ;;
mount)
    disk=$1
    part=$(lsblk -nrpo NAME,TYPE "$disk" | awk '$2 == "part" { print $1; exit }')
    part=${part:-$disk}
    if target=$(findmnt -nro TARGET "$part"); then
        echo "$target"
        exit 0
    fi
    as_user udisksctl mount --no-user-interaction -b "$part" | sed -E 's/^Mounted .* at //; s/\.$//'
    ;;
stop)
    stop_all
    as_user systemctl --user stop robot-keyring.service robot-wm.service robot-x.service >/dev/null 2>&1 || true
    ;;
*)
    echo "speech-seat: no command $command" >&2
    exit 2
    ;;
esac
