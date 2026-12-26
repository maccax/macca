---
name: IsThisModelAHelicopter
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# IsThisModelAHelicopter

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests whether a model belongs to the helicopter vehicle class.

```lua
IsThisModelAHelicopter(modelId: Model): boolean
```

## Parameters

- `modelId` (Model): Model name, or its hash (GetHashKey).

## Returns

True if a model belongs to the helicopter vehicle class.

## Notes

Experimental client call.

See also: IsThisModelAPlane, IsThisModelABicycle
