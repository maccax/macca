---
name: GetPedBlackboardScriptHash
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedBlackboardScriptHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
