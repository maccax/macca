---
name: SpawnpointsGetSearchResult
kind: native
category: PED
status: stable
confidence: verified
---

# SpawnpointsGetSearchResult

Reads a spawn search result into three separate coordinates.

```lua
SpawnpointsGetSearchResult(resultIndex: integer): (number, number, number)
```

## Parameters

- `resultIndex` (integer): Index of the spawn-point result to read.

## Returns

- `outX` (number): X coordinate.
- `outY` (number): Y coordinate.
- `outZ` (number): Z coordinate.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local outX, outY, outZ = SpawnpointsGetSearchResult(0)
print(outX, outY, outZ)
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsStartSearch, SpawnpointsCancelSearch
