---
name: ModifyInfiniteTrailVision
kind: native
category: PLAYER
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ModifyInfiniteTrailVision(PlayerPedId(), 0, true)
```

See also: SetPlayerDeadEyeAuraByHash
