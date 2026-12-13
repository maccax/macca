---
name: SetObjectKickable
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectKickable

Controls whether the object can be kicked.

```lua
SetObjectKickable(object: Object, enabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `enabled` (boolean): True enables the behaviour described here. False clears it.

## Returns

No return value.

## Notes

Experimental client call.
