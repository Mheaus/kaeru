# Codex runs its sessions in a shared background server unless it starts with
# --no-daemon, and then its hooks can't tell which tab a session is in. In a
# tab that kaeru tracks, this starts Codex's interactive screen with
# --no-daemon, so that the session runs in the tab. Other Codex commands run
# as they are. kaeru adds this when its codex-no-daemon option is on.
if [ -n "${__kaeru_cwd_file:-}" ]; then
    codex() {
        local argument
        for argument in "$@"; do
            case $argument in
            --no-daemon | --remote* | KAERU_ONE_OFF_COMMANDS)
                command codex "$@"
                return
                ;;
            esac
        done
        # Codex before 0.156 has no --no-daemon and stops at it, but it has
        # no shared server either. Its help says once per tab.
        if [ -z "${__kaeru_codex_no_daemon:-}" ]; then
            local help
            help=$(command codex --help 2>/dev/null)
            if printf '%s\n' "$help" |
                command grep -Eq '^[[:space:]]+--no-daemon([[:space:]]|$)'; then
                __kaeru_codex_no_daemon=yes
            elif [ -n "$help" ]; then
                __kaeru_codex_no_daemon=no
            fi
        fi
        if [ "${__kaeru_codex_no_daemon:-}" = yes ]; then
            command codex --no-daemon "$@"
        else
            command codex "$@"
        fi
    }
fi
