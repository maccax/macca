---
name: GetPlayerTargetDescriptor
kind: native
category: PLAYER
status: experimental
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

Client only. Read in the game, not tried yet.

## Example

```lua
-- playerIndex: local player index
print(GetPlayerTargetDescriptor(playerIndex))
```
