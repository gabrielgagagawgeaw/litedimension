#!/usr/bin/env bash
# Monta a ISO num PC com qualquer Linux, dentro de um container do Arch. Precisa do podman (o Nobara já tem) e de uns 20 GB livres.
# Uso: sudo ferramentas/montar-no-pc.sh [versão]     A ISO sai na pasta "dev/saida"
set -e
R=$(cd "$(dirname "$0")/.." && pwd); mkdir -p "$R/dev"
podman run --rm --privileged -v /dev:/dev -v "$R":/ld:z -v "$R/dev":/obra:z docker.io/library/archlinux:latest bash -c "pacman -Syu --noconfirm --needed archiso base-devel rust gtk3 librsvg grub git >/dev/null; sed -i '/^#\[multilib\]/,/^#Include/ s/^#//' /etc/pacman.conf; pacman -Sy; LITE_OBRA=/obra LITE_ZSTD=${LITE_ZSTD:-10} bash /ld/ferramentas/montar.sh ${1:-dev}"
