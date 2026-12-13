---
name: SetCargoCompartmentOpen
kind: native
category: VEHICLE
status: experimental
confidence: probable
---

# SetCargoCompartmentOpen

Requests opening or closing of a vehicle cargo compartment.

```lua
SetCargoCompartmentOpen(vehicle: Vehicle, open: boolean, immediate: boolean, compartmentIndex: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or act on. Use the actual vehicle handle.
- `open` (boolean): Requests the open state. Accepts true or false.
- `immediate` (boolean): Requests an immediate transition. Accepts true or false.
- `compartmentIndex` (integer): Selector for the cargo compartment. Observed values include -1.

## Returns

No return value.

## Notes

Client only.
