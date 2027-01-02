---
name: SetEntityTintIndex
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetEntityTintIndex

Applies a tint index when both the tint and the required entity component exist.

```lua
SetEntityTintIndex(entity: Entity, tintIndex: integer): void
```

## Parameters

- `entity` (Entity): Valid world entity.
- `tintIndex` (integer): Existing tint index in the catalog.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; on the 30 objects tried on 2 January 2027 it changed nothing. For an object, use SetObjectTintIndex.

## Example

```lua
SetEntityTintIndex(PlayerPedId(), 0)
```
