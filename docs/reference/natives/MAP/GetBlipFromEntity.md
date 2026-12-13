---
name: GetBlipFromEntity
kind: native
category: MAP
status: experimental
confidence: strong
---

# GetBlipFromEntity

Looks up the map marker attached to an entity for a specified group. Zero means none was found.

```lua
GetBlipFromEntity(entity: Entity, groupHash: Hash): integer
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.
- `groupHash` (Hash): Group key used to label or look up an entity’s attached marker. Observed examples include 0xEA2BE367.

## Returns

Marker handle for this entity and group. Zero means no marker was resolved.

## Notes

Client only.
