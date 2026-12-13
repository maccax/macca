---
name: SetPedSphereDefensiveArea
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedSphereDefensiveArea

Assigns a spherical defensive area to the ped.

```lua
SetPedSphereDefensiveArea(ped: Ped, position: vector3, radius: number, areaOptionA: boolean, areaOptionB: boolean, areaOptionC: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `position` (vector3): World coordinates of the point, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `areaOptionA` (boolean): Additional area a switch. The effect of each state is unresolved.
- `areaOptionB` (boolean): Additional area b switch. The effect of each state is unresolved.
- `areaOptionC` (boolean): Additional area c switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: SetPedDefensiveSphereAttachedToEntity, GetPedDefensiveAreaPosition, IsPedDefensiveAreaActive, RemovePedDefensiveArea
