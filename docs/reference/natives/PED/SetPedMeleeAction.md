---
name: SetPedMeleeAction
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedMeleeAction

Requests a melee action for the ped.

```lua
SetPedMeleeAction(ped: Ped, actionId: integer): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `actionId` (integer): Melee-action selector.

## Returns

Whether the requested change was accepted.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
