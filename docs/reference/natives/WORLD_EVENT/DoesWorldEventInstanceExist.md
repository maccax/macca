---
name: DoesWorldEventInstanceExist
kind: native
category: WORLD_EVENT
status: experimental
confidence: probable
---

# DoesWorldEventInstanceExist

Checks whether a world-event handle still resolves.

```lua
DoesWorldEventInstanceExist(worldEvent: uint32): boolean
```

## Parameters

- `worldEvent` (uint32): World-event instance handle including its generation.

## Returns

True for a live instance.

## Notes

World-event instances have their own lifetime.
