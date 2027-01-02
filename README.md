# PromptCenter

A desktop prompt organiser for Windows. Instead of keeping prompts as
loose blocks of text scattered across notes and chats, PromptCenter
builds them **by sections**: Context, Task, Limits, Output format,
Done criteria… each in its own card, reorderable by dragging, and when
you are finished you copy the complete prompt ready to paste into any
AI.

## Why it exists

The tools that were out there organised prompts by category
(PromptsWallet) or composed them with snippets inside a closed product
with limits on its free tier (Prompttu). None of them, being open and
local, composed prompts by sections with structure templates and a
library of reusable sections. PromptCenter is that tool, designed for
the daily work of someone directing AI agents: the context is written
once, your usual limits live in the library, and every new task starts
from a template instead of a blank page.

It is a [dsco.es](https://dsco.es) project. Website and documentation:
[promptcenter.dsco.es](https://promptcenter.dsco.es).

**[Download for Windows](https://github.com/anteranova/PromptCenter/releases/latest)**
· [Screenshots](#why-it-exists) · [How to use it](#how-to-use-it) ·
[Where the data lives](#where-the-data-lives) ·
[Changelog](CHANGELOG.md)

![PromptCenter: a prompt built by sections](docs/screenshot-prompts.png)

![PromptCenter: a template with empty, library and fixed slots](docs/screenshot-templates.png)

## How to use it

The window has three areas: a classic menu bar at the top, a list on
the left and the editor on the right.

- **Prompts**: create a prompt, add the sections you need, write inside
  each one and reorder them by dragging from the handle. The copy
  button (top right, with a tooltip) assembles the complete prompt as
  text with the section titles and puts it on the clipboard.
  Everything is saved automatically as you type. Prompts can carry
  **tags** to categorise them: they show as chips in the sidebar (at
  most three, then a +N with a tooltip listing them all) and the
  search box matches tag names too, highlighting what matched.
- **Templates**: a template keeps only the **structure** of sections.
  Each slot can be empty (to fill in when used), hold fixed content
  that arrives already written, or reference a library section. From a
  prompt, the "Use as template" button creates the template, deciding
  section by section which content is kept. From a template, one click
  creates a new prompt from it.
- **Section library**: reusable sections with their own name — your
  usual limits, your skills block, your "do not change anything". They
  are stored once and referenced by several templates: if you edit the
  section, the change shows up in every template that uses it.
- **Variables**: write `{{client}}` anywhere in a prompt and, when you
  copy it, PromptCenter asks for each value once and copies the prompt
  already substituted. A preview button shows exactly what will be
  copied, with the variables highlighted.
- **Safety nets**: deleting moves the item to a trash folder with an
  Undo button in the status bar; every prompt keeps a version history
  (last 20, restorable); a damaged data file is set aside and reported
  instead of silently disappearing; opening the app twice brings the
  existing window to front.
- **Search** matches names, tags and content, and ignores accents.
  A single prompt can be exported to a JSON file and imported back.

Shortcuts: `Ctrl+N` creates a new item in the current view,
`Ctrl+Shift+C` copies the open prompt.

The interface is translated into Spanish, English, German, Italian,
Portuguese, Greek and Norwegian; switch it from the **Language** menu
in the top bar and the choice is remembered.

## Where the data lives

Everything is local and offline: no accounts, no cloud, no telemetry.
Each prompt, template and library section is a JSON file in the
application data folder (`%APPDATA%\es.dsco.promptcenter\`, with
`prompts/`, `plantillas/` and `secciones/` inside),
so you can copy them, back them up or version them in Git. The
frontend never touches the disk: the Rust backend exposes the list,
read, save and delete commands for the three entities.

## Download

Grab the latest version from the
[Releases page](https://github.com/anteranova/PromptCenter/releases/latest):

- **PromptCenter-portable.exe**: the portable `.exe`, no installation.
- **PromptCenter_0.3.0_x64-setup.exe**: NSIS installer for the current user.

The executables are not code-signed yet, so Windows SmartScreen may
show "Windows protected your PC": click **More info → Run anyway**.

## Building from source

Requirements: [Rust](https://rustup.rs), [Node.js](https://nodejs.org)
and, on Windows, the Visual Studio C++ build tools with the Windows
SDK (what Tauri asks for). Icons are generated with Python and Pillow.

```powershell
pip install Pillow
python scripts/generar-iconos.py
npm install
npx tauri build
```

The portable executable lands in
`src-tauri/target/release/promptcenter.exe` and the installer in
`src-tauri/target/release/bundle/nsis/`.

For development with hot reload:

```powershell
npx tauri dev
```

The interface is HTML, CSS and JavaScript with no framework and no
build step (`src/`); the backend is Rust with Tauri 2
(`src-tauri/src/lib.rs`).

## Licence

MIT.
