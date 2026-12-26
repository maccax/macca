---
name: SetPedMinimumHealthState
kind: native
category: PED
status: stable
confidence: strong
---

# SetPedMinimumHealthState

Sets the lowest allowed severity of the ped's health state.

```lua
SetPedMinimumHealthState(ped: Ped, healthState: integer): void
```

## Parameters

- `ped` (Ped): Current ped handle.
- `healthState` (integer): Health state from 0 to 6 in game order. States 5 and 6 mean dead or dying.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetPedMinimumHealthState(PlayerPedId(), 0)
```
