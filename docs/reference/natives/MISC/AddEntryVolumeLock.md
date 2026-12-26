---
name: AddEntryVolumeLock
kind: native
category: MISC
status: experimental
confidence: strong
---

# AddEntryVolumeLock

Processes a request record after a volume lock is granted. The exact change is not confirmed yet.

```lua
AddEntryVolumeLock(request: bytes[80]): boolean
```

## Parameters

- `request` (bytes[80]): Valid volume lock request descriptor.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

Client only.
