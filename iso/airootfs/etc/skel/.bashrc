# ~/.bashrc
[[ $- != *i* ]] && return
alias ls='ls --color=auto' grep='grep --color=auto' ll='ls -lah'
HISTSIZE=5000; HISTCONTROL=ignoreboth; shopt -s histappend checkwinsize
PS1='\[\e[1m\]\w\[\e[0m\] \$ '
# a logo e o resumo do PC quando abre o terminal. Não quer? Apaga a linha de baixo
[ -n "$LITE_MESA" ] && [ "$SHLVL" -le 2 ] && lite-info
