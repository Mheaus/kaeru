# Codex runs its sessions in a shared background server unless it starts with
# --no-daemon, and then its hooks can't tell which tab a session is in. In a
# tab that kaeru tracks, this starts Codex's interactive screen with
# --no-daemon, so that the session runs in the tab. Other Codex commands run
# as they are. kaeru adds this when its codex-no-daemon option is on.
if test -n "$__kaeru_cwd_file"
    function codex
        for argument in $argv
            switch $argument
                case --no-daemon '--remote*' KAERU_ONE_OFF_COMMANDS
                    command codex $argv
                    return
            end
        end
        # Codex before 0.156 has no --no-daemon and stops at it, but it has
        # no shared server either. Its help says once per tab.
        if not set -q __kaeru_codex_no_daemon
            set -l help (command codex --help 2>/dev/null)
            if string match -qr '^\s+--no-daemon(\s|$)' -- $help
                set -g __kaeru_codex_no_daemon yes
            else if test -n "$help"
                set -g __kaeru_codex_no_daemon no
            end
        end
        if test "$__kaeru_codex_no_daemon" = yes
            command codex --no-daemon $argv
        else
            command codex $argv
        end
    end
end
