---
name: GetObjectFragmentDamageHealth
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# GetObjectFragmentDamageHealth

Returns the fragment damage-health reading for the object.

```lua
GetObjectFragmentDamageHealth(object: Object, healthOptionA: boolean, healthOptionB: boolean): number
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `healthOptionA` (boolean): True divides a current whole-object measurement by its reference value. False calculates a fraction across fragment entries.
- `healthOptionB` (boolean): Selects which entries contribute to the per-fragment fraction when healthOptionA is false. The exact category is unconfirmed.

## Returns

The fragment damage-health reading for the object.

## Notes

Experimental client call. An unresolved object yields 1.0.
