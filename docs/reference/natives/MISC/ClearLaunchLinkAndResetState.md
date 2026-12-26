---
name: ClearLaunchLinkAndResetState
kind: native
category: MISC
status: stable
confidence: verified
---

# ClearLaunchLinkAndResetState

Finishes the current launch link and resets its indicator before advancing the queue.

```lua
ClearLaunchLinkAndResetState(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearLaunchLinkAndResetState()
```
