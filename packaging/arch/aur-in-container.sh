#!/usr/bin/env bash
# Runs INSIDE the Arch Linux container (see update-aur.sh).
# Expects packaging/arch in /build, output in /out.
set -euo pipefail

pacman -Syu --noconfirm --needed base-devel pacman-contrib >/dev/null

# makepkg and updpkgsums refuse to run as root.
useradd -m builder
WORK=/home/builder/aur
mkdir -p "$WORK"
cp /build/packaging/arch/PKGBUILD "$WORK/"
chown -R builder: "$WORK"
cd "$WORK"

# Downloads GitHub's archive of the tag and puts its checksum in the PKGBUILD.
runuser -u builder -- updpkgsums

# Build and test exactly what AUR users will: that archive, checksum checked.
# build-arch.sh builds the working tree instead, so only this catches a
# PKGBUILD that doesn't fit the published archive.
mapfile -t DEPS < <(
    # shellcheck source=/dev/null
    source ./PKGBUILD
    printf '%s\n' "${depends[@]}" "${makedepends[@]}"
)
pacman -S --noconfirm --needed "${DEPS[@]}" >/dev/null
runuser -u builder -- makepkg -f --noconfirm
echo "Test build of the AUR package passed."

runuser -u builder -- makepkg --printsrcinfo > .SRCINFO

cp PKGBUILD .SRCINFO /out/
echo "Checksum: $(sed -n "s/^sha256sums=//p" PKGBUILD)"
