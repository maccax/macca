---
name: SetPedDefensiveAreaDirection
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedDefensiveAreaDirection

Sets a direction for the ped's defensive area.

```lua
SetPedDefensiveAreaDirection(ped: Ped, direction: vector3, areaOption: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `direction` (vector3): Direction of the defensive area in three dimensions.
- `areaOption` (boolean): Additional area switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
