# CLAUDE.md — daytrace

daytrace is a local command-line time tracker written in Rust. The full spec is in `docs/SPEC.md`. Read it before starting any task, and follow its milestones in order.

## About me (read this first)

- I'm a frontend developer (TypeScript, React) learning Rust. I've been learning for about a month.
- You write most of the code. I review every change, and I need to understand it before it's merged.
- **When you explain Rust, compare it to TypeScript where it helps.** For example: `Option<T>` is like `T | undefined` that the compiler forces you to handle; `Result<T, E>` is like a function that returns either a value or an error instead of throwing.
- After each change, give a short summary: what changed, why, and **one or two Rust concepts the change used** that I should understand.

## How we work

1. **Plan before code.** For anything beyond a one-line fix, describe the plan (files, functions, tests) and wait for my OK.
2. **Small steps.** One task per change. If a task needs more than about 150 changed lines, split it and tell me.
3. **Tests first for logic** in `tracker.rs`, `report.rs` and `time.rs`. Show me the tests before writing the implementation.
4. **Stay inside the current milestone.** Don't build ahead. Suggest ideas for later instead of adding them.
5. **Don't add dependencies** beyond those in the spec without asking me. Use `cargo add` to add them.
6. **Don't commit or push.** I do that myself after reviewing.
7. If you're unsure what I want, ask one short question instead of guessing.
8. Never add Co-Authored-By or other attribution lines to commits or PRs.

## Code style: simple over clever

- Write readable, beginner-friendly Rust. If there's a simple way and a clever way, choose the simple one.
- Prefer owned types (`String`, `Vec`) and `.clone()` over complex lifetimes. Clarity matters more than tiny performance gains here.
- No `unsafe`. No hand-written macros. No trait objects or advanced generics unless the spec needs them (the `Tz: TimeZone` generic in reports is expected).
- No `.unwrap()` or `.expect()` outside tests. Use `?` and `DaytraceError`.
- Use iterators where they read clearly, and a plain `for` loop where that reads better.
- Add short comments that explain **why**, not what. Add a doc comment (`///`) on every public function.

## Architecture rules

- `tracker.rs`, `report.rs` and `time.rs` are **pure**: no clock, no filesystem, no environment variables, no printing. `now` and the time zone are always parameters.
- Only `store.rs` touches the data file. Only `main.rs` prints and sets the exit code. Only `git.rs` runs external commands.
- `cli.rs` holds only clap structs, no logic.
- All errors are variants of `DaytraceError` in `error.rs`, with user-friendly messages.
- Store times in UTC. Convert to local time only for display and for parsing `--at`.
- Saving is always atomic (write to a temp file, then rename). Never overwrite a data file that failed to parse.

## Commands

```bash
cargo build
cargo run -- <args>          # e.g. cargo run -- start "slot algorithm" --tag booking
cargo test
cargo fmt
cargo clippy -- -D warnings
```

Before saying a task is done, run `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test`, and make sure all three pass.

## Testing

- Unit tests live next to the code (`#[cfg(test)] mod tests`). Use fixed dates and a fixed offset, never the real clock.
- End-to-end tests live in `tests/cli.rs`, using `assert_cmd`, `predicates` and a `tempfile` directory passed through `DAYTRACE_DATA_DIR`. Never touch my real data file in tests.
- Every error case in the spec's "Rules and edge cases" section gets a test.
- Name tests by behavior: `stop_fails_when_nothing_is_running`, `session_crossing_midnight_is_split_across_days`.

## When I ask you to explain

- Go line by line if I ask, and keep each explanation short.
- Point me to the relevant chapter of The Rust Book when a concept deserves deeper reading.
- If I misunderstand something, tell me directly.

## Where I am in learning Rust

- I know: ownership, borrowing, slices, String vs &str, Vec, loops, functions.
- Not yet: structs, enums, Option/Result, `?`, modules, traits, generics, iterators, closures.
- When a "not yet" topic appears, explain it as new. I update this list every week.
