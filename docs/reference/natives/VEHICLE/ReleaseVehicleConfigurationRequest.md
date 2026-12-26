---
name: ReleaseVehicleConfigurationRequest
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# ReleaseVehicleConfigurationRequest

Releases a temporary vehicle configuration request.

```lua
ReleaseVehicleConfigurationRequest(requestId: integer): void
```

## Parameters

- `requestId` (integer): Temporary request ID allocated for this configuration.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseVehicleConfigurationRequest(0)
```
