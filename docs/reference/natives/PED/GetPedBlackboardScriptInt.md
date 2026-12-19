---
name: GetPedBlackboardScriptInt
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardScriptInt

Reads a signed integer from the script channel of the ped's blackboard.

```lua
GetPedBlackboardScriptInt(ped: Ped, key: Hash): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

Signed integer from the script channel of the ped's blackboard.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardScriptInt(PlayerPedId(), key))
```

See also: SetPedBlackboardInt, RemovePedBlackboardInt
