---
name: IsVolumeLockRequestValid2
kind: native
category: VOLUME
status: experimental
confidence: strong
---

# IsVolumeLockRequestValid2

Checks whether a volume lock request is still recognized.

```lua
IsVolumeLockRequestValid2(lockRequest: integer): boolean
```

## Parameters

- `lockRequest` (integer): Identifier returned for a request to lock a volume.

## Returns

True if a volume lock request is still recognized, otherwise false.

## Notes

Client only.
