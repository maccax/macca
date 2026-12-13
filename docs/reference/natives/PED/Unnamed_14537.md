---
name: Unnamed_14537
kind: native
category: PED
status: experimental
confidence: probable
---

# Unnamed_14537

Starts the companion appearance request without a separate variant selector and returns the task handle.

```lua
Unnamed_14537(mode: uint32, key: Hash, enabled: boolean, context: int64, taskToken: integer): int64
```

## Parameters

- `mode` (uint32): Selects the execution mode. The complete enumeration is unresolved.
- `key` (Hash): Lookup key for the selected registry. Its accepted keys are unresolved.
- `enabled` (boolean): True requests the enabled state and false the disabled state. Observed values: 0.
- `context` (int64): 64-bit word. Its role or range is unresolved.
- `taskToken` (integer): Token for the task type in the active script program. Observed values: 3968.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_14537` is a placeholder. An idea? Open an issue.
