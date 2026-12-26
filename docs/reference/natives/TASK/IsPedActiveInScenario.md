---
name: IsPedActiveInScenario
kind: native
category: TASK
status: stable
confidence: strong
---

# IsPedActiveInScenario

Checks whether the ped is active in a scenario.

```lua
IsPedActiveInScenario(ped: Ped, scenarioFilter: boolean): boolean
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioFilter` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

true if the ped is active in a scenario, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedActiveInScenario(PlayerPedId(), true))
```
