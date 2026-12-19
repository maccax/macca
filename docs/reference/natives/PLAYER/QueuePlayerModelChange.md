---
name: QueuePlayerModelChange
kind: native
category: PLAYER
status: experimental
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
- `modelOption` (boolean): Additional model switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Does nothing: the queue holds 16 requests and is never emptied. Use SetPlayerModel.

## Example

```lua
-- use SetPlayerModel instead
SetPlayerModel(PlayerId(), GetHashKey("cs_noah"))
```

See also: SetPlayerModel
