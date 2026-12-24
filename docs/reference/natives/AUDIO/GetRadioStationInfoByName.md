---
name: GetRadioStationInfoByName
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetRadioStationInfoByName

Returns the information of a radio station.

```lua
GetRadioStationInfoByName(stationKey: Hash): bytes[24]
```

## Parameters

- `stationKey` (Hash): Station name key.

## Returns

- `info` (bytes[24]): The information, as the game keeps it.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. The stations are in [radio-stations.md](../../radio-stations.md).

## Example

```lua
print(GetRadioStationInfoByName(GetPlayerRadioStationNameHash()))
```
