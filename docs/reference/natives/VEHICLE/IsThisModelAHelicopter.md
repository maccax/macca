---
name: IsThisModelAHelicopter
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelAHelicopter

Tests whether a model belongs to the helicopter vehicle class.

```lua
IsThisModelAHelicopter(modelId: int64): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identifier, obtainable from a world entity.

## Returns

True if a model belongs to the helicopter vehicle class.

## Notes

Experimental client call.

See also: IsThisModelAPlane, IsThisModelABicycle
