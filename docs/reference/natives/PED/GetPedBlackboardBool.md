---
name: GetPedBlackboardBool
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardBool

Reads the Boolean blackboard value associated with a key.

```lua
GetPedBlackboardBool(ped: Ped, key: Hash): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal. Observed values include 0x552A80ED.

## Returns

The Boolean value associated with the supplied key.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardBool(PlayerPedId(), key))
```

See also: SetPedBlackboardBool, GetPedBlackboardScriptBool, RemovePedBlackboardBool
