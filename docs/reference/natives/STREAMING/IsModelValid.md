---
name: IsModelValid
kind: native
category: STREAMING
status: stable
confidence: verified
---

# IsModelValid

Tests whether a model identifier resolves to a model definition.

> In a script, `IsModelValid(...)` is [the function of Macca](../../functions/IsModelValid.md). This page is the native of the game that has the same name.

```lua
IsModelValid(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model identifier resolves to a model definition, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsModelValid(0))
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, RequestModel, IsModelAVehicle
