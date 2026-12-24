---
name: ForcePedAiAndAnimationUpdate
kind: native
category: PED
status: stable
confidence: verified
---

# ForcePedAiAndAnimationUpdate

Requests an AI and animation update for the ped.

```lua
ForcePedAiAndAnimationUpdate(ped: Ped, updateOptionA: boolean = false, updateOptionB: boolean = false): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `updateOptionA` (boolean): Additional update a switch. The effect of each state is unresolved. Observed values include false.
- `updateOptionB` (boolean): Additional update b switch. The effect of each state is unresolved. Observed values include false.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
ForcePedAiAndAnimationUpdate(PlayerPedId())
```

See also: DoesEntityExist, IsEntityAPed
