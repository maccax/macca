---
name: HasPedRecentlyPerceivedEntity
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedRecentlyPerceivedEntity

Checks whether the ped has a recent perception record for the entity.

```lua
HasPedRecentlyPerceivedEntity(ped: Ped, entity: Entity): boolean
```

## Parameters

- `ped` (Ped): Ped in the world.
- `entity` (Entity): Entity in the world.

## Returns

Checks whether the ped has a recent perception record for the entity.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local me = PlayerPedId()
local other = CreatePed(4, 's_m_x_di_privatesecurity_00', GetEntityCoords(me) + vector3(2.0, 0.0, 0.0), 0.0)
Wait(1000)
print(HasPedRecentlyPerceivedEntity(other, me))
```
