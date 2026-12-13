---
name: Unnamed_13775
kind: native
category: PED
status: experimental
confidence: probable
---

# Unnamed_13775

Starts an asynchronous appearance request from a key and a variant and returns the task handle.

```lua
Unnamed_13775(mode: uint32, key: Hash, variant: integer, enabled: boolean, context: int64, taskToken: integer): int64
```

## Parameters

- `mode` (uint32): Selects the execution mode. The complete enumeration is unresolved.
- `key` (Hash): Lookup key for the selected registry. Its accepted keys are unresolved.
- `variant` (integer): 32-bit integer. The valid domain is unresolved.
- `enabled` (boolean): True requests the enabled state and false the disabled state. Observed values: 0.
- `context` (int64): 64-bit word. Its role or range is unresolved.
- `taskToken` (integer): Token for the task type in the active script program. Observed values: 3968.

## Returns

A value of type int64.

## Notes

Requires an active game script with the matching task token and task completion handling.

Nobody knows its real name yet: `Unnamed_13775` is a placeholder. An idea? Open an issue.
