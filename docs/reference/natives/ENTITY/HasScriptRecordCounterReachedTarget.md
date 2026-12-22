---
name: HasScriptRecordCounterReachedTarget
kind: native
category: ENTITY
status: stable
confidence: verified
---

# HasScriptRecordCounterReachedTarget

Checks whether the counter has reached or exceeded its target. Returns false if the counter or its definition is missing.

```lua
HasScriptRecordCounterReachedTarget(recordId: uint32, counterKey: Hash): boolean
```

## Parameters

- `recordId` (uint32): Record ID.
- `counterKey` (Hash): Hash of the counter in this record.

## Returns

Checks whether the counter has reached or exceeded its target. Returns false if the counter or its definition is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasScriptRecordCounterReachedTarget(0, counterKey))
```
