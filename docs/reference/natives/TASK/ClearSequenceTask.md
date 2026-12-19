---
name: ClearSequenceTask
kind: native
category: TASK
status: stable
confidence: verified
---

# ClearSequenceTask

Releases a sequence and clears the caller's sequence ID.

```lua
ClearSequenceTask(sequenceRef: Entity): void
```

## Parameters

- `sequenceRef` (Entity): Variable containing a sequence ID. The call can clear it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearSequenceTask(PlayerPedId())
```
