---
name: GetMetroTrainRouteState
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# GetMetroTrainRouteState

Returns the state code of the local metro route.

```lua
GetMetroTrainRouteState(): uint32
```

## Returns

The state code of the local metro route.

## Notes

Client only. The meanings of all result codes have not been established.

## Example

```lua
print(GetMetroTrainRouteState())
```

See also: SetRandomTrains, RemoveTrainPopulationRule, IsEntityOnTrainTrack
