---
name: Unnamed_13902
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# Unnamed_13902

Applies a magnitude to a component selected by key on a vehicle. An optional entity identifies the source. The exact damage channel and units are unresolved.

```lua
Unnamed_13902(vehicle: Vehicle, componentKey: Hash, amount: number, firstOption: boolean, secondOption: boolean, sourceEntity: Entity, detail: integer): void
```

## Parameters

- `vehicle` (Vehicle): Current vehicle handle.
- `componentKey` (Hash): Key looked up in the vehicle component table.
- `amount` (number): Single-precision value. Units and limits are unresolved. Observed values: 2500, 1.0.
- `firstOption` (boolean): Switch accepting false or true. Its individual effect is unresolved. Observed values: 1.
- `secondOption` (boolean): Switch accepting false or true. Its individual effect is unresolved. Observed values: 0.
- `sourceEntity` (Entity): Source of the operation. A null entity is accepted.
- `detail` (integer): 32-bit integer. The valid domain is unresolved. Observed values: 0.

## Returns

No return value.

See also: SetDisableVehiclePetrolTankFires

Nobody knows its real name yet: `Unnamed_13902` is a placeholder. An idea? Open an issue.
