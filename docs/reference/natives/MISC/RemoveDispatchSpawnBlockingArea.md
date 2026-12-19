---
name: RemoveDispatchSpawnBlockingArea
kind: native
category: MISC
status: stable
confidence: strong
---

# RemoveDispatchSpawnBlockingArea

Removes the specified dispatch spawn exclusion.

```lua
RemoveDispatchSpawnBlockingArea(blockingArea: integer): void
```

## Parameters

- `blockingArea` (integer): Exclusion slot from 0 through 15. Other indices are ignored.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveDispatchSpawnBlockingArea(0)
```
