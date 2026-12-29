# Lite Dimension: leia antes de mexer

Distro Linux leve, base Arch, com um XFCE que parece o Hyprland. O dono do projeto teve a ideia e decide tudo; o Claude escreve o código. Mascote: Fix, um feneco. Logo: o Cubo.

## Como trabalhar com ele
- Fala português do Brasil, bem informal. Responde curto, sem textão.
- Comandos de terminal sempre em bloco, prontos pra copiar e colar. Ele prefere o terminal a ficar clicando.
- **Não cria nem muda nada antes de ele pedir.** Pergunta de "dá pra fazer?" é pergunta: responde primeiro.
- Quando algo tiver risco (disco, boot, apagar arquivo), diz o risco antes e espera o ok.
- Se não testou, diz que não testou. Se errou, diz.

## Regras que não mudam
- Memória parada: 400 a 600 MB, no máximo 700 em PC com NVIDIA. Medir com `free -m` antes e depois de colocar coisa que fica ligada.
- Nada que fica ligado sem necessidade. Na dúvida, sobe só quando a pessoa abre.
- Apps extras (até os da série Lite) são opcionais: nunca vêm instalados sem perguntar.
- Loja: só pacman e Flathub de fábrica. Outra fonte só depois do aviso de 3 cliques.
- Nunca mexer em disco sem a pessoa ter escolhido e confirmado o disco. O instalador tem que proteger a partição de onde a ISO está rodando.
- Este repositório é público: nada de senha, token, e-mail, nome ou dado pessoal, nem em commit.
- O Un-Fix é só uma brincadeira de navegador. Não vira ISO.
- Personagens, logos e artes de outras marcas não entram. Foto só livre (CC0), com o nome do autor em `arte/wallpapers/info.json`.
- Textos do sistema: português simples, frase curta, sem jargão.

## Onde fica cada coisa
- `iso/`: receita da ISO (archiso). O que está em `iso/airootfs` vale pra ISO ligada; o instalador limpa o que é só dela.
- `pacotes/litedimension/`: PKGBUILD com os pacotes da distro. Tudo que vai pro sistema instalado mora aqui, pra dar pra atualizar.
- `apps/`: os programas da distro, em Rust com GTK 3.
- `arte/`: wallpapers, ícones, fontes e logo.
- `ferramentas/`: montar e testar.
- `docs/decisoes.md`: o que já foi decidido e por quê. `docs/ideias.md`: o que ainda vai entrar.
- `DIARIO.md`: o que foi feito, o que quebrou e como foi arrumado. **Escreve nele sempre que terminar algo.**

## Montar e testar
Dentro de um Arch, como root (ou no container `archlinux`, com `--privileged`):

    LITE_ZSTD=3 ferramentas/montar.sh dev      # ISO rápida de teste, sai em /var/tmp/lite/saida
    python3 ferramentas/vm.py ISO pasta uefi   # liga numa VM, tira foto e mostra memória, rede e som
    python3 ferramentas/vm.py ISO pasta bios

No PC dele (Nobara) existe `ferramentas/montar-no-pc.sh`, que usa o podman.
Não dá por pronto sem ligar numa VM e **olhar a foto**.
