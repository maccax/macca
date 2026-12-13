---
name: SetTrainCruiseSpeed
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# SetTrainCruiseSpeed

Sets the train's requested cruise speed.

```lua
SetTrainCruiseSpeed(vehicle: Vehicle, speed: number): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `speed` (number): Requested movement or cruise speed. The conversion to physical speed is unconfirmed for this command.

## Returns

No return value.

## Notes

Client only.
