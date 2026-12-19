---
name: GetPedBlackboardScriptBool
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardScriptBool

Reads the Boolean in the script channel of the ped's blackboard. The failed lookup path returns false.

```lua
GetPedBlackboardScriptBool(ped: Ped, key: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

The stored script Boolean. A failed lookup returns false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardScriptBool(PlayerPedId(), key))
```

See also: SetPedBlackboardBool, GetPedBlackboardBool, RemovePedBlackboardBool
