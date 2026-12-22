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

Client only. Seen in game on 22/12/2026. It does not count the ground of a place put there by a layer (see NavmeshActivateSwap).

## Example

```lua
print(AreAllNavmeshRegionsLoaded())
```
