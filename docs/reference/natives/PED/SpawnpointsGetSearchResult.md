---
name: SpawnpointsGetSearchResult
kind: native
category: PED
status: experimental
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

Client only.

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsStartSearch, SpawnpointsCancelSearch
