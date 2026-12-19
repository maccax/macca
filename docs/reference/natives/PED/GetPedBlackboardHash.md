---
name: GetPedBlackboardHash
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardHash(PlayerPedId(), key))
```

See also: SetPedBlackboardHash, RemovePedBlackboardHash
