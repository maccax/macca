---
name: IsModelAnObject
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelAnObject

Checks whether the model represents a world object.

```lua
IsModelAnObject(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if the model represents a world object, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelAnObject(0))
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
