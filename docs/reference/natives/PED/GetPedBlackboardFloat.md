---
name: GetPedBlackboardFloat
kind: native
category: PED
status: stable
confidence: strong
---

# GetPedBlackboardFloat

Reads a floating-point value from the ped's blackboard.

```lua
GetPedBlackboardFloat(ped: Ped, key: Hash): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal. Observed values include 0xB65EC058, 0xA0F8FEEF.

## Returns

Floating-point value from the ped's blackboard.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPedBlackboardFloat(PlayerPedId(), key))
```

See also: SetPedBlackboardFloat, RemovePedBlackboardFloat, GetPedBlackboardScriptFloat
