---
name: SetTransportConfigFlag
kind: native
category: AITRANSPORT
status: stable
confidence: verified
---

# SetTransportConfigFlag

Sets one configuration bit on a transport. Read the same flag to check the result.

```lua
SetTransportConfigFlag(transport: Entity, configFlag: integer, enabled: boolean): void
```

## Parameters

- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `configFlag` (integer): The setting of the vehicle, by its number, from 0 to 96: [numbers.md](../../numbers.md) says what those we know do, for example 27 (the player cannot get in).
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Checked in game on 25/12/2026 with 27: the player stays outside, with the key as with TaskEnterVehicle (three tries with the flag on, three with it off). configFlag goes from 0 to 96. Beyond that, nothing happens.

## Example

```lua
-- 27: nobody gets in this car
local function closed(car)
    SetTransportConfigFlag(car, 27, true)
end
```

See also: GetTransportConfigFlag
