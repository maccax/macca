---
name: IsEntityBeingDamagedByFire
kind: native
category: FIRE
status: experimental
confidence: strong
---

# IsEntityBeingDamagedByFire

Checks whether an entity is registered as taking fire damage.

```lua
IsEntityBeingDamagedByFire(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.

## Returns

true when the entity has a matching fire-damage entry.

## Notes

Client only.

See also: IsEntityOnFire, StopEntityFire, StartEntityFire
