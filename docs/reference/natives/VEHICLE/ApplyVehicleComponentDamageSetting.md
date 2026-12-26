---
name: ApplyVehicleComponentDamageSetting
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# ApplyVehicleComponentDamageSetting

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tries to apply a damage setting to one part. True means the setting was found, even if the part did not change.

```lua
ApplyVehicleComponentDamageSetting(vehicle: Vehicle, componentKey: Hash, settingKey: Hash): boolean
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `componentKey` (Hash): Key of a component fitted to this model.
- `settingKey` (Hash): Key of a registered damage setting.

## Returns

Tries to apply a damage setting to one part. True means the setting was found, even if the part did not change.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyVehicleComponentDamageSetting(vehicle, componentKey, settingKey)
```
