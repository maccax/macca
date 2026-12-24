---
name: SpawnpointsStartSearch
kind: native
category: PED
status: stable
confidence: probable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SpawnpointsStartSearch(GetEntityCoords(PlayerPedId()), 1.0, 1.0, 0, 1.0, 2000, 1.0, 1.0)
```

See also: SpawnpointsIsSearchActive, SpawnpointsIsSearchComplete, SpawnpointsIsSearchFailed, SpawnpointsGetSearchResult, SpawnpointsCancelSearch
