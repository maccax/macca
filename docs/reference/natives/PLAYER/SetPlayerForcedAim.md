---
name: SetPlayerForcedAim
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetPlayerForcedAim

Controls forced player aim at an entity.

```lua
SetPlayerForcedAim(player: uint32, enabled: boolean, entity: Entity, aimMode: integer, aimOptionA: boolean = false, aimOptionB: boolean = false): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.
- `entity` (Entity): World entity used as the target or attachment reference.
- `aimMode` (integer): Forced-aim mode selector.
- `aimOptionA` (boolean): Additional aim a switch. The effect of each state is unresolved.
- `aimOptionB` (boolean): Additional aim b switch. The effect of each state is unresolved.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
SetPlayerForcedAim(PlayerId(), true, PlayerPedId(), 0, true, true)
```

See also: GetPlayerIndex
