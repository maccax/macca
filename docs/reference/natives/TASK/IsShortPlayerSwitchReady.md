---
name: IsShortPlayerSwitchReady
kind: native
category: TASK
status: experimental
confidence: strong
---

# IsShortPlayerSwitchReady

Checks whether a short change of character has reached its ready state and meets the extra conditions.

```lua
IsShortPlayerSwitchReady(): boolean
```

## Returns

true when it is ready, otherwise false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsShortPlayerSwitchReady()
```
