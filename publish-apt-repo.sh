#!/usr/bin/env bash
# Put a release's .deb into the signed APT repository on GitHub Pages, so
# Debian and Ubuntu users get updates with "apt upgrade". moriartty never
# checks for updates itself, so without this a hand-installed .deb would
# quietly fall behind on security fixes.
#
# Usage:
#   ./publish-apt-repo.sh KEY [TAG]   # KEY: your GPG key's e-mail or fingerprint
#                                     # TAG: default v<version in Cargo.toml>
#
# Run it after ./sign-release.sh. It downloads the release's .deb with
# SHA256SUMS and SHA256SUMS.asc, checks both, and rebuilds the repository in a
# worktree of the gh-pages branch, under apt/:
#   apt/pool/main/m/moriartty/moriartty_<version>-1_amd64.deb  (the newest only;
#                                          older ones stay on the Releases page)
#   apt/dists/stable/main/binary-amd64/Packages, Packages.gz
#   apt/dists/stable/Release, InRelease, Release.gpg
#   apt/moriartty.asc                     (your public key)
# The index files are made in a Debian container (apt-ftparchive), so no
# Debian tools are needed here. Signing happens here, with your key, which
# never goes into the container or into CI.
#
# It commits to gh-pages and never pushes. Review the commit, then:
#   git push origin gh-pages
# Once, on GitHub: Settings → Pages → Deploy from a branch → gh-pages, / (root).
# The repository is then at https://<owner>.github.io/<repo>/apt.
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

KEY="${1:?usage: ./publish-apt-repo.sh KEY [TAG]   (KEY: your GPG key e-mail or fingerprint)}"
VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n1)
TAG="${2:-v$VERSION}"
IMAGE=docker.io/library/debian:trixie

for tool in gpg gh git sha256sum; do
    if ! command -v "$tool" >/dev/null; then
        echo "Need $tool (Fedora: sudo dnf install gnupg2 gh git coreutils)." >&2
        exit 1
    fi
done
if command -v podman >/dev/null; then
    ENGINE=podman
elif command -v docker >/dev/null; then
    ENGINE=docker
else
    echo "Need podman or docker (Fedora: sudo dnf install podman, Debian/Ubuntu: sudo apt install podman)." >&2
    exit 1
fi
if ! gpg --list-secret-keys "$KEY" >/dev/null 2>&1; then
    echo "No secret GPG key for $KEY." >&2
    exit 1
fi
REPO=$(gh repo view --json nameWithOwner --jq .nameWithOwner)

WORK=$(mktemp -d)
PAGES="$WORK/pages"
cleanup() {
    git worktree remove --force "$PAGES" >/dev/null 2>&1 || true
    rm -rf "$WORK"
    git worktree prune
}
trap cleanup EXIT

echo "Downloading the .deb of $TAG from $REPO..."
mkdir "$WORK/dl"
gh release download "$TAG" --repo "$REPO" --dir "$WORK/dl" \
    --pattern '*.deb' --pattern 'SHA256SUMS' --pattern 'SHA256SUMS.asc'
if [[ ! -f "$WORK/dl/SHA256SUMS.asc" ]]; then
    echo "$TAG is not signed yet. Run ./sign-release.sh $KEY $TAG first." >&2
    exit 1
fi
(
    cd "$WORK/dl"
    gpg --verify SHA256SUMS.asc SHA256SUMS
    sha256sum -c SHA256SUMS --ignore-missing
)
debs=("$WORK"/dl/*.deb)
if [[ ! -f "${debs[0]}" ]]; then
    echo "$TAG has no .deb." >&2
    exit 1
fi

# The gh-pages branch: the local one (it may hold an earlier, unpushed run),
# else GitHub's, else a new branch with nothing in it.
git fetch --quiet origin gh-pages 2>/dev/null || true
if git rev-parse --verify --quiet refs/heads/gh-pages >/dev/null; then
    git worktree add --quiet "$PAGES" gh-pages
elif git rev-parse --verify --quiet refs/remotes/origin/gh-pages >/dev/null; then
    git worktree add --quiet -b gh-pages "$PAGES" origin/gh-pages
else
    git worktree add --quiet --detach "$PAGES"
    git -C "$PAGES" checkout --quiet --orphan gh-pages
    git -C "$PAGES" rm -r --quiet --force .
fi

APT="$PAGES/apt"
POOL="$APT/pool/main/m/moriartty"
mkdir -p "$POOL"
rm -f "$POOL"/*.deb
cp "${debs[@]}" "$POOL/"
# Not a Jekyll site: serve the files as they are.
touch "$PAGES/.nojekyll"

# Index files, in a container. Under docker its files would belong to root;
# under rootless podman, root in the container is you already.
FIX_OWNER=":"
if [[ "$ENGINE" == docker ]]; then
    FIX_OWNER="chown -R $(id -u):$(id -g) /repo"
fi
echo "Making the index files in $IMAGE using $ENGINE..."
"$ENGINE" run --rm -i \
    -e FIX_OWNER="$FIX_OWNER" \
    -v "$APT":/repo:Z \
    "$IMAGE" \
    bash -c '
set -euo pipefail
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends apt-utils >/dev/null
cd /repo
rm -rf dists
mkdir -p dists/stable/main/binary-amd64
apt-ftparchive packages pool > dists/stable/main/binary-amd64/Packages
gzip -9nk dists/stable/main/binary-amd64/Packages
apt-ftparchive \
    -o APT::FTPArchive::Release::Origin=moriartty \
    -o APT::FTPArchive::Release::Label=moriartty \
    -o APT::FTPArchive::Release::Suite=stable \
    -o APT::FTPArchive::Release::Codename=stable \
    -o APT::FTPArchive::Release::Architectures=amd64 \
    -o APT::FTPArchive::Release::Components=main \
    -o "APT::FTPArchive::Release::Description=moriartty releases" \
    release dists/stable > /tmp/Release
mv /tmp/Release dists/stable/Release
eval "$FIX_OWNER"
'

echo "Signing the repository with $KEY..."
gpg --local-user "$KEY" --armor --detach-sign --output "$APT/dists/stable/Release.gpg" \
    "$APT/dists/stable/Release"
gpg --local-user "$KEY" --clearsign --output "$APT/dists/stable/InRelease" \
    "$APT/dists/stable/Release"
gpg --armor --export "$KEY" > "$APT/moriartty.asc"

git -C "$PAGES" add -A
if git -C "$PAGES" diff --cached --quiet; then
    echo "The repository already has $TAG; nothing to commit."
    exit 0
fi
git -C "$PAGES" commit --quiet -m "APT repository: moriartty $TAG"

OWNER=${REPO%%/*}
NAME=${REPO#*/}
echo
echo "Committed to gh-pages. Review it, then publish:"
echo "  git log --stat -1 gh-pages"
echo "  git push origin gh-pages"
echo "Users add https://${OWNER,,}.github.io/$NAME/apt (see the README)."
