# Decisões

Data das primeiras: dezembro de 2026.

## Base
- **Arch com kernel LTS.** Tem driver novo e o AUR por perto; o LTS quebra menos. LFS e Ubuntu foram pensados e descartados.
- **XFCE + picom.** O Hyprland de verdade dá mais trabalho com NVIDIA. O XFCE fica parecido e é mais previsível.
- **Btrfs** no sistema instalado, com uma cópia antes de cada atualização, pra dar pra voltar atrás.
- **Vídeo:** AMD e Intel com Mesa. NVIDIA (série 16 pra frente) com `nvidia-open-lts`, baixado na instalação. Na ISO vai o nouveau, senão ela passaria de 2 GB.
- **Som:** PipeWire. **Rede:** NetworkManager sem economia de energia no Wi-Fi.
- As melhores otimizações vêm ligadas, menos as que dão problema. As proteções da CPU (mitigations) ficam ligadas.

## Mesas
- **HyprXFCE** (padrão): o visual da Lite Dimension. **Classic XFCE:** o XFCE normal. As duas vêm na ISO e cada uma guarda as configurações dela.
- Hyprland, KDE, GNOME e outras vêm depois, num catálogo com três camadas: desktop, shell e visual. Shells pra oferecer: Serpantinum (AGPL-3.0), Noctalia, DMS e Caelestia.
- Se uma mesa não abrir, o sistema volta sozinho pra HyprXFCE.

## Visual
- De fábrica: preto e branco, estilo pixel, wallpaper Dunas, fonte Geist Mono (relógio em Doto), cantos de 16 px, 5 áreas.
- Janela tem botão de minimizar, maximizar e fechar, não só atalho.
- Trocar o wallpaper muda cor e fonte junto, e isso dá pra desligar. Na troca, o Fix corre puxando o wallpaper novo.
- Widgets de fábrica: relógio, apps, sistema, calendário e Liteart. Dá pra tirar todos.
- Liquid glass é opcional e vem desligado.
- Primeira versão: 12 das 50 customizações (cor, tema, wallpaper, fonte, ícones, barra, animações, widgets e afins), teclado básico inteiro e a parte principal da acessibilidade (lupa, contraste, cursor gigante, teclado na tela, menos animação, leitor de tela).

## Programas da distro
- **Lite Hello:** instalador, com barras coloridas das partições, escolha de mesa, apps pra marcar e "quero o sistema limpo" quando nada está marcado. Firefox é o primeiro da lista.
- **Litestore:** loja com pacman e Flathub, joguinho durante o download e aviso de 3 cliques pra outra fonte.
- **Litekeys:** trocar os atalhos. **Aparência:** tema, cor, wallpaper, widgets e presets.
- Em Rust, pra gastar pouca memória.

## Privacidade
- Nada de telemetria. Localização só se a pessoa ligar.
