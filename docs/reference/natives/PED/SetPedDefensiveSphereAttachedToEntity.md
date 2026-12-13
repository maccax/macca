---
name: SetPedDefensiveSphereAttachedToEntity
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedDefensiveSphereAttachedToEntity

Attaches the ped’s spherical defensive area to an entity.

```lua
SetPedDefensiveSphereAttachedToEntity(ped: Ped, entity: Entity, offset: vector3, radius: number, areaOptionA: boolean, areaOptionB: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `entity` (Entity): World entity used as the target or attachment reference.
- `offset` (vector3): Translation in the local frame, in world distance units.
- `radius` (number): Radius measured from the supplied centre, in world distance units.
- `areaOptionA` (boolean): Additional area a switch. The effect of each state is unresolved.
- `areaOptionB` (boolean): Additional area b switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: SetPedSphereDefensiveArea, GetPedDefensiveAreaPosition, IsPedDefensiveAreaActive, RemovePedDefensiveArea
