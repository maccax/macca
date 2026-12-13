---
name: IsShockingEventInSphere
kind: native
category: EVENT
status: experimental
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
