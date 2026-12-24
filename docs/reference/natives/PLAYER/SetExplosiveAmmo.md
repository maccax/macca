---
name: SetExplosiveAmmo
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetExplosiveAmmo

Toggles explosive ammunition for the selected game player.

```lua
SetExplosiveAmmo(playerIndex: uint32, enabled: boolean): void
```

## Parameters

- `playerIndex` (uint32): Player slot, encoded in the low byte. Use 0 for the local player. 255 denotes an unassigned player.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetExplosiveAmmo(PlayerId(), true)
```

See also: SetFireAmmo
