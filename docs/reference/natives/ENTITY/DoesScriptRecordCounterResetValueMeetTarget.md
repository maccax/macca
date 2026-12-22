---
name: DoesScriptRecordCounterResetValueMeetTarget
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoesScriptRecordCounterResetValueMeetTarget

Checks whether the counter's reset value meets its target. Returns false if the counter or definition is missing.

```lua
DoesScriptRecordCounterResetValueMeetTarget(recordId: uint32, counterKey: Hash): boolean
```

## Parameters

- `recordId` (uint32): Record ID.
- `counterKey` (Hash): Hash of the counter in this record.

## Returns

Checks whether the counter's reset value meets its target. Returns false if the counter or definition is missing.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScriptRecordCounterResetValueMeetTarget(0, counterKey))
```
