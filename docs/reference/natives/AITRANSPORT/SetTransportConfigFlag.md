---
name: SetTransportConfigFlag
kind: native
category: AITRANSPORT
status: experimental
confidence: strong
---

# SetTransportConfigFlag

Sets one configuration bit on a transport. Read the same flag to check the result.

```lua
SetTransportConfigFlag(transport: Entity, configFlag: integer, enabled: boolean): void
```

## Parameters

- `transport` (Entity): Live transport entity whose seats or configuration are being used.
- `configFlag` (integer): Index of the configuration bit, 0 to 96. The behaviour assigned to each bit is unconfirmed. Examples: 49, 48, 67, 60, 50, 56, 54, 77, 18, 57, 44, 0, 47, 51, 3, 27, 59, 72.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only.

See also: GetTransportConfigFlag
