---
name: SetObjectInteractionPreset
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectInteractionPreset

Selects an interaction preset for the object.

```lua
SetObjectInteractionPreset(object: Object, presetId: integer): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `presetId` (integer): Interaction preset selector for this object. The preset list depends on the object. Observed values (0).

## Returns

No return value.

## Notes

Experimental client call.
