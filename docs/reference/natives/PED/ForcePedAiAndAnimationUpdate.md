---
name: ForcePedAiAndAnimationUpdate
kind: native
category: PED
status: experimental
confidence: probable
---

# ForcePedAiAndAnimationUpdate

Requests an AI and animation update for the ped.

```lua
ForcePedAiAndAnimationUpdate(ped: Ped, updateOptionA: boolean, updateOptionB: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `updateOptionA` (boolean): Additional update a switch. The effect of each state is unresolved. Observed values include false.
- `updateOptionB` (boolean): Additional update b switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
