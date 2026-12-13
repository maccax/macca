---
name: Unnamed_14261
kind: native
category: PED
status: experimental
confidence: strong
---

# Unnamed_14261

Tests whether the selected ped event has a nonzero timestamp younger than the supplied window. The comparison is strict.

```lua
Unnamed_14261(ped: Ped, selector: integer, windowMs: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped receiving the operation.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved. Observed values (88, 90, 97, 1, 3, 45).
- `windowMs` (uint32): Maximum age in milliseconds, excluded. A window of zero can never match. Observed values (20000, 5000, 45000).

## Returns

Boolean result of the test.

Nobody knows its real name yet: `Unnamed_14261` is a placeholder. An idea? Open an issue.
