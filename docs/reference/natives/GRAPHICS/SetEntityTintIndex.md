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

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityTintIndex(PlayerPedId(), 0)
```
