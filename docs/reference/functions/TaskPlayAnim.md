---
name: TaskPlayAnim
kind: function
category: TASK
status: stable
confidence: verified
---

# TaskPlayAnim

Plays an animation on a ped.

```lua
TaskPlayAnim(ped: Ped, dict: string, clip: string, blendIn?: number, blendOut?: number, duration?: integer, flag?: integer, phase?: number): void
```

## Parameters

- `ped` (Ped): The ped.
- `dict` (string): An animation dictionary of the game, loaded with RequestAnimDict.
- `clip` (string): The name of the clip.
- `blendIn` (number): Blend-in speed, 8.0 by default; 1000 is at once.
- `blendOut` (number): Blend-out speed, 8.0 by default; its sign does not matter.
- `duration` (integer): Milliseconds, -1 for the whole clip.
- `flag` (integer): Added together: 1 in a loop, 16 upper body only, 32 over walking. 49 is the three of them. The others do nothing.
- `phase` (number): Where to start, from 0 to 1.

## Returns

No return value.

## Notes

Client only. The dictionaries of the previous game do not exist in the game: the names change, the call does not. Nothing plays when the dictionary is not loaded. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local dict = 'gameplay@gestures@amb@jason@standing'
RequestAnimDict(dict)
while not HasAnimDictLoaded(dict) do Wait(0) end
TaskPlayAnim(PlayerPedId(), dict, 'j_greet_nod_001', 8.0, 8.0, -1, 49)
-- later
StopAnimTask(PlayerPedId(), dict, 'j_greet_nod_001', 1.0)
```

See also: RequestAnimDict, HasAnimDictLoaded, IsEntityPlayingAnim, StopAnimTask, PlayEntityScriptedAnim
