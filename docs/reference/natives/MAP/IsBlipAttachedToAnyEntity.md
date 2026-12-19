---
name: IsBlipAttachedToAnyEntity
kind: native
category: MAP
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsBlipAttachedToAnyEntity(0))
```
