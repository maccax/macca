---
name: SpawnpointsIsSearchActive
kind: native
category: PED
status: stable
confidence: strong
---

# SpawnpointsIsSearchActive

Checks whether a spawn-point search is active.

```lua
SpawnpointsIsSearchActive(): boolean
```

## Returns

true if a spawn-point search is active, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SpawnpointsIsSearchActive())
```

See also: SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsGetSearchResult, SpawnpointsStartSearch, SpawnpointsCancelSearch
