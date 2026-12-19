---
name: SetLootingFlag
kind: native
category: PED
status: stable
confidence: strong
---

# SetLootingFlag

Changes a looting flag on the ped.

```lua
SetLootingFlag(ped: Ped, lootFlag: integer, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `lootFlag` (integer): Index of the looting flag to change. Observed values include 1, 2, 3.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetLootingFlag(PlayerPedId(), 0, true)
```

See also: SetPedDamageCleanliness
