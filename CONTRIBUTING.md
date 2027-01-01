# Contributing

Thanks for your interest in PromptCenter.

## Reporting bugs and ideas

Open an issue. For a bug, include your Windows version, the
PromptCenter version and the steps to reproduce it. For an idea,
explain the problem it solves, not only the feature.

## Sending code

1. Fork the repository and create a branch.
2. The interface is plain HTML, CSS and JavaScript in `src/`, the
   backend is Rust (Tauri) in `src-tauri/`.
3. Keep changes small and focused. One change per pull request.
4. If you touch the interface, check every menu and toolbar button,
   including tooltips, and switch the language once: labels are
   re-rendered and clicks must keep working.
5. Describe what you changed and how you tested it.

## Design principles

- Local first. No accounts, no cloud of ours, no telemetry.
- Data stays in plain JSON files the user can copy and version.
- Simple interface, no decorative noise.
