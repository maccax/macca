---
name: RaiseScriptRecordProgress
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# RaiseScriptRecordProgress

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Raises progress on a channel only if the supplied value is higher.

```lua
RaiseScriptRecordProgress(entryId: integer, selector: uint32, value: uint32): void
```

## Parameters

- `entryId` (integer): Progress record ID.
- `selector` (uint32): Progress channel, 0 or 1.
- `value` (uint32): New high value from 0 to 255.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- entryId: progress record ID
-- selector: progress channel, 0 or 1
-- value: new high value from 0 to 255
RaiseScriptRecordProgress(entryId, selector, value)
```
