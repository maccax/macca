---
name: KnockOffPedProp
kind: native
category: PED
status: stable
confidence: strong
---

# KnockOffPedProp

Requests removal of a worn prop from the ped.

```lua
KnockOffPedProp(ped: Ped, propOptionA: boolean = false, propOptionB: boolean = false, propOptionC: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `propOptionA` (boolean): Additional prop a switch. The effect of each state is unresolved. Observed values include false, true.
- `propOptionB` (boolean): Additional prop b switch. The effect of each state is unresolved. Observed values include false, true.
- `propOptionC` (boolean): Additional prop c switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
KnockOffPedProp(PlayerPedId(), true, true)
```

See also: DoesEntityExist, IsEntityAPed
