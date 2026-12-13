---
name: RemovePedBlackboardBool
kind: native
category: PED
status: experimental
confidence: strong
---

# RemovePedBlackboardBool

Removes the Boolean entry associated with this blackboard key.

```lua
RemovePedBlackboardBool(ped: Ped, key: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

No return value.

## Notes

Client only.

See also: SetPedBlackboardBool, GetPedBlackboardScriptBool, GetPedBlackboardBool
