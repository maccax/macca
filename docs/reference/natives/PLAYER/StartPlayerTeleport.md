---
name: StartPlayerTeleport
kind: native
category: PLAYER
status: experimental
confidence: guess
---

# StartPlayerTeleport

Starts a player teleport to the destination and heading.

```lua
StartPlayerTeleport(player: uint32, position: vector3, heading: number, teleportOptionA: boolean, teleportOptionB: boolean, teleportOptionC: boolean, teleportOptionD: boolean, teleportOptionE: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `position` (vector3): World coordinates of the point, in world distance units.
- `heading` (number): Destination heading in radians, normalised over one full turn (2π).
- `teleportOptionA` (boolean): Additional teleport a switch. The effect of each state is unresolved.
- `teleportOptionB` (boolean): Additional teleport b switch. The effect of each state is unresolved.
- `teleportOptionC` (boolean): Additional teleport c switch. The effect of each state is unresolved.
- `teleportOptionD` (boolean): Additional teleport d switch. The effect of each state is unresolved.
- `teleportOptionE` (boolean): Additional teleport e switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: IsPlayerTeleportActive, UpdatePlayerTeleport, StopPlayerTeleport
