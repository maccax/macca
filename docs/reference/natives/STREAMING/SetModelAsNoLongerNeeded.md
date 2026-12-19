---
name: SetModelAsNoLongerNeeded
kind: native
category: STREAMING
status: stable
confidence: verified
---

# SetModelAsNoLongerNeeded

Releases the calling script's claim on a streaming model. Other users can keep it resident.

```lua
SetModelAsNoLongerNeeded(modelId: Model): void
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetModelAsNoLongerNeeded(0)
```

See also: GetModelDimensions, RequestModel, IsModelAVehicle, IsModelValid
