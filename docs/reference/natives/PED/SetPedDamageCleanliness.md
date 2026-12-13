---
name: SetPedDamageCleanliness
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedDamageCleanliness

Sets the cleanliness rating associated with damage on the ped.

```lua
SetPedDamageCleanliness(ped: Ped, cleanliness: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `cleanliness` (integer): Damage cleanliness classification from 0 to 3 inclusive. The class labels remain unresolved.

## Returns

No return value.

## Notes

Experimental.

See also: SetLootingFlag
