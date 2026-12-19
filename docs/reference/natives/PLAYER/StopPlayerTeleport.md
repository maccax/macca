---
name: StopPlayerTeleport
kind: native
category: PLAYER
status: stable
confidence: strong
---

# StopPlayerTeleport

Stops the current player teleport.

```lua
StopPlayerTeleport(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopPlayerTeleport()
```

See also: StartPlayerTeleport, IsPlayerTeleportActive, UpdatePlayerTeleport
