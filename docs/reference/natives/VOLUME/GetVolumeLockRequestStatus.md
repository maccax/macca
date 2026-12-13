---
name: GetVolumeLockRequestStatus
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# GetVolumeLockRequestStatus

Reads the status code for the specified volume lock request.

```lua
GetVolumeLockRequestStatus(lockRequest: integer): integer
```

## Parameters

- `lockRequest` (integer): Identifier returned for a request to lock a volume.

## Returns

The lock request's status word, or zero when no status is resolved. Reading status 3 can acknowledge a pending flag.

## Notes

Client only.
