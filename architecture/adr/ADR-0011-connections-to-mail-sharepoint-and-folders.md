# ADR-0011: Connections that bring mail, SharePoint and folder content in

## Status
Proposed. Built in the pre-alpha demo application at the owner's request (2026-12-13: a window where the access data for e-mail and SharePoint is entered, so that it can be automated). The owner has not yet reviewed this record.

## Context
Content that shows what happened (messages, documents) arrives in mailboxes, in SharePoint libraries and in folders. Typing it in again loses the order of events. The product must stay deterministic and offline-first (AGENTS.md 13, 14), keep native integrations outside the Runtime process (rule 12, Baseline: native integrations run isolated and reach the Runtime only through controlled APIs), avoid speculative dependencies (rule 17) and use only dependencies compatible with GPL-2.0-only. SPEC-005 (synchronization engine) is a Gate 0 draft and authorizes no code; this is not synchronization: nothing is written to the other side and nothing is kept in step.

## Decision
- **SharePoint is on hold** (owner, 2026-12-13): what is built stays and does nothing unless filled in. Reading through the browser instead was suggested by the owner; no choice has been made.
- **Three sources**, set up in a *Connections* window (desktop) and page (browser): a mailbox over IMAP; Microsoft 365 (mail) with one SharePoint document library over Microsoft Graph; a folder on the disk (a synced SharePoint or OneDrive folder, a network share).
- **The transfer is a separate program**: the `curl` Windows carries, started for each step. No network code and no TLS library is linked into the application, and no new dependency is added. Its orders, including the password or token, are given on its standard input, never on a command line.
- **What arrives is only files.** They are written into a temporary folder and taken in with the ordinary `import-emails` / `import-documents`, which turn them into journaled commands. The journal therefore holds facts, not connections; a replay needs no network. The Runtime is not touched.
- **Read only.** Microsoft Graph is asked for `Mail.Read` and `Sites.Read.All` only. IMAP fetching marks a message as read, so messages that were unread are marked unread again. Sent mail is read from the folder the server marks as such (RFC 6154), unless switched off.
- **Secrets.** Passwords and refresh tokens are protected with the data protection of Windows (DPAPI, a few `unsafe` lines in `secret.rs`) and kept in `open-eqms-desktop.connections`, apart from the journal and never part of a shared container. A password is never shown again. Signing in to Microsoft uses the device-code flow: the person types the password only on Microsoft's page. On other systems than Windows nothing secret is kept.
- **Nothing runs unless set up.** Without a connection the application touches no network. With *every N minutes* it looks while the program runs; there is no service.
- **What arrives is not trusted.** Attachments and documents are read by the application's own readers, which are bounded in work and memory, guarded against faults and tried against damaged and hostile files (`damaged_files.rs`). Saved Outlook messages (`.msg`) are read the same way and need no connection at all.
- Encrypted connections only; plain IMAP is allowed to this computer alone (tests). The Graph token is sent only to `graph.microsoft.com`.

## Consequences
- The owner's organisation has to register an application in Microsoft Entra ID (public client, device-code flow allowed) and give its tenant and client identity. Many Microsoft 365 tenants no longer accept a password over IMAP; they need the Microsoft connection.
- Tested against a mailbox imitation on this computer with the real `curl`, and against recorded answers for Microsoft Graph. **Not yet tried against a real server or tenant.**
- The content of messages and documents is personal and business data; an excerpt of it is kept in the local journal. Sharing a container shares those excerpts.
- A connection that fails is said and tried again at the next look; the mark of what was seen is advanced only after the journal was written, and only for what was actually taken (a file held by another program waits for the next look).
- Mail that arrives by itself grows the container by thousands of records. The store therefore tells the history which Objects were written and keeps an index of texts for names (`storage.rs`); without both, opening 20,000 messages took 86 s, with them 0.6 s.
- Fetching runs beside the window; taking the files in happens on the window's own thread and may pause it for a large batch (at most 200 a source a time).
