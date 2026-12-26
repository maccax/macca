---
name: ClearScriptRecordValue
kind: native
category: GRAPHICS
status: experimental
confidence: verified
---

# ClearScriptRecordValue

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears the stored value of a record group.

```lua
ClearScriptRecordValue(groupId: integer): void
```

## Parameters

- `groupId` (integer): Record group ID.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: record group ID
ClearScriptRecordValue(groupId)
```
