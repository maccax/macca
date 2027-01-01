# Camera shakes

The 185 shakes of the game, for [ShakeGameplayCam](natives/CAM/ShakeGameplayCam.md) and [ShakeCam](natives/CAM/ShakeCam.md). The strength is the widest
turn of the view on one axis, in degrees, during the first half second with an amplitude of 1.0: 0.2 can hardly be seen, 5 throws the view around. Half the amplitude is half of it. A slow shake
takes several seconds to build up, and ends up stronger than its number: the drunk one goes from 1.3 to 2.7 degrees, the bobbing of the water from nothing to 2.6. Most go on until
[StopGameplayCamShaking](natives/CAM/StopGameplayCamShaking.md).

```lua
-- client: a blow to the head
ShakeGameplayCam('MELEE_KNOCKOUT_SHAKE', 0.6)
```

## Moods and states

| Name | When the game uses it | Strength |
|---|---|---|
| `VIBRATE_SHAKE` | Vibration | 0.1 |
| `JOLT_SHAKE` | Jolt | 6.0 |
| `KILL_SHOT_SHAKE` | Kill shot | 2.6 |
| `TASER_SHAKE` | Hit by a taser | 1.2 |
| `DEFAULT_KILL_EFFECT_SHAKE` | Kill, usual effect | 0.1 |
| `DRUNK_SHAKE` | Drunk | 2.1 |
| `DEATH_FAIL_IN_EFFECT_SHAKE` | Death, start | 12.3 |
| `LOW_HEALTH_SHAKE` | Low health | 0.3 |
| `FLASHBANG_SHAKE` | Flashbang | 2.7 |
| `DEATH_FAIL_OUT_EFFECT_SHAKE` | Death, end | 30.1 |
| `DANCING_SHAKE` | Dancing | 2.3 |

## Hits and falls

| Name | When the game uses it | Strength |
|---|---|---|
| `MELEE_KNOCKOUT_SHAKE` | Knockout | 3.0 |
| `HIGH_FALL_SHAKE` | High fall | 2.6 |
| `DOOR_BARGE_SHAKE` | Barging through a door | 6.3 |
| `FPS_MELEE_HIT_SHAKE` | Hit in a fight, first person | 11.2 |
| `HIGH_FALL_IMPACT_SHAKE` | High fall, landing | 7.1 |
| `MELEE_IMPACT_SHAKE` | Hit in a fight | 1.3 |
| `TACKLE_IMPACT_SHAKE` | Tackle | 4.7 |
| `MELEE_KNOCKOUT_LEFT_SHAKE` | Knockout, from the left | 7.6 |
| `MELEE_IMPACT_RIGHT_SHAKE` | Hit in a fight, from the right | 6.3 |
| `MELEE_KNOCKOUT_RIGHT_SHAKE` | Knockout, from the right | 7.7 |
| `MELEE_IMPACT_LEFT_SHAKE` | Hit in a fight, from the left | 6.8 |
| `GROUND_IMPACT_SHAKE` | Hitting the ground | 5.9 |

## Movement

| Name | When the game uses it | Strength |
|---|---|---|
| `FISHING_STRUGGLE_SHAKE` | Fishing, the fish pulls | 13.2 |
| `HIGH_DIVE_SHAKE` | High dive | 1.8 |
| `DIVE_IMPACT_SHAKE` | Dive, hitting the water | 1.4 |
| `FOLIAGE_RIGHT_SHAKE` | Through plants, on the right | 1.0 |
| `FOLLOW_SWIM_SHAKE` | Swimming | 1.3 |
| `FOLIAGE_LEFT_SHAKE` | Through plants, on the left | 1.0 |
| `COVER_SLIDE_SHAKE` | Sliding into cover | 1.0 |
| `COVER_ENTRY_SHAKE` | Getting into cover | 2.7 |
| `LEDGE_GRAB_SHAKE` | Grabbing a ledge | 8.1 |
| `FISHING_IDLE_SHAKE` | Fishing, waiting | 0.4 |
| `COVER_IMPACT_SHAKE` | Bumping into cover | 0.7 |
| `FOLLOW_RUN_SHAKE` | Running | 0.8 |
| `WATER_BOB_SHAKE` | Floating in water | 0.9 |

## Vehicles, parachute and lifts

| Name | When the game uses it | Strength |
|---|---|---|
| `REV_VEHICLE_SHAKE` | Revving the engine | 0.9 |
| `ELEVATOR_MOVING_SHAKE` | Lift, moving | 2.7 |
| `BIL_WHEEL_SHAKE` | Big wheel | 0.5 |
| `FIRST_PERSON_DEPLOY_PARACHUTE_SHAKE` | Opening a parachute, first person | 14.0 |
| `ELEVATOR_END_SHAKE` | Lift, stopping | 1.9 |
| `HORSE_SPEED_SHAKE` | Horse, galloping | 1.7 |
| `ELEVATOR_START_SHAKE` | Lift, starting | 1.6 |
| `SKY_DIVING_SHAKE` | Skydiving | 1.0 |
| `BOAT_WATER_ENTRY_SHAKE` | Boat hitting the water | 6.1 |
| `OFFROAD_VEHICLE_SHAKE` | Off-road | 0.9 |
| `VEH_IMPACT_SHAKE` | Vehicle crash | 4.7 |
| `HIGH_SPEED_VEHICLE_SHAKE` | High speed | 0.8 |
| `PARACHUTING_SHAKE` | Parachute | 0.6 |
| `HORSE_JUMP_LAND_SHAKE` | Horse, landing a jump | 0.3 |

## Explosions

| Name | When the game uses it | Strength |
|---|---|---|
| `GAMEPLAY_EXPLOSION_SHAKE` | Explosion, usual | 2.1 |
| `LARGE_EXPLOSION_SHAKE` | Large explosion | 32.7 |
| `SMALL_EXPLOSION_SHAKE` | Small explosion | 22.3 |
| `MEDIUM_EXPLOSION_SHAKE` | Medium explosion | 24.0 |
| `GRENADE_EXPLOSION_SHAKE` | Grenade | 2.7 |

## Weapons

| Name | When the game uses it | Strength |
|---|---|---|
| `FPS_REPEATER_RECOIL_SHAKE` | Recoil, repeater, first person | 1.2 |
| `PISTOL_RECOIL_SHAKE` | Recoil, pistol | 0.8 |
| `FPS_PISTOL_RECOIL_SHAKE` | Recoil, pistol, first person | 0.9 |
| `FPS_LASSO_RECOIL_SHAKE` | Recoil, lasso, first person | 0.9 |
| `RIFLE_RECOIL_SHAKE` | Recoil, rifle | 0.2 |
| `FIRST_PERSON_AIM_SHAKE` | Aiming, first person | 0.1 |
| `FPS_REVOLVER_RECOIL_SHAKE` | Recoil, revolver, first person | 1.0 |
| `FPS_RIFLE_RECOIL_SHAKE` | Recoil, rifle, first person | 1.3 |
| `DEFAULT_THIRD_PERSON_RECOIL_SHAKE` | Recoil, usual | 0.4 |
| `RIFLE_HEAVY_RECOIL_SHAKE` | Recoil, heavy rifle | 0.2 |
| `FPS_ZOOM_IN_SHAKE` | Aiming down the sights | 0.5 |
| `SMG_RECOIL_SHAKE` | Recoil, submachine gun | 0.3 |
| `FPS_TURRET_RECOIL_SHAKE` | Recoil, turret, first person | 2.2 |
| `SHOTGUN_RECOIL_SHAKE` | Recoil, shotgun | 0.6 |
| `LASSO_RECOIL_SHAKE` | Recoil, lasso | 0.9 |
| `FPS_SHOTGUN_RECOIL_SHAKE` | Recoil, shotgun, first person | 0.7 |
| `RPG_RECOIL_SHAKE` | Recoil, rocket launcher | 2.0 |
| `REVOLVER_RECOIL_SHAKE` | Recoil, revolver | 2.6 |
| `SNIPER_RECOIL_SHAKE` | Recoil, sniper rifle | 4.5 |
| `REPEATER_RECOIL_SHAKE` | Recoil, repeater | 0.4 |

## Animals

| Name | When the game uses it | Strength |
|---|---|---|
| `GATOR_ATTACK_SHAKE` | Alligator attack | 3.3 |
| `BEAR_CHARGE_SHAKE` | Bear charge | 1.8 |
| `GATOR_QUICK_GRAB_SHAKE` | Alligator, quick grab | 1.3 |
| `GATOR_PUNCH_SHAKE` | Punching an alligator | 2.4 |

## Kinds of camera

| Name | When the game uses it | Strength |
|---|---|---|
| `MINIGAME_SHAKE` | Mini-game | 3.1 |
| `CINEMATIC_MOVING_VEHICLE_SHAKE` | Cinematic camera, moving vehicle | 0.5 |
| `CINEMATIC_HELI_CHASE_SHAKE` | Cinematic camera, helicopter chase | 1.7 |
| `SWITCH_HAND_SHAKE` | Hand-held camera, changing character | 0.3 |
| `CINEMATIC_IDLE_SHAKE` | Cinematic camera, still | 1.0 |
| `POSTER_IDLE_SHAKE` | Looking at a poster | 0.9 |
| `PHOTO_MODE_COLLISION_SHAKE` | Photo mode, bumping something | 0.1 |
| `HAND_SHAKE` | Hand-held camera | 1.7 |
| `CINEMATIC_CHASE_SHAKE` | Cinematic camera, chase | 8.1 |

## Without a known name

Give the number. In brackets, its strength.

`0x002136d8` (3.0), `0x00f2d8a0` (0.6), `0x04113336` (0.6), `0x050a470f` (1.4), `0x0bce032a` (2.5), `0x1055be35` (1.4), `0x10acd04e` (0.9), `0x1255852b` (0.6), `0x1262ed18` (10.1), `0x14902e00` (1.1), `0x15419235` (3.6), `0x184c04e4` (0.7), `0x187990b8` (9.3), `0x19de122b` (3.5), `0x1fb6132f` (0.1), `0x206bc113` (0.2), `0x2195b335` (0.0), `0x26f27541` (2.0), `0x28317d12` (2.5), `0x28592572` (1.7), `0x2be0e689` (1.5), `0x2fcf4b59` (2.0), `0x327bfbf1` (3.3), `0x33f37b7b` (4.9), `0x38aef2a2` (2.7), `0x397da3d3` (1.2), `0x3c168799` (2.7), `0x403c90ad` (0.8), `0x42d03c55` (0.9), `0x44424d04` (1.3), `0x4b5f8587` (3.1), `0x4d7d453e` (0.4), `0x51238c17` (1.5), `0x51eb5d75` (8.2), `0x539b9556` (2.5), `0x5d0fb3e8` (2.5), `0x5d893f93` (0.8), `0x5eb4fb9f` (0.9), `0x6378b03a` (0.4), `0x64e84e14` (1.8), `0x66656eac` (2.6), `0x6f7779ca` (1.3), `0x6f9d6170` (7.7), `0x6fc852ef` (0.8), `0x78dbd85a` (2.1), `0x7a7e9eb4` (1.7), `0x7b5982d2` (5.6), `0x7c593069` (4.8), `0x7e436c3f` (5.3), `0x7ead0b7e` (1.3), `0x85c07493` (2.5), `0x89fff617` (0.2), `0x8ae0bfa6` (2.3), `0x8d231c33` (4.8), `0x8d274a8a` (0.4), `0x8daceda4` (1.2), `0x8e284168` (0.3), `0x8e60c7bf` (1.4), `0x8f5235bb` (1.1), `0x8fd5eea9` (4.5), `0x91016ffe` (18.1), `0x913647c9` (2.6), `0x924e1a0e` (1.3), `0x9605ff83` (4.4), `0x972f7ad0` (1.2), `0x977abeb9` (10.2), `0x9af99ad9` (13.8), `0x9c63898a` (0.5), `0x9f400216` (2.4), `0x9f85db9e` (0.1), `0xa03ff21d` (4.6), `0xa1e09801` (10.3), `0xa1e98a1f` (2.1), `0xaa0c70c1` (0.5), `0xad6bdec7` (4.8), `0xb28a5f06` (2.1), `0xb4a70343` (0.3), `0xb5698d39` (1.0), `0xb6231f38` (13.9), `0xb7af6261` (4.3), `0xbcdbcdff` (1.1), `0xbe295c70` (3.7), `0xc6b7ce12` (0.4), `0xc9b45467` (2.3), `0xcf3718f2` (1.4), `0xcf7eaedb` (4.8), `0xd4c691cb` (0.9), `0xd666bdab` (0.5), `0xda5b4752` (1.3), `0xdd8274ab` (2.7), `0xe5abe032` (2.2), `0xe94ff9e2` (2.4), `0xeb864fe5` (3.1), `0xf3cc9eff` (2.7), `0xf78f46cb` (0.6), `0xfe378486` (0.9), `0xffa67713` (0.2)
