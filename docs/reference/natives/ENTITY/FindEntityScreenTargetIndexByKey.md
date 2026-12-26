---
name: FindEntityScreenTargetIndexByKey
kind: native
category: ENTITY
status: stable
confidence: strong
---

# FindEntityScreenTargetIndexByKey

Computes an entity's display target index from a screen key. Returns -1 if no match is found.

```lua
FindEntityScreenTargetIndexByKey(entity: Entity, screenKey: uint32): integer
```

## Parameters

- `entity` (Entity): Live world entity.
- `screenKey` (uint32): Screen key to look up in the active definition.

## Returns

The entity's display target index for the screen key, or -1 if none matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(FindEntityScreenTargetIndexByKey(PlayerPedId(), 0))
```
