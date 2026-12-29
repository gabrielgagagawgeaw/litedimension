#!/bin/sh
# monta.sh PASTA: cria o tema de ícones "Lite" em PASTA/Lite, com um atalho pra cada nome da lista
set -e; d=$(cd "$(dirname "$0")" && pwd); o=$1/Lite; mkdir -p "$o"
printf '[Icon Theme]\nName=Lite\nComment=Ícones da Lite Dimension\nInherits=Adwaita,hicolor\nDirectories=24,48,96\n' > "$o/index.theme"
for t in 24 48 96; do mkdir -p "$o/$t"; min=$t; max=$t; [ $t = 24 ] && min=16 && max=30; [ $t = 48 ] && min=31 && max=64; [ $t = 96 ] && min=65 && max=512
  printf '\n[%s]\nSize=%s\nType=Scalable\nMinSize=%s\nMaxSize=%s\n' $t $t $min $max >> "$o/index.theme"
  grep -v '^#' "$d/nomes.txt" | while IFS=': ' read -r k nomes; do set -- $nomes; um=$1; shift; install -m644 "$d/$t/$k.png" "$o/$t/$um.png"; for n in "$@"; do ln -sf "$um.png" "$o/$t/$n.png"; done; done
done
