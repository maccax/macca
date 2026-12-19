---
name: UnlockMinimapAngle
kind: native
category: MAP
status: stable
confidence: strong
---

# UnlockMinimapAngle

Releases the minimap's fixed orientation.

```lua
UnlockMinimapAngle(): void
```

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
UnlockMinimapAngle()
```
