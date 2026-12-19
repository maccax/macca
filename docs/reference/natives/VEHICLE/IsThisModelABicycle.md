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
IsThisModelABicycle(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model belongs to the bicycle vehicle class.

## Notes

Experimental client call.

See also: IsThisModelAHelicopter, IsThisModelAPlane
