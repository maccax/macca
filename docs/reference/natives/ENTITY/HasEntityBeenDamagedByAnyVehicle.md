---
name: HasEntityBeenDamagedByAnyVehicle
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HasEntityBeenDamagedByAnyVehicle

Tests whether the entity's damage history includes a vehicle.

```lua
HasEntityBeenDamagedByAnyVehicle(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the entity's damage history includes a vehicle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasEntityBeenDamagedByAnyVehicle(PlayerPedId()))
```
