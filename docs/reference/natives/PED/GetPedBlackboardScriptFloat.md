---
name: GetPedBlackboardScriptFloat
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedBlackboardScriptFloat

Reads a floating-point value from the script channel of the ped's blackboard.

```lua
GetPedBlackboardScriptFloat(ped: Ped, key: Hash): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

Floating-point value from the script channel of the ped's blackboard.

## Notes

Client only.

See also: GetPedBlackboardFloat, SetPedBlackboardFloat, RemovePedBlackboardFloat
