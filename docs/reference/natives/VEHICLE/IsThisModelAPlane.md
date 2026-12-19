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
IsThisModelAPlane(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model belongs to the plane vehicle class.

## Notes

Experimental client call.

See also: IsThisModelAHelicopter, IsThisModelABicycle
