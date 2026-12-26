---
name: TryGetAsyncQueryResults
kind: native
category: TASK
status: stable
confidence: verified
---

# TryGetAsyncQueryResults

Gives the results of an asynchronous query, once there are some.

```lua
TryGetAsyncQueryResults(asyncQueryId: integer): (boolean, table)
```

## Parameters

- `asyncQueryId` (integer): Existing asynchronous query ID, before release.

## Returns

- `ready` (boolean): True when there are results; false when the query is missing or has none.
- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- query: the ID of an asynchronous query
local ready, results = TryGetAsyncQueryResults(query)
if ready then print(#results) end
```
