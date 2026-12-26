---
name: Unnamed_14917
kind: native
category: TASK
status: experimental
confidence: strong
---

# Unnamed_14917

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a game-script task with a scalar setting and packed input, then returns the task identifier.

```lua
Unnamed_14917(arg1: integer, arg2: number, arg3: integer, data: bytes[16], context: int64, taskToken: integer): int64
```

## Parameters

- `arg1` (integer): 32-bit integer. Its domain is not confirmed yet.
- `arg2` (number): Single-precision value. Its unit and bounds are unknown.
- `arg3` (integer): 32-bit integer. Its domain is not confirmed yet.
- `data` (bytes[16]): Sixteen-byte block copied into the request.
- `context` (int64): Task creation context.
- `taskToken` (integer): Task type token.

## Returns

Identifier of the requested task.

## Notes

Requires a matching game-script task context and a valid prepared request.

Nobody knows its real name yet: `Unnamed_14917` is a placeholder. An idea? Open an issue.
