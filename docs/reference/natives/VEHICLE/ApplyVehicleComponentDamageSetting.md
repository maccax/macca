---
name: ApplyVehicleComponentDamageSetting
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# ApplyVehicleComponentDamageSetting

Tries to apply a damage setting to one part. True means the setting was found, even if the part did not change.

```lua
ApplyVehicleComponentDamageSetting(vehicle: Vehicle, componentKey: Hash, settingKey: Hash): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.
- `settingKey` (Hash): Key of a registered damage setting.

## Returns

True if the damage setting was found, even if the part remained unchanged.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ApplyVehicleComponentDamageSetting(GetVehiclePedIsUsing(PlayerPedId()), componentKey, settingKey))
```
