# The commands of one seat of the speech checks in their VM (docs/platforms/vm-linux.md, "The speech
# checks"). The names in the VM (the users robotN, the units robot-*, /var/lib/robots, and
# /opt/robots) keep the names of the robot users, for which the VM was made.
# The driver runs this script as root with bash: `bash -s SEAT COMMAND [ARGS]`. Seat N is
# the user robotN with the display :(10+N). The speech of the seat is the lines
# "SPEECH OUTPUT:" and the pieces of Say All ("DEFAULT: SAY ALL:") of the debug file of its Orca. The script never deletes a file: a reset
# of a home copies the saved home over it with rsync --delete.
set -euo pipefail
seat=$1
command=$2
shift 2
user=robot$seat
uid=$((2000 + seat))
home=/home/$user
display=:$((10 + seat))
debug=$home/orca-debug.txt
# A local copy of the binaries of the shared volume: a binary on virtiofs can fail to start
# ("Bad address") after the build replaced it. The driver syncs the copy after each build.
bin=/var/lib/robots/bin
homes=/var/lib/robots/homes

as_user() {
    runuser -u "$user" -- env HOME="$home" USER="$user" LOGNAME="$user" \
        XDG_RUNTIME_DIR=/run/user/$uid DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus \
        DISPLAY="$display" "$@"
}

# After a boot of the VM, the systemd user manager of the seat (lingering) can still be on
# its way: the commands wait for its bus, at most 60 s.
if [[ ! -S /run/user/$uid/bus ]]; then
    systemctl start "user@$uid.service" >/dev/null 2>&1 || true
    for _ in $(seq 240); do
        [[ -S /run/user/$uid/bus ]] && break
        sleep 0.25
    done
fi

# The number of lines of speech that Orca has said since its start.
speech_count() {
    grep -c -a -e 'SPEECH OUTPUT:' -e 'DEFAULT: SAY ALL:' "$debug" 2>/dev/null || true
}

# Gives the input focus back to the window of the app if no window has it. Without an
# active window, Orca keeps no key grabs, and a key of Orca (KP_Enter) also reaches the app
# (found by the robot users; docs/platforms/vm-linux.md, "The speech checks"). A desktop gives
# the focus to a window; openbox in Xvfb does not always do it, for example after a dialog of the system closed.
focus_app() {
    local focused
    focused=$(as_user xdotool getwindowfocus 2>/dev/null) || focused=
    if [[ -z $focused ]] || ! as_user xdotool getwindowname "$focused" >/dev/null 2>&1; then
        # The log of the seat beside the speech: a key of Orca just after a change of the
        # active window can reach the app (run 4, details-07).
        echo "$(date +%H:%M:%S.%N) - SEAT: focus_app activates the app (focus was '$focused')" >>"$debug"
        as_user timeout 10 xdotool search --limit 1 --class com.readwyn.Readwyn \
            windowactivate --sync >/dev/null 2>&1 || true
        sleep 1
    fi
}

# Turns NumLock off: the number pad keys are keys of Orca only while NumLock is off (the
# desktop layout); with NumLock on, KP_Add is a plus sign, and the keys of flat review are
# digits that reach the app.
numlock_off() {
    if as_user xset q 2>/dev/null | grep -q "Num Lock: *on"; then
        as_user xdotool key Num_Lock
    fi
}

# Waits until Orca says nothing new for SETTLE milliseconds, at most LIMIT milliseconds.
# After each step of a check: 1.5 s of quiet, at most 12 s.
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

# Waits at most 30 seconds until Orca says that it is on.
orca_spoke() {
    for _ in $(seq 120); do
        grep -q -a "SPEECH OUTPUT: 'Screen reader on" "$debug" 2>/dev/null && return 0
        sleep 0.25
    done
    return 1
}

# The lines of speech after the first FROM lines, each as Orca logged it.
speech_from() {
    grep -a -e 'SPEECH OUTPUT:' -e 'DEFAULT: SAY ALL:' "$debug" 2>/dev/null | tail -n +$(($1 + 1)) || true
}

# True the first time that the step TOKEN comes, and records it. The last token of the seat
# is in /var/lib/robots/steps/USER.
first_time() {
    local file=/var/lib/robots/steps/$user
    mkdir -p /var/lib/robots/steps
    [[ $(cat "$file" 2>/dev/null) != "$1" ]] || return 1
    echo "$1" >"$file"
}

stop_all() {
    # A new check starts without a step token.
    mkdir -p /var/lib/robots/steps
    : >"/var/lib/robots/steps/$user"
    as_user systemctl --user stop robot-app.service robot-orca.service >/dev/null 2>&1 || true
    as_user systemctl --user reset-failed robot-app.service >/dev/null 2>&1 || true
    pkill -u "$user" -x readwyn >/dev/null 2>&1 || true
    pkill -u "$user" -x ryn-check >/dev/null 2>&1 || true
    as_user systemctl --user stop robot-peer.service >/dev/null 2>&1 || true
    pkill -u "$user" -x ryn-server >/dev/null 2>&1 || true
    # A speech-dispatcher whose module died stays and takes the speech of each later Orca:
    # Orca then says nothing (run 4, seat 1). Orca starts a new one.
    pkill -u "$user" -f speech-dispatcher >/dev/null 2>&1 || true
    for mount in /media/"$user"/*; do
        [[ -d $mount ]] || continue
        mountpoint -q "$mount" && umount "$mount" >/dev/null 2>&1 || true
    done
}

case "$command" in
up)
    # The X server, the window manager, and the keyring of the seat.
    as_user systemctl --user daemon-reload
    as_user systemctl --user start robot-x.service robot-wm.service robot-keyring.service
    ;;
reset)
    # reset HOME-NAME: the saved home over the home of the seat.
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
    # save HOME-NAME: the home of the seat as a saved home.
    name=$1
    stop_all
    mkdir -p "$homes/$name/$user"
    : >"$debug"
    rsync -a --delete "$home/" "$homes/$name/$user/"
    ;;
check)
    # check ARGS...: ryn-check as the user of the seat.
    # A read of the state has a bound: an app that does not answer must not hold a check
    # (run 4 of the robot users, first-run-10). A step of a setup (a sync, a send) can take
    # longer.
    if [[ ${1:-} == state || ${1:-} == books ]]; then
        as_user timeout 45 "$bin/ryn-check" "$@"
    else
        as_user "$bin/ryn-check" "$@"
    fi
    ;;
as)
    # as COMMAND...: a command as the user of the seat, in its home.
    cd "$home"
    as_user "$@"
    ;;
start)
    # start [APP-ARGS...]: Orca, then the app. Prints the count of the speech before the
    # app, so that the driver reads the speech of the app after it.
    as_user systemctl --user start robot-x.service robot-wm.service robot-keyring.service
    : >"$debug"
    chown "$user:$user" "$debug"
    as_user systemctl --user start robot-orca.service
    if ! orca_spoke; then
        # Once more, with a new speech-dispatcher.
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
    # The first window takes some seconds on the CPU renderer.
    for _ in $(seq 120); do
        (($(speech_count) > from)) && break
        sleep 0.5
    done
    # openbox maps the window of the app without the input focus (the window has no
    # WM_HINTS). Without it, Orca has no active window, and a key of Orca (KP_Enter) also
    # reaches the app. A desktop focuses a new window: the seat does it once here.
    as_user timeout 20 xdotool search --sync --limit 1 --class com.readwyn.Readwyn \
        windowactivate --sync >/dev/null 2>&1 || true
    numlock_off
    # Orca sets its key grabs again for the active window; a key of Orca before that also
    # reaches the app.
    sleep 5
    settle 2500 20000
    echo "$from"
    ;;
key)
    # key TOKEN FROM KEY...: each key or chord with xdotool, then the speech after the first
    # FROM lines (the speech since the last step). A second call with the same TOKEN (the
    # driver tries again after a cut connection) sends no key: it only waits and reads.
    token=$1
    from=$2
    shift 2
    if first_time "$token"; then
        focus_app
        for key in "$@"; do
            # Insert is the key of Orca, not a modifier of X: xdotool sends "insert+t" as a
            # plain "t". The key of Orca stays down while the rest goes.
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
    # type TOKEN FROM TEXT: the text with xdotool, then the speech after the first FROM lines.
    if first_time "$1"; then
        as_user xdotool type --clearmodifiers --delay 70 -- "$3"
    fi
    settle
    speech_from "$2"
    ;;
wait)
    # wait TOKEN FROM SECONDS: no key, then the speech after the first FROM lines.
    first_time "$1" && sleep "$3"
    settle 1000 4000
    speech_from "$2"
    ;;
speech)
    # speech FROM: the lines of speech after the first FROM lines.
    speech_from "$1"
    ;;
serve)
    # serve: the headless server of the seat, as the other computer of another seat.
    as_user systemctl --user start robot-keyring.service
    as_user systemd-run --user --quiet --unit=robot-peer --collect \
        --working-directory="$home" "$bin/ryn-server" run
    for _ in $(seq 120); do
        (cd "$home" && as_user "$bin/ryn-server" status >/dev/null 2>&1) && break
        sleep 0.5
    done
    ;;
running)
    # Exit status 0 if the app of the seat runs.
    pgrep -u "$user" -x readwyn >/dev/null
    ;;
mount)
    # mount DEVICE: mounts the first partition of the disk DEVICE through udisks, as the
    # desktop does for a USB drive. Prints the mount point. A second call (after a cut
    # connection) prints the mount point of the first.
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
