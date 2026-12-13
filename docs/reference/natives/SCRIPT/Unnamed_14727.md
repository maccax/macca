---
name: Unnamed_14727
kind: native
category: SCRIPT
status: experimental
confidence: guess
---

# Unnamed_14727

Builds a script request from two structured inputs and returns a handle for its result.

```lua
Unnamed_14727(key: integer, firstData: script reference, secondData: script reference, enabled: boolean, context: int64, taskToken: integer): int64
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.
- `firstData` (script reference): Memory layout or ownership is unresolved.
- `secondData` (script reference): Memory layout or ownership is unresolved. Observed values: 0.
- `enabled` (boolean): True requests the enabled state and false the disabled state. Observed values: 1.
- `context` (int64): 64-bit word. Its role or range is unresolved.
- `taskToken` (integer): Token for the task type in the active script program. Observed values: 32091, 38325.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_14727` is a placeholder. An idea? Open an issue.
