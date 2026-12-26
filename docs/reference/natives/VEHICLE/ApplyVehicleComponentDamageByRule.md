---
name: ApplyVehicleComponentDamageByRule
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ApplyVehicleComponentDamageByRule

Applies a damage amount computed by a rule to one part.

```lua
ApplyVehicleComponentDamageByRule(vehicle: Vehicle, componentKey: Hash, damageRule: Hash, additive: boolean, sourceEntity: Entity, detail: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.
- `damageRule` (Hash): Hash of the rule that provides the amount.
- `additive` (boolean): True adds the amount. False targets this total.
- `sourceEntity` (Entity): Entity to credit for the damage.
- `detail` (integer): Detail passed with the source. Values are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyVehicleComponentDamageByRule(GetVehiclePedIsUsing(PlayerPedId()), componentKey, damageRule, true, PlayerPedId(), 0)
```
