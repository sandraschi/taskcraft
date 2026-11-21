# AGENTS.md - taskcraft

Local-first issue tracker craft app (Linear/Jira replacement for a small team). Read first:
`mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md`,
`mcp-central-docs/projects/craft-fleet-expansion/BACKOFFICE_CRAFT_SUITE.md` (section 4.2).

## Layout

- `crates/taskcraft-store` (L1): projects, issues (KEY-n numbering per project), milestones, relations, commit links, event history on SQLite WAL. All workflow invariants live here.
- `crates/taskcraft-core` (L1): `Command` bus, `dispatch`, MCP catalog, git log sync (`gitsync.rs`), bus inbox, demo seed.
- `crates/taskcraft-mcp` (L2): `taskcraft` binary. CLI verbs map onto the same tool calls as MCP.
- `crates/taskcraft-app` (L3): eframe/egui desktop workstation with Kanban board, issues table, interactive inspector drawer, relations DAG management, milestone burn-up, git commit sync, Ctrl+K command palette, and cross-app bus signals.
- Shared kernel: `../craft-biz` (bus, MCP loop, confinement, date parsing).

## Workflow invariants (never weaken)

- Issue numbers are per project and never reused.
- `blocks` relations form a DAG; a cycle is refused at insert time.
- Moving to in_progress / in_review / done is refused while an unfinished issue blocks it, unless `force` is passed explicitly. Forced moves are recorded in history.
- Every mutation writes an event row with actor (`agent`, OS user, `git:<author>`, `bus:<app>`).
- Git sync links a commit to an issue at most once; status changes only on the first sighting, so re-syncing never reopens or re-closes anything.
- Only explicit closing phrases (closes/fixes/resolves KEY-n) close issues. A bare mention only links.

## Docs (keep current in the same commit)

- `README.md`: what it does, quick start, MCP config, build.
- `HELP.md`: task-oriented how-to; update when a verb or workflow changes.
- `docs/PRD.md`: purpose, boundaries, honest gaps, next steps; update "Today" and "Gaps" with every release.
- `docs/TOOLS.md`: generated. After any tool change run `just docs`; the `tools_doc_is_current` test fails otherwise.
- `CHANGELOG.md`: one entry per change set.
- CLI help: `about`, argument doc comments and `AFTER_HELP` in the mcp crate's `main.rs`.

## Rules

- Zero-panic: unwrap/expect/panic/todo/unimplemented denied outside tests.
- MCP mode: stdout is JSON-RPC only; diagnostics to stderr.
- Repo paths go through `Confinement::check`; in `mcp` mode git sync needs `--allow-path`.
- Git is invoked as a subprocess (`git -C <repo> log`), read-only. Never write to a repo.
- Demo data only via `demo-seed`, only on an empty tracker, always flagged demo.
- Every bug fix ships with a regression test.

## Repo hygiene

- LF line endings only (`.gitattributes`). CRLF breaks commit hooks.
- Single trunk `main`. No agent branches or leftover WIP branches.
- No em dash characters in code, docs or commit messages.
- No `*.bak`, `*.db`, `target/`, binaries in git.

## Gates

1. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
2. `cargo test --workspace`
3. `cargo fmt --all --check`
4. MCP probe: `initialize` -> `tools/list` -> `tools/call`, stdout pure JSON
5. `Cargo.lock` committed, clean `git status`
6. `CHANGELOG.md` entry; README / HELP / PRD updated if behaviour changed


## Documentation preservation and hooks

On 2026-11-20 a README "standardization" sweep across the fleet deleted project descriptions,
status sections and user warnings in nine repos. Full rules:
`mcp-central-docs/standards/CONTENT_PRESERVATION_STANDARD.md`.

- Applying any standard or template restructures; it never deletes. Move content (within the file
  or to `docs/` with a link), do not drop it. Never remove what the project is, what it is based on,
  its status (what works, what does not, what is not built) or warnings to users.
- Remove content only when Sandra explicitly asks for that removal, in this repo.
- Never add claims you have not verified (release downloads, versions, test counts, features).
- Only standards with `status: active` may be applied across repos. A change across several repos is
  done on one repo first and approved by Sandra; its commits name the tool and carry a `Sweep-Id:` line.
- `.githooks/commit-msg` blocks a commit that deletes a Markdown file, removes 20% of its lines
  (15 or more) or removes 3 or more headings. A removal Sandra asked for passes with
  `Docs-Removal-Approved: <who and why>` in the message. Enable once per clone:
  `git config core.hooksPath .githooks`. Never use `--no-verify`; if a hook blocks you, stop and ask.
