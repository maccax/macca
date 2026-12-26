---
name: RegisterVehicleControlSettings
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# RegisterVehicleControlSettings

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Registers a set of driving settings by key.

```lua
RegisterVehicleControlSettings(vehicle: Vehicle, settings: bytes[56]): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `settings` (bytes[56]): 56-byte block with a nonzero key in the first word.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RegisterVehicleControlSettings(vehicle, settings)
```
