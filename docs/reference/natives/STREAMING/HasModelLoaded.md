---
name: HasModelLoaded
kind: native
category: STREAMING
status: stable
confidence: verified
---

# HasModelLoaded

Checks whether the specified streaming model is loaded.

```lua
HasModelLoaded(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if the specified streaming model is loaded, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasModelLoaded(0))
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
