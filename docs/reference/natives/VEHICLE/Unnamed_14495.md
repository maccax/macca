---
name: Unnamed_14495
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# Unnamed_14495

Sends a selected mode and options to a vehicle component. Modes above 2 fall back to 0.

```lua
Unnamed_14495(vehicle: Vehicle, entryCode: uint32, enabled: boolean, mode: uint32, option: integer): void
```

## Parameters

- `vehicle` (Vehicle): Live vehicle reference.
- `entryCode` (uint32): Key of the entry in the selected collection.
- `enabled` (boolean): Switch passed to the operation. Observed literals include 0, 1.
- `mode` (uint32): Selects the processing branch. Observed literals include 0.
- `option` (integer): Switch that selects a processing path. Its gameplay meaning is unresolved. Observed literals include 0.

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14495` is a placeholder. An idea? Open an issue.
