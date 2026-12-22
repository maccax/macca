---
name: CountScriptRecordCountersAtTarget
kind: native
category: ENTITY
status: stable
confidence: strong
---

# CountScriptRecordCountersAtTarget

Counts record counters that have reached or exceeded their targets.

```lua
CountScriptRecordCountersAtTarget(recordId: uint32): uint32
```

## Parameters

- `recordId` (uint32): Record ID.

## Returns

Counts record counters that have reached or exceeded their targets.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CountScriptRecordCountersAtTarget(0))
```
