---
name: IsModelInCdimage
kind: native
category: STREAMING
status: stable
confidence: strong
---

# IsModelInCdimage

Checks whether the model is registered in the game's streaming data.

```lua
IsModelInCdimage(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if the model is registered in the game's streaming data, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelInCdimage(0))
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
