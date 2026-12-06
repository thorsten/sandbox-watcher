//! Who is running inside a sandbox container.

use std::sync::Arc;

use crate::Result;
use crate::adapter::{ExecRequest, RuntimeAdapter};
use crate::model::{AgentKind, Readiness, Session};
use crate::sandbox::{ProbeReport, parse_probe, status_probe_command};
use crate::sandbox_status::StatusReport;
use crate::transcripts::SessionDiscovery;

const SHELLS: &[&str] = &["sh", "bash", "zsh", "fish", "dash", "ash"];
const WRAPPERS: &[&str] = &[
    "node", "bun", "deno", "npx", "pnpx", "bunx", "python", "python3", "env", "exec", "timeout",
    "nice",
];

fn basename(token: &str) -> &str {
    token.rsplit(['/', '\\']).next().unwrap_or(token)
}

impl AgentKind {
    /// Classify a session by its command line.
    ///
    /// Looks at the program name first, then at script paths for the usual
    /// Node-based launchers (`node .../claude-code/cli.js`).
    pub fn classify(command: &str) -> AgentKind {
        let lower = command.to_ascii_lowercase();
        let mut tokens = lower
            .split_whitespace()
            .filter(|t| !t.contains('=') || t.starts_with('-'));
        let mut program = None;
        for token in tokens.by_ref() {
            let name = basename(token);
            if WRAPPERS.contains(&name) {
                continue;
            }
            program = Some(name.to_string());
            break;
        }
        match program.as_deref() {
            Some("claude") => return AgentKind::ClaudeCode,
            Some("codex") => return AgentKind::Codex,
            Some("opencode") => return AgentKind::OpenCode,
            Some("pi") => return AgentKind::Pi,
            Some(name)
                if SHELLS.contains(&name) || SHELLS.contains(&name.trim_start_matches('-')) =>
            {
                return AgentKind::Shell;
            }
            _ => {}
        }
        if lower.contains("claude-code") || lower.contains("@anthropic-ai/claude") {
            AgentKind::ClaudeCode
        } else if lower.contains("@openai/codex") || lower.contains("/codex/") {
            AgentKind::Codex
        } else if lower.contains("opencode") {
            AgentKind::OpenCode
        } else if lower.contains("@mariozechner/pi") || lower.contains("pi-coding-agent") {
            AgentKind::Pi
        } else {
            AgentKind::Other
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "Claude Code",
            AgentKind::Codex => "Codex",
            AgentKind::OpenCode => "OpenCode",
            AgentKind::Pi => "Pi",
            AgentKind::Shell => "Shell",
            AgentKind::Other => "Other",
        }
    }
}

/// Readiness plus classified sessions of one container, with what the
/// probe learned about their transcripts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ContainerProbe {
    pub readiness: Readiness,
    pub sessions: Vec<Session>,
    pub discovery: SessionDiscovery,
}

/// Run the status probe inside a running container. `None` when it exits
/// with an error.
async fn run_probe(
    adapter: &Arc<dyn RuntimeAdapter>,
    container_id: &str,
) -> Result<Option<ProbeReport>> {
    let output = adapter
        .exec(container_id, ExecRequest::new(status_probe_command()))
        .await?;
    Ok((output.exit_code == 0).then(|| parse_probe(&output.stdout)))
}

/// Readiness, sessions and their transcripts from the status probe alone.
pub async fn probe_container(
    adapter: &Arc<dyn RuntimeAdapter>,
    container_id: &str,
) -> Result<ContainerProbe> {
    let Some(report) = run_probe(adapter, container_id).await? else {
        return Ok(ContainerProbe::default());
    };
    let sessions: Vec<Session> = report
        .sessions
        .into_iter()
        .map(|(pid, command)| Session {
            pid,
            agent: AgentKind::classify(&command),
            command,
        })
        .collect();
    let discovery = SessionDiscovery::from_probe(
        &sessions,
        &report.clock,
        report.transcripts,
        report.has_discovery,
    );
    Ok(ContainerProbe {
        readiness: report.readiness,
        sessions,
        discovery,
    })
}

/// Readiness and sessions as `sandbox status --json` reported them, with
/// the probe only for what sandbox does not tell: the session clocks and
/// the transcript listing. A container without sessions costs no exec.
///
/// Sandbox reports the command a session was asked to run. When that does
/// not name a known agent (a session command wrapper, a script), the
/// process's own command line from the probe decides the agent. A failed
/// probe keeps sandbox's sessions and leaves their transcripts unknown.
pub async fn probe_with_status(
    adapter: &Arc<dyn RuntimeAdapter>,
    container_id: &str,
    status: StatusReport,
) -> ContainerProbe {
    if status.sessions.is_empty() {
        return ContainerProbe {
            readiness: status.readiness,
            ..ContainerProbe::default()
        };
    }
    let probe = run_probe(adapter, container_id).await.ok().flatten();
    let titles: &[(u32, String)] = probe.as_ref().map_or(&[], |p| &p.sessions);
    let sessions: Vec<Session> = status
        .sessions
        .into_iter()
        .map(|(pid, command)| {
            let agent = match AgentKind::classify(&command) {
                AgentKind::Other => titles
                    .iter()
                    .find(|(title_pid, _)| *title_pid == pid)
                    .map_or(AgentKind::Other, |(_, title)| AgentKind::classify(title)),
                known => known,
            };
            Session {
                pid,
                agent,
                command,
            }
        })
        .collect();
    let discovery = match probe {
        Some(p) => {
            SessionDiscovery::from_probe(&sessions, &p.clock, p.transcripts, p.has_discovery)
        }
        None => SessionDiscovery::from_probe(&sessions, &Default::default(), vec![], false),
    };
    ContainerProbe {
        readiness: status.readiness,
        sessions,
        discovery,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_known_agents() {
        let cases = [
            ("claude", AgentKind::ClaudeCode),
            (
                "claude --dangerously-skip-permissions",
                AgentKind::ClaudeCode,
            ),
            ("/home/sandbox/.local/bin/claude", AgentKind::ClaudeCode),
            (
                "node /usr/lib/node_modules/@anthropic-ai/claude-code/cli.js",
                AgentKind::ClaudeCode,
            ),
            ("codex --full-auto", AgentKind::Codex),
            (
                "node /usr/local/lib/node_modules/@openai/codex/bin/codex.js",
                AgentKind::Codex,
            ),
            ("opencode", AgentKind::OpenCode),
            ("bun /opt/opencode/dist/index.js", AgentKind::OpenCode),
            ("pi", AgentKind::Pi),
            (
                "node /usr/lib/node_modules/@mariozechner/pi-coding-agent/dist/cli.js",
                AgentKind::Pi,
            ),
            ("zsh -l", AgentKind::Shell),
            ("-zsh", AgentKind::Shell),
            ("/bin/bash", AgentKind::Shell),
            ("TERM=xterm env FOO=1 bash", AgentKind::Shell),
            ("npm test", AgentKind::Other),
            ("unknown", AgentKind::Other),
            ("", AgentKind::Other),
        ];
        for (command, expected) in cases {
            assert_eq!(AgentKind::classify(command), expected, "{command:?}");
        }
    }

    #[tokio::test]
    async fn probes_mock_container() {
        use crate::mock::MockAdapter;
        let adapter: Arc<dyn RuntimeAdapter> = Arc::new(MockAdapter::demo());
        let probe = probe_container(&adapter, "sandbox-web-shop").await.unwrap();
        assert_eq!(probe.readiness, Readiness::Ready);
        assert_eq!(probe.sessions.len(), 2);
        assert_eq!(probe.sessions[0].agent, AgentKind::ClaudeCode);
        assert_eq!(probe.sessions[1].agent, AgentKind::Shell);
        assert!(probe.discovery.errors.is_empty());
        assert_eq!(probe.discovery.starts.len(), 2);
        assert!(probe.discovery.starts[0].started_at.is_some());
        assert_eq!(probe.discovery.listing.len(), 1, "one exec told it all");
    }

    #[tokio::test]
    async fn sandbox_status_names_the_sessions_and_the_probe_the_agent() {
        use crate::mock::MockAdapter;
        let mock = MockAdapter::demo();
        let adapter: Arc<dyn RuntimeAdapter> = Arc::new(mock.clone());
        // A session command wrapper hides the agent from the requested
        // command; the mock's process 4300 is `zsh -l`.
        let status = StatusReport {
            readiness: Readiness::Ready,
            sessions: vec![
                (4242, "codex --full-auto".into()),
                (4300, "with-secrets run".into()),
                (5000, "with-secrets run".into()),
            ],
        };
        let probe = probe_with_status(&adapter, "sandbox-web-shop", status).await;
        let agents: Vec<AgentKind> = probe.sessions.iter().map(|s| s.agent).collect();
        assert_eq!(
            agents,
            vec![AgentKind::Codex, AgentKind::Shell, AgentKind::Other],
            "requested command first, then the process, else unknown"
        );
        assert_eq!(probe.sessions[1].command, "with-secrets run");
        assert_eq!(probe.discovery.starts.len(), 3);
        assert!(probe.discovery.starts[1].started_at.is_some());
        assert_eq!(mock.exec_log().len(), 1);
    }

    #[tokio::test]
    async fn sandbox_status_without_sessions_needs_no_exec() {
        use crate::mock::MockAdapter;
        let mock = MockAdapter::demo();
        let adapter: Arc<dyn RuntimeAdapter> = Arc::new(mock.clone());
        let status = StatusReport {
            readiness: Readiness::Starting,
            sessions: vec![],
        };
        let probe = probe_with_status(&adapter, "sandbox-web-shop", status).await;
        assert_eq!(probe.readiness, Readiness::Starting);
        assert_eq!(probe.discovery, SessionDiscovery::default());
        assert!(mock.exec_log().is_empty());
    }
}
