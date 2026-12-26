---
name: StopEntityFire
kind: native
category: FIRE
status: stable
confidence: strong
---

# StopEntityFire

Puts out the fire on an entity. On a ped, it kills it.

```lua
StopEntityFire(entity: Entity, extinguishOption: boolean = false, otherEntityOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.
- `extinguishOption` (boolean): Changes the flags applied when extinguishing the entity. false is observed. The visible effect of true is not confirmed yet.
- `otherEntityOption` (boolean): Secondary extinguishing mode for non-character entities. Both values occur. Characters use their own extinguishing path.

## Returns

No return value.

## Notes

Client only. Seen in game on 25/12/2026: putting out a ped kills it. All its health goes at once, about fifty milliseconds after the call, whatever the two options, even when it is fire-proof or invincible. ExtinguishEntityFire and StopFireInRange do the same. To keep a ped alive, keep it from catching fire: SetEntityProofs(ped, 2, false). On a car or an object, what it does was read in the game, not tried on its own. The game itself gives false/true or false/false.

## Example

```lua
-- client: put out the car I drive
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 and IsEntityOnFire(car) then StopEntityFire(car, false, false) end
```

See also: IsEntityOnFire, StartEntityFire, IsEntityBeingDamagedByFire, SetEntityProofs
