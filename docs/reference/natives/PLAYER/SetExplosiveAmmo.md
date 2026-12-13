---
name: SetExplosiveAmmo
kind: native
category: PLAYER
status: experimental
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

Client only.

See also: SetFireAmmo
