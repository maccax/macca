---
name: GetPedBlackboardScriptHash
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardScriptHash

Reads a hash from the script channel of the ped's behaviour memory. Returns zero on failure.

```lua
GetPedBlackboardScriptHash(ped: Ped, key: Hash): Hash
```

## Parameters

- `ped` (Ped): Ped in the world.
- `key` (Hash): Behaviour memory key.

## Returns

The hash in the script channel of the ped's behavior memory, or 0 on failure.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardScriptHash(PlayerPedId(), key))
```
