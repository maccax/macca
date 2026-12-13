---
name: IsThisModelAPlane
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelAPlane

Tests whether a model belongs to the plane vehicle class.

```lua
IsThisModelAPlane(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identifier, obtainable from a world entity.

## Returns

True if a model belongs to the plane vehicle class.

## Notes

Experimental client call.

See also: IsThisModelAHelicopter, IsThisModelABicycle
