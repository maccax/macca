---
name: SetPedBlackboardHash
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedBlackboardHash

Writes a hash value to a keyed entry on the ped's blackboard.

```lua
SetPedBlackboardHash(ped: Ped, key: Hash, valueHash: Hash, lifetimeMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
- `valueHash` (Hash): Hash to store as the value, distinct from the entry key.
- `lifetimeMs` (integer): Entry lifetime in milliseconds. -1 is used for entries without a finite timer. The stored timer field is 16 bits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedBlackboardHash(PlayerPedId(), key, valueHash, 0)
```

See also: RemovePedBlackboardHash, GetPedBlackboardHash
