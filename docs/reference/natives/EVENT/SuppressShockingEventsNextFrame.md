---
name: SuppressShockingEventsNextFrame
kind: native
category: EVENT
status: stable
confidence: strong
---

# SuppressShockingEventsNextFrame

Requests suppression of shocking events for the next frame.

```lua
SuppressShockingEventsNextFrame(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SuppressShockingEventsNextFrame()
```
