---
name: Unnamed_14985
kind: native
category: POPULATION
status: experimental
confidence: guess
---

# Unnamed_14985

Builds an ambient-population request using the same subsystem as avoidance restrictions. The low 13 bits of the last input supply flags.

```lua
Unnamed_14985(volumeId: integer, firstMask: integer, secondMask: integer, recordId: integer, firstFilter: integer, secondFilter: integer, flags: uint32): void
```

## Parameters

- `volumeId` (integer): Identifier of the volume the population request will affect.
- `firstMask` (integer): Mask narrowed to the low 29 bits. The individual bit meanings are unresolved. Observed values (0).
- `secondMask` (integer): Mask narrowed to the low 29 bits. The individual bit meanings are unresolved. Observed values (0).
- `recordId` (integer): Identifier used to select the record. Signed 32-bit input. Its valid application range is unresolved. Observed values (0).
- `firstFilter` (integer): Signed 32-bit input. Its valid application range is unresolved. Observed values (0).
- `secondFilter` (integer): Signed 32-bit input. Its valid application range is unresolved. Observed values (0).
- `flags` (uint32): Request flags in the low 13 bits. The operation also sets its own internal flag. Observed values (0).

## Returns

No return value.

Nobody knows its real name yet: `Unnamed_14985` is a placeholder. An idea? Open an issue.
