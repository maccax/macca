---
name: SpawnpointsIsSearchComplete
kind: native
category: PED
status: stable
confidence: strong
---

# SpawnpointsIsSearchComplete

Checks whether the spawn-point search is complete.

```lua
SpawnpointsIsSearchComplete(): boolean
```

## Returns

true if the spawn-point search is complete, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SpawnpointsIsSearchComplete())
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchFailed, SpawnpointsGetSearchResult, SpawnpointsStartSearch, SpawnpointsCancelSearch
