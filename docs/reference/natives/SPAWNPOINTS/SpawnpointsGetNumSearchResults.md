---
name: SpawnpointsGetNumSearchResults
kind: native
category: SPAWNPOINTS
status: stable
confidence: strong
---

# SpawnpointsGetNumSearchResults

Returns the number of results from the spawn-point search.

```lua
SpawnpointsGetNumSearchResults(): integer
```

## Returns

The number of results from the spawn-point search.

## Notes

Client only.

## Example

```lua
print(SpawnpointsGetNumSearchResults())
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchFailed
