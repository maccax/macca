---
name: IsPackedRequestReady
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# IsPackedRequestReady

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the identified request has reached the state expected before removal.

```lua
IsPackedRequestReady(packedId: integer): boolean
```

## Parameters

- `packedId` (integer): Composite ID supplied by the manager.

## Returns

Checks whether the identified request has reached the state expected before removal.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- packedId: composite ID supplied by the manager
print(IsPackedRequestReady(packedId))
```
