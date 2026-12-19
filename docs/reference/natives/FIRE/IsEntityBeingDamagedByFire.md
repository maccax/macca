---
name: IsEntityBeingDamagedByFire
kind: native
category: FIRE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityBeingDamagedByFire(PlayerPedId()))
```

See also: IsEntityOnFire, StopEntityFire, StartEntityFire
