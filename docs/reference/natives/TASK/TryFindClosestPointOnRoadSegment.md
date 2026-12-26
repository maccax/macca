---
name: TryFindClosestPointOnRoadSegment
kind: native
category: TASK
status: experimental
confidence: strong
---

# TryFindClosestPointOnRoadSegment

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a road segment and fills the block with its ID, a projected point and segment data.

```lua
TryFindClosestPointOnRoadSegment(roadQuery: bytes[88]): (boolean, bytes[88])
```

## Parameters

- `roadQuery` (bytes[88]): Aligned block containing the starting point, filters and result fields. At least 84 usable bytes.

## Returns

- `result` (boolean): What it says is not confirmed yet: true, most likely, when a segment was found.
- `roadQuery` (bytes[88]): Aligned block containing the starting point, filters and result fields. At least 84 usable bytes.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryFindClosestPointOnRoadSegment(roadQuery)
```
