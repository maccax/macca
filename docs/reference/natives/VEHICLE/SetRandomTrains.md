---
name: SetRandomTrains
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetRandomTrains

Enables or disables ambient train traffic.

```lua
SetRandomTrains(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true lets the trains run, without bringing one at once; false stops them.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetRandomTrains(true)
```

See also: CanSpawnTrainConsist, GetMetroTrainRouteState
