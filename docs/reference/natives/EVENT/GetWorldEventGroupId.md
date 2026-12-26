---
name: GetWorldEventGroupId
kind: native
category: EVENT
status: experimental
confidence: strong
---

# GetWorldEventGroupId

Returns the apparent group ID linked to the world event definition, or zero if that definition is missing.

```lua
GetWorldEventGroupId(eventKey: bytes[16]): uint32
```

## Parameters

- `eventKey` (bytes[16]): Composite 16-byte key for a world-event record.

## Returns

uint32 value.

## Notes

Experimental client call. The client has no matching result marker. This call discards the result.
