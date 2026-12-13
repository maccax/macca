---
name: SetRandomTrains
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetRandomTrains

Enables or disables ambient train traffic.

```lua
SetRandomTrains(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetRandomTrains(true)
```

See also: CanSpawnTrainConsist, GetMetroTrainRouteState
