---
name: IsThisModelABike
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelABike

Returns true for motorcycle and bicycle models. An unknown model or a different vehicle class gives false.

```lua
IsThisModelABike(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): Identifier accepted by the model registry.

## Returns

Boolean. Returns true for motorcycle and bicycle models.

## Notes

Experimental client call.
