# ADR-0015: Recorded Time and Kept Facts in the Application

Status: Accepted. Drafted and approved by the owner 2026-12-22.

Date: 2026-12-22

## Context

The reference application (the desktop window and the browser are its views) keeps one
journal of commands and replays it on every open. ADR-0006 and SPEC-009 give it a SQLite
provider; `export-database` writes a verified copy. Two properties of today's replay matter
before the database can be called a record:

1. **Times are not real.** Events and Transactions take their time from a scripted demo clock
   (it starts 2026-07-15T10:00:00Z and counts on). Replay is deterministic because of it, and
   no record says when something was done.
2. **Facts are computed again at every open.** A change in the program changes what the
   Event and Transaction logs say about the past. The hash fix of 2026-12-22 changed every
   Level 2+ hash. Baseline Section 21 asks for append-only regulated history.

Speed is not a reason to change: 10,000 records are replayed, written to a database and
compared in about 1.2 s (release build, one machine).

## Decision

1. **The journal records when.** A command that is run by a person (not replayed) takes the
   time of the machine in UTC, written as its own line `@time <timestamp>` before the command.
   Replay uses the recorded time, so it stays deterministic. Entries without it keep the demo
   clock. A program from before this change ignores the line as an unknown command.
2. **The database keeps the facts.** Beside the journal `<name>.journal` there is
   `<name>.db`. After a command, the new Events and Transactions are written to it. They are
   never written again. On open, what the replay computes is compared with what is kept; a
   difference is shown to the person, and the kept record is the one that counts.
3. **The journal stays the way the state and the past-state view are rebuilt.** Making the
   database the only store is a later decision: it needs Object history, which the Object
   Runtime does not keep (SPEC-001), and generators seeded from what is stored.

## Consequences

- Audit times become real, from the day of the change on. Earlier entries stay as they are.
- The time is that of the machine; it is not a trusted time source (Level 2 server receipt
  time remains the application's own until there is a server).
- Two files have to be moved and backed up together. A missing database is made again from
  the journal, and the program says that it was.
- A program change that alters past facts becomes visible instead of silent.

## Alternatives

- **The database as the only store now.** Loses the past-state view or needs a history design
  first; a much larger change.
- **Keep the journal only.** No work; the two properties above remain.

## References

- Architecture Baseline Section 21; ADR-0002, ADR-0006; SPEC-009
