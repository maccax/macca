---
name: DoAllScriptRecordResetValuesMeetTargets
kind: native
category: ENTITY
status: stable
confidence: strong
---

# DoAllScriptRecordResetValuesMeetTargets

Checks whether the record has counters and all reset values meet their targets.

```lua
DoAllScriptRecordResetValuesMeetTargets(recordId: uint32): boolean
```

## Parameters

- `recordId` (uint32): Record ID.

## Returns

Checks whether the record has counters and all reset values meet their targets.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoAllScriptRecordResetValuesMeetTargets(0))
```
