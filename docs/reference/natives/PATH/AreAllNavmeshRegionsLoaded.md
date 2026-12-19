---
name: AreAllNavmeshRegionsLoaded
kind: native
category: PATH
status: stable
confidence: strong
---

# AreAllNavmeshRegionsLoaded

Checks whether all requested navigation mesh regions are loaded.

```lua
AreAllNavmeshRegionsLoaded(): boolean
```

## Returns

True if all requested navigation mesh regions are loaded, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(AreAllNavmeshRegionsLoaded())
```
