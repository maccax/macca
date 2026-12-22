---
name: DoesScriptRecordCounterExist
kind: native
category: ENTITY
status: stable
confidence: verified
---

# DoesScriptRecordCounterExist

Checks whether this record contains the counter, even if its value is zero.

```lua
DoesScriptRecordCounterExist(recordId: uint32, counterKey: Hash): boolean
```

## Parameters

- `recordId` (uint32): Record ID.
- `counterKey` (Hash): Hash of the counter in this record.

## Returns

Checks whether this record contains the counter, even if its value is zero.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScriptRecordCounterExist(0, counterKey))
```
