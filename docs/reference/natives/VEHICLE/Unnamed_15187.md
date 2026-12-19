---
name: Unnamed_15187
kind: native
category: VEHICLE
status: experimental
confidence: strong
---

# Unnamed_15187

Reads a second integer property of a vehicle modification definition when its state is 1. A missing definition yields minus one.

```lua
Unnamed_15187(modCode: uint32): integer
```

## Parameters

- `modCode` (uint32): Code identifying a vehicle modification definition.

## Returns

Integer property for a definition in state 1, otherwise -1.

## Notes

Experimental client call.

See also: GetVehicleModCategory

Nobody knows its real name yet: `Unnamed_15187` is a placeholder. An idea? Open an issue.
