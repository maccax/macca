---
name: GetWorldEventGroupId
kind: native
category: EVENT
status: experimental
confidence: strong
---

# GetWorldEventGroupId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
