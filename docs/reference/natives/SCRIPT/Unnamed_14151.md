---
name: Unnamed_14151
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# Unnamed_14151

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a script request and returns the handle used to follow its progress. The request uses the low two mode bits.

```lua
Unnamed_14151(mode: integer, context: int64, taskToken: integer): int64
```

## Parameters

- `mode` (integer): Selects the execution mode. The complete list is not known yet. Seen in the game: 0.
- `context` (int64): 64-bit word. Its role or range is not known yet.
- `taskToken` (integer): Token for the task type in the active script program. Seen in the game: 0x8000002E.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_14151` is a placeholder. An idea? Open an issue.
