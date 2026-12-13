---
name: SetPedDefensiveAreaVolume
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedDefensiveAreaVolume

Assigns a defensive volume to the ped.

```lua
SetPedDefensiveAreaVolume(ped: Ped, volumeId: integer, areaOptionA: boolean, areaOptionB: boolean, areaOptionC: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `volumeId` (integer): Handle of an existing spatial volume.
- `areaOptionA` (boolean): Additional area a switch. The effect of each state is unresolved.
- `areaOptionB` (boolean): Additional area b switch. The effect of each state is unresolved.
- `areaOptionC` (boolean): Additional area c switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
