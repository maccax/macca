---
name: SetObjectAllowLowLodBuoyancy
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectAllowLowLodBuoyancy

Controls whether the object may use low-detail buoyancy.

```lua
SetObjectAllowLowLodBuoyancy(object: Object, enabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Experimental client call.
