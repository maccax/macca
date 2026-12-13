---
name: SetObjectBreakScale
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectBreakScale

Sets the object’s breakage scale factor.

```lua
SetObjectBreakScale(object: Object, breakScale: number): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `breakScale` (number): Multiplier on the object’s breakage response. A model-dependent range is possible.

## Returns

No return value.

## Notes

Experimental client call.
