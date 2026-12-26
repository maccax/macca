---
name: TryGetScriptRecord
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# TryGetScriptRecord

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
