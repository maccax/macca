---
name: IsEntityOnFire
kind: native
category: FIRE
status: experimental
confidence: verified
---

# IsEntityOnFire

Checks whether an existing world entity is burning.

```lua
IsEntityOnFire(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Existing world entity whose fire state is being inspected or changed.

## Returns

true when the entity is burning.

## Notes

Client only.

See also: StopEntityFire, StartEntityFire, IsEntityBeingDamagedByFire
