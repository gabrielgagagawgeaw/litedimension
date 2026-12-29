# Diário

Mais novo em cima. Formato: o que foi feito, o que quebrou, como foi arrumado, o que falta.

## 29 de dezembro de 2026
**ISO 0.2, o visual da demo (mesa HyprXFCE)**
- Um programa só, em Rust com GTK 3 (`apps/lite`), faz barra, menu, painel rápido, avisos, bandeja, wallpaper, widgets e Aparência. Ele ocupa o lugar do painel, do fundo, do ícone de rede e dos avisos do XFCE, que somados gastavam mais.
- A Aparência escreve o tema dos programas, da borda das janelas e dos efeitos, e o sistema troca na hora.
- Trocar de mesa (HyprXFCE e Classic) sem digitar senha: `lite-sessao --troca classic`.
- Se a mesa cair, o `lite-mesa` abre de novo; se cair 3 vezes seguidas, entra o painel do XFCE.
- Quebrou: as fontes sumiam na ISO. A lista de fontes era feita cedo demais e as datas iguais enganavam o sistema. Agora ela é refeita no fim.
- Quebrou: o systemd ligava rede e contas dele no primeiro boot, sem uso. Agora tem uma lista do que liga (`10-lite.preset`).
- Medido na VM (3 GB, sem placa de vídeo, rodando da ISO): 579 MB em uso na HyprXFCE, 638 MB na Classic.
- Decidi sozinho, dá pra mudar: os atalhos; o editor de texto (Mousepad) e o de imagens (Ristretto) já vêm; teclado na tela e leitor de tela vêm só na ISO; Super arrasta janela.
- Não testado: Wi-Fi e Bluetooth de verdade, NVIDIA, dois monitores.

**ISO 0.1, a primeira que liga**
- Receita com kernel LTS, XFCE (mesa Classic), rede, som e firmware das placas comuns.
- Quebrou: tela preta na VM. Motivo: o compositor do XFCE trava sem placa de vídeo. Agora quem faz os efeitos é o picom, pelo `lite-efeitos`, que escolhe o modo conforme a placa.
- Quebrou: o `systemd-nsresourced` gastava CPU no boot. Ficou desligado.
- Decidi sozinho, dá pra mudar: conta `lite` sem senha só na ISO; fuso de São Paulo; teclado ABNT2.
- Falta: o dono do projeto escolher a licença do código (sugestão: GPL-3.0).
