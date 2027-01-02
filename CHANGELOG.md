# Changelog

All notable changes to PromptCenter are documented here.

## 0.3.0 — 2027-01-02

- Deleting a prompt, template or section moves it to a `papelera` trash folder inside your data folder, with an Undo button in the status bar for a few seconds. The trash (and version history) travel along when you move the data folder.
- Data files now carry a schema `version`; old files without it are read as version 1 and migrated on save.
- Single instance: opening PromptCenter again brings the existing window to front instead of starting a second process.
- A damaged JSON file no longer disappears silently: it is set aside as `.corrupto` and the status bar tells you.
- Variables: `{{name}}` placeholders in a prompt ask for their values in a dialog when copying, and the copy comes out already substituted. Cancelling copies nothing.
- Preview button showing exactly what would be copied, with variables highlighted.
- Export the open prompt to a JSON file and import a prompt from a file (new id, format and schema version validated).
- Version history per prompt: dated copies under `historial/`, at most one per minute and the last 20 kept, restorable from the history button. Restoring first saves the current state too.
- Search ignores accents: "configuracion" finds "configuración".
- Unit tests for the critical logic (moving the data folder, settings parsing, update version comparison, search filter and counters), running in CI before every build.

## 0.2.1 — 2027-01-01

- On startup, if there is internet, PromptCenter checks GitHub for a newer release and shows a quiet download link in the status bar. No data is sent; without a connection it simply stays silent.

## 0.2.0 — 2027-01-01

- Search now also looks inside the content of prompts, templates and library sections, not only names and tags.
- Character and word counter under each section, updating as you type.
- New Settings menu with a configurable data folder: keep your prompts wherever you want (for example a synced folder), and choose whether existing items move with you. The move copies everything first and verifies each file before deleting the originals, so a full disk or a conflict never loses data.
- "Open my prompts folder" in the File and Settings menus, opening the data folder in Windows Explorer.

## 0.1.0 — 2026-12-31

- First public release.
- Prompts built from section cards, with autosave and one-click copy of the assembled prompt.
- Templates with empty, fixed and library-linked slots.
- Library of reusable sections.
- Tags with search and highlighting.
- Interface in Spanish, English, German, Italian, Portuguese, Greek and Norwegian.
- Local JSON files in your own folder. No accounts, no cloud, no telemetry.
