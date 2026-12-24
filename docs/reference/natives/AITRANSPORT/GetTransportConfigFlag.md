---
name: GetTransportConfigFlag
kind: native
category: AITRANSPORT
status: stable
confidence: verified
---

# GetTransportConfigFlag

Reads a transport configuration bit. False is also returned for an invalid index or an unavailable transport.

```lua
GetTransportConfigFlag(transport: Entity, configFlag: integer): boolean
```

## Parameters

- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `configFlag` (integer): The setting of the vehicle, by its number, from 0 to 96: [numbers.md](../../numbers.md) says what those we know do, for example 27 (the player cannot get in).

## Returns

True when the selected bit is set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- 27: is the player kept out of this car?
print(GetTransportConfigFlag(GetVehiclePedIsUsing(PlayerPedId()), 27))
```

See also: SetTransportConfigFlag
