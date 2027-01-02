# Changelog

All notable changes to PromptCenter are documented here.

## Unreleased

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
