---
name: AnimpostfxPlayTag
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# AnimpostfxPlayTag

Plays an effect of the game over the whole picture, with its own movement: a pulse, a flash, a blur.

```lua
AnimpostfxPlayTag(tagHash: Hash): void
```

## Parameters

- `tagHash` (Hash): The effect, by its name or its hash. Seen in game: 'Player_HealthLowCritical', 'Player_HealthAdrenalinShot', 'Player_MeleeDodge', 'Player_BulletTime', 'Vehicle_NitrousBoost', 'Transition_KillCam' and 'Mission_BilFinale_SpecialFocus'. The other names of the group "Screen effects" of [screen-filters.md](../../screen-filters.md) are worth a try.

## Returns

No return value.

## Notes

Client only: only this player sees it. Seen in game on 22/12/2026. Drawn by the graphics card: far cheaper than a page over the whole screen.

## Example

```lua
AnimpostfxPlayTag('Player_HealthLowCritical')
Wait(4000)
AnimpostfxStopTag('Player_HealthLowCritical')
```

See also: AnimpostfxStopTag, AnimpostfxGetStackhash, AnimpostfxStopAll, SetTimecycleModifier
