---
name: RequestGpsRouteSlotReset
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# RequestGpsRouteSlotReset

Requests a reset of a GPS route slot unless one is already pending.

```lua
RequestGpsRouteSlotReset(slot: integer): void
```

## Parameters

- `slot` (integer): Owned GPS slot from 0 to 3.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RequestGpsRouteSlotReset(slot)
```
