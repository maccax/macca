---
name: SetObjectTargettable
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# SetObjectTargettable

Controls whether the object can be targeted.

```lua
SetObjectTargettable(object: Object, targetable: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `targetable` (boolean): True allows targeting. False clears that targetable state. Observed values (1).

## Returns

No return value.

## Notes

Client only.
