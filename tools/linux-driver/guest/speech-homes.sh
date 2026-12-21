# Makes the saved homes of one seat of the speech checks (docs/platforms/vm-linux.md, "The speech
# checks"). The driver runs it as root with bash: `bash -s SEAT [HOME...]`. A saved home is
# the whole home folder of the seat user after its setup, in /var/lib/robots/homes/<name>/<user>.
# Each seat has its own copy, because the app keeps paths of the home in its files. The
# homes: empty, base, kobo, kindle, stats, and peer (base, and the home of the other
# computer in /var/lib/robots/homes/peer/<user>-peer). The home base, and each home that
# starts from it, holds one reader session of The Keeper's Almanac in the app on the display
# of the seat (keeper_session).
set -euo pipefail
# The number of seats: seat N+__SEATS__ is the other computer of seat N.
seats=__SEATS__
seat=$1
shift
names=("$@")
((${#names[@]})) || names=(empty base kobo kindle stats peer)
user=robot$seat
uid=$((2000 + seat))
home=/home/$user
# A local copy of the binaries of the shared volume: a binary on virtiofs can fail to start
# ("Bad address") after the build replaced it. The driver syncs the copy after each build.
bin=/var/lib/robots/bin
data=/opt/robots/data
homes=/var/lib/robots/homes
skel=/var/lib/robots/skel/$user
seat_script=/var/lib/robots/speech-seat.sh

as_user() {
    runuser -u "$user" -- env HOME="$home" USER="$user" LOGNAME="$user" \
        XDG_RUNTIME_DIR=/run/user/$uid DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/$uid/bus \
        "$@"
}
check() {
    (cd "$home" && as_user "$bin/ryn-check" "$@")
}
# The ID of the book with the exact title, in the first library with books.
book() {
    check books | jq -r --arg t "$1" '.ok[] | select(.title == $t) | .id' | head -1
}

# The skeleton: the files of the seat that the setup wrote, before any home.
if [[ ! -d $skel ]]; then
    mkdir -p "$skel"
    rsync -a --include='.config/' --include='.config/robot/***' \
        --include='.config/speech-dispatcher/***' --include='.config/xdg-desktop-portal/***' --include='.bash*' --include='.profile' \
        --exclude='*' "$home/" "$skel/"
fi

# The Natural voices: downloaded once for every seat (under a lock), then copied.
voices() {
    local store=/var/lib/robots/voices target=$home/.local/share/readwyn/Voices
    mkdir -p "$store"
    (
        flock 9
        if [[ ! -f $store/natural/ready ]]; then
            check download-voice natural >/dev/null
            rsync -a "$target/" "$store/"
        fi
    ) 9>/var/lib/robots/voices.lock
    if [[ ! -f $target/natural/ready ]]; then
        mkdir -p "$target"
        rsync -a "$store/" "$target/"
        chown -R "$user:$user" "$home/.local"
    fi
}
fresh() {
    bash "$seat_script" "$seat" stop >/dev/null 2>&1 || true
    rsync -a --delete "$skel/" "$home/"
    chown -R "$user:$user" "$home"
    bash "$seat_script" "$seat" up
    # No ryn-check may serve the libraries when the app starts.
    sleep 1
}
finish() {
    pkill -u "$user" -x ryn-check >/dev/null 2>&1 || true
    bash "$seat_script" "$seat" save "$1"
    echo "home $1 of $user: saved"
}
downloads() {
    mkdir -p "$home/Downloads"
    cp "$data/downloads/"* "$home/Downloads/"
    chown -R "$user:$user" "$home/Downloads"
}
calibre() {
    as_user "$bin/ryn-make-fixtures" "$home/Calibre Library" >/dev/null
}
# Exit status 0 when FILE holds JSON, at most SECONDS seconds from now.
kept() {
    local file=$1 _
    for _ in $(seq "$2"); do
        [[ -s $file ]] && jq -e . "$file" >/dev/null 2>&1 && return 0
        sleep 1
    done
    return 1
}
# One reader session of The Keeper's Almanac. The page of the book keeps the page starts
# of the last layout of the reader in the cache (docs/storage.md, "The pages of the reader"), so that the
# Highlights tab of a later session gives the page of the reader. The page starts need the
# text system of a real window: the app runs on the display of the seat, and the keys of
# a reader open the book in the reader (the path of the check
# highlight-page-estimate-disagrees). The home fails without the file.
keeper_session() {
    local title="The Keeper's Almanac" id library file status after started from
    id=$(book "$title")
    library=$(check libraries | jq -r '.ok[] | select(.name == "My library") | .id' | head -1)
    if [[ -z $id || -z $library ]]; then
        echo "speech-homes: no $title in My library of $user" >&2
        return 1
    fi
    file=$home/.cache/readwyn/$library/page-starts/$id.json
    status=$(check books | jq -r --argjson id "$id" '.ok[] | select(.id == $id) | .status // "none"')
    # No ryn-check may serve the libraries when the app starts.
    pkill -u "$user" -x ryn-check >/dev/null 2>&1 || true
    sleep 1
    from=$(bash "$seat_script" "$seat" start)
    from=${from##*$'\n'}
    # The search of the library takes the typed title; Return opens the page of the first
    # book that it finds, with the focus on Read; Return opens the reader.
    bash "$seat_script" "$seat" type home/keeper/1 "$from" Keeper >/dev/null
    sleep 2
    bash "$seat_script" "$seat" key home/keeper/2 "$from" Return >/dev/null
    bash "$seat_script" "$seat" key home/keeper/3 "$from" Return >/dev/null
    # The reader writes the file when its count of the whole book ends. The page of the
    # book writes it too when it shows after a complete count.
    kept "$file" 180 || true
    bash "$seat_script" "$seat" key home/keeper/4 "$from" Escape >/dev/null
    if ! kept "$file" 60; then
        echo "speech-homes: no page starts of $title in $file for $user; the speech:" >&2
        bash "$seat_script" "$seat" speech "$from" >&2 || true
        bash "$seat_script" "$seat" stop >/dev/null 2>&1 || true
        return 1
    fi
    # Quit, as a reader does; `finish` stops an app that is still there.
    bash "$seat_script" "$seat" key home/keeper/5 "$from" ctrl+q >/dev/null
    for _ in $(seq 30); do
        bash "$seat_script" "$seat" running || break
        sleep 1
    done
    bash "$seat_script" "$seat" stop >/dev/null 2>&1 || true
    bash "$seat_script" "$seat" up
    # The session must not change what the tasks of the home expect of the book: its
    # status, and "Read" on its page (progress 0).
    after=$(check books | jq -r --argjson id "$id" '.ok[] | select(.id == $id) | .status // "none"')
    if [[ $after != "$status" ]]; then
        check set-status "$id" "$status" >/dev/null
    fi
    started=$(check books | jq -r --argjson id "$id" '.ok[] | select(.id == $id) | (.percent // 0) > 0')
    if [[ $started == true ]]; then
        echo "speech-homes: $title of $user has progress after its reader session" >&2
    fi
}
base() {
    fresh
    downloads
    # The reader of every home but `empty` went through the first run before.
    check introduced >/dev/null
    # A new folder each time: the tool refuses a folder that holds a library. Nothing deletes
    # the old folders; /tmp is empty again after a boot.
    local source
    source=$(as_user mktemp -d /tmp/speech-calibre-XXXXXX)/library
    as_user "$bin/ryn-make-fixtures" "$source" >/dev/null
    # The calibre library stays in its usual place after its import, and a friend's copy.
    calibre
    as_user "$bin/ryn-make-fixtures" "$home/Old Calibre" >/dev/null
    check import-into 'My library' "$source" >/dev/null
    local args=()
    for file in "$data/library/"*; do
        args+=(add "$file")
    done
    check "${args[@]}" >/dev/null
    check set-status "$(book 'Pride and Prejudice')" currently-reading \
        progress "$(book 'Pride and Prejudice')" 35 \
        set-status "$(book 'Great Expectations')" to-read \
        set-status "$(book 'Walden')" next-up \
        shelf "$(book 'Pride and Prejudice')" 'Book club' \
        shelf "$(book 'Emma')" 'Book club' >/dev/null
    # The place where the reader stopped in Pride and Prejudice: the start of chapter 21,
    # about a third of the book.
    check position "$(book 'Pride and Prejudice')" 'The discussion of Mr. Collins' >/dev/null
    voices
    keeper_session
}

for name in "${names[@]}"; do
    case "$name" in
    empty)
        fresh
        downloads
        calibre
        finish empty
        ;;
    base)
        base
        finish base
        ;;
    kobo)
        base
        args=()
        while IFS= read -r file; do
            args+=(add "$file")
        done < <(find "$data/calibre" -name '*.epub' -not -name '._*' | sort)
        check "${args[@]}" >/dev/null
        finish kobo
        ;;
    kindle)
        base
        args=()
        for file in "$data/kindle/"*; do
            args+=(add "$file")
        done
        check "${args[@]}" >/dev/null
        finish kindle
        ;;
    stats)
        base
        library=$(check libraries | jq -r '.ok[0].name')
        as_user "$bin/ryn-make-library" --home "$home" --reading-time --library "$library" --until "$(date -u -d tomorrow +%Y-%m-%dT00:00:00Z)" >/dev/null
        # Three books finished in 2025, for the tasks about that year: the first, the
        # longest (the most pages), and the last.
        as_user "$bin/ryn-make-library" --home "$home" --library "$library" \
            --finish "Grimm's Fairy Tales=2025-02-09T20:00:00Z" \
            --finish "Great Expectations=2025-06-21T20:00:00Z" \
            --finish "Walden=2025-11-30T20:00:00Z" >/dev/null
        for id in $(check books | jq -r '.ok[].id'); do
            check count-words "$id" >/dev/null || true
        done
        finish stats
        ;;
    peer)
        base
        finish peer
        # The other computer of this seat: seat N+8, with its own library and server.
        bash "$0" $((seat + seats)) peerhome
        ;;
    peerhome)
        # The home of the other computer: a headless server on 127.0.0.1:(7400+N) of the
        # seat N that it serves, with The Iliad and The Odyssey.
        fresh
        bash "$seat_script" "$seat" serve
        (cd "$home" && as_user "$bin/ryn-server" listen local $((7400 + seat - seats))) >/dev/null
        check add "$data/peer/the-iliad.epub" add "$data/peer/the-odyssey.epub" >/dev/null
        finish peerhome
        ;;
    *)
        echo "speech-homes: no home $name" >&2
        exit 2
        ;;
    esac
done
