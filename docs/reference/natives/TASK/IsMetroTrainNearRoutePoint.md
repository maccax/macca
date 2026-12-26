---
name: IsMetroTrainNearRoutePoint
kind: native
category: TASK
status: stable
confidence: verified
---

# IsMetroTrainNearRoutePoint

Checks whether the selected train is within five units of the route point and meets the movement conditions.

```lua
IsMetroTrainNearRoutePoint(): boolean
```

## Returns

True if the selected train is within five units of the route point and meets the movement conditions.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMetroTrainNearRoutePoint())
```
