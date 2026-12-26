---
name: GetScriptObjectTypeId
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptObjectTypeId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the apparent type ID of a managed object. Some objects use a default descriptor.

```lua
GetScriptObjectTypeId(scriptObject: bytes[24]): int64
```

## Parameters

- `scriptObject` (bytes[24]): Live managed object whose type descriptor is read.

## Returns

64-bit value read from the selected type descriptor.

## Notes

Experimental client call.
