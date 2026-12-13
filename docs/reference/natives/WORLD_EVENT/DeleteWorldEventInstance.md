---
name: DeleteWorldEventInstance
kind: native
category: WORLD_EVENT
status: experimental
confidence: probable
---

# DeleteWorldEventInstance

Requests removal of a world-event instance.

```lua
DeleteWorldEventInstance(worldEvent: uint32): void
```

## Parameters

- `worldEvent` (uint32): World-event instance handle including its generation.

## Returns

No return value.

## Notes

World-event instances have their own lifetime.
