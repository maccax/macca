---
name: ReadScriptEventData
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# ReadScriptEventData

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the payload for one filtered event.

```lua
ReadScriptEventData(group: integer, index: integer, dataOut: output buffer, byteCount: uint32): integer
```

## Parameters

- `group` (integer): Queue group, 0 through 8.
- `index` (integer): Zero-based index in the most recently prepared selection.
- `dataOut` (output buffer): Writable storage for this event's payload.
- `byteCount` (uint32): Requested payload length in bytes. Fixed-size events require an exact match.

## Returns

Status 0 on success, 1 for a null buffer, 2 for an unsupported size, 3 for an unsupported reader, 4 for an expired reference, or 5 for a missing index.

## Notes

Some event classes return success without writing any bytes.

See also: ReadScriptEventTypes
