---
name: ReleasePackedRequest
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ReleasePackedRequest

Requests removal of a request using its three-part ID and reports the result.

```lua
ReleasePackedRequest(packedId: integer): boolean
```

## Parameters

- `packedId` (integer): Composite ID supplied by the manager.

## Returns

True if the removal request for the three-part ID succeeded.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ReleasePackedRequest(0))
```
