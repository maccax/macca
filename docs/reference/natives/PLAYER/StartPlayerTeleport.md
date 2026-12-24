---
name: StartPlayerTeleport
kind: native
category: PLAYER
status: stable
confidence: probable
---

# StartPlayerTeleport

Starts a player teleport to the destination and heading.

```lua
StartPlayerTeleport(player: uint32, position: vector3, heading: number, teleportOptionA: boolean = false, teleportOptionB: boolean = false, teleportOptionC: boolean = false, teleportOptionD: boolean = false, teleportOptionE: boolean = false): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `position` (vector3): World coordinates of the point, in world distance units.
- `heading` (number): Destination heading in degrees, normalised over one full turn (360).
- `teleportOptionA` (boolean): Additional teleport a switch. The effect of each state is unresolved.
- `teleportOptionB` (boolean): Additional teleport b switch. The effect of each state is unresolved.
- `teleportOptionC` (boolean): Additional teleport c switch. The effect of each state is unresolved.
- `teleportOptionD` (boolean): Additional teleport d switch. The effect of each state is unresolved.
- `teleportOptionE` (boolean): Additional teleport e switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
StartPlayerTeleport(PlayerId(), GetEntityCoords(PlayerPedId()), 1.0, true, true, true, true, true)
```

See also: IsPlayerTeleportActive, UpdatePlayerTeleport, StopPlayerTeleport
