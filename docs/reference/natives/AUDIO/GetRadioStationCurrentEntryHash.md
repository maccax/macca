---
name: GetRadioStationCurrentEntryHash
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# GetRadioStationCurrentEntryHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the key of the station's current broadcast entry or zero when missing.

```lua
GetRadioStationCurrentEntryHash(stationKey: Hash): Hash
```

## Parameters

- `stationKey` (Hash): Radio station key.

## Returns

Reads the key of the station's current broadcast entry or zero when missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- stationKey: radio station key
print(GetRadioStationCurrentEntryHash(stationKey))
```
