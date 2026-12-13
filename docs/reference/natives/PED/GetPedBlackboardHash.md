---
name: GetPedBlackboardHash
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedBlackboardHash

Reads the hash value associated with a blackboard key.

```lua
GetPedBlackboardHash(ped: Ped, key: Hash): Hash
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

Hash value associated with a blackboard key.

## Notes

Client only.

See also: SetPedBlackboardHash, RemovePedBlackboardHash
