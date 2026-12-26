---
name: RequestVolumeChannelById
kind: native
category: PATHFIND
status: stable
confidence: strong
---

# RequestVolumeChannelById

Registers a request for a volume, on a channel from 0 to 24, and returns the identifier of the request.

```lua
RequestVolumeChannelById(volumeId: integer, channel: uint32, enabled: boolean): uint32
```

## Parameters

- `volumeId` (integer): Existing volume for the request.
- `channel` (uint32): Channel from 0 through 24.
- `enabled` (boolean): Option sent with the channel mask.

## Returns

A value of type uint32.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(RequestVolumeChannelById(zone, 0, true))
```
