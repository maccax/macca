---
name: WasPedKilledByTakedown
kind: native
category: PED
status: experimental
confidence: strong
---

# WasPedKilledByTakedown

Checks whether a takedown killed the ped.

```lua
WasPedKilledByTakedown(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if a takedown killed the ped, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
