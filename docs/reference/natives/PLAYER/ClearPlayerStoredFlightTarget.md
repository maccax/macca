---
name: ClearPlayerStoredFlightTarget
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# ClearPlayerStoredFlightTarget

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the pending vehicle target for the player's flight task.

```lua
ClearPlayerStoredFlightTarget(player: uint32): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearPlayerStoredFlightTarget(PlayerId())
```
