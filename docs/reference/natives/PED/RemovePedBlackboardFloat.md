---
name: RemovePedBlackboardFloat
kind: native
category: PED
status: stable
confidence: strong
---

# RemovePedBlackboardFloat

Removes the floating-point entry for a blackboard key.

```lua
RemovePedBlackboardFloat(ped: Ped, key: Hash): void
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
RemovePedBlackboardFloat(PlayerPedId(), key)
```

See also: GetPedBlackboardFloat, SetPedBlackboardFloat, GetPedBlackboardScriptFloat
