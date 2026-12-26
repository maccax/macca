---
name: ApplyVehicleComponentDamage
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ApplyVehicleComponentDamage

Applies a magnitude to a component selected by key on a vehicle. An optional entity identifies the source. The exact damage channel and units are not known yet.

```lua
ApplyVehicleComponentDamage(vehicle: Vehicle, componentKey: Hash, amount: number, firstOption: boolean, secondOption: boolean, sourceEntity: Entity, detail: integer): void
```

## Parameters

- `vehicle` (Vehicle): Current vehicle handle.
- `componentKey` (Hash): Key looked up in the vehicle component table.
- `amount` (number): Single-precision value. Units and limits are not known yet.
- `firstOption` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `secondOption` (boolean): Switch accepting false or true. What it does on its own is not known yet.
- `sourceEntity` (Entity): Source of the operation. A null entity is accepted.
- `detail` (integer): 32-bit integer. Which values are valid is not known yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyVehicleComponentDamage(GetVehiclePedIsUsing(PlayerPedId()), componentKey, 1.0, true, true, PlayerPedId(), 0)
```

See also: SetDisableVehiclePetrolTankFires
