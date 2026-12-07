#!/bin/bash
# End-to-end test of keytether-gadget and keytether-core in a QEMU virtual
# machine running the Ubuntu kernel. The dummy_hcd USB controller connects
# the gadget to a USB host on the same machine, so the test can check the
# keys and mouse events the host receives.
#
# Usage: tests/gadget/run.sh TYPE_TEXT MOUSE
#
#   TYPE_TEXT, MOUSE  the keytether-core type_text and mouse examples,
#                     statically linked:
#                     cargo build -p keytether-core --examples --release \
#                         --target x86_64-unknown-linux-musl
#
# Needs: qemu-system-x86, busybox-static, cpio, zstd, curl, a C compiler, and
# the linux-headers package of the kernel under test (KERNEL_VERSION, by
# default the one linux-image-generic depends on).

set -euo pipefail

[ $# -eq 2 ] || { sed -n '7,12p' "$0" >&2; exit 2; }
type_text=$(realpath "$1")
mouse=$(realpath "$2")
here=$(dirname "$(realpath "$0")")
repo=$(realpath "$here/../..")

kernel=${KERNEL_VERSION:-$(apt-cache depends linux-image-generic |
    grep -o 'linux-image-[0-9][^ ]*-generic' | head -n 1 | sed 's/^linux-image-//')}
headers=/usr/src/linux-headers-$kernel
[ -d "$headers" ] || { echo "missing $headers: install linux-headers-$kernel" >&2; exit 1; }
echo "Kernel: $kernel"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

apt-get download -q "linux-image-unsigned-$kernel" "linux-modules-$kernel" \
    "linux-modules-extra-$kernel" 2>/dev/null
for deb in ./*.deb; do
    dpkg-deb -x "$deb" kernel
done
modules=kernel/lib/modules/$kernel/kernel

# Ubuntu does not build dummy_hcd: build it from the upstream source of the
# same kernel release.
release=${kernel%%-*}
tag=v${release%.0}
mkdir dummy
curl -fsSL -o dummy/dummy_hcd.c \
    "https://raw.githubusercontent.com/torvalds/linux/$tag/drivers/usb/gadget/udc/dummy_hcd.c"
echo 'obj-m := dummy_hcd.o' > dummy/Makefile
make -s -C "$headers" M="$work/dummy" modules

mkdir -p root/{bin,usr/bin,etc,proc,sys,dev,tmp,modules}
cp "$(command -v busybox)" root/bin/busybox
for applet in $(root/bin/busybox --list); do
    [ "$applet" = busybox ] || ln -s busybox "root/bin/$applet"
done
order=(udc-core libcomposite usb_f_hid u_serial usb_f_acm u_ether usb_f_ecm hid usbhid hid-generic cdc-acm)
for module in "${order[@]}"; do
    path=$(find "$modules" -name "$module.ko.zst" | head -n 1)
    zstd -q -d "$path" -o "root/modules/$module.ko"
done
cp dummy/dummy_hcd.ko root/modules/
printf '%s\n' "${order[@]}" dummy_hcd > root/modules/order
printf 'root:x:0:0::/:/bin/sh\nphablet:x:32011:32011::/tmp:/bin/sh\n' > root/etc/passwd
printf 'root:x:0:\nphablet:x:32011:\n' > root/etc/group
cp "$here/init" root/init
cp "$repo/keytether-gadget" "$type_text" "$mouse" root/usr/bin/
(cd root && find . | cpio -o -H newc --quiet | gzip > ../initrd.gz)

accel=tcg
[ -w /dev/kvm ] && accel=kvm
timeout 600 qemu-system-x86_64 -accel "$accel" -m 1024 -smp 2 -nographic -no-reboot \
    -kernel "kernel/boot/vmlinuz-$kernel" -initrd initrd.gz \
    -append "console=ttyS0 quiet panic=-1" | tr -d '\r' | tee log |
    grep -E '^(PASS|FAIL|RESULT|---|  expected)'
grep -q '^RESULT: PASS' log
