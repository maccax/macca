---
name: SetRandomBoats
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetRandomBoats

Enables or disables ambient boat traffic.

```lua
SetRandomBoats(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true lets the boats of the traffic sail, false does not.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetRandomBoats(true)
```

See also: SetVehicleDensityMultiplierThisFrame
