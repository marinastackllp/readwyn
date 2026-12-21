# The units of the headless server, for the scripts of the packages: `stop_units` stops
# and disables every instance of readwyn-server@.service, `restart_units` restarts the
# instances that run. Each does nothing without systemd.
stop_units() {
    [ -d /run/systemd/system ] || return 0
    for unit in $(systemctl list-units --all --plain --no-legend 'readwyn-server@*.service' | awk '{print $1}'); do
        systemctl stop "$unit" || true
    done
    for link in /etc/systemd/system/*.wants/readwyn-server@*.service; do
        [ -L "$link" ] && systemctl disable "$(basename "$link")" || true
    done
}

restart_units() {
    [ -d /run/systemd/system ] || return 0
    systemctl daemon-reload || true
    systemctl try-restart 'readwyn-server@*.service' || true
}
