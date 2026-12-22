# TaskCraft v0.2.0

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

Changes since v0.1.4.

## What is new

- Epics, stories and subtasks, with progress rolled up to the parent.
- Comments, @mentions and watchers.
- German throughout the app window.
- Insert, Modify and Commands menus, and File > Export Issues as CSV.
- Accepts `task.requested` events from any craft.
- The database is upgraded when first opened (schema v2). A copy is saved beside it as `<db>.v1.bak`. Older versions cannot open the upgraded file.
- Shared window library updated to craft-biz v0.3.7.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `taskcraft-0.2.0-setup.exe`: installer for your user account, no admin rights needed.
- `taskcraft.exe`: the desktop window.
- `taskcraft-cli.exe`: command line and MCP server.
- `taskcraft-v0.2.0.mcpb`: extension for Claude Desktop.
- `taskcraft-0.2.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
