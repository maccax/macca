---
name: RequestWorldStateUpdate
kind: native
category: UNKNOWN
status: stable
confidence: verified
---

# RequestWorldStateUpdate

Requests processing of pending world state changes on an upcoming update.

```lua
RequestWorldStateUpdate(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestWorldStateUpdate()
```
