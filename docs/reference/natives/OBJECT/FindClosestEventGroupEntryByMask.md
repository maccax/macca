---
name: FindClosestEventGroupEntryByMask
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# FindClosestEventGroupEntryByMask

Returns the closest group entry key within the radius after filtering masked attributes, or zero if none matches.

```lua
FindClosestEventGroupEntryByMask(position: vector3, radius: number, groupKey: integer, mask: uint32, expected: uint32): uint32
```

## Parameters

- `position` (vector3): Search center.
- `radius` (number): Exclusive distance limit.
- `groupKey` (integer): Group lookup key, falling back to a global search if unresolved.
- `mask` (uint32): Mask of attributes to compare.
- `expected` (uint32): Value expected after masking.

## Returns

Unsigned integer.

## Notes

Experimental client call.
