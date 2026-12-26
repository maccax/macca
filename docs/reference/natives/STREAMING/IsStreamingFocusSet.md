---
name: IsStreamingFocusSet
kind: native
category: STREAMING
status: stable
confidence: verified
---

# IsStreamingFocusSet

Checks whether world streaming has an explicit focus.

```lua
IsStreamingFocusSet(): boolean
```

## Returns

True if world streaming has an explicit focus.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsStreamingFocusSet())
```
