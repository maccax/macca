---
name: GetGpsRoutePointCountInSlot
kind: native
category: DRAW
status: stable
confidence: verified
---

# GetGpsRoutePointCountInSlot

Returns the number of GPS route points in the selected slot.

```lua
GetGpsRoutePointCountInSlot(slot: integer): integer
```

## Parameters

- `slot` (integer): GPS slot from 0 to 3.

## Returns

Returns the number of GPS route points in the selected slot.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetGpsRoutePointCountInSlot(0))
```
