---
name: RequestVolumeChannel
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# RequestVolumeChannel

Submits a request for a volume channel. Channels outside zero through twenty-four return zero.

```lua
RequestVolumeChannel(volumeId: integer, channel: uint32, enabled: boolean): uint32
```

## Parameters

- `volumeId` (integer): Volume to process.
- `channel` (uint32): Channel index from 0 to 24, used to form a single-bit mask.
- `enabled` (boolean): Switch passed to the operation.

## Returns

Unsigned 32-bit result.

## Notes

Client only. The current result markers cannot retrieve this unsigned result. The example discards it. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- zone: the number CreateVolumeByHash gave.
print(RequestVolumeChannel(zone, 0, true))
```
