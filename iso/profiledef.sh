#!/usr/bin/env bash
# shellcheck disable=SC2034
# Receita da ISO da Lite Dimension. Baseada no perfil "releng" do archiso (GPL-3.0-or-later).

iso_name="litedimension"
iso_label="LITE_$(date --date="@${SOURCE_DATE_EPOCH:-$(date +%s)}" +%Y%m)"
iso_publisher="Lite Dimension <https://github.com/gabrielgagagawgeaw/litedimension>"
iso_application="Lite Dimension: testar e instalar"
iso_version="${LITE_VERSAO:-dev}"
install_dir="lite"
bootmodes=('bios.syslinux' 'uefi.grub')
pacman_conf="${LITE_PACMAN_CONF:-pacman.conf}"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' "${LITE_ZSTD:-19}" '-b' '1M')
file_permissions=(
  ["/etc/shadow"]="0:0:400"
  ["/etc/gshadow"]="0:0:400"
  ["/etc/sudoers.d"]="0:0:750"
  ["/etc/sudoers.d/live"]="0:0:440"
  ["/root"]="0:0:750"
  ["/usr/local/bin/lite-instala"]="0:0:755"
)
