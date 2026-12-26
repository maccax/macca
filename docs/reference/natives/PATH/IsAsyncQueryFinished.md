---
name: IsAsyncQueryFinished
kind: native
category: PATH
status: experimental
confidence: strong
---

# IsAsyncQueryFinished

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns true when the query has finished or no longer exists. Results are not guaranteed.

```lua
IsAsyncQueryFinished(queryId: integer): boolean
```

## Parameters

- `queryId` (integer): ID of the asynchronous query being tracked.

## Returns

Returns true when the query has finished or no longer exists. Results are not guaranteed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- queryId: iD of the asynchronous query being tracked
print(IsAsyncQueryFinished(queryId))
```
