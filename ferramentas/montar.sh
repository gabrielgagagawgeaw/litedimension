#!/usr/bin/env bash
# Monta os pacotes da Lite Dimension e depois a ISO. Roda como root DENTRO de um Arch
# (no GitHub é o container "archlinux"; no teu PC use ferramentas/montar-no-pc.sh).
# Uso: montar.sh [versão]      LITE_SO_PACOTES=1 para antes da ISO      LITE_ZSTD=3 comprime rápido, pra teste
set -euo pipefail
R=$(cd "$(dirname "$0")/.." && pwd); O=${LITE_OBRA:-/var/tmp/lite}; export LITE_VERSAO=${1:-dev}
[ "$(id -u)" = 0 ] || { echo "precisa ser root"; exit 1; }
pacman -S --needed --noconfirm archiso base-devel git rust gtk3 librsvg grub python >/dev/null
id monta >/dev/null 2>&1 || useradd -m monta
rm -rf "$O/fonte" "$O/iso-perfil"; mkdir -p "$O"/{repo,saida,fonte,cache-rust/cargo,novos}
# trabalha numa cópia, pra não deixar arquivo de montagem na pasta do projeto
cp -a "$R"/{pacotes,arte} "$O/fonte/"; cp -a "$R/apps" "$O/fonte/"; chown -R monta "$O"/{fonte,novos,cache-rust}
sed -i "s/^pkgrel=.*/pkgrel=$(date +%s)/" "$O/fonte/pacotes/litedimension/PKGBUILD"
# erro bobo de digitação aparece aqui, e não com a ISO pronta
for x in "$R"/iso/airootfs/usr/local/bin/*; do case $(head -1 "$x") in *python3*) python3 -I -c 'import sys; compile(open(sys.argv[1]).read(), sys.argv[1], "exec")' "$x" ;; *) bash -n "$x" ;; esac; done
for x in "$R"/pacotes/litedimension/desktop/{bin,lib}/*; do bash -n "$x"; done
echo "==> pacotes"
# -d: as dependências são da ISO, não precisam estar instaladas aqui
( cd "$O/fonte/pacotes/litedimension" && sudo -u monta env HOME=/home/monta PATH="$PATH" CARGO_TARGET_DIR="$O/cache-rust" CARGO_HOME="$O/cache-rust/cargo" ${https_proxy:+https_proxy="$https_proxy"} ${CARGO_HTTP_CAINFO:+CARGO_HTTP_CAINFO="$CARGO_HTTP_CAINFO"} PKGDEST="$O/novos" makepkg -df --noconfirm --skipinteg )
rm -f "$O"/repo/*; mv "$O"/novos/*.pkg.tar.zst "$O/repo/"; repo-add -q "$O/repo/lite-local.db.tar.gz" "$O"/repo/*.pkg.tar.zst
ls -la "$O/repo"; [ -n "${LITE_SO_PACOTES:-}" ] && exit 0
echo "==> ISO"
cp -a "$R/iso" "$O/iso-perfil"; sed -i "s#@REPO@#$O/repo#" "$O/iso-perfil/pacman.conf"
# o pacman guarda cópia dos nossos pacotes: apaga pra não usar um velho
rm -f /var/cache/pacman/pkg/lite-*; rm -rf "$O/trabalho"
mkarchiso -v -r -w "$O/trabalho" -o "$O/saida" "$O/iso-perfil"
cd "$O/saida" && sha256sum "litedimension-$LITE_VERSAO-x86_64.iso" | tee "litedimension-$LITE_VERSAO-x86_64.iso.sha256"; ls -la
