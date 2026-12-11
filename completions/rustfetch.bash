# rustfetch Bash completion
_rustfetch_completions() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local prev="${COMP_WORDS[COMP_CWORD-1]}"
    local modules="title separator os host kernel uptime packages shell display de wm wmtheme theme icons font cursor terminal terminalfont cpu gpu memory swap disk localip battery poweradapter locale break colors"
    local logos="arch debian ubuntu fedora opensuse mint manjaro nixos alpine void gentoo pop kali endeavouros almalinux rocky centos rhel oraclelinux zorin elementary mxlinux garuda raspbian android windows macos freebsd openbsd netbsd dragonflybsd chromeos nobara artix arcolinux slackware devuan mageia solus deepin kdeneon parrot tails bazzite steamos puppy antix clearlinux blackarch archcraft peppermint bodhi haiku solaris illumos openindiana aix freedos reactos plan9 hurd ios generic"
    local flags="-c --config -s --structure -l --logo --format --gen-config --print-structure --pipe --stat -h --help -V --version"

    case "$prev" in
        --format) COMPREPLY=( $(compgen -W "text json" -- "$cur") ); return ;;
        --pipe) COMPREPLY=( $(compgen -W "true false" -- "$cur") ); return ;;
        -l|--logo) COMPREPLY=( $(compgen -W "auto none $logos" -- "$cur") ); return ;;
        -c|--config) COMPREPLY=( $(compgen -f -- "$cur") ); return ;;
        -s|--structure) COMPREPLY=( $(compgen -W "$modules" -- "$cur") ); return ;;
    esac

    if [[ "$cur" == -* ]]; then
        COMPREPLY=( $(compgen -W "$flags" -- "$cur") )
    else
        COMPREPLY=( $(compgen -W "$modules" -- "$cur") )
    fi
}
complete -F _rustfetch_completions rustfetch
