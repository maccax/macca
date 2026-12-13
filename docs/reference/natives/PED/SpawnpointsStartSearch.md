---
name: SpawnpointsStartSearch
kind: native
category: PED
status: experimental
confidence: guess
---

# SpawnpointsStartSearch

Starts a spawn-point search around a position.

```lua
SpawnpointsStartSearch(position: vector3, width: number, searchExtent: number, searchFlags: integer, searchScale: number, durationMs: integer, searchValueA: number, searchValueB: number): void
```

## Parameters

- `position` (vector3): World coordinates of the point, in world distance units.
- `width` (number): Width of the search area, in world distance units.
- `searchExtent` (number): Additional search extent parameter. Its interpretation and accepted range remain unconfirmed.
- `searchFlags` (integer): Additional search flags parameter. Its interpretation and accepted range remain unconfirmed.
- `searchScale` (number): Additional search scale parameter. Its interpretation and accepted range remain unconfirmed.
- `durationMs` (integer): Duration in milliseconds.
- `searchValueA` (number): Additional search value a parameter. Its interpretation and accepted range remain unconfirmed. Observed values include 0.
- `searchValueB` (number): Additional search value b parameter. Its interpretation and accepted range remain unconfirmed. Observed values include 0.

## Returns

No return value.

## Notes

Experimental.

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsGetSearchResult, SpawnpointsCancelSearch
