---
name: Unnamed_15480
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_15480

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Creates a game-script task using a time value and context. It returns a task identifier rather than waiting for completion.

```lua
Unnamed_15480(duration: integer, context: int64, taskToken: integer): int64
```

## Parameters

- `duration` (integer): 32-bit integer. Its domain is not confirmed yet. Seen in the game: 10000.
- `context` (int64): Context belonging to the request.
- `taskToken` (integer): Token issued by the game program for this task type. Seen in the game: 36804.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_15480` is a placeholder. An idea? Open an issue.
