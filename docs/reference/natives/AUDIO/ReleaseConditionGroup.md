---
name: ReleaseConditionGroup
kind: native
category: AUDIO
status: stable
confidence: verified
---

# ReleaseConditionGroup

Releases the requested condition group and removes its result from the registry.

```lua
ReleaseConditionGroup(groupKey: uint32): void
```

## Parameters

- `groupKey` (uint32): Condition group key.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseConditionGroup(0)
```
