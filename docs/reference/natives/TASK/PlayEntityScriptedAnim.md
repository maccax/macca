---
name: PlayEntityScriptedAnim
kind: native
category: TASK
status: stable
confidence: verified
---

# PlayEntityScriptedAnim

Plays an animation clip on an entity, from an animation object. Load the dictionary first.

```lua
PlayEntityScriptedAnim(entity: Entity, anim: table): void
```

## Parameters

- `entity` (Entity): The ped or entity to animate.
- `anim` (table): What to play, and how. Its fields are below. Bytes made with string.pack still work.

### The fields of `anim`

| Field | Type | Without it | Meaning |
|---|---|---|---|
| `dict` | name or hash | required | The dictionary. Load it first (RequestAnimDict). |
| `clip` | name or hash | required | The clip in that dictionary. |
| `start` | number | 0 | Where it starts, from 0.0 to 1.0. |
| `rate` | number | 1 | Its speed: 2.0 is twice as fast. |
| `weight` | number | 1 | How much it counts against the movement under it, from 0.0 to 1.0. |
| `filter` | name or hash | 0 | The bones it moves: 'upperbody_filter' for the upper body, 0 for all. |
| `blendIn` | number | 0.125 | How long it takes to come in, in seconds. |
| `blendOut` | number | 0.125 | How long it takes to leave, in seconds. |
| `duration` | integer | -1 | Stops after that many milliseconds; -1: at its end. |
| `loop` | true or false |  | true: it starts again at its end, until StopEntityAnim. |
| `hold` | true or false |  | true: it keeps its last image, until StopEntityAnim. |
| `overlay` | true or false |  | true: over what the body does, walking included. With filter for the upper body. |
| `origin` | vector3 |  | The place around which clips made to be played together were recorded: the same for each. The game puts the entity where its clip says. |
| `heading` | number |  | With origin: which way the whole scene faces, in degrees. |

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: Jason's and Lucia's gestures play; with filter = 'upperbody_filter' and overlay = true, only the upper body moves; blends of 0.5 and 0.6 are smoother than 0.125. Do not start it every frame. A ped that gets out of a vehicle is not done when GetVehiclePedIsUsing returns 0. Seen in game on 23/12/2026: its tasks cleared and its place changed at that moment, the game cancels its animations on their first frame for about two seconds. Wait until GetIsTaskActive(ped, 2) is false first. An animation played over the body (overlay) is cut when TaskGoToEntity reaches its target: play it again (seen in game on 23/12/2026). Clips made to be played together (a handshake, a haircut) share an origin: start them in the same frame with the same origin and heading, and the game puts each one where it belongs. The other players see such a scene in place too, each character within 3 cm (seen in game on 25/12/2026). A gesture with the whole body (without overlay) takes the place of the walk: some move the ped by themselves, and the player who plays one aims but cannot fire (seen in game on 24/12/2026).

## Example

```lua
-- Jason's nod, the upper body only, while he walks.
local dict = 'gameplay@gestures@amb@jason@standing'
RequestAnimDict(dict)
while not HasAnimDictLoaded(dict) do Wait(0) end
PlayEntityScriptedAnim(PlayerPedId(), { dict = dict, clip = 'j_greet_nod_001', filter = 'upperbody_filter', overlay = true, blendIn = 0.5, blendOut = 0.6 })
```

See also: StopAnimTask, IsEntityPlayingAnim
