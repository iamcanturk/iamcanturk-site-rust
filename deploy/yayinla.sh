#!/usr/bin/env bash
# iamcanturk.dev'i bu repodan yayına alır: Vite, Linux x86_64 derlemesi (Docker), rsync, servisi yeniden başlatma.
#   SUNUCU=root@<ip> SSH_ANAHTAR=~/.ssh/<anahtar> deploy/yayinla.sh
# Sunucuda: /home/iamcanturk/site-rust/{surumler/<sürüm>,current,shared/.env}. Geri dönmek için:
#   ln -sfn <eski sürüm> /home/iamcanturk/site-rust/current && systemctl restart iamcanturk-site
# Servis yeniden başlarken nginx birkaç yüz milisaniye son Astro derlemesini verir (vhost'taki @statik).
set -euo pipefail
cd "$(dirname "$0")/.."
: "${SUNUCU:?SUNUCU=root@<ip> verin}"
SSH=(ssh -i "${SSH_ANAHTAR:-$HOME/.ssh/id_ed25519}" -o IdentitiesOnly=yes -o BatchMode=yes)
KOK=/home/iamcanturk/site-rust
SURUM="$(date -u +%Y%m%d-%H%M%S)-$(git rev-parse --short HEAD)"
[ -z "$(git status --porcelain)" ] || { echo "Commit edilmemiş değişiklik var."; exit 1; }

npx vite build --logLevel error
docker run --rm -v "$PWD":/src -v "$HOME/.cargo/registry":/usr/local/cargo/registry -v iamcanturk-cargo-build:/usr/local/cargo/build -w /src rust:1-bookworm bash -c '
  apt-get update -qq >/dev/null && apt-get install -y -qq gcc-x86-64-linux-gnu >/dev/null
  rustup target add x86_64-unknown-linux-gnu >/dev/null 2>&1
  CARGO_TARGET_DIR=/src/target/linux CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
  CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc cargo build --release --locked --target x86_64-unknown-linux-gnu'

rsync -a --delete -e "${SSH[*]}" \
  --exclude /target --exclude /node_modules --exclude /.git --exclude /src --exclude /tests --exclude /docs \
  --exclude /scripts --exclude /deploy --exclude /.env --exclude /public/shorts --exclude '/storage/logs/*.log' \
  ./ "$SUNUCU:$KOK/surumler/$SURUM/"
rsync -a -e "${SSH[*]}" target/linux/x86_64-unknown-linux-gnu/release/iamcanturk-site "$SUNUCU:$KOK/surumler/$SURUM/"

"${SSH[@]}" "$SUNUCU" bash -s -- "$KOK" "$SURUM" <<'EOF'
set -euo pipefail
KOK=$1; YENI=$KOK/surumler/$2
ln -sfn "$KOK/shared/.env" "$YENI/.env"
ln -sfn /home/iamcanturk/shorts-medya "$YENI/public/shorts"
chown -R iamcanturk:iamcanturk "$YENI"
ESKI=$(readlink -f "$KOK/current" || true)
ln -sfn "$YENI" "$KOK/current.yeni" && mv -Tf "$KOK/current.yeni" "$KOK/current"
systemctl restart iamcanturk-site
for i in $(seq 30); do curl -fsS -o /dev/null http://127.0.0.1:8811/up && break; sleep 0.5; done
if ! curl -fsS -o /dev/null -H 'Host: iamcanturk.dev' http://127.0.0.1:8811/yazilar/; then
  echo "Yeni sürüm cevap vermedi, geri dönülüyor: $ESKI"
  [ -n "$ESKI" ] && ln -sfn "$ESKI" "$KOK/current" && systemctl restart iamcanturk-site
  exit 1
fi
# Son 5 sürüm kalsın
ls -1dt "$KOK"/surumler/* | tail -n +6 | xargs -r rm -rf
echo "yayında: $(basename "$YENI")"
EOF
