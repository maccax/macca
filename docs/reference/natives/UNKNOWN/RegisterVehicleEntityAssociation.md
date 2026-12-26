---
name: RegisterVehicleEntityAssociation
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# RegisterVehicleEntityAssociation

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- associationCode: association code, 9 and 10 observed
RegisterVehicleEntityAssociation(GetVehiclePedIsUsing(PlayerPedId()), PlayerPedId(), associationCode)
```
