---
name: SetPedActivePlayerType
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedActivePlayerType

Sets the ped's active-player classification.

```lua
SetPedActivePlayerType(ped: Ped, playerType: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `playerType` (integer): Active-player type selector.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
