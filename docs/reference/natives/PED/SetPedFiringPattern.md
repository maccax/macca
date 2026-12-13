---
name: SetPedFiringPattern
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedFiringPattern

Assigns a firing pattern to the ped.

```lua
SetPedFiringPattern(ped: Ped, patternHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `patternHash` (Hash): Identifier of a firing-pattern definition. Observed values include 0xAB33510C.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
