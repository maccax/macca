---
name: ReleaseAsyncQuery
kind: native
category: SCRIPT
status: experimental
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

Experimental client call.
