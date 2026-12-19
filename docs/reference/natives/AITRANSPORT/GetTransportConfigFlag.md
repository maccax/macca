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
- `configFlag` (integer): Index of the configuration bit, 0-96. The behaviour assigned to each bit is unconfirmed. Examples: 44, 66, 54, 77, 50, 79.

## Returns

True when the selected bit is set.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTransportConfigFlag(PlayerPedId(), 0))
```

See also: SetTransportConfigFlag
