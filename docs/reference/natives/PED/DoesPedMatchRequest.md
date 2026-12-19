---
name: DoesPedMatchRequest
kind: native
category: PED
status: experimental
confidence: strong
---

# DoesPedMatchRequest

Tests the ped against an identifier. A low 16-bit value of 65535 fails the test.

```lua
DoesPedMatchRequest(ped: Ped, requestId: integer): boolean
```

## Parameters

- `ped` (Ped): Handle of the target ped.
- `requestId` (integer): Request token whose low sixteen bits must differ from 65535.

## Returns

Boolean. Tests the ped against an identifier.

## Notes

Experimental client call.
