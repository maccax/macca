---
name: Unnamed_15533
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# Unnamed_15533

Applies one of the game's fixed preparations (paint, livery, parts) to a vehicle already created.

```lua
Unnamed_15533(vehicle: Vehicle, presetHash: Hash): void
```

## Parameters

- `vehicle` (Vehicle): A vehicle already created.
- `presetHash` (Hash): Key of one of the game's fixed preparations, as for the preparation argument of CreateVehicle.

## Returns

No return value.

## Notes

Client only. Experimental: a server on your own PC, called by number with Macca.InvokeNative. Read in the game's code (reverse study of 18/12/2026, one call site), not yet tried in game.

## Example

```lua
Macca.InvokeNative(15533, Macca.EntityRef(vehicle), preset)
```

See also: CreateVehicle

Nobody knows its real name yet: `Unnamed_15533` is a placeholder. An idea? Open an issue.
