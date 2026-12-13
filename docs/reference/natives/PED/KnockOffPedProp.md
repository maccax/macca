---
name: KnockOffPedProp
kind: native
category: PED
status: experimental
confidence: probable
---

# KnockOffPedProp

Requests removal of a worn prop from the ped.

```lua
KnockOffPedProp(ped: Ped, propOptionA: boolean, propOptionB: boolean, propOptionC: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `propOptionA` (boolean): Additional prop a switch. The effect of each state is unresolved. Observed values include false, true.
- `propOptionB` (boolean): Additional prop b switch. The effect of each state is unresolved. Observed values include false, true.
- `propOptionC` (boolean): Additional prop c switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
