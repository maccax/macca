---
name: ModifyInfiniteTrailVision
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# ModifyInfiniteTrailVision

Changes infinite trail vision for the specified player ability.

```lua
ModifyInfiniteTrailVision(playerPed: Ped, abilitySlot: integer, enabled: boolean): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `abilitySlot` (integer): Index of a special-ability slot on the player ped. Only use a known slot. Observed values include 0, 1.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Experimental.

See also: SetPlayerDeadEyeAuraByHash
