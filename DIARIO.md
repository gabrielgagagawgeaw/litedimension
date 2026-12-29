# Diário

Mais novo em cima. Formato: o que foi feito, o que quebrou, como foi arrumado, o que falta.

## 29 de dezembro de 2026
**ISO 0.1, a primeira que liga**
- Receita com kernel LTS, XFCE (mesa Classic), rede, som e firmware das placas comuns.
- Quebrou: tela preta na VM. Motivo: o compositor do XFCE trava sem placa de vídeo. Agora quem faz os efeitos é o picom, pelo `lite-efeitos`, que escolhe o modo conforme a placa.
- Quebrou: o `systemd-nsresourced` gastava CPU no boot. Ficou desligado.
- Decidi sozinho, dá pra mudar: conta `lite` sem senha só na ISO; fuso de São Paulo; teclado ABNT2.
- Falta: o dono do projeto escolher a licença do código (sugestão: GPL-3.0).
