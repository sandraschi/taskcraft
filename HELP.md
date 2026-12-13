# TaskCraft Help

## Get Started

TaskCraft is an issue tracker for a team of one to ten people: projects, issues with keys like
`BC-7`, blockers, milestones, epics and a Kanban board, with commits linked from git. All
projects live in one local database that saves every change at once.

### First steps

1. **Start the window** with `start.bat` (or `.\start.ps1`) and press Demo Seed to look around.
2. **Create a project** with + New: a short key, a name and optionally its git repo.
3. **Add issues** with + New Issue, or `+` on a board column.
4. **Drag cards** across the board from Backlog to Done; a blocked card refuses to move.
5. **Link commits**: Git Sync, then Scan Git Commits; `closes BC-12` in a commit closes the issue.

## Functions

- **Projects and issues** with status, priority, points, labels, assignee, due date.
- **Blockers** (`blocks` links without cycles), plus `relates_to` and `duplicates`.
- **Milestones** with progress and a burn-up view.
- **Epics, stories, subtasks** with a points rollup.
- **Comments, @mentions and watchers.**
- **Git sync**: reads `git log` and links commits; `closes`, `fixes`, `resolves` finish issues.
- **Inbox** for issues from DeskCraft and ContractCraft and capacity from TeamCraft.
- **Views**: Kanban Board, Issues Table (CSV export), Milestones, Git Sync, Activity Log.

## Usage (GUI, CLI & MCP)

### In the window

Pick a project at the top, then Kanban Board, Issues Table, Milestones, Git Sync or Activity
Log. Click a card to edit it in the inspector. Ctrl+K runs any tool through a form.

### CLI

```powershell
taskcraft new BC "Fix CSV export" --priority high --labels bug,export
taskcraft move BC-5 in_progress
taskcraft board BC
```

Add `--json` for machine-readable output; `taskcraft <command> --help` lists all options.

### MCP

`taskcraft mcp` (or `.\start.ps1 -Mcp`) serves every command as a tool (`task_issue_create`,
`task_issue_move`, `task_board`, `task_git_sync` and the rest; full list in `docs/TOOLS.md`).
Agent changes appear in the history with the actor `agent`.

## Tips & Tricks

- Put the issue key in your commit messages; Git Sync links them.
- Use `--force` to move a blocked issue only when you mean it; it is recorded.
- Group work under an epic to see points and percent done in one place.
- Lanes by priority or assignee keep a busy board readable.
- `taskcraft list` shows unfinished issues, urgent first.

## Common Pitfalls & Safety

- **Git is read-only**: TaskCraft never writes to a repo. Git sync only reads repos inside the
  folders allowed with `--allow-path` (always required over MCP).
- **A `closes` commit finishes the issue** unless it is blocked; check before you push such a
  message.
- **Undo and Redo do nothing yet**; the Edit menu says so.
- **Only the author can edit or delete a comment**; deleted comments stay in the history.
- **Keys are never reused**; a deleted or canceled issue keeps its number.
- **One database file**: `%LOCALAPPDATA%\taskcraft\taskcraft.db` (or `TASKCRAFT_DB`).

## Planned Extensions

Open items in `docs/TIERED_PLAN.md` (as of 2026-12-13):

- Undo and redo, skills, and a chat panel (Ctrl+J).
- Attachments as file references, a "My work" view, issue templates, custom fields, saved
  views.
- Sprints planned against TeamCraft capacity, with burndown and velocity.
- Importers from Jira, Linear, Asana, Trello, ClickUp and GitHub, and `.ics` and PDF reports.

## Other Crafts

- **DeskCraft** escalations become `[Support]` issues.
- **ContractCraft** notice deadlines become `[Contract]` issues.
- **TeamCraft** capacity per week shows in `taskcraft status`.
- **Task requests** (`task.requested`) from SMBCraft workflows, BillCraft refunds and DealCraft
  arrive as issues.
- StockCraft sends `stock.low` and reorder requests here, but TaskCraft does not apply those
  events yet (as of 2026-12-13).
- `taskcraft inbox-drain` (or the bus dock) applies them.

## Reference

The task guide that follows was the whole of this file before 2026-12-13 and is kept as it was.

# taskcraft help

Local-first replacement for Linear, Jira, Asana, and GitHub Projects for small teams (1-10 people). Combines a native egui 0.37 desktop workstation, FastMCP stdio server, and CLI on top of an embedded SQLite database.

Task-oriented guide. Every command also exists as an MCP tool ([docs/TOOLS.md](docs/TOOLS.md)); add `--json` for machine-readable output; `taskcraft <command> --help` lists all options.

## Projects and issues

```powershell
taskcraft project create BC "BuchCraft roadmap" --repo D:\Dev\repos\buchcraft
taskcraft new BC "Fix CSV export" --priority high --labels bug,export --estimate 2 --due 30.11.2026
taskcraft list --project BC                 # unfinished, urgent first
taskcraft list --status done,canceled --project BC
taskcraft show BC-7                         # relations, blockers, commits, full history
taskcraft update BC-7 --assignee "Joe Mocky" --milestone "v1.0 Release"
taskcraft update BC-7 --clear-assignee
```

Keys are `PROJECT-n`, numbered per project and never reused.

## Status and blockers

Statuses: backlog, todo, in_progress, in_review, done, canceled.

```powershell
taskcraft link BC-4 blocks BC-5
taskcraft move BC-5 in_progress             # refused while BC-4 is unfinished
taskcraft move BC-5 in_progress --force     # override; recorded in the history
taskcraft unlink BC-4 blocks BC-5
```

`blocks` links may not form a cycle. `relates_to` and `duplicates` are informational.

## Board and milestones

```powershell
taskcraft board BC
taskcraft milestone create BC "v1.0 Release" --due 31.01.2027
taskcraft milestone list --project BC       # issues and points done / total
taskcraft milestone close BC "v1.0 Release"
```

## Epics, stories and subtasks

```powershell
taskcraft new BC "GUI polish" --kind epic            # BC-11
taskcraft new BC "Table alignment" --kind story --parent BC-11 --estimate 3
taskcraft reparent BC-7 BC-11                        # move an existing issue under the epic
taskcraft reparent BC-7 --detach
taskcraft show BC-11                                 # children + rollup (points, percent done)
```

- Kinds: epic, story, task (default), bug, subtask. An epic has no parent, nothing goes under a subtask, parent and child share a project, and cycles are refused.
- The rollup counts every descendant, skips canceled issues, and measures progress in points (or in issues when nothing has points).

## Comments, mentions and watchers

```powershell
taskcraft people add "Ana Mockova" --handle ana     # people list shows every @handle
taskcraft comment add BC-5 "ping @ana"               # mentions Ana, she now watches BC-5
taskcraft comment edit 1 "ping @ana, see BC-6" --version 1
taskcraft comment delete 1                           # soft: flagged, the text stays in history
taskcraft watch BC-5 joe-mocky                       # --stop to unwatch
```

- You comment as yourself (your OS user on the CLI, `agent` over MCP). Assignees are people too, so `@joe-mocky` works for the demo assignee.
- An `@handle` nobody has is listed under `unknown_mentions`; the comment is saved anyway and nobody is created.
- Only the author can edit or delete a comment. `--version` makes the change fail if the comment changed since you looked.
- In the desktop app the inspector shows the thread, who watches, and a box to post; Delete appears on your own comments.

## Git

```powershell
taskcraft git-sync BC --allow-path D:\Dev\repos\buchcraft
```

Reads the repo's `git log` (read-only). Commits that mention `BC-12` are linked; `closes BC-12`, `fixes BC-12` or `resolves BC-12` also move the issue to done (unless it is blocked). Re-running links nothing twice and never reopens or re-closes.

## From other apps

```powershell
taskcraft inbox-drain
```

- deskcraft `ticket.escalated` becomes a `[Support]` issue (labels support, bug).
- contractcraft `contract.deadline` becomes a `[Contract]` issue with the due date.
- teamcraft `capacity.changed` is stored per week and shown in `taskcraft status`.

Issues go into the project named in the event, else the first project.

## Desktop workstation (egui)

Launch via `start.ps1` or `start.bat`:

```powershell
.\start.ps1                     # Launches native desktop app
.\start.ps1 -Smoke              # Verifies startup and exits
.\start.ps1 -Mcp                # Starts TaskCraft MCP server on stdio
```

Features:
- **Kanban Board**: Drag and drop cards, live blocker rules, column `+` button to create issues, priority/assignee swimlanes, and live filter toolbar.
- **Interactive Inspector**: Click or double-click any card to view and edit title, description, status, priority, assignee, estimate, due date, milestones, labels, blockers/relations, and git commits in place.
- **Views**: Quick navigation between Kanban Board, Issues Table (sortable with CSV export), Milestones & Burn-up, Git Commits & Sync, and Activity Log.
- **Palette**: Press `Ctrl+K` to open the command palette and run any tool via auto-generated forms.

## Troubleshooting

- **"blocked: ..."**: finish or unlink the blocker, or pass `--force`.
- **git-sync "outside the allowed paths"**: pass `--allow-path` covering the repo (always required in MCP mode).
- **Inbox rejected an event**: see `taskcraft --json inbox-drain`; the reason is written next to the event in the bus `failed` folder.
