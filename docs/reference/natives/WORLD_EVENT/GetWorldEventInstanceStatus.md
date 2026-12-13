---
name: GetWorldEventInstanceStatus
kind: native
category: WORLD_EVENT
status: experimental
confidence: probable
---

# GetWorldEventInstanceStatus

Reads a world-event instance's status.

```lua
GetWorldEventInstanceStatus(worldEvent: uint32): uint32
```

## Parameters

- `worldEvent` (uint32): World-event instance handle including its generation.

## Returns

Instance status code. The enumeration is unresolved.

## Notes

World-event instances have their own lifetime.
