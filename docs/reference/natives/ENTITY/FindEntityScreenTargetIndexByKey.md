---
name: FindEntityScreenTargetIndexByKey
kind: native
category: ENTITY
status: experimental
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

Computes an entity's display target index from a screen key. Returns -1 if no match is found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- screenKey: screen key to look up in the active definition
print(FindEntityScreenTargetIndexByKey(PlayerPedId(), screenKey))
```
