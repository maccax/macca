---
name: SetTaskVehicleChaseIdealPursuitDistance
kind: native
category: TASK
status: experimental
confidence: strong
---

# SetTaskVehicleChaseIdealPursuitDistance

Changes the driver’s desired pursuit distance.

```lua
SetTaskVehicleChaseIdealPursuitDistance(ped: Ped, distance: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `distance` (number): Distance requested by the operation, in world distance units. Observed values include 25.

## Returns

No return value.

## Notes

Client only.
