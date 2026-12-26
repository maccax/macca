---
name: ReleasePackedRequest
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ReleasePackedRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of a request using its three-part ID and reports the result.

```lua
ReleasePackedRequest(packedId: integer): boolean
```

## Parameters

- `packedId` (integer): Composite ID supplied by the manager.

## Returns

Requests removal of a request using its three-part ID and reports the result.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- packedId: composite ID supplied by the manager
print(ReleasePackedRequest(packedId))
```
