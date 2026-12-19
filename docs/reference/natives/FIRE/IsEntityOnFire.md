---
name: IsEntityOnFire
kind: native
category: FIRE
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityOnFire(PlayerPedId()))
```

See also: StopEntityFire, StartEntityFire, IsEntityBeingDamagedByFire
