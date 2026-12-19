---
name: ReleaseAsyncQuery
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ReleaseAsyncQuery

Requests release of an asynchronous query after its results have been retrieved. The exact time of invalidation is unclear.

```lua
ReleaseAsyncQuery(queryId: integer): void
```

## Parameters

- `queryId` (integer): Identifier of the asynchronous query to resolve.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseAsyncQuery(0)
```
