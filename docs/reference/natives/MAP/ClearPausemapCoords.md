---
name: ClearPausemapCoords
kind: native
category: MAP
status: stable
confidence: strong
---

# ClearPausemapCoords

Clears the script-defined pause map center.

```lua
ClearPausemapCoords(): void
```

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPausemapCoords()
```
