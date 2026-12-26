---
name: IsLaunchLinkPending
kind: native
category: CLOCK
status: stable
confidence: strong
---

# IsLaunchLinkPending

Checks whether a launch link is pending.

```lua
IsLaunchLinkPending(): boolean
```

## Returns

True if a launch link is pending.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsLaunchLinkPending())
```
