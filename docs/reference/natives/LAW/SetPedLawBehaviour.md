---
name: SetPedLawBehaviour
kind: native
category: LAW
status: stable
confidence: strong
---

# SetPedLawBehaviour

Updates a ped's law behaviour and requests a refresh of the associated state.

```lua
SetPedLawBehaviour(ped: Ped, behaviourKey: integer): void
```

## Parameters

- `ped` (Ped): Character whose state or task is being inspected or changed.
- `behaviourKey` (integer): Law behaviour selector for this ped. Values and labels are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedLawBehaviour(PlayerPedId(), 0)
```
