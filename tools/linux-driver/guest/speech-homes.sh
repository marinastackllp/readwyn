# Each seat has its own copy of a saved home, because the app keeps paths of the home in its files.
set -euo pipefail
seats=__SEATS__
seat=$1
shift
names=("$@")
((${#names[@]})) || names=(empty base kobo kindle stats peer)
user=robot$seat
uid=$((2000 + seat))
home=/home/$user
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
book() {
    check books | jq -r --arg t "$1" '.ok[] | select(.title == $t) | .id' | head -1
}

if [[ ! -d $skel ]]; then
    mkdir -p "$skel"
    rsync -a --include='.config/' --include='.config/robot/***' \
        --include='.config/speech-dispatcher/***' --include='.config/xdg-desktop-portal/***' --include='.bash*' --include='.profile' \
        --exclude='*' "$home/" "$skel/"
fi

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
kept() {
    local file=$1 _
    for _ in $(seq "$2"); do
        [[ -s $file ]] && jq -e . "$file" >/dev/null 2>&1 && return 0
        sleep 1
    done
    return 1
}
# The page starts need the text system of a real window, so the app itself makes the file.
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
    # No `ryn-check` may serve the libraries when the app starts.
    pkill -u "$user" -x ryn-check >/dev/null 2>&1 || true
    sleep 1
    from=$(bash "$seat_script" "$seat" start)
    from=${from##*$'\n'}
    bash "$seat_script" "$seat" type home/keeper/1 "$from" Keeper >/dev/null
    sleep 2
    bash "$seat_script" "$seat" key home/keeper/2 "$from" Return >/dev/null
    bash "$seat_script" "$seat" key home/keeper/3 "$from" Return >/dev/null
    # If the reader did not write the file, the page of the book writes it after a complete count.
    kept "$file" 180 || true
    bash "$seat_script" "$seat" key home/keeper/4 "$from" Escape >/dev/null
    if ! kept "$file" 60; then
        echo "speech-homes: no page starts of $title in $file for $user; the speech:" >&2
        bash "$seat_script" "$seat" speech "$from" >&2 || true
        bash "$seat_script" "$seat" stop >/dev/null 2>&1 || true
        return 1
    fi
    bash "$seat_script" "$seat" key home/keeper/5 "$from" ctrl+q >/dev/null
    for _ in $(seq 30); do
        [[ $(bash "$seat_script" "$seat" running) == yes ]] || break
        sleep 1
    done
    bash "$seat_script" "$seat" stop >/dev/null 2>&1 || true
    bash "$seat_script" "$seat" up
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
    check introduced >/dev/null
    local source
    source=$(as_user mktemp -d /tmp/speech-calibre-XXXXXX)/library
    as_user "$bin/ryn-make-fixtures" "$source" >/dev/null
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
        bash "$0" $((seat + seats)) peerhome
        ;;
    peerhome)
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
