---
name: SetObjectForceVehiclesToAvoid
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# SetObjectForceVehiclesToAvoid

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Changes whether vehicles should avoid this object.

```lua
SetObjectForceVehiclesToAvoid(object: Object, enabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Experimental client call.
