---
name: DoorSystemGetIsPhysicsLoaded
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# DoorSystemGetIsPhysicsLoaded

Tests whether the door system has loaded physics for the specified door.

```lua
DoorSystemGetIsPhysicsLoaded(doorId: int64): boolean
```

## Parameters

- `doorId` (int64): 64-bit identifier for a door-system entry. Preserve the identifier returned by the door lookup.

## Returns

True if the door system has loaded physics for the specified door.

## Notes

Client only.
