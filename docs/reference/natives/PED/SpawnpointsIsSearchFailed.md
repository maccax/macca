---
name: SpawnpointsIsSearchFailed
kind: native
category: PED
status: stable
confidence: strong
---

# SpawnpointsIsSearchFailed

Checks whether the spawn-point search has failed.

```lua
SpawnpointsIsSearchFailed(): boolean
```

## Returns

true if the spawn-point search has failed, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SpawnpointsIsSearchFailed())
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsGetSearchResult, SpawnpointsStartSearch, SpawnpointsCancelSearch
