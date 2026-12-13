---
name: SetPedIsIgnoredByAutoOpenDoors
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedIsIgnoredByAutoOpenDoors

Controls whether automatic doors ignore the ped.

```lua
SetPedIsIgnoredByAutoOpenDoors(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
