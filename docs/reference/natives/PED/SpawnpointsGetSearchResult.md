---
name: SpawnpointsGetSearchResult
kind: native
category: PED
status: experimental
confidence: guess
---

# SpawnpointsGetSearchResult

Reads a spawn search result into three separate coordinates.

```lua
SpawnpointsGetSearchResult(resultIndex: integer, outX: out<number>, outY: out<number>, outZ: out<number>): void
```

## Parameters

- `resultIndex` (integer): Index of the spawn-point result to read.
- `outX` (out<number>): Writable output for the X component.
- `outY` (out<number>): Writable output for the Y component.
- `outZ` (out<number>): Writable output for the Z component.

## Returns

No return value.

## Notes

Native contract only. The Lua binding cannot supply the required writable storage.

## Example

```lua
-- Writable storage is required by SpawnpointsGetSearchResult.
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsStartSearch, SpawnpointsCancelSearch
