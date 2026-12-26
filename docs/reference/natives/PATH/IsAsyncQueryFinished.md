---
name: IsAsyncQueryFinished
kind: native
category: PATH
status: stable
confidence: strong
---

# IsAsyncQueryFinished

Returns true when the query has finished or no longer exists. Results are not guaranteed.

```lua
IsAsyncQueryFinished(queryId: integer): boolean
```

## Parameters

- `queryId` (integer): ID of the asynchronous query being tracked.

## Returns

True if the query has finished or no longer exists, even without results.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsAsyncQueryFinished(0))
```
