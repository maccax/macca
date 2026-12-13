---
name: IsIplActiveHash
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# IsIplActiveHash

Checks whether the map placement resource is active.

```lua
IsIplActiveHash(iplId: int64): boolean
```

## Parameters

- `iplId` (int64): 64-bit identifier of a map placement resource. Preserve its full width.

## Returns

True if the map placement resource is active, otherwise false.

## Notes

Client only.

See also: RemoveIplHash, RequestIplHash
