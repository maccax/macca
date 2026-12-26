---
name: ClearPlayerInteractiveFocus
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# ClearPlayerInteractiveFocus

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests clearing the player's interaction focus.

```lua
ClearPlayerInteractiveFocus(playerIndex: uint32): void
```

## Parameters

- `playerIndex` (uint32): Local player index.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- playerIndex: local player index
ClearPlayerInteractiveFocus(playerIndex)
```
