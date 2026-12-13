---
name: Unnamed_13708
kind: native
category: SCENARIO
status: experimental
confidence: probable
---

# Unnamed_13708

Starts a timed script request for a keyed scenario selection and returns a handle to follow it.

```lua
Unnamed_13708(key: integer, duration: integer, context: int64, taskToken: integer): int64
```

## Parameters

- `key` (integer): Lookup key for the selected registry. Its accepted keys are unresolved.
- `duration` (integer): Duration supplied to the request. Its time unit is unresolved. Observed values: 10000, 5000.
- `context` (int64): 64-bit word. Its role or range is unresolved.
- `taskToken` (integer): Token for the task type in the active script program. Observed values: 36804, 30839, 31378.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_13708` is a placeholder. An idea? Open an issue.
