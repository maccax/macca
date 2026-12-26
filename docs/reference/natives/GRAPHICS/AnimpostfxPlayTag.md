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

- `tagHash` (Hash): The effect, by its name or its hash. The 22 that show are in the notes.

## Returns

No return value.

## Notes

Client only: only this player sees it. Drawn by the graphics card: far cheaper than a page over the whole screen. The 22 effects that show, played one by one in game on 26/12/2026. Equipment: 'Equipment_ScopeBinoculars' (binoculars), 'Equipment_ScopeSniper' (sniper scope). Player: 'Player_BulletTime' (slow motion), 'Player_HealthAdrenalinShot' (adrenaline shot), 'Player_HealthHit' (taking a hit), 'Player_HealthLow' (low health), 'Player_HealthLowCritical' (critical health), 'Player_MeleeDodge' (dodge in a fight), 'Player_PedKill' (kill). Vehicles: 'Vehicle_FuelBoost' (fuel boost), 'Vehicle_NitrousBoost' (nitrous boost). Transition: 'Transition_KillCam' (kill camera). Interface: 'HUD_PauseMenu' (pause menu). Missions: 'Game_MeditationDistractionLoss' (meditation, focus lost), 'Game_MeditationEndFail' (meditation, failed), 'Mission_BilFinale_SpecialFocus' (last mission, special focus), 'Mission_BilFun_ClubDrugs' (club and drugs), 'Mission_BilHouseAtt_Concussion' (house attacked, concussion), 'Mission_IEUFOAbductionDamageFireRoom' (UFO, burning room), 'Mission_IEUFOAbductionDamageRadiationRoom' (UFO, radioactive room), 'Mission_MoneyEscort_Molly' (night out, ecstasy), 'Mission_RusWheel_JasonInjured' (Jason injured). The other names of the group "Screen effects" of [screen-filters.md](../../screen-filters.md) are filters, not effects: they go to SetTimecycleModifier.

## Example

```lua
AnimpostfxPlayTag('Player_HealthLowCritical')
Wait(4000)
AnimpostfxStopTag('Player_HealthLowCritical')
```

See also: AnimpostfxStopTag, AnimpostfxGetStackhash, AnimpostfxStopAll, SetTimecycleModifier
