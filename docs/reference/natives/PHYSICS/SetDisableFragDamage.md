---
name: SetDisableFragDamage
kind: native
category: PHYSICS
status: experimental
confidence: strong
---

# SetDisableFragDamage

Disables or restores damage to an object's destructible fragments.

```lua
SetDisableFragDamage(object: Object, disabled: boolean): void
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `disabled` (boolean): True suppresses the behaviour. False lifts the restriction. Observed values (1).

## Returns

No return value.

## Notes

Client only.

See also: SetDisableBreaking
