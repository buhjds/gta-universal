# GTA Universal — AI Development Instructions

## Project identity
This project is called GTA Universal. It is an independent desktop application for managing legitimate Grand Theft Auto installations.

## Before making changes
- Inspect the existing project structure and relevant source files before editing.
- Check `git status` before modifying files.
- Preserve existing user work and uncommitted changes.
- Never overwrite or delete substantial existing code without understanding it.
- Prefer small, focused changes over large rewrites.
- If a task is ambiguous or destructive, explain the risk and ask first.

## Architecture
- `crates/core/` contains the shared Rust core and SQLite database logic.
- `apps/desktop/` contains the Tauri v2 desktop application and its frontend.
- The desktop frontend uses React, TypeScript, and Vite.
- `apps/desktop/src-tauri/` contains the Tauri Rust backend.
- `database/migrations/` contains database migrations.
- Keep responsibilities separated: business logic belongs in the core where practical, desktop integration belongs in the Tauri backend, and presentation belongs in the frontend.

Do not assume a file, feature, command, or API exists. Inspect it first.

## Implementation standards
- Write real, working implementations. Do not substitute fake functionality or pretend placeholders are complete.
- Keep Rust code idiomatic, safe, formatted, and reasonably documented.
- Use TypeScript types instead of `any` where practical.
- Handle errors explicitly and show useful error messages.
- Avoid unnecessary dependencies.
- Keep the UI responsive and visually consistent with the existing dark, GTA-inspired design.
- Preserve existing database schemas and migrations unless a change is necessary and understood.
- Do not silently discard existing user data.

## Legal and security boundaries
- Do not bundle, redistribute, or download copyrighted GTA game binaries or assets.
- Do not implement DRM, ownership, account, or authentication bypasses.
- Support legitimate game installations and user-provided files.
- Never execute arbitrary commands or scripts from untrusted input.
- Validate paths and user input. Avoid unsafe filesystem operations.
- Back up user data before operations that could overwrite or delete it.

## Performance
- Keep the application lightweight, especially on systems with limited RAM and CPU resources.
- Avoid unnecessary background processes, polling, and expensive UI updates.
- Do not increase Cargo build parallelism without explicit approval.
- Respect the existing `~/.cargo/config.toml` setting of two build jobs.

## Verification requirements
After making changes:
1. Run `cargo fmt --check`.
2. Run `cargo test --workspace`.
3. Run `cargo clippy --workspace --all-targets -- -D warnings`.
4. Inspect `apps/desktop/package.json` and run its actual frontend type-check and build scripts when available.
5. If Tauri configuration or backend code changes, run an appropriate Tauri build/check when practical.
6. Fix failures caused by your changes before reporting completion.

Never claim a check passed unless you actually ran it and saw it pass. Clearly distinguish completed checks from checks that could not be run.

## Reporting
At the end of each task, report:
- What changed.
- Which files changed.
- Commands and checks actually run.
- Test/build results.
- Known limitations or unfinished work.

Do not commit, push, or publish changes unless the user explicitly requests it.
