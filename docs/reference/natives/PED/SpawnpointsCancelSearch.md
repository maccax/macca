---
name: SpawnpointsCancelSearch
kind: native
category: PED
status: stable
confidence: strong
---

# SpawnpointsCancelSearch

Cancels the current spawn-point search.

```lua
SpawnpointsCancelSearch(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SpawnpointsCancelSearch()
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsGetSearchResult, SpawnpointsStartSearch
