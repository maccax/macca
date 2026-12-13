---
name: GetEntityLodDist
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityLodDist

Returns the level-of-detail distance setting from 0 to 65535, or −1 for an unresolved entity.

```lua
GetEntityLodDist(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The level-of-detail distance setting from 0 to 65535, or −1 for an unresolved entity.

## Notes

Client only.

See also: SetEntityLodDist
