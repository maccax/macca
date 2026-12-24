---
name: GetDiscoverableNameHashAndTypeForEntity
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetDiscoverableNameHashAndTypeForEntity

Returns the name the player can discover for an entity, and its type.

```lua
GetDiscoverableNameHashAndTypeForEntity(entity: Entity): (Hash, integer)
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

- `nameHash` (Hash): The name, or 0.
- `nameType` (integer): Its type; 4 when there is none.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local nameHash, nameType = GetDiscoverableNameHashAndTypeForEntity(PlayerPedId())
print(nameHash, nameType)
```
