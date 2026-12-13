---
name: IsEntityConsumedByFire
kind: native
category: FIRE
status: experimental
confidence: strong
---

# IsEntityConsumedByFire

Checks whether the fire system marks an entity as consumed.

```lua
IsEntityConsumedByFire(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.

## Returns

true when the entity's fire entry has a consumed-state flag.

## Notes

Client only.

See also: IsEntityOnFire, StopEntityFire, StartEntityFire
