---
name: Unnamed_13708
kind: native
category: SCENARIO
status: experimental
confidence: strong
---

# Unnamed_13708

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Starts a timed task by key and returns a tracking identifier.

```lua
Unnamed_13708(key: integer, duration: integer, context: int64, taskToken: integer): int64
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.
- `duration` (integer): Delay added to the current counter, unit not confirmed yet.
- `context` (int64): Context passed to the task constructor.
- `taskToken` (integer): Token for the task type in the active script program.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_13708` is a placeholder. An idea? Open an issue.
