---
name: GetRadioStationName
kind: native
category: AUDIO
status: stable
confidence: strong
---

# GetRadioStationName

Returns the numeric name key for the selected radio station.

```lua
GetRadioStationName(stationIndex: integer): Hash
```

## Parameters

- `stationIndex` (integer): Zero-based station index, compared with the station table size before lookup.

## Returns

The 32-bit station name key. A station without a name record can give zero.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetRadioStationName(0))
```
