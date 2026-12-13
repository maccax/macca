---
name: SetPedCombatBehaviour
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCombatBehaviour

Assigns a combat behaviour to the ped.

```lua
SetPedCombatBehaviour(ped: Ped, behaviourHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `behaviourHash` (Hash): Identifier of a combat behaviour definition.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
