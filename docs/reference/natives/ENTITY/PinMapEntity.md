---
name: PinMapEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# PinMapEntity

Returns a map pin for this entity.

```lua
PinMapEntity(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

A map pin for this entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PinMapEntity(PlayerPedId()))
```

See also: UnpinMapEntity, IsMapEntityPinned, GetPinnedMapEntity
