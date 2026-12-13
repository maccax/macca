---
name: IsBlipAttachedToAnyEntity
kind: native
category: MAP
status: experimental
confidence: strong
---

# IsBlipAttachedToAnyEntity

Reports whether the marker is attached to a world entity.

```lua
IsBlipAttachedToAnyEntity(blip: integer): boolean
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.

## Returns

True if the marker is attached to a world entity, otherwise false.

## Notes

Client only.
