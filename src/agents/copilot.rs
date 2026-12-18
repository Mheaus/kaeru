//! GitHub Copilot CLI: how to recognize its process, which runs are
//! interactive, where it keeps its files, and how to resume a session. Its
//! `SessionStart` hook sends the fields that `agents::HookInput` reads, under
//! the same names as Claude Code's, at a session's first message.

use std::path::{Path, PathBuf};

/// Returns the command that brings a session back: `copilot --resume <id>`,
/// or plain `copilot` when the conversation can't be resumed because its
/// file is gone.
pub fn resume_command(session_id: &str, conversation_exists: bool) -> Vec<String> {
    if conversation_exists && super::is_uuid(session_id) {
        vec!["copilot".into(), "--resume".into(), session_id.into()]
    } else {
        vec!["copilot".into()]
    }
}

/// Returns whether a process is the Copilot CLI. The native build runs as
/// `copilot` or `copilot.exe`, and the npm build as `node` running the
/// package `@github/copilot`, with either kind of slash in its path.
pub fn is_copilot_process(name: &str, command_line: &str) -> bool {
    let name = name.to_ascii_lowercase();
    match name.as_str() {
        "copilot" | "copilot.exe" => true,
        "node" | "node.exe" => {
            command_line.contains("@github/copilot") || command_line.contains(r"@github\copilot")
        }
        _ => false,
    }
}

/// Returns whether a command line starts an interactive session. Runs such
/// as `copilot -p` and the Agent Client Protocol server are not tabs, so
/// kaeru ignores them.
pub fn is_interactive(command_line: &str) -> bool {
    !command_line.split_whitespace().any(|arg| {
        matches!(arg, "-p" | "--prompt" | "--acp")
            || arg.starts_with("--prompt=")
            || arg.starts_with("--output-format")
    })
}

/// Returns Copilot CLI's folder: `COPILOT_HOME` when that is set, or else
/// `~/.copilot`.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("COPILOT_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|home| home.join(".copilot")))
}

/// Returns where Copilot CLI keeps the conversation `session_id`:
/// `session-state/<id>/events.jsonl` in its folder `home`. Its hook doesn't
/// send this path, so kaeru's hook records it.
pub fn transcript_path(home: &Path, session_id: &str) -> PathBuf {
    home.join("session-state")
        .join(session_id)
        .join("events.jsonl")
}

/// Returns the file of the conversation `session_id`, for a note that didn't
/// record it, when the file exists.
pub fn find_transcript(home: &Path, session_id: &str) -> Option<PathBuf> {
    if !super::is_uuid(session_id) {
        return None;
    }
    Some(transcript_path(home, session_id)).filter(|path| path.is_file())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    const ID: &str = "00000000-0000-4000-8000-000000000001";

    #[test]
    fn resumes_only_conversations_that_exist() {
        assert_eq!(resume_command(ID, true), ["copilot", "--resume", ID]);
        assert_eq!(resume_command(ID, false), ["copilot"]);
        assert_eq!(resume_command("bad", true), ["copilot"]);
    }

    #[test]
    fn recognizes_the_copilot_process() {
        assert!(is_copilot_process("copilot.exe", ""));
        assert!(is_copilot_process("copilot", ""));
        assert!(is_copilot_process(
            "node",
            "node /usr/lib/node_modules/@github/copilot/index.js"
        ));
        assert!(is_copilot_process(
            "node.exe",
            r"node C:\npm\node_modules\@github\copilot\index.js"
        ));
        assert!(!is_copilot_process("node", "node server.js"));
        assert!(!is_copilot_process("copilot-language-server", ""));
        assert!(!is_copilot_process("bash", ""));
    }

    #[test]
    fn prompt_mode_and_the_protocol_server_are_not_interactive() {
        assert!(is_interactive("copilot"));
        assert!(is_interactive(
            "copilot --resume 00000000-0000-4000-8000-000000000001"
        ));
        assert!(is_interactive("copilot -i hello"));
        assert!(!is_interactive("copilot -p hello"));
        assert!(!is_interactive("copilot --prompt hello"));
        assert!(!is_interactive("copilot --prompt=hello"));
        assert!(!is_interactive("copilot --acp"));
        assert!(!is_interactive("copilot -p hello --output-format=json"));
    }

    #[test]
    fn a_conversation_is_found_in_its_session_folder() {
        let dir = tempfile::tempdir().unwrap();
        let session = dir.path().join("session-state").join(ID);
        fs::create_dir_all(&session).unwrap();
        assert_eq!(find_transcript(dir.path(), ID), None);
        fs::write(session.join("events.jsonl"), "{}").unwrap();
        assert_eq!(
            find_transcript(dir.path(), ID),
            Some(session.join("events.jsonl"))
        );
        assert_eq!(
            find_transcript(dir.path(), "00000000-0000-4000-8000-00000000000f"),
            None
        );
        assert_eq!(find_transcript(dir.path(), "../../etc"), None);
    }
}
