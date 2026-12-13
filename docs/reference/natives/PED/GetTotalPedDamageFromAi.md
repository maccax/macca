---
name: GetTotalPedDamageFromAi
kind: native
category: PED
status: experimental
confidence: strong
---

# GetTotalPedDamageFromAi

Reads the ped’s total damage value attributed to AI.

```lua
GetTotalPedDamageFromAi(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s total damage value attributed to AI.

## Notes

Client only.

See also: SetTotalPedDamageFromAi
