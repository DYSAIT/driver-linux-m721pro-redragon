#!/usr/bin/env bash
# Comando de release SemVer: scripts/release.sh <major|minor|patch|X.Y.Z>
# Atualiza Cargo.toml + tauri.conf.json, commita e cria tag anotada vX.Y.Z.
# Push é sempre manual.
set -euo pipefail

cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"

bump="${1:-}"
case "$bump" in
  major|minor|patch) ;;
  v[0-9]*.[0-9]*.[0-9]*|[0-9]*.[0-9]*.[0-9]*) ;;
  *) echo "uso: $0 <major|minor|patch|X.Y.Z>" >&2; exit 2 ;;
esac

if [ "$(git branch --show-current)" != "master" ]; then
  echo "rode a release a partir da branch master" >&2
  exit 1
fi

if [ -n "$(git status --porcelain)" ]; then
  echo "working tree sujo; commite ou stashe antes da release" >&2
  exit 1
fi

cur=$(sed -n 's/^version = "\(.*\)"/\1/p' src-tauri/Cargo.toml | head -1)
IFS=. read -r maj min pat <<<"$cur"

case "$bump" in
  major) next="$((maj + 1)).0.0" ;;
  minor) next="${maj}.$((min + 1)).0" ;;
  patch) next="${maj}.${min}.$((pat + 1))" ;;
  *) next="${bump#v}" ;;
esac

if ! [[ "$next" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "versão inválida: $next" >&2
  exit 2
fi

if git rev-parse -q --verify "refs/tags/v$next" >/dev/null; then
  echo "tag v$next já existe" >&2
  exit 1
fi

sed -i "0,/^version = \".*\"/s//version = \"$next\"/" src-tauri/Cargo.toml
sed -i "s/\"version\": \"$cur\"/\"version\": \"$next\"/" src-tauri/tauri.conf.json
sed -i "/^name = \"m721pro\"$/{n;s/^version = \".*\"/version = \"$next\"/}" src-tauri/Cargo.lock
files=(src-tauri/Cargo.toml src-tauri/tauri.conf.json src-tauri/Cargo.lock)
if [ -f CHANGELOG.md ] && [ -d docs/projeto ]; then
  cp CHANGELOG.md docs/projeto/changelog.md
  files+=(docs/projeto/changelog.md)
fi
if [ -f packaging/arch/PKGBUILD ]; then
  sed -i "s/^pkgver=.*/pkgver=$next/" packaging/arch/PKGBUILD
  files+=(packaging/arch/PKGBUILD)
fi

# tarball do asset (usado pelo PKGBUILD; sha256 entra no PKGBUILD antes do commit)
asset_dir="/tmp/m721pro-v$next-linux-x86_64"
asset_tar="/tmp/m721pro-v$next-linux-x86_64.tar.gz"
cargo build --release --manifest-path src-tauri/Cargo.toml
rm -rf "$asset_dir"
mkdir -p "$asset_dir"
cp src-tauri/target/release/m721pro "$asset_dir/"
cp src-tauri/icons/icon.png "$asset_dir/m721pro.png"
cp scripts/99-redragon-m721pro.rules "$asset_dir/"
cp install.sh "$asset_dir/"
chmod +x "$asset_dir/install.sh"
printf '[Desktop Entry]\nType=Application\nName=Redragon M721-Pro\nComment=Configurador Redragon M721-Pro\nExec=m721pro\nIcon=m721pro\nTerminal=false\nCategories=Utility;Settings;\nStartupNotify=true\n' > "$asset_dir/m721pro.desktop"
tar -C /tmp -czf "$asset_tar" "m721pro-v$next-linux-x86_64"
sha=$(sha256sum "$asset_tar" | cut -d' ' -f1)
if [ -f packaging/arch/PKGBUILD ]; then
  sed -i "s/^sha256sums=('[0-9a-f]*'/sha256sums=('$sha'/" packaging/arch/PKGBUILD
fi

git add "${files[@]}"
git commit -m "chore(release): v$next"
git tag -a "v$next" -m "release v$next"

# mantém develop sincronizado com master para evitar conflitos
if git show-ref -q --verify refs/heads/develop; then
  git checkout -q develop
  git merge --no-edit master
  git checkout -q master
else
  git branch develop master
fi

echo "v$next criada e develop sincronizada."
echo "Asset para anexar: $asset_tar (sha256 $sha)"
echo "Push manual: git push origin master develop --follow-tags"
