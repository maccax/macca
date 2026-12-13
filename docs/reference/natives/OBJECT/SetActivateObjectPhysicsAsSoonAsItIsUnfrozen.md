---
name: SetActivateObjectPhysicsAsSoonAsItIsUnfrozen
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# SetActivateObjectPhysicsAsSoonAsItIsUnfrozen

Controls whether physics activates as soon as the object is unfrozen.

```lua
SetActivateObjectPhysicsAsSoonAsItIsUnfrozen(object: Object, enabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Client only.
