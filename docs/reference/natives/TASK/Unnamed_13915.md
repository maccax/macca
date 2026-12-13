---
name: Unnamed_13915
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_13915

Creates a game-script task and returns its identifier. The contents of the request are only partly understood.

```lua
Unnamed_13915(requestValue: uint32, context: int64, taskToken: integer): int64
```

## Parameters

- `requestValue` (uint32): Unsigned 32-bit value. Its domain is unconfirmed. Observed: 6.
- `context` (int64): Context belonging to the request.
- `taskToken` (integer): Token issued by the game program for this task type. Observed: 44831.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_13915` is a placeholder. An idea? Open an issue.
