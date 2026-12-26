---
name: SetScriptRecordGroupAndMask
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# SetScriptRecordGroupAndMask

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptRecordGroupAndMask(0, 0, 0)
```
