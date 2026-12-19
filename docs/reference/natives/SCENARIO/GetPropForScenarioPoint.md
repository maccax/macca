---
name: GetPropForScenarioPoint
kind: native
category: SCENARIO
status: stable
confidence: strong
---

# GetPropForScenarioPoint

Looks up an associated entity using a scenario point and a secondary key.

```lua
GetPropForScenarioPoint(pointId: int64, linkKey: int64): Entity
```

## Parameters

- `pointId` (int64): Identifies the selected scenario point.
- `linkKey` (int64): Key of the link to look up for this point.

## Returns

A value of type Entity.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetPropForScenarioPoint(0, 0))
```
