---
name: ExtinguishEntityFire
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ExtinguishEntityFire

Puts out the fire on an entity, like StopEntityFire with both options. On a ped, it kills it.

```lua
ExtinguishEntityFire(entity: Entity): void
```

## Parameters

- `entity` (Entity): Valid world entity.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: a ped it puts out dies at once, even fire-proof or invincible, as with StopEntityFire. On a car or an object, what it does was read in the game, not tried on its own.

## Example

```lua
-- client: put out the car I drive
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 and IsEntityOnFire(car) then ExtinguishEntityFire(car) end
```

See also: StopEntityFire, StopFireInRange, IsEntityOnFire
