---
name: IsModelAVehicle
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelAVehicle

Checks whether a model identifier describes a vehicle.

> In a script, `IsModelAVehicle(...)` is [the function of Macca](../../functions/IsModelAVehicle.md). This page is the native of the game that has the same name.

```lua
IsModelAVehicle(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model identifier describes a vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelAVehicle(0))
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelValid
