# Tag Me Hub

## Purpose

The hub stores durable product and engineering decisions for `tag-me`. Tickets
under `tickets/` are the acceptance criteria for implementation work.

## Ticket Naming

- Use `TM-xxxx-lowercase-hyphenated-title.md`.
- `xxxx` is a zero-padded, monotonically increasing number beginning at `0001`.
- Inspect existing `TM-*.md` files before choosing the next number.
- Keep the title short, descriptive, lowercase, and hyphen-separated.
- Do not renumber existing tickets.

## Ticket Status

Ticket status must be exactly one of:

- `Todo`
- `In Progress`
- `Completed`

## Ticket Structure

Every ticket must include:

1. An H1 containing the ticket ID and a plain-language title.
2. A compact metadata table with status, created date, and updated date.
3. A summary explaining the problem and intended outcome.
4. Scope and implementation guidance.
5. Observable acceptance criteria.
6. Verification requirements when implementation is involved.

Keep tickets understandable without chat history. Update the ticket as decisions
change, and mark acceptance criteria only when evidence proves them complete.

## Index

Keep `tickets/00-table-of-contents.md` updated whenever a ticket is created,
renamed, or materially repurposed.
