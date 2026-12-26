---
name: ClearItemDisplayEntries
kind: native
category: HUD
status: stable
confidence: verified
---

# ClearItemDisplayEntries

Clears the entries in the current item display list.

```lua
ClearItemDisplayEntries(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearItemDisplayEntries()
```
