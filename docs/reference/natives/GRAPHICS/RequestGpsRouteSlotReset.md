---
name: RequestGpsRouteSlotReset
kind: native
category: GRAPHICS
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestGpsRouteSlotReset(0)
```
