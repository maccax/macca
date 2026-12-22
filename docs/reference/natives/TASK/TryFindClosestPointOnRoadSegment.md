---
name: TryFindClosestPointOnRoadSegment
kind: native
category: TASK
status: experimental
confidence: strong
---

# TryFindClosestPointOnRoadSegment

Looks up a road segment and fills the block with its ID, a projected point and segment data.

```lua
TryFindClosestPointOnRoadSegment(roadQuery: bytes[88]): (boolean, bytes[88])
```

## Parameters

- `roadQuery` (bytes[88]): Aligned block containing the starting point, filters and result fields. At least 84 usable bytes.

## Returns

- `result` (boolean): Looks up a road segment and fills the block with its ID, a projected point and segment data.
- `roadQuery` (bytes[88]): Aligned block containing the starting point, filters and result fields. At least 84 usable bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryFindClosestPointOnRoadSegment(roadQuery)
```
