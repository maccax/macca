---
name: BlipAddForVolume
kind: native
category: MAP
status: stable
confidence: verified
---

# BlipAddForVolume

Creates a map marker for a volume. An unresolved volume gives a zero handle.

```lua
BlipAddForVolume(styleHash: Hash, volume: integer, markerSwitch: boolean): integer
```

## Parameters

- `styleHash` (Hash): Name key of a map marker style. Observed examples include 0x3ED1133E.
- `volume` (integer): Handle of a world volume, as returned by a volume creation call.
- `markerSwitch` (boolean): Switch forwarded to the marker or map operation. Its visual effect remains unconfirmed. Observed examples include false.

## Returns

A handle for the new map marker.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(BlipAddForVolume(styleHash, zone, true))
```
