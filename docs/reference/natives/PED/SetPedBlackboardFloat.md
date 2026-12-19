---
name: SetPedBlackboardFloat
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedBlackboardFloat

Writes a floating-point value to the ped's blackboard.

```lua
SetPedBlackboardFloat(ped: Ped, key: Hash, value: number, lifetimeMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `key` (Hash): 32-bit blackboard key. Use the same key and value type for subsequent reads or removal.
- `value` (number): Value to store under the specified key.
- `lifetimeMs` (integer): Entry lifetime in milliseconds. -1 is used for entries without a finite timer. The stored timer field is 16 bits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedBlackboardFloat(PlayerPedId(), key, 1.0, 0)
```

See also: GetPedBlackboardFloat, RemovePedBlackboardFloat, GetPedBlackboardScriptFloat
