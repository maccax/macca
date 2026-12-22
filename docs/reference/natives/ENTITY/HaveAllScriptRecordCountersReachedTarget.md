---
name: HaveAllScriptRecordCountersReachedTarget
kind: native
category: ENTITY
status: stable
confidence: strong
---

# HaveAllScriptRecordCountersReachedTarget

Checks whether the record defines at least one counter and all counters have reached their targets.

```lua
HaveAllScriptRecordCountersReachedTarget(recordId: uint32): boolean
```

## Parameters

- `recordId` (uint32): Record ID.

## Returns

Checks whether the record defines at least one counter and all counters have reached their targets.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HaveAllScriptRecordCountersReachedTarget(0))
```
