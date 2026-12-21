---
name: GetVehicleModelRoadOrWaterMask
kind: native
category: PATH
status: stable
confidence: verified
---

# GetVehicleModelRoadOrWaterMask

Returns 1 for a car, quad or two-wheeler, 4 for a boat and 0 for other models.

```lua
GetVehicleModelRoadOrWaterMask(modelId: Model): uint32
```

## Parameters

- `modelId` (Model): Full vehicle model identifier.

## Returns

Returns 1 for a car, quad or two-wheeler, 4 for a boat and 0 for other models.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleModelRoadOrWaterMask('akane'))
```
