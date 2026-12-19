---
name: DeleteWorldEventInstance
kind: native
category: WORLD_EVENT
status: stable
confidence: verified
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

Client only. World-event instances have their own lifetime. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DeleteWorldEventInstance(0)
```
