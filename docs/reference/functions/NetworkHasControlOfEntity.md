---
name: NetworkHasControlOfEntity
kind: function
category: NETWORK
status: stable
confidence: verified
---

# NetworkHasControlOfEntity

Tells whether this player simulates an entity. A shared entity lives in one game only, the others see a copy: orders, health and position are given there.

```lua
NetworkHasControlOfEntity(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): A ped, a vehicle or an object.

## Returns

true when this game simulates it: your orders are followed.

## Notes

Client only. True for an entity that exists only in this game. When the player who simulates a shared entity leaves or walks away, the nearest player takes over: check it again before each order.

## Example

```lua
-- Each player drives the enemies they simulate.
for _, ped in ipairs(GetGamePool('CPed')) do
    if GetEntityScript(ped) == GetCurrentResourceName() and NetworkHasControlOfEntity(ped) then
        TaskCombatPed(ped, PlayerPedId())
    end
end
```

See also: NetworkRequestControlOfEntity, NetworkGetEntityOwner
