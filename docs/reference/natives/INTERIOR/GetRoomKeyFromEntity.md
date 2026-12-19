---
name: GetRoomKeyFromEntity
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# GetRoomKeyFromEntity

Returns the room name key associated with the entity.

```lua
GetRoomKeyFromEntity(entity: Entity): Hash
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

The numeric room key associated with this entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRoomKeyFromEntity(PlayerPedId()))
```

See also: GetInteriorFromEntity, IsValidInterior, GetInteriorAtCoords, IsInteriorEntitySetActive
