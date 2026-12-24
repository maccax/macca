---
name: RequestVolumeChannelFromShape
kind: native
category: POPULATION
status: stable
confidence: strong
---

# RequestVolumeChannelFromShape

Registers a spatial record with a selected channel from 0 to 24. An invalid record or channel yields zero.

```lua
RequestVolumeChannelFromShape(volumeId: integer, channel: uint32, enabled: boolean): uint32
```

## Parameters

- `volumeId` (integer): Volume whose shape is used for the request.
- `channel` (uint32): Channel from 0 through 24.
- `enabled` (boolean): Option sent with the request.

## Returns

A value of type uint32.

## Notes

Client only. The client has no matching result marker for this type. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(RequestVolumeChannelFromShape(zone, 0, true))
```
