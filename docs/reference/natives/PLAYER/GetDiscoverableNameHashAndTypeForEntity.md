---
name: GetDiscoverableNameHashAndTypeForEntity
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetDiscoverableNameHashAndTypeForEntity

Looks up an entity's discoverable name and writes its type to an output argument.

```lua
GetDiscoverableNameHashAndTypeForEntity(entity: Entity): (Hash, integer)
```

## Parameters

- `entity` (Entity): World entity used as the target or attachment reference.

## Returns

- `nameHash` (Hash): Discovered name hash, or 0 on failure. The separate output receives its category.
- `nameType` (integer): Name type, 4 as a fallback.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local nameHash, nameType = GetDiscoverableNameHashAndTypeForEntity(PlayerPedId())
print(nameHash, nameType)
```
