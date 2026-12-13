---
name: SetLootingFlag
kind: native
category: PED
status: experimental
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

Client only.

See also: SetPedDamageCleanliness
