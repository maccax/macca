---
name: Unnamed_13915
kind: native
category: TASK
status: experimental
confidence: strong
---

# Unnamed_13915

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a game-script task and returns its identifier. The contents of the request are only partly understood.

```lua
Unnamed_13915(requestValue: uint32, context: int64, taskToken: integer): int64
```

## Parameters

- `requestValue` (uint32): Selector read as one byte, observed value six.
- `context` (int64): Context belonging to the request.
- `taskToken` (integer): Token issued by the game program for this task type.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_13915` is a placeholder. An idea? Open an issue.
