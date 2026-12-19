---
name: IsEntityConsumedByFire
kind: native
category: FIRE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityConsumedByFire(PlayerPedId()))
```

See also: IsEntityOnFire, StopEntityFire, StartEntityFire
