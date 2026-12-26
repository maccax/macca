---
name: IsSelectedMetroTrainAtAssignedPoint
kind: native
category: PED
status: stable
confidence: verified
---

# IsSelectedMetroTrainAtAssignedPoint

Checks that the train is present and its route index matches the selected point. No distance is computed.

```lua
IsSelectedMetroTrainAtAssignedPoint(): boolean
```

## Returns

True if the train is present and its route index matches the selected point regardless of distance.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsSelectedMetroTrainAtAssignedPoint())
```
