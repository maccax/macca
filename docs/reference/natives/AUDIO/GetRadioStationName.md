---
name: GetRadioStationName
kind: native
category: AUDIO
status: experimental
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

Client only.
