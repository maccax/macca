---
name: RemoveIplHash
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# RemoveIplHash

Releases the script's request for a map placement resource.

```lua
RemoveIplHash(iplId: int64): void
```

## Parameters

- `iplId` (int64): 64-bit identifier of a map placement resource. Preserve its full width. Observed examples include 2092121241.

## Returns

No direct return value.

## Notes

Client only.

See also: IsIplActiveHash, RequestIplHash
