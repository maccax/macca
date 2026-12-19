---
name: GetKeyForEntityInRoom
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# GetKeyForEntityInRoom

Returns a key identifying the entity's interior room, or zero when unavailable.

```lua
GetKeyForEntityInRoom(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

The numeric room key associated with this entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetKeyForEntityInRoom(PlayerPedId()))
```
