# Sandbox status fixtures

Hand-written output of `sandbox status --json --all` in schema version 1, as
sandbox 0.76.0 documents it in `docs/SESSIONS.md` ("Machine-readable status")
and builds it in `src/modules/sandbox-containers/cli/status-json.ts`. Not a
recording: the first container is the documented example with a second
session added, the others cover the cases the format names.

- `status-all.json`: a ready container with two sessions, one that is still
  starting (`ready: false`), one sandbox could not read (`ready` and
  `sessions` are `null`), and one with a session of an older sandbox
  (`id` and `command` are `null`).

Replace with a capture from a host with running sandbox containers when
available; `sandbox status` does not run inside a sandbox.
