---
name: SetObjectTargettableFocus
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectTargettableFocus

Changes the object’s targeting focus settings.

```lua
SetObjectTargettableFocus(object: Object, targetable: boolean, focusOption: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `targetable` (boolean): True allows targeting. False clears that targetable state.
- `focusOption` (boolean): Secondary focus switch, cleared when targeting is disabled.

## Returns

No return value.

## Notes

Experimental client call.
