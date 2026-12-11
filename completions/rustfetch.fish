# rustfetch Fish completion
complete -c rustfetch -n "__fish_use_subcommand" -l config -s c -d "config file" -r -F
complete -c rustfetch -n "__fish_use_subcommand" -l structure -s s -d "select and order modules" -x -a "title separator os host kernel uptime packages shell display de wm wmtheme theme icons font cursor terminal terminalfont cpu gpu memory swap disk localip battery poweradapter locale break colors"
complete -c rustfetch -n "__fish_use_subcommand" -l logo -s l -d "builtin logo, file, or none" -x -a "auto none arch debian ubuntu fedora opensuse mint manjaro nixos alpine void gentoo pop kali endeavouros almalinux rocky centos rhel oraclelinux zorin elementary mxlinux garuda raspbian android windows macos freebsd openbsd netbsd dragonflybsd chromeos nobara artix arcolinux slackware devuan mageia solus deepin kdeneon parrot tails bazzite steamos puppy antix clearlinux blackarch archcraft peppermint bodhi haiku solaris illumos openindiana aix freedos reactos plan9 hurd ios generic"
complete -c rustfetch -n "__fish_use_subcommand" -l format -d "output format" -x -a "text json"
complete -c rustfetch -n "__fish_use_subcommand" -l gen-config -d "write example config"
complete -c rustfetch -n "__fish_use_subcommand" -l print-structure -d "print default module structure"
complete -c rustfetch -n "__fish_use_subcommand" -l pipe -d "force pipe mode" -x -a "true false"
complete -c rustfetch -n "__fish_use_subcommand" -l stat -d "print per-module timings"
complete -c rustfetch -n "__fish_use_subcommand" -s h -l help -d "show help"
complete -c rustfetch -n "__fish_use_subcommand" -s V -l version -d "show version"
