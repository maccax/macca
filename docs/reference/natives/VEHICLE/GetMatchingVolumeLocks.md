---
name: GetMatchingVolumeLocks
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# GetMatchingVolumeLocks

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Writes the list of matching volume lock IDs and returns true if the list is available.

```lua
GetMatchingVolumeLocks(request: bytes[80]): (boolean, int64)
```

## Parameters

- `request` (bytes[80]): Lock request block with a position or entity, radius, options and optional filter lists.

## Returns

- `result` (boolean): Writes the list of matching volume lock IDs and returns true if the list is available.
- `locksOut` (int64): Slot that receives a managed list reference for the lock IDs. Unchanged if there are no matches.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetMatchingVolumeLocks(request)
```
