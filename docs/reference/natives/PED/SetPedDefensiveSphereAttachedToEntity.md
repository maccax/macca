---
name: SetPedDefensiveSphereAttachedToEntity
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedDefensiveSphereAttachedToEntity

Attaches the ped's spherical defensive area to an entity.

```lua
SetPedDefensiveSphereAttachedToEntity(ped: Ped, entity: Entity, offset: vector3, radius: number, areaOptionA: boolean = false, areaOptionB: boolean = false): void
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 'guard' defends five metres around this car
local function protect(guard, car)
    SetPedDefensiveSphereAttachedToEntity(guard, car, vector3(0.0, 0.0, 0.0), 5.0)
end
```

See also: SetPedSphereDefensiveArea, GetPedDefensiveAreaPosition, IsPedDefensiveAreaActive, RemovePedDefensiveArea
