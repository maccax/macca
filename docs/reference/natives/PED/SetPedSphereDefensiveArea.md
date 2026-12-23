---
name: SetPedSphereDefensiveArea
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedSphereDefensiveArea

Assigns a spherical defensive area to the ped.

```lua
SetPedSphereDefensiveArea(ped: Ped, position: vector3, radius: number, areaOptionA: boolean = false, areaOptionB: boolean = false, areaOptionC: boolean = false): void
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedSphereDefensiveArea(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, true, true, true)
```

See also: SetPedDefensiveSphereAttachedToEntity, GetPedDefensiveAreaPosition, IsPedDefensiveAreaActive, RemovePedDefensiveArea
