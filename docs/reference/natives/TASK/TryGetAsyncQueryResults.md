---
name: TryGetAsyncQueryResults
kind: native
category: TASK
status: experimental
confidence: verified
---

# TryGetAsyncQueryResults

Copies available asynchronous query results into a managed list. Returns false if the query is missing or has no results.

```lua
TryGetAsyncQueryResults(asyncQueryId: integer, queryList: int64): (boolean, int64)
```

## Parameters

- `asyncQueryId` (integer): Existing asynchronous query ID, before release.
- `queryList` (int64): Writable reference to a compatible managed list, initialized to zero or already valid.

## Returns

- `result` (boolean): Copies available asynchronous query results into a managed list. Returns false if the query is missing or has no results.
- `queryList` (int64): Writable reference to a compatible managed list, initialized to zero or already valid.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetAsyncQueryResults(asyncQueryId, queryList)
```
