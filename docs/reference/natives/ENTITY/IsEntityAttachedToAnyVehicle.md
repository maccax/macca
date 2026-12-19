---
name: IsEntityAttachedToAnyVehicle
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityAttachedToAnyVehicle

Tests whether the attachment parent is a vehicle.

```lua
IsEntityAttachedToAnyVehicle(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

True if the attachment parent is a vehicle.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityAttachedToAnyVehicle(PlayerPedId()))
```
