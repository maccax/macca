---
name: ApplyVehiclePartGroupDamageByRule
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ApplyVehiclePartGroupDamageByRule

Evaluates a damage rule for each part in the group.

```lua
ApplyVehiclePartGroupDamageByRule(vehicle: Vehicle, partGroupHash: Hash, damageRule: Hash, additive: boolean, sourceEntity: Entity, detail: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `partGroupHash` (Hash): Hash of the part group.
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
ApplyVehiclePartGroupDamageByRule(GetVehiclePedIsUsing(PlayerPedId()), partGroupHash, damageRule, true, PlayerPedId(), 0)
```
