---
name: IsAnySelectedPlayerInteractionActive
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# IsAnySelectedPlayerInteractionActive

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether any of six selected interactions is registered. An empty mask returns false.

```lua
IsAnySelectedPlayerInteractionActive(actionMask: uint32): boolean
```

## Parameters

- `actionMask` (uint32): Combine 1, 2, 4, 8, 16 and 32. Action names unknown.

## Returns

Checks whether any of six selected interactions is registered. An empty mask returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsAnySelectedPlayerInteractionActive(actionMask)
```
