#!/bin/bash
# Concurrent worktrees must not overwrite each other's makepkg staging directories, nor leave them behind.
set -euo pipefail
source "$(dirname -- "${BASH_SOURCE[0]}")/../lib.sh"
need_tools repo-add bsdtar

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/bin"
export PATH="$scratch/bin:$PATH"
cat > "$scratch/bin/makepkg" <<'MOCK'
#!/bin/bash
set -euo pipefail
[[ -z ${GIT_INDEX_FILE:-} ]]
mkdir -p "$BUILDDIR"
[[ ! -f $BUILDDIR/owner ]] || [[ $(cat "$BUILDDIR/owner") == "$PKGDEST" ]]
echo "$PKGDEST" > "$BUILDDIR/owner"
printf "%s\n" "$BUILDDIR" >> "$PKGDEST/builders"
startdir=$PWD
source ./PKGBUILD
metadata=$(mktemp -d)
for release in 9 10; do
  printf 'pkgname = %s\npkgver = 1-%s\npkgdesc = Package indexing fixture\nsize = 0\narch = any\n' "$pkgname" "$release" > "$metadata/.PKGINFO"
  bsdtar -cJf "$PKGDEST/$pkgname-1-$release-any.pkg.tar.xz" -C "$metadata" .PKGINFO
done
repo-add -q "$PKGDEST/fuze.db.tar.gz" "$PKGDEST/$pkgname-1-9-any.pkg.tar.xz"
rm -rf "$metadata"
MOCK
chmod +x "$scratch/bin/"*
for name in first second; do
  repo=$scratch/$name
  mkdir -p "$repo/tools" "$repo/packaging/fuze" "$repo/packaging/example"
  cp "$ROOT/tools/package" "$repo/tools/package"
  printf '#!/bin/bash\nexec "$@"\n' > "$repo/tools/machine"
  chmod +x "$repo/tools/machine"
  printf 'pkgname=fuze\npkgver=1\npkgrel=10\narch=(any)\n' > "$repo/packaging/fuze/PKGBUILD"
  cat > "$repo/packaging/example/PKGBUILD" <<'RECIPE'
pkgname=example
pkgver=1
pkgrel=10
arch=(any)
_src=${FUZE_SRC:-$startdir/../..}
RECIPE
  GIT_INDEX_FILE=$scratch/index bash "$repo/tools/package" >/dev/null
  for package in fuze example; do
    [[ $(bsdtar -xOf "$repo/build/repo/fuze.db.tar.gz" "$package-1-10/desc") == *$'%VERSION%\n1-10'* ]] || fail "package index: an older archive replaced the newest revision"
  done
done
for name in first second; do
  while read -r dir; do
    [[ $dir == /var/tmp/* ]] || fail "package build: staging is outside the Linux filesystem"
    [[ ! -e $(dirname -- "$dir") ]] || fail "package build: staging left behind" "$dir"
  done < "$scratch/$name/build/repo/builders"
done
(( $(cat "$scratch/"*/build/repo/builders | sort -u | wc -l) == 4 )) || fail "package build: packages share staging"
orphan=$(mktemp -d /var/tmp/fuze-makepkg-XXXXXX)
live=$(mktemp -d /var/tmp/fuze-makepkg-XXXXXX)
trap 'rm -rf "$scratch" "$orphan" "$live"' EXIT
echo "$scratch/removed" > "$orphan/checkout"
echo "$scratch/second" > "$live/checkout"
bash "$scratch/first/tools/package" >/dev/null
[[ ! -e $orphan ]] || fail "package build: a removed checkout's staging survived"
[[ -f $live/checkout ]] || fail "package build: a live checkout's staging was removed"
pass "package build: independent staging, removed after the build and with its checkout, newest revisions retained regardless of archive order"
