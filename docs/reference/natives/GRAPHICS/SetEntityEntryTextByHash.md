---
name: SetEntityEntryTextByHash
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetEntityEntryTextByHash

Replaces an entity entry's text with the label found for a key. An unknown key produces empty text.

```lua
SetEntityEntryTextByHash(entity: Entity, entryIndex: uint32, textHash: Hash): void
```

## Parameters

- `entity` (Entity): Valid world entity.
- `entryIndex` (uint32): Zero-based index in the entity's text list.
- `textHash` (Hash): Hash of a registered text label.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityEntryTextByHash(PlayerPedId(), 0, textHash)
```
