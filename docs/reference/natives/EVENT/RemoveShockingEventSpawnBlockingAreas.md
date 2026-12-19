---
name: RemoveShockingEventSpawnBlockingAreas
kind: native
category: EVENT
status: stable
confidence: strong
---

# RemoveShockingEventSpawnBlockingAreas

Clears spawn-blocking areas maintained for shocking events.

```lua
RemoveShockingEventSpawnBlockingAreas(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveShockingEventSpawnBlockingAreas()
```
