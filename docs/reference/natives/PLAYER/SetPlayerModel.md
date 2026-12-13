---
name: SetPlayerModel
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetPlayerModel

Requests a player model change using a model identifier.

```lua
SetPlayerModel(player: uint32, modelId: int64, modelOption: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `modelId` (int64): 64-bit model identifier, as returned by GetEntityModel for a matching world entity.
- `modelOption` (boolean): Additional model switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: GetPlayerIndex
