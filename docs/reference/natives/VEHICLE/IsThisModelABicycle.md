---
name: IsThisModelABicycle
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelABicycle

Tests whether a model belongs to the bicycle vehicle class.

```lua
IsThisModelABicycle(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identifier, obtainable from a world entity.

## Returns

True if a model belongs to the bicycle vehicle class.

## Notes

Experimental client call.

See also: IsThisModelAHelicopter, IsThisModelAPlane
