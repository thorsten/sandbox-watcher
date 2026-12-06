# Working on Sandbox Watcher

Guidance for AI coding agents and new contributors. Keep it short and current.

## What this is

A Tauri 2 desktop app that shows what is happening in running
[MaibornWolff Sandbox](https://github.com/MaibornWolff/sandbox) containers.
The plan and acceptance criteria per milestone are in `docs/MILESTONES.md`;
decisions are in `docs/adr/`. Read both before changing architecture.

## Layout

| Path                  | Role                                                                                                                                                                |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `crates/sandbox-core` | All logic: domain model, `RuntimeAdapter` trait, Docker/Podman/Apple adapters, sandbox conventions, probes, parsers, stats hub, actions. Source of truth for types. |
| `src-tauri`           | Thin Tauri shell: commands call core and return serialisable state. No logic here.                                                                                  |
| `src`                 | React + TypeScript UI. `src/types.ts` mirrors the Rust types by hand.                                                                                               |
| `fixtures/`           | Recorded or hand-written runtime responses used by tests. Each folder has a README saying which.                                                                    |
| `scripts/`            | Helpers such as fixture recording.                                                                                                                                  |

## Rules that matter

- **Sandbox conventions live in one place.** Labels, marker paths, container
  tools paths and log formats come from a specific sandbox release and are
  documented in `crates/sandbox-core/src/sandbox.rs` with the source file they
  were read from. When you touch them, bump `TESTED_SANDBOX_VERSION` and
  re-check the upstream file. Nothing of this is a public API of sandbox.
  The files the watcher depends on are listed with their hashes in
  `scripts/sandbox-upstream.json`; a weekly workflow compares them with the
  latest release. After bumping, run `pnpm check:upstream --update`, and add
  any newly cited upstream file to the list.
- **Never read environment variable values** from containers, only names.
  Never send data anywhere. The app only talks to the local runtime and to
  remote hosts the user added, through the user's own `ssh`.
- **Remote command arguments always go through `ssh::shell_quote`;**
  host-side commands call `require_local` first.
- **Features talk to the `RuntimeAdapter` trait only.** New runtime support
  means a new adapter plus the conformance suite in
  `crates/sandbox-core/tests/conformance.rs`, not special cases elsewhere.
- **Paths and destructive actions are decided on the Rust side.** The webview
  never passes a path to open; commands derive it from the container's own
  mounts. Stopping asks for confirmation in the UI.
- **The only sandbox config edit is the allow list,** and only through the
  Allow dialog: `allowlist.rs` replicates `sandbox network allow`'s file
  rewrite, writes to the two paths sandbox itself would use, and shows the
  exact lines first. Nothing else touches `config.toml`. The write validates
  every entry, edits the parsed document, treats only a missing file as
  empty, refuses symlinks for the project config and follows them only to
  regular files for the global one, and goes through a fresh temporary file
  under a directory lock; keep these properties when touching it. On remote
  hosts `allowlist_remote.rs` applies the same rules through POSIX scripts over
  the SSH master: the new file content is computed on this machine with
  `inject_allowed_domains`, and the script only reads the remote file and
  replaces it as a SHA-256 compare-and-swap under `flock`. Keep both paths in
  step.
- **Our own execs must not trigger refreshes, and every exec costs the
  container a process.** Every script passes a `sandbox-watcher-*` sentinel
  as `$0` (`PROBE_SENTINEL`, `NETWORK_SENTINEL`, `READY_SENTINEL`, ...) and
  `is_relevant` in `live.rs` drops those events, plus sandbox's own
  `network diagnostic` and ready-marker execs. Without that filter
  one refresh triggers the next; that is what loaded idle sandboxes at 60 %
  CPU before 0.9.2. The budget is in `tests/exec_budget.rs`: one exec per
  running container per cycle (the status probe, which also carries the
  session clock and the transcript listing), one more every
  `network_poll_interval_secs` for the network logs, one chunk read per
  transcript that grew. The Activity panel adds three per poll for the
  selected container only. Before adding an exec, fold it into an existing
  script; `SANDBOX_WATCHER_DEBUG_EXECS=1` prints the rate per refresh.
- **Readiness and sessions come from `sandbox status --json --all` where it
  applies** (`sandbox_status.rs`, sandbox 0.75.0 and later): local
  containers of the runtime sandbox's user configuration selects. It is the
  only documented format the watcher reads, so it wins over the marker
  probe; the probe stays for remote hosts, a second runtime, older sandbox
  releases and machines without `sandbox` on the `PATH`, and it still runs
  for containers with sessions, because sandbox reports neither process
  start times nor transcripts. Sandbox's status run is one exec per running
  container on top of ours; a container without sessions gets none from us
  then. A failed run pauses the reader for five minutes. Only schema
  version 1 is accepted; unknown fields are ignored.
- **Keep `src/types.ts` in sync** when a serialised Rust type changes.
  Serialisation is kebab-case for enums, flat for `ContainerOverview`.
  `crates/sandbox-core/tests/contracts.rs` writes `fixtures/contracts/`
  and `pnpm check:contracts` type-checks them against `src/types.ts`; after
  a type change run
  `SANDBOX_WATCHER_UPDATE_CONTRACTS=1 cargo test -p sandbox-core --test contracts`
  and commit the fixtures. A new bridged type needs a sample for every
  variant and both states of every `Option`. See `docs/CHECKS.md`.
- **Points in time are `Timestamp`** (`crates/sandbox-core/src/timestamp.rs`),
  durations its `Duration`. It wraps the `time` crate and owns the wire
  format: RFC 3339 in UTC with `Z`, which the history file and
  `fixtures/contracts/` rely on. No other date type in the model, and no
  `chrono` (unmaintained, RUSTSEC-2026-0543).
- **Every user-visible string goes through the dictionaries.** In the
  webview, `t()`/`tx()` from `src/i18n` with a key in `en.ts` and the same
  key in `de.ts` (`tsc` fails otherwise); whole sentences, never fragments.
  Tray, native menu and notification texts go through `i18n::text` in core,
  one function per text with an exhaustive `match`. Product names, commands,
  log lines and ids used as CSS classes stay literal. The language comes
  from the shell (`resolved_language`), never from `navigator.language`.
  Tauri commands fail with `CommandError` (`command_error.rs`), never with
  a `String`: the webview shows every caught rejection through
  `describeError` in `src/errors.ts`, which translates the `code`; what a
  runtime, ssh or the OS said goes untranslated into `detail`/`reason`. A
  new variant needs a contract sample, the `KEYS` entry and `error.<name>`
  in both dictionaries. Adding a language: a variant in `Language` and
  `LanguageChoice`, a dictionary typed as `Dictionary`, an option in the
  Settings select, and regenerated contract fixtures. See
  `docs/adr/0003-localisation.md`.
- **Report partial failures, never swallow them.** `stop_all` returns a
  `StopReport` with one `StopFailure` per host and runtime whose containers
  could not be listed; activity and history carry `Coverage` and
  `Attribution` so incomplete or shared numbers are labelled as such.

## Commands

```sh
pnpm install                     # also installs the git hooks
pnpm tauri:dev:mock              # app with demo data, no runtime needed
pnpm tauri dev                   # live against Docker / Podman / Apple container

cargo test -p sandbox-core
cargo clippy -p sandbox-core --all-targets -- -D warnings
cargo fmt --all --check
pnpm lint && pnpm format:check && pnpm check:contracts && pnpm test && pnpm build

cargo deny check                                  # advisories, licences, sources (cargo install cargo-deny)
pnpm audit --audit-level moderate
pnpm check:actions                                # workflow actions pinned to SHAs
cargo bench -p sandbox-core --bench perf          # measurements; budgets: docs/PERFORMANCE.md
```

Conformance against a real runtime needs a prepared container; the recipe is
in `.github/workflows/ci.yml` (Docker and Podman) and in the README (Apple).
`docs/CHECKS.md` describes every automated check, how to run it locally and
how to handle findings; `docs/PERFORMANCE.md` the benchmarks and budgets.

## UI tests

Vitest runs in Node by default. Components are rendered with
`react-dom/server` (`src/test/render.tsx`) and asserted on markup and text;
the Tauri bridge is mocked globally in `src/test/tauriMock.ts`, and
`src/test/fixtures.ts` builds containers, sessions, reports and settings.
Effects do not run under static rendering, so that path covers initial
states and pure modules.

Behaviour that needs effects, timers or user interaction (polling, Follow,
scrolling) is tested in jsdom: put `// @vitest-environment jsdom` at the top
of the file, mount with `src/test/dom.tsx` (`mount`, `rerender`, `unmount`,
`advance`, `deferred`), fake timers with `vi.useFakeTimers` and answer each
backend call with a `deferred` promise so slow, late and failing responses
can be scripted. Polling panels go through `src/usePolling.ts`: one request
in flight, the next one `intervalMs` after the previous settled, paused while
the document is hidden (window closed to the tray), late answers dropped
after key change, mode change or unmount, last data kept on error,
`refresh()` for an immediate re-read after an action. Use it instead of
`setInterval` for new polling.

## Verification expectations

- Run the Rust and web checks above before every commit; the pre-commit hook
  runs the web ones including the contract check. Commit messages follow
  Conventional Commits and are checked by commitlint.
- GitHub Actions are pinned to full commit SHAs with the version in a
  comment; Dependabot updates them. Workflows start with `contents: read`
  and widen per job only. Dependency audits run in `audit.yml`; exceptions
  need a reason and a re-check date (`docs/CHECKS.md`).
- Performance budgets live in `crates/sandbox-core/tests/budgets.rs`; the
  data-volume ones run with every `cargo test`, the wall-clock ones in CI's
  `perf` job. Measure with `cargo bench -p sandbox-core --bench perf` before
  changing a budget and update `docs/PERFORMANCE.md` with it.
- If you change `src-tauri`, compile it. On Linux without GTK/WebKit, a
  `cargo clippy -p sandbox-watcher --target aarch64-apple-darwin` cross-check
  works if the C compiler for one Objective-C helper is stubbed; CI builds
  the real thing on all three OSes.
- Cross-check Windows when touching platform code:
  `cargo clippy -p sandbox-core --all-targets --target x86_64-pc-windows-msvc`.
  bollard, for example, has no `connect_with_unix` there.
- A milestone counts as done only after it ran on a real machine against
  real sandbox containers. Say explicitly what was verified where.

## Tooling

oxlint and oxfmt for TypeScript (not Biome, not ESLint, not Prettier). rustfmt
and clippy with warnings as errors for Rust. pnpm with `supportedArchitectures`
set, because the project folder is used from macOS and a Linux sandbox.

## Activity view coupling

`crates/sandbox-core/src/activity.rs` reads each agent's own session store
inside the container and parses its shapes. None of these formats are ours,
and they were written from the agents' known layouts, not from captured
files; when a timeline stays empty for a real session, capture a sample and
fix the parser:

| Agent       | Location in the container                                                               | Shape                                                                                                 |
| ----------- | --------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Claude Code | `~/.claude/projects/<cwd>/<session>.jsonl`                                              | `assistant`/`user` lines with `tool_use`/`tool_result` content                                        |
| Codex       | `~/.codex/sessions/YYYY/MM/DD/rollout-*.jsonl`                                          | `response_item` envelopes with `message`, `function_call`, `function_call_output`, `custom_tool_call` |
| Pi          | `~/.pi/agent/sessions/<cwd>/<session>.jsonl`                                            | `message` lines with `toolCall` parts and `toolResult` role                                           |
| OpenCode    | `~/.local/share/opencode/storage/message/<session>/*.json` plus `part/<message>/*.json` | message and part JSON files; tool parts carry `state.status`                                          |

`transcripts.rs` decides which running session wrote a transcript, from facts
the container gives: an open file descriptor in `/proc/<pid>/fd` (Codex holds
its rollout open), the process start time from `/proc/<pid>/stat`, and the
first and last line times of the file. The first two and the transcript
listing come with the status probe (`ContainerOverview.discovery`, not
serialised), so neither the history refresh nor the Activity panel runs a
discovery exec of its own. One candidate session is a
`session` attribution; several are an `agent` attribution, which the UI and
the history show as shared rather than guessing. A file last written before
every session of its agent started is stale and never read or shown.

Transcripts are read incrementally: `TranscriptCache` keeps the byte offset
after the last complete line and the running totals per container key and
path, so a refresh reads only what was appended (4 MiB per round trip, four
per refresh; the rest follows on the next refresh and `Coverage.complete`
stays false until then). A new inode or a size below the offset means the
file was replaced or truncated: it is read again from byte 0, earlier totals
are kept and `Coverage.restarts` counts it. Lines longer than a chunk are
skipped and counted in `skipped_bytes`. History records get the lines written
since the session process started, so a resumed transcript does not count
twice; the Activity panel shows the whole transcript and, for resumed ones,
the session's own part next to it. OpenCode's store is rewritten in place and
is dumped whole each time.

Files per session come from the same transcript lines (`files.rs`). Codex
reads are inferred from simple shell commands (`cat`, `sed -n`, `head`, …);
everything else comes from explicit file tools.

## Known gaps

- Apple `container` adapter is tested only against sandbox's fixture JSON.
- Fixtures under `fixtures/docker` and `fixtures/sandbox-logs` are
  hand-written from documented formats, not recordings.
- Persisted data size per project (M4 optional) is not implemented.
- Docker and Podman start times come from one `inspect` per running
  container, cached in `StartTimeCache` until a start, stop, die or remove
  event or until the container leaves the listing. A `docker restart` that
  happens entirely between two polls on a runtime without events keeps the
  old start time until the next such event.
- Session attribution is only as good as the container's facts: a Claude
  Code `/clear` mid-session creates a second transcript for the same pid
  (shown as a second block, usage summed in history), and two sessions of
  one agent that both started long before a transcript was written stay
  `agent`-level.
- Price table defaults cover the models known at the time of writing; newer
  model ids show tokens only until added in Settings.
