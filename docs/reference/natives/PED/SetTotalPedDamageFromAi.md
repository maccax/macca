---
name: SetTotalPedDamageFromAi
kind: native
category: PED
status: experimental
confidence: strong
---

# SetTotalPedDamageFromAi

Sets the ped's total damage value attributed to AI.

```lua
SetTotalPedDamageFromAi(ped: Ped, damage: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `damage` (number): Damage amount associated with this operation. The scale is unconfirmed. Observed values include 1.

## Returns

No return value.

## Notes

Client only.

See also: GetTotalPedDamageFromAi
