---
name: IsPlayerTeleportActive
kind: native
category: PLAYER
status: stable
confidence: strong
---

# IsPlayerTeleportActive

Checks whether a player teleport is in progress.

```lua
IsPlayerTeleportActive(): boolean
```

## Returns

true if a player teleport is in progress, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPlayerTeleportActive())
```

See also: StartPlayerTeleport, UpdatePlayerTeleport, StopPlayerTeleport
