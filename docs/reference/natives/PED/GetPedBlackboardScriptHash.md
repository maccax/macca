---
name: GetPedBlackboardScriptHash
kind: native
category: PED
status: experimental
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

Reads a hash from the script channel of the ped's behaviour memory. Returns zero on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- key: behaviour memory key
print(GetPedBlackboardScriptHash(PlayerPedId(), key))
```
