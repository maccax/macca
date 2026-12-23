---
name: CreateVehicle
kind: native
category: VEHICLE
status: requires-vm-setting
confidence: verified
---

# CreateVehicle

Queues vehicle creation from a packed request.

> In a script, `CreateVehicle(...)` is [the function of Macca](../../functions/CreateVehicle.md). This page is the native of the game that has the same name.

```lua
CreateVehicle(requestData: bytes[96], context: int64, taskToken: uint32): int64
```

## Parameters

- `requestData` (bytes[96]): 96-byte vehicle creation descriptor. Contains the model, world position and heading in radians.
- `context` (int64): Context value of the owning script for this request. The public calls do not supply a context builder.
- `taskToken` (uint32): Task token issued for the owning game script and request type.

## Returns

The vehicle creation request ID.

## Notes

Client only. Requires the game script VM setting and an active script VM. The global CreateVehicle calls the model-based layer function. This descriptor form uses Macca.InvokeNative with the registered name and returns a task ID. It requires a valid owner token.

## Example

```lua
local function requestVehicle(requestData, context, taskToken)
    return Macca.InvokeNative("CreateVehicle", requestData, context, taskToken, Macca.ResultAsLong())
end
```

See also: CreateVehicle (layer), GetPedInVehicleSeat, GetVehiclePrimarySeatIndex
