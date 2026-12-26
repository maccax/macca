---
name: GetWorldEventInstanceStatus
kind: native
category: WORLD_EVENT
status: stable
confidence: verified
---

# GetWorldEventInstanceStatus

Reads a world-event instance's status.

```lua
GetWorldEventInstanceStatus(worldEvent: uint32): uint32
```

## Parameters

- `worldEvent` (uint32): World-event instance handle including its generation.

## Returns

Instance status code. The enumeration is not known yet.

## Notes

Client only. World-event instances have their own lifetime. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWorldEventInstanceStatus(0))
```
