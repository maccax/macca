---
name: HasActiveLaunchLink
kind: native
category: CAMERA
status: stable
confidence: verified
---

# HasActiveLaunchLink

Checks whether there is a link in the active launch slot.

```lua
HasActiveLaunchLink(): boolean
```

## Returns

True if the active launch slot contains a link.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasActiveLaunchLink())
```
