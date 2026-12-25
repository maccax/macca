---
name: RequestAmbientPopulationChannelClear
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# RequestAmbientPopulationChannelClear

Requests clearing the selected ambient population channel.

```lua
RequestAmbientPopulationChannelClear(channel: uint32): void
```

## Parameters

- `channel` (uint32): Ambient population channel from 0 to 3.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- channel: ambient population channel from 0 to 3
RequestAmbientPopulationChannelClear(channel)
```
