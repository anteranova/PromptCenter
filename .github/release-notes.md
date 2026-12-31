## PromptCenter v0.1.0

First public release of PromptCenter, a desktop prompt organiser for
Windows, and the first open-source project under dsco.es.

Instead of loose blocks of text scattered across notes and chats,
PromptCenter builds prompts **by sections** — Context, Task, Limits,
Output format, Done criteria — each in its own card, reorderable by
dragging. One click copies the complete prompt, ready to paste into
any AI.

### Highlights

- Prompts composed by sections, with tags for categorising and
  searching (matches are highlighted in the name or the tag).
- Structure templates: empty slots, fixed content, or slots linked
  to the reusable section library.
- Section library: write your usual limits or skills block once,
  reuse them everywhere.
- Seven interface languages: Spanish, English, German, Italian,
  Portuguese, Greek and Norwegian.
- Built with Rust and Tauri: light native app, no Electron, no
  accounts, no cloud, no telemetry. Everything is stored locally as
  JSON files you can copy, back up or version in Git.

### Download

- **PromptCenter-portable.exe** — no installation, just run it.
- **PromptCenter_0.1.0_x64-setup.exe** — installer for the current user.

The executables are not code-signed yet, so Windows SmartScreen may
show "Windows protected your PC": click **More info → Run anyway**.
The full source is in this repository and the binaries are built by
GitHub Actions from it.

MIT licensed. Feedback and ideas are very welcome!
