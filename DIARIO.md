# Diário

Mais novo em cima. Formato: o que foi feito, o que quebrou, como foi arrumado, o que falta.

## 30 de dezembro de 2026
**ISO 0.5: ícones oficiais, joguinhos e firewall**
- Ícones (`icones.rs`): vêm do Flathub na hora e ficam guardados em `~/.cache/litedimension/icones`. A lista `icones.txt` diz qual pacote do Arch usa qual ícone; foi feita cruzando os dados do Arch com os do Flathub, então não chuta pelo nome. Nenhuma arte de fora entra no repositório nem na ISO.
- App do AUR fica com a letra de propósito: ícone oficial num pacote que ninguém conferiu passa confiança errada.
- Joguinhos (`joguinhos.rs`): os três da demo, reescritos em Rust. Só gastam processador durante a partida.
- Firewall: regras em `firewall.nft`, carregadas uma vez ao ligar, sem nada rodando depois. Quem atualiza da 0.4 ganha ele ligado.
- **Achado importante:** o instalador não reconhecia outro sistema em Btrfs (tipo o Nobara), porque o kernel novo tirou a opção `nologreplay`. Ele não ia apagar nada sozinho, mas a partição aparecia sem nome, e isso é perigoso na hora de escolher. Agora usa `rescue=nologreplay`, e na VM reconheceu certinho um Windows (NTFS), um Nobara (Btrfs) e a própria Lite Dimension.
- Arrumado: Super+M e Alt+F4 (o xfwm4 só aceita um atalho por ação, então o segundo passa pelo `lite janela`), widgets que subiam, fundo do Notas.
- Testado em VM com UEFI: instalar no espaço livre ao lado de um "Nobara" de mentira em Btrfs. O arquivo de teste dele ficou idêntico e o boot dele não foi tocado. O driver da NVIDIA (`nvidia-open-lts`) instalou e o sistema ligou, mas sem placa de verdade não dá pra saber se o vídeo funciona.
- Testado o firewall com uma rede separada dentro da VM: porta comum barrada, LocalSend liberado só na rede de casa, abrir e fechar porta.
- Testado depois de sair: um sistema instalado com a 0.4 atualizou pra 0.5 pela lista do GitHub e ganhou o firewall ligado.
- Decidi sozinho, dá pra mudar: as portas liberadas em casa (LocalSend, Steam, KDE Connect e busca de impressora) e o joguinho abrir sozinho na loja.
- Não testado: PC de verdade, NVIDIA, Wi-Fi, Bluetooth, dois monitores, pendrive, AUR. Internet pelo celular no USB: o driver reconhece, mas a rede USB do simulador não passou dados, então falta ver com um celular.

## 29 de dezembro de 2026
**ISO 0.4, Litestore, atualizações com volta e widgets**
- A Litestore e as Atualizações são janelas do mesmo programa (`loja.rs`, `atualiza.rs`). Quem mexe nos pacotes é o `lite-pacotes`, que só roda com a senha da pessoa e recusa tirar peça do sistema.
- Uma trava do pacman (`05-lite-copia.hook`) guarda uma versão antes de qualquer mudança, até quando a pessoa usa o terminal.
- Testado em VM, no sistema instalado (UEFI): instalar o VLC pela loja, ver a versão guardada aparecer, clicar em "Voltar pra essa", reiniciar e conferir que o VLC sumiu. Ligar uma versão guardada pelo menu do boot. Instalar e abrir o Flatseal, do Flathub.
- Quebrou: apps do Flathub feitos em GTK 4 abriam sem nenhuma letra quando não tem placa de vídeo. Agora o `lite-sessao` pede o desenho simples (`GSK_RENDERER=cairo`) só nesse caso.
- Quebrou: depois de pedir pra voltar, a janela dizia que o PC já estava na versão guardada, antes de reiniciar. Arrumado.
- Quebrou: o menu fechava sozinho se outra janela fechasse na mesma hora. Arrumado.
- Medido na VM: 567 MB parado, instalado.
- Decidi sozinho, dá pra mudar: os 82 apps da lista; app do Flathub instala só pra conta da pessoa; a lista de atualizações da Lite Dimension mora no release `pacotes`.
- **Atenção:** essa lista ainda não é assinada (`TrustAll`). Ela vem por HTTPS do GitHub, então quem conseguir entrar na conta do projeto consegue mandar atualização pra todo mundo. Assinar antes da ISO pública, e deixar a conta com verificação em duas etapas.
- Testado depois de sair: o sistema instalado achou 2 pacotes novos na lista do GitHub, atualizou pela janela e guardou a versão de antes.
- Testado também com os comandos de VM que vão pro dono do projeto (BIOS, disco vazio), sem KVM.
- Faltou do combinado: firewall ligado de fábrica e os joguinhos durante o download.
- Não testado: AUR, PC de verdade, NVIDIA, Wi-Fi, Bluetooth, dois monitores, pendrive. Os efeitos com desfoque só rodaram sem placa de vídeo, devagar.

**ISO 0.3, Lite Hello instalando de verdade**
- A janela (`apps/lite/src/hello.rs`) só junta as escolhas. Quem mexe no disco é o `lite-instala` (Python), que só existe na ISO e confere tudo de novo por conta própria.
- Testado em VM, do começo ao fim: UEFI com disco vazio pela janela; BIOS do lado de um "Nobara" de mentira, em espaço livre. O arquivo que estava no outro sistema continuou lá.
- Testado: `lite-copia volta 1` e reiniciar. O arquivo criado depois sumiu, como tem que ser, e a versão de antes ficou guardada.
- Instalado gasta 1,7 GB de disco e 555 MB de memória parado (VM sem placa de vídeo).
- Quebrou: no BIOS o instalador parava na partição. Se parar no meio agora, ele apaga a partição que criou e devolve o espaço livre.
- Quebrou: remover o que é só da ISO refazia a imagem de boot à toa e levava minutos. Agora ela é feita uma vez, no fim.
- Se a internet falha, instala do mesmo jeito e avisa que os apps ficaram pra depois (aconteceu no teste e funcionou).
- Decidi sozinho, dá pra mudar: mínimo de 15 GB; conta root travada; se tem Windows do lado, o relógio usa a hora local; leitor de tela e teclado na tela só ficam no sistema instalado se estavam ligados na ISO.
- Não testado: PC de verdade, NVIDIA, Windows do lado, pendrive, `.iso` ligada de uma partição.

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
