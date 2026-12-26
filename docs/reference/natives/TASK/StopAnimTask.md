---
name: StopAnimTask
kind: native
category: TASK
status: stable
confidence: strong
---

# StopAnimTask

Stops a specific animation task for the ped.

```lua
StopAnimTask(ped: Ped, dictionaryHash: Hash, animationHash: Hash, blendOutSpeed: number): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `dictionaryHash` (Hash): 32-bit identifier of the animation dictionary.
- `animationHash` (Hash): 32-bit identifier of the animation clip.
- `blendOutSpeed` (number): Blend-out setting for stopping the clip. Its units are not confirmed yet. Seen in the game: 0.125.

## Returns

No return value.

## Notes

Client only. Both animation identifiers are 32-bit codes. The last argument is a float. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- dict, clip: what the ped is playing
local function stop(ped, dict, clip)
    StopAnimTask(ped, dict, clip, 0.125)
end
```
