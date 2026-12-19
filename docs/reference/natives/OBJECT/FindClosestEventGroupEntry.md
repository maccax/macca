---
name: FindClosestEventGroupEntry
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# FindClosestEventGroupEntry

Returns the closest group entry key within the radius, or zero if no point qualifies.

```lua
FindClosestEventGroupEntry(position: vector3, radius: number, groupKey: integer): uint32
```

## Parameters

- `position` (vector3): Search center.
- `radius` (number): Exclusive distance limit.
- `groupKey` (integer): Group lookup key with a global fallback.

## Returns

Unsigned integer.

## Notes

Experimental client call.
