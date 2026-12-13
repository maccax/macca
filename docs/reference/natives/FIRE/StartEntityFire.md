---
name: StartEntityFire
kind: native
category: FIRE
status: experimental
confidence: probable
---

# StartEntityFire

Starts a fire attached to a world entity.

```lua
StartEntityFire(entity: Entity, fireScale: number, entityFireOption: integer, fireFlags: uint32): void
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.
- `fireScale` (number): Fire setting stored as a single-precision number. The physical meaning, units and normal range are unconfirmed.
- `entityFireOption` (integer): Entity fire parameter forwarded with the target. Zero is observed. Other values and units are unconfirmed.
- `fireFlags` (uint32): Fire behaviour mask. Zero sets no optional bits. The individual gameplay effects are unconfirmed.

## Returns

No return value.

## Notes

Experimental client call. The largest finite single-precision value occurs with both integer options zero. Its meaning as a sentinel is unconfirmed.

See also: IsEntityOnFire, StopEntityFire, IsEntityBeingDamagedByFire
