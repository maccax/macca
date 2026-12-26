---
name: IsPackedRequestReady
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# IsPackedRequestReady

Checks whether the identified request has reached the state expected before removal.

```lua
IsPackedRequestReady(packedId: integer): boolean
```

## Parameters

- `packedId` (integer): Composite ID supplied by the manager.

## Returns

True if the request has reached the state required for removal.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPackedRequestReady(0))
```
