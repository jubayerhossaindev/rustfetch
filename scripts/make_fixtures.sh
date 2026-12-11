#!/usr/bin/env bash
# Generates the committed fixture trees used by the test suite.
# All personal data is synthetic (user "dev", host "fixture-host").
set -euo pipefail
cd "$(dirname "$0")/../tests/fixtures"

# ---------------------------------------------------------------- intel-desktop
S=intel-desktop
rm -rf "$S"; mkdir -p "$S"/{etc,proc/{self,net,42,41},sys/{class/{dmi/id,power_supply/{BAT0,AC},drm},devices/system/cpu},usr/share/{gnome,hwdata,icons/default},var/lib/{dpkg,pacman/local,flatpak/app},lib/apk/db,snap,home/.config/gtk-3.0}; rm -rf "$S/home/.config/kdeglobals"

cat > "$S/etc/os-release" <<'EOF'
NAME="Ubuntu"
PRETTY_NAME="Ubuntu 24.04 LTS"
ID=ubuntu
ID_LIKE=debian
VERSION_ID="24.04"
VERSION_CODENAME=noble
EOF

for i in 0 1; do
  mkdir -p "$S/proc/$i"
done
cat > "$S/proc/cpuinfo" <<'EOF'
processor       : 0
vendor_id       : GenuineIntel
cpu MHz         : 2400.000
model name      : Intel(R) Core(TM) i5-8250U CPU @ 1.80GHz
flags           : sse2 ssse3 sse4_1 sse4_2 popcnt avx avx2 bmi1 bmi2 fma movbe

processor       : 1
vendor_id       : GenuineIntel
cpu MHz         : 2400.000
model name      : Intel(R) Core(TM) i5-8250U CPU @ 1.80GHz
flags           : sse2 ssse3 sse4_1 sse4_2 popcnt avx avx2 bmi1 bmi2 fma movbe
EOF

cat > "$S/proc/meminfo" <<'EOF'
MemTotal:       16384000 kB
MemFree:         2000000 kB
MemAvailable:    8000000 kB
Buffers:          100000 kB
Cached:           500000 kB
SwapCached:            0 kB
Shmem:             50000 kB
SReclaimable:      60000 kB
SwapTotal:       2097152 kB
SwapFree:        1048576 kB
EOF

echo "3690.55 7000.12" > "$S/proc/uptime"
echo "Linux version 6.6.0-fixture (gcc 13) #1 SMP" > "$S/proc/version"

cat > "$S/proc/self/mountinfo" <<'EOF'
24 1 8:1 / / rw,relatime - ext4 /dev/sda1 rw
25 24 0:6 / /proc rw,nosuid - proc proc rw
26 24 0:20 / /dev rw,nosuid - tmpfs tmpfs mode=755
27 24 8:2 / /home rw,relatime - ext4 /dev/sdb1 rw
28 24 0:21 / /run rw,nosuid - tmpfs tmpfs rw
EOF

cat > "$S/proc/net/route" <<'EOF'
Iface   Destination     Gateway Flags   RefCnt  Use     Metric  Iface
eth0    00000000        C0A80101        0003    0       0       0       eth0
EOF

for pid in 42 41; do
  mkdir -p "$S/proc/$pid"
done
echo "42 (fish) S 41 0 0 0" > "$S/proc/42/stat"
echo "41 (kitty) S 1 0 0 0" > "$S/proc/41/stat"
mkdir -p "$S/proc/100"
echo "100 (mutter) S 1 0 0 0" > "$S/proc/100/stat"

echo "ASUSTeK COMPUTER INC." > "$S/sys/class/dmi/id/sys_vendor"
echo "TUF Gaming F15" > "$S/sys/class/dmi/id/product_name"
echo "FX506" > "$S/sys/class/dmi/id/product_version"

for i in 0 1 2 3; do
  mkdir -p "$S/sys/devices/system/cpu/cpu$i/topology" "$S/sys/devices/system/cpu/cpu$i/cpufreq"
  echo 0 > "$S/sys/devices/system/cpu/cpu$i/topology/physical_package_id"
  echo "$i" > "$S/sys/devices/system/cpu/cpu$i/topology/core_id"
  echo 3800000 > "$S/sys/devices/system/cpu/cpu$i/cpufreq/cpuinfo_max_freq"
done

echo Battery > "$S/sys/class/power_supply/BAT0/type"
echo 85 > "$S/sys/class/power_supply/BAT0/capacity"
echo Discharging > "$S/sys/class/power_supply/BAT0/status"
echo TestBat > "$S/sys/class/power_supply/BAT0/model_name"
echo Mains > "$S/sys/class/power_supply/AC/type"
echo 1 > "$S/sys/class/power_supply/AC/online"

mkdir -p "$S/sys/class/drm/card0/device" "$S/sys/class/drm/card0-HDMI-A-1"
echo 0x8086 > "$S/sys/class/drm/card0/device/vendor"
echo 0x3ea0 > "$S/sys/class/drm/card0/device/device"
echo 0x030000 > "$S/sys/class/drm/card0/device/class"
echo connected > "$S/sys/class/drm/card0-HDMI-A-1/status"
printf '1920x1080\n1680x1050\n' > "$S/sys/class/drm/card0-HDMI-A-1/modes"

cat > "$S/usr/share/gnome/gnome-version.xml" <<'EOF'
<gnome-version>
<platform>46</platform>
<minor>2</minor>
<micro>1</micro>
</gnome-version>
EOF

cat > "$S/usr/share/hwdata/pci.ids" <<'EOF'
8086  Intel Corporation
EOF
printf '\t3ea0  UHD Graphics 620\n' >> "$S/usr/share/hwdata/pci.ids"

cat > "$S/usr/share/icons/default/index.theme" <<'EOF'
[Icon Theme]
Inherits=Adwaita
EOF

cat > "$S/var/lib/dpkg/status" <<'EOF'
Package: bash
Status: install ok installed

Package: coreutils
Status: install ok installed

Package: dpkg
Status: install ok installed

Package: notinstalled
Status: deinstall ok config-files
EOF

mkdir -p "$S/var/lib/pacman/local/bash-5.2" "$S/var/lib/pacman/local/coreutils-9.1"
mkdir -p "$S/var/lib/flatpak/app/org.test.App"
cat > "$S/lib/apk/db/installed" <<'EOF'
P:alpine-baselayout
P:busybox
EOF
mkdir -p "$S/snap/firefox"

cat > "$S/home/.config/gtk-3.0/settings.ini" <<'EOF'
[Settings]
gtk-theme-name=Adwaita
gtk-icon-theme-name=Papirus
gtk-font-name=Cantarell 11
gtk-cursor-theme-name=Bibata-Modern-Ice
gtk-cursor-theme-size=24
EOF

cat > "$S/home/.config/kdeglobals" <<'EOF'
[KDE]
widgetStyle=Breeze
EOF

# ---------------------------------------------------------------- arm-board
S=arm-board
rm -rf "$S"; mkdir -p "$S"/{proc/{device-tree,self},etc}
printf 'Raspberry Pi 4 Model B\0\n' > "$S/proc/device-tree/model"
cat > "$S/proc/cpuinfo" <<'EOF'
processor       : 0
model name      : ARMv7 Processor rev 3 (v7l)
BogoMIPS        : 108.00
Hardware        : BCM2835
EOF
cat > "$S/proc/meminfo" <<'EOF'
MemTotal:        1000000 kB
MemAvailable:     500000 kB
SwapTotal:             0 kB
SwapFree:              0 kB
EOF
cat > "$S/etc/os-release" <<'EOF'
NAME="Raspbian GNU/Linux"
PRETTY_NAME="Raspbian GNU/Linux 12 (bookworm)"
ID=raspbian
ID_LIKE=debian
EOF

# ---------------------------------------------------------------- container
S=container
rm -rf "$S"; mkdir -p "$S"/{etc,proc/self}
cat > "$S/etc/os-release" <<'EOF'
NAME="Alpine Linux"
ID=alpine
PRETTY_NAME="Alpine Linux v3.21"
EOF
cat > "$S/proc/meminfo" <<'EOF'
MemTotal:         500000 kB
MemAvailable:     400000 kB
SwapTotal:             0 kB
SwapFree:              0 kB
EOF
echo "120.5 30.0" > "$S/proc/uptime"

# ---------------------------------------------------------------- escape-eval
S=escape-eval
rm -rf "$S"; mkdir -p "$S"/etc
CSI=$(printf '\033[')
printf "NAME=\"${CSI}31mEvil${CSI}0m Distro\"\nPRETTY_NAME=\"\033]0;evil\007Bad${CSI}31mName${CSI}0m\"\nID=evil\n" > "$S/etc/os-release"

echo "fixtures written:"
find . -maxdepth 1 -mindepth 1 -type d | sort
