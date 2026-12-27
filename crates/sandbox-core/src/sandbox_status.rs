//! `sandbox status --json --all`, sandbox's own report on its containers.
//!
//! Since 0.75.0 sandbox prints readiness and sessions as a versioned JSON
//! document (`docs/SESSIONS.md`, "Machine-readable status";
//! `src/modules/sandbox-containers/cli/status-json.ts`). Unlike the marker
//! files the probe in [`crate::sandbox`] reads, this is a documented format,
//! so the overview prefers it and keeps the probe as the fallback.
//!
//! What it covers: this machine and the one runtime sandbox's user
//! configuration selects. Remote hosts, a second runtime, older sandbox
//! releases and machines without `sandbox` on the `PATH` stay on the probe.
//! It does not report process start times or transcripts, so a container
//! with sessions still gets the watcher's probe exec for those.
//!
//! Cost: sandbox runs one exec per running container itself. Its command
//! names the ready marker, which is how `is_relevant` in `live.rs` keeps it
//! from triggering a refresh.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::model::{Readiness, RuntimeKind};
use crate::runner::CommandRunner;
use crate::ssh::shell_quote;
use crate::{Error, Result};

/// The `schemaVersion` this reader understands. Sandbox keeps it for added
/// fields and increments it for anything that changes a field's meaning.
pub const STATUS_SCHEMA_VERSION: u64 = 1;

/// How long `sandbox status` may take before the cycle goes on without it.
const STATUS_TIMEOUT: Duration = Duration::from_secs(5);

/// How long to stay on the probe after `sandbox status` failed, so a missing
/// or older sandbox does not cost a process start on every cycle.
const RETRY_AFTER: Duration = Duration::from_secs(300);

/// The document of `sandbox status --json`. Only the fields the watcher
/// uses; unknown ones are ignored, as the format asks.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusDocument {
    pub schema_version: u64,
    /// `docker`, `podman`, `apple-container` or, since 0.77.0, `microsandbox`,
    /// which has no adapter here: its document matches no container.
    pub runtime: String,
    pub containers: Vec<StatusContainer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusContainer {
    pub container_id: String,
    /// `None` when sandbox could not read the container.
    pub ready: Option<bool>,
    /// `None` when sandbox could not read the container.
    pub sessions: Option<Vec<StatusSession>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusSession {
    pub pid: u32,
    /// Requested argv. `None` for sessions started by an older sandbox.
    pub command: Option<Vec<String>>,
}

/// Readiness and sessions of one container, as sandbox reports them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub readiness: Readiness,
    /// `(pid, requested command line)` of each live session.
    pub sessions: Vec<(u32, String)>,
}

impl StatusDocument {
    /// Parse the stdout of `sandbox status --json`. Fails on a schema
    /// version other than [`STATUS_SCHEMA_VERSION`].
    pub fn parse(stdout: &str) -> Result<Self> {
        let document: StatusDocument = serde_json::from_str(stdout)?;
        if document.schema_version != STATUS_SCHEMA_VERSION {
            return Err(Error::Protocol(format!(
                "sandbox status has schema version {}, expected {STATUS_SCHEMA_VERSION}",
                document.schema_version
            )));
        }
        Ok(document)
    }

    /// What sandbox knows about the container `id` of runtime `kind`.
    /// `None` when the document is about another runtime, does not list the
    /// container, or leaves something open that the probe would know: an
    /// unreadable container or a session without its command.
    pub fn report(&self, kind: RuntimeKind, id: &str) -> Option<StatusReport> {
        if self.runtime != kind.as_str() {
            return None;
        }
        let container = self.containers.iter().find(|c| c.container_id == id)?;
        let readiness = if container.ready? {
            Readiness::Ready
        } else {
            Readiness::Starting
        };
        let sessions = container
            .sessions
            .as_ref()?
            .iter()
            .map(|session| {
                let argv = session.command.as_ref().filter(|argv| !argv.is_empty())?;
                let command = argv
                    .iter()
                    .map(|arg| shell_quote(arg))
                    .collect::<Vec<_>>()
                    .join(" ");
                Some((session.pid, command))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(StatusReport {
            readiness,
            sessions,
        })
    }
}

/// Runs `sandbox status --json --all` on this machine.
pub struct SandboxStatusReader {
    runner: CommandRunner,
    /// Set after a failure: no new attempt before this instant.
    retry_at: Mutex<Option<Instant>>,
}

impl Default for SandboxStatusReader {
    fn default() -> Self {
        Self::new(CommandRunner::Local)
    }
}

impl SandboxStatusReader {
    pub fn new(runner: CommandRunner) -> Self {
        Self {
            runner,
            retry_at: Mutex::new(None),
        }
    }

    /// The current document, or `None` when sandbox is missing, too old,
    /// fails or answers with an unknown schema version. After a `None` the
    /// next attempt waits for [`RETRY_AFTER`]; callers use the probe.
    pub async fn read(&self) -> Option<StatusDocument> {
        self.read_at(Instant::now()).await
    }

    async fn read_at(&self, now: Instant) -> Option<StatusDocument> {
        if self.retry_at().is_some_and(|at| now < at) {
            return None;
        }
        let document = self.run().await.ok();
        *self.retry_at.lock().expect("sandbox status state poisoned") = match document {
            Some(_) => None,
            None => Some(now + RETRY_AFTER),
        };
        document
    }

    fn retry_at(&self) -> Option<Instant> {
        *self.retry_at.lock().expect("sandbox status state poisoned")
    }

    async fn run(&self) -> Result<StatusDocument> {
        let (binary, args) = status_command();
        let output = self.runner.run(binary, &args, STATUS_TIMEOUT).await?;
        if output.exit_code != 0 {
            return Err(Error::Protocol(format!(
                "sandbox status exited with code {}",
                output.exit_code
            )));
        }
        StatusDocument::parse(&output.stdout)
    }
}

/// `sandbox status --json --all`. On Windows the npm launcher is a `.cmd`
/// shim, which only `cmd` can start.
fn status_command() -> (&'static str, Vec<String>) {
    let args = ["status", "--json", "--all"];
    if cfg!(windows) {
        let args = ["/C", "sandbox"].iter().chain(&args);
        ("cmd", args.map(|a| a.to_string()).collect())
    } else {
        ("sandbox", args.iter().map(|a| a.to_string()).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::runner::{CommandOutput, FakeRunner};

    /// The example of sandbox 0.76.0's `docs/SESSIONS.md`, plus a container
    /// sandbox could not read and one that is still starting.
    pub(crate) const DOCUMENT: &str =
        include_str!("../../../fixtures/sandbox-status/status-all.json");

    const DOCUMENTED: &str = "3f9c2a7d1e8b4c6a9f0e2d5b7a1c3e8f6d4b2a0c9e7f5d3b1a8c6e4f2d0b9a7c";

    fn key() -> String {
        let (binary, args) = status_command();
        format!("{binary} {}", args.join(" "))
    }

    fn answering(exit_code: i64, stdout: &str) -> (Arc<FakeRunner>, SandboxStatusReader) {
        let output = CommandOutput {
            exit_code,
            stdout: stdout.into(),
            stderr: String::new(),
        };
        let fake = Arc::new(FakeRunner::new(vec![(key().as_str(), output)]));
        let reader = SandboxStatusReader::new(CommandRunner::Fake(fake.clone()));
        (fake, reader)
    }

    #[test]
    fn reads_the_documented_example() {
        let document = StatusDocument::parse(DOCUMENT).unwrap();
        assert_eq!(document.runtime, "docker");
        let report = document.report(RuntimeKind::Docker, DOCUMENTED).unwrap();
        assert_eq!(report.readiness, Readiness::Ready);
        assert_eq!(
            report.sessions,
            vec![
                (74, "claude --resume".to_string()),
                (91, "sh -c 'echo hi; exec zsh'".to_string()),
            ]
        );
    }

    #[test]
    fn starting_containers_have_no_sessions_yet() {
        let document = StatusDocument::parse(DOCUMENT).unwrap();
        let report = document.report(RuntimeKind::Docker, "starting").unwrap();
        assert_eq!(report.readiness, Readiness::Starting);
        assert!(report.sessions.is_empty());
    }

    #[test]
    fn leaves_what_it_does_not_know_to_the_probe() {
        let document = StatusDocument::parse(DOCUMENT).unwrap();
        // Another runtime than the one sandbox reported on.
        assert_eq!(document.report(RuntimeKind::Podman, DOCUMENTED), None);
        // Not in the document.
        assert_eq!(document.report(RuntimeKind::Docker, "missing"), None);
        // `ready` and `sessions` are null: sandbox could not read it.
        assert_eq!(document.report(RuntimeKind::Docker, "unreadable"), None);
        // A session of an older sandbox, without its command.
        assert_eq!(document.report(RuntimeKind::Docker, "old-session"), None);
    }

    #[test]
    fn a_microsandbox_document_matches_no_container() {
        // Sandbox 0.77.0 reports VMs with ids such as `local:58` when its
        // configuration selects Microsandbox; the probe keeps covering ours.
        let document = StatusDocument::parse(
            r#"{"schemaVersion":1,"runtime":"microsandbox","containers":[
                {"containerId":"local:58","ready":true,"sessions":[]}]}"#,
        )
        .unwrap();
        for kind in [
            RuntimeKind::Docker,
            RuntimeKind::Podman,
            RuntimeKind::AppleContainer,
        ] {
            assert_eq!(document.report(kind, "local:58"), None);
        }
    }

    #[test]
    fn refuses_another_schema_version() {
        let newer = DOCUMENT.replace("\"schemaVersion\": 1", "\"schemaVersion\": 2");
        let error = StatusDocument::parse(&newer).unwrap_err();
        assert!(error.to_string().contains("schema version 2"), "{error}");
        assert!(StatusDocument::parse("").is_err());
    }

    #[tokio::test]
    async fn reads_through_the_runner() {
        let (fake, reader) = answering(0, DOCUMENT);
        let document = reader.read().await.unwrap();
        assert_eq!(document.containers.len(), 4);
        assert_eq!(fake.calls(), vec![key()]);
    }

    #[tokio::test]
    async fn a_failure_pauses_further_attempts() {
        // An older sandbox: `error: unknown option '--json'`, exit code 1.
        let (fake, reader) = answering(1, "");
        let start = Instant::now();
        assert_eq!(reader.read_at(start).await, None);
        assert_eq!(reader.read_at(start + RETRY_AFTER / 2).await, None);
        assert_eq!(fake.calls().len(), 1, "no second process within the pause");
        assert_eq!(reader.read_at(start + RETRY_AFTER).await, None);
        assert_eq!(fake.calls().len(), 2, "tried again after the pause");
    }

    #[tokio::test]
    async fn a_missing_sandbox_is_not_an_error() {
        let fake = Arc::new(FakeRunner::new(vec![]).with_error(&key(), "cannot start sandbox"));
        let reader = SandboxStatusReader::new(CommandRunner::Fake(fake));
        assert_eq!(reader.read().await, None);
    }
}
