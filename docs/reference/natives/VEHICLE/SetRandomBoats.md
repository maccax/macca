---
name: SetRandomBoats
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# SetRandomBoats

Enables or disables ambient boat traffic.

```lua
SetRandomBoats(enabled: boolean): void
```

## Parameters

- `enabled` (boolean): true enables the stated behaviour, false disables it.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetRandomBoats(true)
```

See also: SetVehicleDensityMultiplierThisFrame
