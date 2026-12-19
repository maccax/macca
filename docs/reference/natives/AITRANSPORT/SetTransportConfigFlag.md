---
name: SetTransportConfigFlag
kind: native
category: AITRANSPORT
status: stable
confidence: strong
---

# SetTransportConfigFlag

Sets one configuration bit on a transport. Read the same flag to check the result.

```lua
SetTransportConfigFlag(transport: Entity, configFlag: integer, enabled: boolean): void
```

## Parameters

- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `configFlag` (integer): Index of the configuration bit, 0-96. The behaviour assigned to each bit is unconfirmed. Examples: 49, 48, 67, 60, 50, 56, 54, 77, 18, 57, 44, 0, 47, 51, 3, 27, 59, 72.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. configFlag goes from 0 to 96. Beyond that, nothing happens.

## Example

```lua
SetTransportConfigFlag(PlayerPedId(), 0, true)
```

See also: GetTransportConfigFlag
