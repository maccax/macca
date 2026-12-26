---
name: GetScenarioPointPedIsUsing
kind: native
category: TASK
status: stable
confidence: strong
---

# GetScenarioPointPedIsUsing

Returns the scenario point currently used by the ped, or an empty reference.

```lua
GetScenarioPointPedIsUsing(ped: Ped, scenarioFilter: boolean): ScenarioPoint
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `scenarioFilter` (boolean): Switch for this operation. Its precise behavioural effect is not confirmed yet. Accepts true or false.

## Returns

The scenario point currently used by the ped, or an empty reference.

## Notes

Client only. A ScenarioPoint is an opaque reference returned by a scenario lookup or creation. Keep the returned point reference intact for subsequent scenario-point queries. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointPedIsUsing(PlayerPedId(), true))
```
