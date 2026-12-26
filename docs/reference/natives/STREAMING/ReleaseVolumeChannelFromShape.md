---
name: ReleaseVolumeChannelFromShape
kind: native
category: STREAMING
status: stable
confidence: strong
---

# ReleaseVolumeChannelFromShape

Requests removal of a channel associated with the volume shape. An invalid channel or volume returns zero.

```lua
ReleaseVolumeChannelFromShape(volumeId: integer, channel: uint32, enabled: boolean): uint32
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `channel` (uint32): Channel of the request to remove, from 0 to 24.
- `enabled` (boolean): Option matching the initial request.

## Returns

The channel removal request result, or 0 for an invalid channel or volume.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ReleaseVolumeChannelFromShape(0, 0, true))
```
