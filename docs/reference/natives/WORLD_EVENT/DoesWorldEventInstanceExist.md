---
name: DoesWorldEventInstanceExist
kind: native
category: WORLD_EVENT
status: stable
confidence: verified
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

Client only. World-event instances have their own lifetime. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesWorldEventInstanceExist(0))
```
