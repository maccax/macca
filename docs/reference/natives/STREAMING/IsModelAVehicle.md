---
name: IsModelAVehicle
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelAVehicle

Checks whether a model identifier describes a vehicle.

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
