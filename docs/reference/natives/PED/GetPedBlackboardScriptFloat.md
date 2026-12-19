---
name: GetPedBlackboardScriptFloat
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardScriptFloat

Reads a floating-point value from the script channel of the ped's blackboard.

```lua
GetPedBlackboardScriptFloat(ped: Ped, key: Hash): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.

## Returns

Floating-point value from the script channel of the ped's blackboard.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardScriptFloat(PlayerPedId(), key))
```

See also: GetPedBlackboardFloat, SetPedBlackboardFloat, RemovePedBlackboardFloat
