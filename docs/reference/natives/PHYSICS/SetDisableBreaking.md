---
name: SetDisableBreaking
kind: native
category: PHYSICS
status: experimental
confidence: strong
---

# SetDisableBreaking

Disables or restores breaking on a destructible object.

```lua
SetDisableBreaking(object: Object, disabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction. Observed values (1).

## Returns

No return value.

## Notes

Client only.

See also: SetDisableFragDamage
