---
name: QueuePlayerModelChange
kind: native
category: PLAYER
status: stable
confidence: verified
---

# QueuePlayerModelChange

Stores a request to change the player model, which nothing reads in this version of the game.

```lua
QueuePlayerModelChange(player: uint32, modelId: Model, modelOption: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `modelOption` (boolean): Additional model switch. What each state does is not known yet.

## Returns

No return value.

## Notes

Client only. Does nothing: the queue holds 16 requests and is never emptied. Use SetPlayerModel. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
QueuePlayerModelChange(0, 'akane', true)
```

See also: SetPlayerModel
