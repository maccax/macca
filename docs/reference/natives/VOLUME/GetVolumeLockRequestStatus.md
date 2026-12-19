---
name: GetVolumeLockRequestStatus
kind: native
category: VOLUME
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVolumeLockRequestStatus(0))
```
