# taskcraft PRD

## Part 1: What TaskCraft Is (For Founders & Friends)

Small teams of one to ten people need a clear shared to-do list that connects everyday business work — like filing an employee registration, fixing a customer bug, or shipping a release — without drowning in complex enterprise project-management boards.

**TaskCraft** is a fast, local-first task and issue tracker designed for small teams. You organize work by project and priority, link engineering tasks directly to code commits, and automatically receive incoming action items from your other backoffice apps (like first-30-days founding tasks from SetupCraft or customer bugs escalated from DeskCraft).

**What TaskCraft deliberately does not do:** It does not force heavy corporate Scrum ceremonies, charge per-user cloud fees, or lock your task history on someone else's server.

---

## Part 2: Engineering & Acceptance Specification

## What it is

A local-first issue tracker for a 1-10 person team (Linear / Jira / Asana replacement for the small case), with git commit linking and inputs from the other back-office craft apps. Pure Rust, ArtCraft pattern. Suite plan: `BACKOFFICE_CRAFT_SUITE.md`, section 4.2.

## What this replaces

- **Linear / Jira / Asana / ClickUp**: Replaces multi-tenant cloud SaaS trackers with a local-first SQLite WAL database, removing vendor subscriptions, latency, and cloud lock-in.
- **GitHub Projects / Trello**: Replaces web-based Kanban boards with a native 60fps desktop GUI (`taskcraft-app`), cycle-checked blocker DAGs, and automatic local `git log` commit linking without cloud webhook tokens.

## Users

- Sandra and a small team planning work per repo or project.
- Agents over MCP: create and triage issues, move them, link commits. Every agent change is in the history with actor `agent`.

## Jobs

1. Keep one honest list of work per project, with priorities, estimates and due dates.
2. Make blockers impossible to ignore.
3. Connect work to commits without a hosted service.
4. Collect work that other apps discover (support escalations, contract deadlines).

## Today (v0.1.3)

- egui desktop workstation (`taskcraft-app`): interactive drag-and-drop Kanban board with workflow rule enforcement, swimlanes (priority, assignee, none), filter toolbar, issues table, full interactive inspector drawer with in-place editing, relations and blockers management, milestone burn-up cards, git commit sync history, Ctrl+K command palette, and cross-app bus signals dock.
- Projects with keys, `KEY-n` issues, statuses, priorities, points, labels, assignee, due date, milestones with progress.
- Relations with a cycle check on `blocks`; moving a blocked issue to in_progress / in_review / done needs `force`.
- Full per-issue history (agent, user, `git:<author>`, `bus:<app>`).
- `git-sync`: read-only `git log`, mention linking, explicit closing keywords, idempotent.
- Inbox: `ticket.escalated` (deskcraft) and `contract.deadline` (contractcraft) become issues; `capacity.changed` (teamcraft) is shown in status. All three verified end to end.
- 17 MCP tools ([TOOLS.md](TOOLS.md), generated and test-checked), CLI with board view.

## Boundaries

- No hosted sync, no GitHub/GitLab issue sync in v1 (gitops-mcp covers GitHub).
- Git is read-only; taskcraft never writes to a repo.
- No time tracking (teamcraft) and no customer communication (deskcraft).

## Gaps (honest)

- No comments or attachments on issues.
- No sprints / cycles; capacity is shown, not planned against.
- Git sync on demand only (no hook or watcher).
- Synthetic data only.

## Next

Skills and in-app chat (Tier 4b, fleet pilot, added 2026-11-14): taskcraft bundles skills (served to agents as `skill://` MCP resources and `task_skill_read`), and a Window > Chat dock uses those skills plus the live board and the open issue as preprompt. A local model is the default, and every tool call that changes data needs a click to confirm. Spec: `CRAFT_SKILLS_AND_CHAT_STANDARD.md` in mcd.

Scope extended 2026-11-14 from issue tracker to project management for a startup or small company. Full tier specs in [TIERED_PLAN.md](TIERED_PLAN.md), Tiers 5-10:

1. Tier 5: comments, attachments, mentions/watchers, epic -> issue -> subtask hierarchy, templates, custom fields, saved views.
2. Tier 6: sprints planned against teamcraft capacity (minus leave and AT holidays), burndown, velocity.
3. Tier 7: timeline / Gantt with start dates, durations, FS/SS/FF dependencies, working-calendar scheduler, critical path, baselines, milestone forecast, `milestone.slipped`.
4. Tier 8: portfolio across projects, programs, workload heatmap with advisory levelling, actual hours from teamcraft (`time.logged`), optional cost, and billable hours to billcraft as `timesheet.approved`.

Schema per tier, code findings and test criteria: [PM_SPEC.md](PM_SPEC.md).
5. Tier 9: importers (Jira, Linear, Asana, Trello, ClickUp, GitHub) with dry-run diff, MS Project XML round-trip, .ics export, PDF status reports.
6. Tier 10: team sharing, decided 2026-11-14 as option A: one host runs `taskcraft serve` as the only DB writer. Clients run the egui app with `--server`, and every change goes through the command bus over HTTP with version checks and per-user tokens. Binds to LAN or Tailscale only.

Target replacement set after Tier 9: Jira Software, Asana, ClickUp, Linear, Trello, plus the planning half of MS Project / Smartsheet. Not targeted: enterprise resource pools, portfolio finance, hosted multi-tenant use.

## UI/UX Architecture & Menu Bar Standard

In accordance with [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md):
- **Pattern 2 (Viewport-Centric Craft Workstation):** Persistent Kanban board / issue grid viewport with swimlanes and collapsible detail drawer. Top quick button row acts as accelerators into the `View` menu. To add a new issue view or backlog board:
  1. Register a visibility toggle in the `View` or `Window` menu.
  2. Add an entry in the sidebar Project / Status toolbox.
  3. Wire the action directly into the universal `Command::dispatch` bus.
- **Top Menu Bar Hierarchy:**
  - `File`: New Project (`Ctrl+N`), Open Project (`Ctrl+O`), Open Recent ▸, Save (`Ctrl+S`), Export Issues / CSV (`Ctrl+E`), Close Project (`Ctrl+W`), Quit (`Ctrl+Q`).
  - `Edit`: Undo (`Ctrl+Z`), Redo (`Ctrl+Y`), Cut, Copy, Paste, Select All, Preferences (`Ctrl+,`).
  - `View`: Kanban Board, Issues Table, Backlog List, Milestone Burn-up, Git Sync History, Theme (`Dark`/`Light`).
  - `Insert`: Add Issue (`C` / `Ctrl+Shift+I`), Add Milestone, Add Issue Dependency (`Blocks`), Link Git Commit.
  - `Modify`: Move Issue Status, Change Assignee, Update Priority / Points, Edit Labels.
  - `Commands`: Run Git Log Sync, Drain Escalations Inbox, Check Blocker Cycles, Audit Capacity.
  - `Window`: Reset Layout, Board Viewport, Issue Inspector Drawer, Cross-App Bus Dock.
  - `Help` (Mandatory 5-Dialog Suite): `Command Palette...` (`Ctrl+K`), `Keyboard Shortcuts...` (`F1`), `Project Files & Docs...`, `Licenses & Notices...`, `About TaskCraft`.
- **Behavioral Mechanics:** Smooth `switch_on_hover` between top-level menus, zero-unsafe immediate-mode rendering, and headless `--smoke` parity.
- **Built as of 2026-11-15 (v0.1.4 + Unreleased):**
  - `File`: New Project... (`Ctrl+N`), Export Issues as CSV... (`Ctrl+E`), Refresh (`F5`), Quit (`Ctrl+Q`).
  - `Insert`: New Issue... (`Ctrl+Shift+I`), New Milestone..., Relation from Selected Issue... (palette form, `source` filled in).
  - `Modify` (selected issue): Move To > six statuses, Priority > four levels, Edit Fields... (`task_issue_update` form, covers assignee, labels, estimate, due date), Open in Inspector.
  - `Commands`: Run Git Sync, Drain Cross-App Inbox, Tool Palette... (`Ctrl+K`), Seed Demo Data (empty database only).
  - `View`, `Edit`, `Window`, `Help`: from the shared bookend.
- **Not built, on purpose:** Open Project, Open Recent, Save and Close Project. taskcraft keeps all projects in one SQLite database that writes every change immediately, so there is nothing to open, save or close; the project switcher is in the top bar. Check Blocker Cycles is not needed because `task_relation_add` refuses cycles on insert. Audit Capacity and Link Git Commit wait for tools that do not exist yet (capacity: Tier 8; manual commit link: not planned, git sync links commits by message). The single-key `C` shortcut is not bound, because it would fire inside text fields.
