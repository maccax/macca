---
name: SetPedBlackboardInt
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedBlackboardInt

Writes a signed integer to the ped’s blackboard.

```lua
SetPedBlackboardInt(ped: Ped, key: Hash, value: integer, lifetimeMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
- `value` (integer): Value to store under the specified key.
- `lifetimeMs` (integer): Entry lifetime in milliseconds. −1 is used for entries without a finite timer. The stored timer field is 16 bits. Observed values include -1.

## Returns

No return value.

## Notes

Client only.

See also: GetPedBlackboardScriptInt, RemovePedBlackboardInt
