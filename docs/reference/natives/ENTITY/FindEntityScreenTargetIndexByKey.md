---
name: FindEntityScreenTargetIndexByKey
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# FindEntityScreenTargetIndexByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
