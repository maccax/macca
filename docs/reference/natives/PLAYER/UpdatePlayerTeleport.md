---
name: UpdatePlayerTeleport
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# UpdatePlayerTeleport

Updates an ongoing player teleport and returns its Boolean status.

```lua
UpdatePlayerTeleport(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

Teleport update status. The exact transition indicated by true remains unconfirmed.

## Notes

Experimental.

See also: StartPlayerTeleport, IsPlayerTeleportActive, StopPlayerTeleport
