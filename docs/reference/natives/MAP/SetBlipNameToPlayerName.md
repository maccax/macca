---
name: SetBlipNameToPlayerName
kind: native
category: MAP
status: experimental
confidence: probable
---

# SetBlipNameToPlayerName

Uses the designated player’s display name as the marker label.

```lua
SetBlipNameToPlayerName(blip: integer, playerIndex: uint32): void
```

## Parameters

- `blip` (integer): Handle of a map marker, as returned when a marker is created.
- `playerIndex` (uint32): Player number used for the displayed name. Only the low byte is consumed.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
