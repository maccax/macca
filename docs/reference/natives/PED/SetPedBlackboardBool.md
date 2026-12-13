---
name: SetPedBlackboardBool
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedBlackboardBool

Writes a Boolean to the ped's blackboard until its expiry.

```lua
SetPedBlackboardBool(ped: Ped, key: Hash, value: boolean, lifetimeMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
- `value` (boolean): Value to store under the specified key. Observed values include false, true.
- `lifetimeMs` (integer): Lifetime in milliseconds. Examples include 1, 60000 and -1. The low 16 bits are stored. -1 is used without a finite expiry. Observed values include -1.

## Returns

No return value.

## Notes

Client only.

See also: GetPedBlackboardScriptBool, GetPedBlackboardBool, RemovePedBlackboardBool
