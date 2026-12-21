---
name: RemoveVehicleMounts
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# RemoveVehicleMounts

Disables carrier mounts without the extra model check.

```lua
RemoveVehicleMounts(carrier: Entity): void
```

## Parameters

- `carrier` (Entity): Carrier vehicle equipped for this link.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
RemoveVehicleMounts(carrier)
```
