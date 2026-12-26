---
name: UpdatePlayerTeleport
kind: native
category: PLAYER
status: stable
confidence: verified
---

# UpdatePlayerTeleport

Updates an ongoing player teleport and returns its Boolean status.

```lua
UpdatePlayerTeleport(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

Teleport update status. The exact transition indicated by true is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(UpdatePlayerTeleport(0))
```

See also: StartPlayerTeleport, IsPlayerTeleportActive, StopPlayerTeleport
