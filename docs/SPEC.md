# daytrace — Spec v1

A small command-line tool that tracks what I work on and for how long, and turns it into a daily and weekly summary.

## Why

At the end of the day I want to answer two questions in one command: **how long did I work, and on what?** At the end of the week I want a summary I can paste into my Sunday review (learning-log.md and time-log.md).

## Who it's for

Me first: a developer working on several things a day (main project, Rust practice, side projects). It should also work for any developer who wants simple, local time tracking without an account or a web app.

## Principles

- **Local and private.** One data file on my machine. No accounts, no network.
- **Fast to type.** Every common action is one short command.
- **Forgiving.** Forgot to start or stop? Fix it with `--at`. Mistakes are easy to correct.
- **Never lose data.** Saves are atomic, and a corrupt file is never overwritten.
- **Simple, readable Rust.** It's a learning project, so clarity beats cleverness.

## Not in v1

Syncing between machines, a web or desktop UI, editing old sessions (beyond `--at` on start/stop), billing or rates, reminders and notifications, and integrations other than git.

---

## Commands

| Command | What it does |
| --- | --- |
| `daytrace start <task> [--tag <tag>] [--at HH:MM]` | Start tracking a task. Fails if a session is already running. |
| `daytrace stop [--at HH:MM]` | Stop the running session. |
| `daytrace switch <task> [--tag <tag>]` | Stop the running session and start a new one at the same moment. |
| `daytrace status` | Show what's running and for how long, or "Nothing running." |
| `daytrace cancel` | Discard the running session without saving it. |
| `daytrace note <text>` | Add a note. Linked to the running task if there is one. |
| `daytrace today [--date YYYY-MM-DD] [--md]` | Summary of one day (default: today). |
| `daytrace week [--date YYYY-MM-DD] [--md]` | Summary of the Monday–Sunday week containing the date (default: this week). |
| `daytrace repo add <path>` / `repo list` / `repo remove <path>` | Git repos to read commits from (milestone 3). |

### Rules and edge cases

- `start` while a session is running → error: `Already tracking "slot algorithm" since 09:02. Run "daytrace stop" or "daytrace switch <task>".`
- `stop`, `cancel` or `switch` with nothing running → error: `Nothing is running.`
- An empty or whitespace-only task name → error.
- `--at HH:MM` means that time **today, local time**. It must not be in the future, and a stop time must be after the session's start.
- A session that crosses midnight is **split across the two days** in summaries (10 pm–1 am = 2h on day 1, 1h on day 2). It's stored as one session.
- A running session counts up to "now" in summaries and is marked `(running)`.
- Durations are calculated in seconds and shown as `1h 05m`. Sessions under 1 minute still count.
- Tags are optional, lowercase, with no spaces (`booking`, `rust`, `daytrace`). Sessions without a tag are grouped as `untagged`.
- Exit code 0 on success, 1 on any error. Errors go to stderr, output to stdout.

---

## Example output

```
$ daytrace today
Monday 30 Nov 2026

  09:02–10:31   1h 29m   slot algorithm       #booking
  10:45–12:00   1h 15m   ownership chapter    #rust
  14:10–now     0h 40m   store.rs             #daytrace  (running)

By task
  slot algorithm       1h 29m
  ownership chapter    1h 15m
  store.rs             0h 40m

By tag
  booking   1h 29m
  rust      1h 15m
  daytrace  0h 40m

Total   3h 24m

Notes
  10:12   stuck on DST gap  (slot algorithm)
```

```
$ daytrace week
Week 49 · 30 Nov – 6 Dec 2026

  Mon   5h 12m
  Tue   4h 40m
  Wed   0h 00m
  ...

By tag
  booking   14h 20m
  rust       8h 10m
  daytrace   3h 35m

Total   26h 05m
```

With `--md`, the same content prints as Markdown (headings, tables, bullet notes) so I can run `daytrace week --md >> time-log.md`.

---

## Data

- One JSON file: `data.json` in the OS data directory (found with the `directories` crate, e.g. `~/.local/share/daytrace/` on Linux).
- The environment variable `DAYTRACE_DATA_DIR` overrides the location. Tests always use it with a temp directory.
- Timestamps are stored in **UTC** (RFC 3339) and shown in **local time**.
- Saving writes to a temp file in the same folder, then renames it over `data.json`, so a crash can't leave a half-written file.
- A missing file means "no data yet". A file that can't be parsed → error that names the path. Never overwrite it.

```json
{
  "version": 1,
  "sessions": [
    { "task": "slot algorithm", "tag": "booking",
      "start": "2026-11-30T08:02:00Z", "end": "2026-11-30T09:31:00Z" },
    { "task": "store.rs", "tag": "daytrace",
      "start": "2026-11-30T13:10:00Z", "end": null }
  ],
  "notes": [
    { "at": "2026-11-30T09:12:00Z", "text": "stuck on DST gap", "task": "slot algorithm" }
  ],
  "repos": []
}
```

**Invariant:** at most one session has `"end": null`, and it's the running one.

---

## Architecture

```
src/
  main.rs      parse CLI, load data, call logic, save, print; turn errors into exit code 1
  cli.rs       clap derive structs (commands and flags only, no logic)
  model.rs     Data, Session, Note (serde structs)
  store.rs     data path, load, atomic save
  tracker.rs   pure logic: start, stop, switch, cancel, note
  report.rs    pure logic: build day/week summaries, format as text or markdown
  time.rs      parse --at, format durations, split a session across days
  git.rs       (milestone 3) read commits by running `git log`
  error.rs     one DaytraceError enum (thiserror)
tests/
  cli.rs       end-to-end tests with assert_cmd + tempfile + DAYTRACE_DATA_DIR
```

**The key rule:** `tracker.rs`, `report.rs` and `time.rs` are **pure**. They never read the clock, the filesystem or environment variables. `now` and the time zone are passed in as arguments. This is the same idea as the slot algorithm in my booking project: pure logic is easy to test.

Report functions are generic over `Tz: chrono::TimeZone`, so tests can use a fixed offset and the binary uses `chrono::Local`.

### Dependencies

`clap` (derive), `serde`, `serde_json`, `chrono` (serde feature), `thiserror`, `directories`.
Dev: `assert_cmd`, `predicates`, `tempfile`.
Add them with `cargo add`. Nothing else without asking.

---

## Milestones (about 1 hour a day)

### Milestone 1: Track a day (week 1)
- `cargo new`, dependencies, the module files, CI-ready `cargo fmt` / `clippy` / `test`.
- `model.rs`, `store.rs` with atomic save and `DAYTRACE_DATA_DIR`.
- `start`, `stop`, `status`, `cancel`.
- Basic `today`: sessions list and total.
- **Done when:** I can track a real day with it, and tests cover every error case listed in "Rules and edge cases" for these four commands.
- **Rust I'll learn:** structs and enums, `Option` and `Result`, `?`, serde derive, `match`, modules.

### Milestone 2: Notes and summaries (week 2)
- `note`, `switch`, `--tag`, `--at`.
- Full `today` (by task, by tag, notes) and `week`.
- Midnight splitting, with tests (22:00–01:00, a session spanning 3 days, a running session).
- `--md` output.
- **Done when:** `daytrace week --md` produces my Sunday review summary, and the time functions have 15+ unit tests.
- **Rust I'll learn:** iterators (`filter`, `map`, `fold`), `HashMap` / `BTreeMap`, traits (`Display`), generics with `TimeZone`.

### Milestone 3: Git commits (week 3)
- `repo add/list/remove`, stored in `data.json`.
- `today` and `week` show my commits in each repo for that period: run `git log --since --until --author=<my git email> --pretty=...` with `std::process::Command`.
- A repo that no longer exists or isn't a git repo → a warning line, not a crash.
- **Done when:** `daytrace today` shows what I worked on *and* what I shipped.
- **Rust I'll learn:** `std::process::Command`, `PathBuf`, handling external failures.

### Milestone 4: Ship it (week 4)
- README: install, a 30-second example, the commands table, where data lives.
- GitHub Actions: fmt, clippy (`-D warnings`), tests on Linux, macOS and Windows.
- Friendly error messages everywhere, `--help` text for every command.
- Check that the name is free on crates.io (if `daytrace` is taken, pick a new one), then publish so anyone can `cargo install` it.
- **Done when:** a stranger can install it and track a day from the README alone.

### Later (optional)
45-minute "still on this?" reminder in `status`, CSV export, a `daytrace edit` command, a Tauri desktop app, or a small web dashboard (that part could use Nest + Postgres).

---

## How I work on it with Claude Code

1. One small task at a time, taken from the current milestone.
2. Claude plans first (plan mode). I read the plan and push back before any code is written.
3. Tests first for logic. I review the tests before the implementation.
4. I review every diff. Anything I don't understand, I ask about until I could explain it to someone else.
5. I write the PR description or commit message myself, in my own words.
6. I don't merge anything I couldn't explain in a code review.
