---
name: RegisterVehicleEntityAssociation
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# RegisterVehicleEntityAssociation

Registers an association between the vehicle and another entity with a relationship code.

```lua
RegisterVehicleEntityAssociation(vehicle: Vehicle, entity: Entity, associationCode: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle in the world.
- `entity` (Entity): Entity in the world.
- `associationCode` (integer): Association code, 9 and 10 observed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RegisterVehicleEntityAssociation(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId(), 0)
```
