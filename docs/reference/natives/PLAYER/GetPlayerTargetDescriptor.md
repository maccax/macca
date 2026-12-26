---
name: GetPlayerTargetDescriptor
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetPlayerTargetDescriptor

Copies the player's target data when available.

```lua
GetPlayerTargetDescriptor(playerIndex: uint32): (boolean, bytes[64])
```

## Parameters

- `playerIndex` (uint32): Local player index.

## Returns

- `result` (boolean): Copies the player's target data when available.
- `targetOut` (bytes[64]): Receives the target descriptor only on success.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, targetOut = GetPlayerTargetDescriptor(0)
print(result, targetOut)
```
