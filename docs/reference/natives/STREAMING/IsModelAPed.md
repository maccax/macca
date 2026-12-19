---
name: IsModelAPed
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelAPed

Tests whether the model represents a ped.

```lua
IsModelAPed(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if the model represents a ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelAPed(0))
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
