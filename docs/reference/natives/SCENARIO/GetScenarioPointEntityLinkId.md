---
name: GetScenarioPointEntityLinkId
kind: native
category: SCENARIO
status: stable
confidence: strong
---

# GetScenarioPointEntityLinkId

Returns an entity link key if the point has one, otherwise zero.

```lua
GetScenarioPointEntityLinkId(pointId: int64): uint32
```

## Parameters

- `pointId` (int64): Identifies the selected scenario point.

## Returns

A value of type uint32.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScenarioPointEntityLinkId(0))
```
