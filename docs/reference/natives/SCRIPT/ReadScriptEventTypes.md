---
name: ReadScriptEventTypes
kind: native
category: SCRIPT
status: experimental
confidence: verified
---

# ReadScriptEventTypes

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Copies a batch of event type codes and advances the cursor.

```lua
ReadScriptEventTypes(group: integer, cursor: in/out uint32, typesOut: output uint32[], capacity: uint32): boolean
```

## Parameters

- `group` (integer): Queue group, 0 through 8.
- `cursor` (in/out uint32): Next filtered index. Start at zero and preserve the updated value across batches.
- `typesOut` (output uint32[]): Writable array receiving consecutive type codes.
- `capacity` (uint32): Number of elements available in the output array. Use a positive value.

## Returns

True when more entries remain after this batch.

## Notes

The cursor difference gives the number written, including the final batch.

See also: GetNumberOfScriptEvents, ReadScriptEventData
