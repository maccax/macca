---
name: IsShockingEventInSphere
kind: native
category: EVENT
status: stable
confidence: strong
---

# IsShockingEventInSphere

Tests for an active shocking stimulus of the specified type within a sphere.

```lua
IsShockingEventInSphere(eventOrdinal: integer, center: vector3, radius: number): boolean
```

## Parameters

- `eventOrdinal` (integer): Internal event ordinal used by this operation.
- `center` (vector3): World coordinates at the center of the search.
- `radius` (number): Search radius in world-distance units.

## Returns

True if a matching stimulus is within range.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsShockingEventInSphere(0, GetEntityCoords(PlayerPedId()), 1.0))
```
