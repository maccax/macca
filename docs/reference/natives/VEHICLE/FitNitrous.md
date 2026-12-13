---
name: FitNitrous
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# FitNitrous

Fits a nitrous kit to the vehicle.

```lua
FitNitrous(vehicle: Vehicle, kitHash: Hash): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `kitHash` (Hash): Nitrous kit identifier. 0x587B20F4 is one known kit.

## Returns

No return value.

## Notes

Client only.

See also: SetNitrousLevel, HasNitrous
