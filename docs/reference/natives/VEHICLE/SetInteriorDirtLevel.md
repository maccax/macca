---
name: SetInteriorDirtLevel
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# SetInteriorDirtLevel

Sets the dirt level inside the vehicle. Values outside 0 to 1 are ignored.

```lua
SetInteriorDirtLevel(vehicle: Vehicle, dirtFraction: number): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.
- `dirtFraction` (number): Interior dirt fraction, 0.0 clean to 1.0 at the upper limit.

## Returns

No return value.

## Notes

Client only.
