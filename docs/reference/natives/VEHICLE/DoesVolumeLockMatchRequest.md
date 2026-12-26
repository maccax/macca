---
name: DoesVolumeLockMatchRequest
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# DoesVolumeLockMatchRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks if an existing lock matches the request area and filters.

```lua
DoesVolumeLockMatchRequest(request: bytes[80], useContext: boolean): boolean
```

## Parameters

- `request` (bytes[80]): Lock request block with a position or entity, radius, options and optional filter lists.
- `useContext` (boolean): True includes the current context in the filter.

## Returns

Checks if an existing lock matches the request area and filters.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesVolumeLockMatchRequest(request, useContext)
```
