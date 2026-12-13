---
name: SetPedCombatRange
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCombatRange

Selects the ped’s combat range preference.

```lua
SetPedCombatRange(ped: Ped, rangeMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `rangeMode` (integer): Preferred combat range category. Observed values include 0, 3.

## Returns

No return value.

## Notes

Client only.

See also: GetPedCombatRange
