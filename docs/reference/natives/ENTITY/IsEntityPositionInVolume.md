---
name: IsEntityPositionInVolume
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityPositionInVolume

Tests whether the entity position lies in a volume, optionally filtering characters by transport state.

```lua
IsEntityPositionInVolume(entity: Entity, volumeId: integer, transportMode: integer): boolean
```

## Parameters

- `entity` (Entity): Live entity handle.
- `volumeId` (integer): Existing volume ID.
- `transportMode` (integer): For a character, 0 accepts either state, 1 requires no transport and 2 requires transport.

## Returns

Tests whether the entity position lies in a volume, optionally filtering characters by transport state.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsEntityPositionInVolume(entity, volumeId, transportMode)
```
