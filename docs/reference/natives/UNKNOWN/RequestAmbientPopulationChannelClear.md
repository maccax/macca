---
name: RequestAmbientPopulationChannelClear
kind: native
category: UNKNOWN
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestAmbientPopulationChannelClear(0)
```
