---
name: GetTrainCarriage
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetTrainCarriage

Returns the requested carriage of the train.

```lua
GetTrainCarriage(vehicle: Vehicle, carriageIndex: integer): Vehicle
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `carriageIndex` (integer): Index of the car within the train or configuration. Observed values include 1.

## Returns

The requested carriage of the train.

## Notes

Client only.
