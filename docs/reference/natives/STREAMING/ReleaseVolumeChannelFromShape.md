---
name: ReleaseVolumeChannelFromShape
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# ReleaseVolumeChannelFromShape

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Requests removal of a channel associated with the volume shape. An invalid channel or volume returns zero.

```lua
ReleaseVolumeChannelFromShape(volumeId: integer, channel: uint32, enabled: boolean): uint32
```

## Parameters

- `volumeId` (integer): Identifier of an existing volume.
- `channel` (uint32): Channel of the request to remove, from 0 to 24.
- `enabled` (boolean): Option matching the initial request.

## Returns

Requests removal of a channel associated with the volume shape. An invalid channel or volume returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeId: identifier of an existing volume
-- channel: channel of the request to remove, from 0 to 24
print(ReleaseVolumeChannelFromShape(volumeId, channel, true))
```
