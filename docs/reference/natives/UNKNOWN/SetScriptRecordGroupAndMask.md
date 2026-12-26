---
name: SetScriptRecordGroupAndMask
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# SetScriptRecordGroupAndMask

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Associates a key and mask with the record. A change to either value sends a notification.

```lua
SetScriptRecordGroupAndMask(recordId: uint32, groupKey: uint32, mask: uint32): void
```

## Parameters

- `recordId` (uint32): Identifier of an existing script record.
- `groupKey` (uint32): Key associated with this record.
- `mask` (uint32): Association flags to replace together.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- recordId: identifier of an existing script record
-- groupKey: key associated with this record
-- mask: association flags to replace together
SetScriptRecordGroupAndMask(recordId, groupKey, mask)
```
