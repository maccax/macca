---
name: SetPlayerDeadEyeAuraByHash
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerDeadEyeAuraByHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Selects a special-ability aura by hash.

```lua
SetPlayerDeadEyeAuraByHash(playerPed: Ped, auraHash: Hash, abilitySlot: integer): void
```

## Parameters

- `playerPed` (Ped): World ped controlled by the player. Use PlayerPedId().
- `auraHash` (Hash): Identifier of the special-ability aura.
- `abilitySlot` (integer): Index of a special-ability slot on the player ped. Only use a known slot.

## Returns

No return value.

## Notes

Experimental.

See also: ModifyInfiniteTrailVision
