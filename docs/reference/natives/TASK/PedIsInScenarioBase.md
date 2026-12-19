---
name: PedIsInScenarioBase
kind: native
category: TASK
status: stable
confidence: strong
---

# PedIsInScenarioBase

Checks whether the ped is in the base scenario state.

```lua
PedIsInScenarioBase(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.

## Returns

true if the ped is in the base scenario state, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(PedIsInScenarioBase(PlayerPedId()))
```
