---
name: Unnamed_14727
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14727

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Builds a script request from two structured inputs and returns a handle for its result.

```lua
Unnamed_14727(key: integer, firstData: script reference, secondData: script reference, enabled: boolean, context: int64, taskToken: integer): int64
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are not known yet.
- `firstData` (script reference): Memory layout or ownership is not known yet.
- `secondData` (script reference): Memory layout or ownership is not known yet. Seen in the game: 0.
- `enabled` (boolean): True requests the enabled state and false the disabled state. Seen in the game: 1.
- `context` (int64): 64-bit word. Its role or range is not known yet.
- `taskToken` (integer): Token for the task type in the active script program. Seen in the game: 32091, 38325.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_14727` is a placeholder. An idea? Open an issue.
