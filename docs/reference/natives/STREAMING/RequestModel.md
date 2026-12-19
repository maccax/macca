---
name: RequestModel
kind: native
category: STREAMING
status: stable
confidence: verified
---

# RequestModel

Requests a model for asynchronous streaming. Poll its loading state before using it.

```lua
RequestModel(modelId: Model): void
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestModel(0)
```

See also: GetModelDimensions, SetModelAsNoLongerNeeded, IsModelAVehicle, IsModelValid
