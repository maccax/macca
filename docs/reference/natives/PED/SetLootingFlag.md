---
name: SetLootingFlag
kind: native
category: PED
status: stable
confidence: strong
---

# SetLootingFlag

Enables or disables looting flags selected by a 23-bit mask. A value of 3 selects the first two flags.

```lua
SetLootingFlag(ped: Ped, lootFlags: integer, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `lootFlags` (integer): The flags, added together (bits 0 to 22).
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetLootingFlag(ped, lootFlags, enabled)
```

See also: SetPedDamageCleanliness
