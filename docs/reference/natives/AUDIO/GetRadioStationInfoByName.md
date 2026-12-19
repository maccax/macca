---
name: GetRadioStationInfoByName
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetRadioStationInfoByName

Copies the information associated with a radio station key.

```lua
GetRadioStationInfoByName(stationKey: Hash): bytes[24]
```

## Parameters

- `stationKey` (Hash): Station name key.

## Returns

- `info` (bytes[24]): info

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local info = GetRadioStationInfoByName(stationKey)
print(info)
```
