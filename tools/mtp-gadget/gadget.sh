#!/usr/bin/env bash
# The USB gadget of an MTP e-reader, for the end-to-end checks of layer 2
# (docs/information/kindle.md, "The MTP gadget"). Run it as root in the Linux desktop VM
# of the build server only, never on a host: it loads kernel modules.
#
#   gadget.sh build KVER OUT                  in a work container (it has the internet): put
#                                             umtprd, usbip, and usbipd for the kernel KVER into OUT
#   gadget.sh up kindle|tolino FOLDER [--export]
#                                             in the VM: serve FOLDER as the device. Without
#                                             --export, the VM plugs the device into itself.
#                                             With --export, the device waits on USB/IP port
#                                             3240 for another machine (the Windows VM).
#   gadget.sh down                            unplug the gadget and stop the responder
#   gadget.sh status                          the gadget, the responder, and lsusb
#
# The responder is umtprd (uMTP-Responder, GPL-3.0). `build` builds it from its public
# repository in a throwaway work container, and the VM gets only the binary. It is never
# shipped, vendored, or committed. The desktop VM has no internet, so `up` builds nothing:
# copy the files of OUT to /root/mtp-gadget of the VM first.
#
# The VM boots with Secure Boot, so it loads only signed modules. Ubuntu has no
# `dummy_hcd`, and a module that a script builds is unsigned: `insmod` gives "Key was
# rejected by service". The gadget therefore binds to the virtual device controller of
# USB/IP (`usbip-vudc`), and the VM attaches it through the virtual host controller
# (`vhci-hcd`). Both are modules of the Ubuntu kernel. `usbip` and `usbipd` come from the
# package `linux-tools-<version of the VM kernel>`.
set -euo pipefail

WORK=/root/mtp-gadget
G=/sys/kernel/config/usb_gadget/readwyn
FFS=/dev/ffs-mtp
UDC=usbip-vudc.0
UMTP_REPO=https://github.com/viveris/uMTP-Responder.git
UMTP_TAG=umtprd-1.8.1

build() {
    local kver="$1" out="$2" src
    mkdir -p "$out"
    out="$(cd "$out" && pwd)"
    DEBIAN_FRONTEND=noninteractive apt-get update -qq
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq build-essential git >/dev/null
    src="$(mktemp -d)"
    git clone -q -c advice.detachedHead=false --depth 1 --branch "$UMTP_TAG" "$UMTP_REPO" "$src/umtp"
    make -s -C "$src/umtp"
    cp "$src/umtp/umtprd" "$out/"
    # usbip and usbipd of the kernel version of the VM, from the Ubuntu package.
    (cd "$src" && apt-get download -qq "linux-tools-${kver%-generic}" 2>/dev/null)
    dpkg-deb -x "$src"/linux-tools-*.deb "$src/tools"
    cp "$src/tools/usr/lib/linux-tools-${kver%-generic}/usbip" "$src/tools/usr/lib/linux-tools-${kver%-generic}/usbipd" "$out/"
    rm -rf "$src"
    ls -l "$out"
}

# The identity of the device: vendor, product, manufacturer, product name.
identity() {
    case "$1" in
    kindle) echo "0x1949 0x9981 Amazon Kindle" ;;
    tolino) echo "0x4173 0x8000 tolino tolino" ;;
    *) echo "unknown device: $1 (kindle or tolino)" >&2; exit 2 ;;
    esac
}

up() {
    local kind="$1" folder="$2" export="${3:-}" vid pid manufacturer product
    [[ -d "$folder" ]] || { echo "no folder: $folder" >&2; exit 2; }
    for f in umtprd usbip usbipd; do
        [[ -x "$WORK/$f" ]] || { echo "missing $WORK/$f: run build and copy its files" >&2; exit 2; }
    done
    read -r vid pid manufacturer product <<<"$(identity "$kind")"
    down quiet
    modprobe libcomposite
    modprobe usbip-vudc
    modprobe vhci-hcd
    mkdir -p "$G"
    echo "$vid" >"$G/idVendor"
    echo "$pid" >"$G/idProduct"
    echo 0x0223 >"$G/bcdDevice"
    echo 0x0200 >"$G/bcdUSB"
    mkdir -p "$G/strings/0x409"
    echo "$manufacturer" >"$G/strings/0x409/manufacturer"
    echo "$product" >"$G/strings/0x409/product"
    # Not a real serial number: Readwyn never uses one.
    echo "READWYN-TEST" >"$G/strings/0x409/serialnumber"
    mkdir -p "$G/configs/c.1/strings/0x409"
    echo MTP >"$G/configs/c.1/strings/0x409/configuration"
    mkdir -p "$G/functions/ffs.mtp"
    ln -s "$G/functions/ffs.mtp" "$G/configs/c.1/"
    mkdir -p "$FFS"
    mount -t functionfs mtp "$FFS"
    mkdir -p /etc/umtprd
    cat >/etc/umtprd/umtprd.conf <<CONF
loop_on_disconnect 1
storage "$folder" "Internal Storage" "rw"
manufacturer "$manufacturer"
product "$product"
serial "READWYN-TEST"
firmware_version "Readwyn test"
interface "MTP"
usb_vendor_id $vid
usb_product_id $pid
usb_class 0x6
usb_subclass 0x1
usb_protocol 0x1
usb_dev_version 0x0223
usb_functionfs_mode 0x1
usb_dev_path "$FFS/ep0"
usb_epin_path "$FFS/ep1"
usb_epout_path "$FFS/ep2"
usb_epint_path "$FFS/ep3"
usb_max_packet_size 0x200
CONF
    setsid "$WORK/umtprd" >/var/log/umtprd.log 2>&1 </dev/null &
    echo $! >/run/umtprd.pid
    # The responder writes the descriptors to ep0, and FunctionFS then makes the endpoints.
    for _ in $(seq 50); do [[ -e "$FFS/ep1" ]] && break; sleep 0.1; done
    echo "$UDC" >"$G/UDC"
    setsid "$WORK/usbipd" --device >/var/log/usbipd.log 2>&1 </dev/null &
    echo $! >/run/usbipd.pid
    sleep 1
    if [[ "$export" != --export ]]; then
        "$WORK/usbip" attach -r 127.0.0.1 -d "$UDC"
        for _ in $(seq 50); do lsusb -d "${vid#0x}:${pid#0x}" >/dev/null 2>&1 && break; sleep 0.1; done
    fi
    status
}

down() {
    if [[ -x "$WORK/usbip" ]]; then
        local port
        for port in $("$WORK/usbip" port 2>/dev/null | sed -n 's/^Port \([0-9]*\):.*/\1/p'); do
            "$WORK/usbip" detach -p "$port" >/dev/null 2>&1 || true
        done
    fi
    local pidfile
    for pidfile in /run/usbipd.pid /run/umtprd.pid; do
        if [[ -f "$pidfile" ]]; then kill "$(cat "$pidfile")" 2>/dev/null || true; rm -f "$pidfile"; fi
    done
    if [[ -f "$G/UDC" ]] && [[ -n "$(cat "$G/UDC" 2>/dev/null)" ]]; then echo "" >"$G/UDC" || true; fi
    if mountpoint -q "$FFS"; then umount "$FFS"; fi
    if [[ -d "$G" ]]; then
        rm -f "$G/configs/c.1/ffs.mtp"
        rmdir "$G/configs/c.1/strings/0x409" "$G/configs/c.1" "$G/functions/ffs.mtp" "$G/strings/0x409" "$G" 2>/dev/null || true
    fi
    [[ "${1:-}" == quiet ]] || echo "gadget down"
}

status() {
    echo "UDC: $(cat "$G/UDC" 2>/dev/null || echo none)"
    if [[ -f /run/umtprd.pid ]] && kill -0 "$(cat /run/umtprd.pid)" 2>/dev/null; then echo "umtprd: running"; else echo "umtprd: stopped"; fi
    lsusb | grep -Ei '1949:9981|4173:8000' || echo "lsusb: no MTP e-reader on this machine"
}

case "${1:-}" in
build) build "${2:?kernel version}" "${3:?out folder}" ;;
up) up "${2:?kind}" "${3:?folder}" "${4:-}" ;;
down) down ;;
status) status ;;
*) sed -n '2,17p' "$0"; exit 2 ;;
esac
