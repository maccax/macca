---
name: GetVolumeLockIdFromRequest
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetVolumeLockIdFromRequest

Returns the short ID associated with a volume lock request, or zero if missing.

```lua
GetVolumeLockIdFromRequest(requestId: integer): uint32
```

## Parameters

- `requestId` (integer): Volume lock request ID.

## Returns

Unsigned integer. Returns an unsigned property for an identifier used in volume-lock requests.

## Notes

Experimental client call.
