---
name: SetPlayerModel
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetPlayerModel

Requests a player model change using a model identifier.

```lua
SetPlayerModel(player: uint32, modelId: Model, modelOption: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `modelId` (Model): Model name, or its hash (GetHashKey).
- `modelOption` (boolean): Additional model switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: GetPlayerIndex
