---
name: SetObjectBurnLevel
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetObjectBurnLevel

Changes the burn state of the object's drawable.

```lua
SetObjectBurnLevel(object: Object, burnLevel: number, burnOption: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `burnLevel` (number): Level to apply. Its scale and accepted range are unconfirmed.
- `burnOption` (boolean): Chooses between applying the level and an alternate burn-state path.

## Returns

No return value.

## Notes

Experimental client call.
