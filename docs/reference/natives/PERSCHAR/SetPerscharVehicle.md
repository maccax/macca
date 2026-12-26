---
name: SetPerscharVehicle
kind: native
category: PERSCHAR
status: stable
confidence: verified
---

# SetPerscharVehicle

Links a vehicle to the persistent character. An empty reference does not remove the link.

```lua
SetPerscharVehicle(perschar: Entity, vehicleLive: Vehicle): void
```

## Parameters

- `perschar` (Entity): Live persistent character handle.
- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- perschar: one of the persistent characters of the game
SetPerscharVehicle(perschar, GetVehiclePedIsUsing(PlayerPedId()))
```
