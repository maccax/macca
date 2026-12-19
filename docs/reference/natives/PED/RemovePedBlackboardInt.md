---
name: RemovePedBlackboardInt
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedBlackboardInt

Removes the signed integer entry for this blackboard key.

```lua
RemovePedBlackboardInt(ped: Ped, key: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemovePedBlackboardInt(PlayerPedId(), key)
```

See also: SetPedBlackboardInt, GetPedBlackboardScriptInt
