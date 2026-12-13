---
name: WouldEntityBeOccluded
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# WouldEntityBeOccluded

Tests whether a model placed at the given world position would be occluded.

```lua
WouldEntityBeOccluded(modelId: int64, position: vector3): boolean
```

## Parameters

- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `position` (vector3): World position in metres, ordered x, y, z.

## Returns

True if a model placed at the given world position would be occluded.

## Notes

Experimental client call.

See also: IsTrackedEntityVisible, SetEntityShouldFreezeWaitingOnCollision
