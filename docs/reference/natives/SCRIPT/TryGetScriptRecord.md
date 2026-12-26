---
name: TryGetScriptRecord
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetScriptRecord

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies a 160-byte record into caller-owned storage if the identifier resolves. The result reports whether a source was found.

```lua
TryGetScriptRecord(recordId: uint32): (boolean, bytes[160])
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.

## Returns

- `result` (boolean): Not described yet.
- `recordOut` (bytes[160]): Not described yet.

## Notes

Experimental client call.
