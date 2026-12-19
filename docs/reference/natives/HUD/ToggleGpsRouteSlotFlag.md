---
name: ToggleGpsRouteSlotFlag
kind: native
category: HUD
status: stable
confidence: verified
---

# ToggleGpsRouteSlotFlag

Toggles a GPS flag on an active route slot owned by the current context. Its visible effect is unknown.

```lua
ToggleGpsRouteSlotFlag(slot: integer): void
```

## Parameters

- `slot` (integer): Owned active GPS route slot, from 0 to 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ToggleGpsRouteSlotFlag(0)
```
