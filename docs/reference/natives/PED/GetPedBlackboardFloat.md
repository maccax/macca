---
name: GetPedBlackboardFloat
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedBlackboardFloat

Reads a floating-point value from the ped’s blackboard.

```lua
GetPedBlackboardFloat(ped: Ped, key: Hash): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal. Observed values include 0xB65EC058, 0xA0F8FEEF.

## Returns

Floating-point value from the ped’s blackboard.

## Notes

Client only.

See also: SetPedBlackboardFloat, RemovePedBlackboardFloat, GetPedBlackboardScriptFloat
