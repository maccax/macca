# Combat profiles

How the characters of the game fight: 66 profiles, by the name that [SetPedCombatInfo](natives/PED/SetPedCombatInfo.md) takes. Rate is how fast they shoot, 1 for most of them.

```lua
-- client: this guard fights like a soldier of the game
SetPedCombatInfo(guard, 'MILITARY')
```

## Passers-by and animals

| Name | Who | Skill | Aim | Cover | Rate | Arrests |
|---|---|---|---|---|---|---|
| `AGGRO_MIX` | Hothead | Average | Usual | Bold | 1 |  |
| `AGGRO_STRONG` | Hothead, strong | Average | Usual | Bold | 1 |  |
| `AGGRO_UNTRAINED` | Hothead, untrained | Average | Usual | Usual | 1 |  |
| `AVERAGE_MELEE_STANDARD_PED_AGGRESSIVE` | Aggressive passer-by, average fighter | Average | Usual | Usual | 1 |  |
| `COMBAT_ANIMAL` | Animal | Average | Usual |  | 1 |  |
| `DEFAULT` | Usual | Average | Usual | Usual | 1 |  |
| `GYM_BRO` | Gym regular | Average | Usual | Usual | 1 |  |
| `SHOUTER` | Shouter | Average | Usual | Usual | 1 |  |
| `SHOVER` | Shover | Average | Usual | Usual | 1 |  |
| `SKETCHY_PED_AGGRESSIVE` | Shady character | Average | Usual | Usual | 1 |  |
| `STANDARD_PED_AGGRESSIVE` | Aggressive passer-by | Average | Usual | Usual | 1 |  |
| `STRONG_MELEE_STANDARD_PED_AGGRESSIVE` | Aggressive passer-by, strong fighter | Average | Usual | Usual | 1 |  |
| `TIMID` | Shy | Average | Usual | Usual | 1 |  |
| `TRIGGER_HAPPY_SHOPKEEPER` | Trigger-happy shopkeeper | Average | Good | Usual | 1 |  |
| `WEAK_MELEE_STANDARD_PED_AGGRESSIVE` | Aggressive passer-by, weak fighter | Average | Usual | Usual | 1 |  |

## Police and army

| Name | Who | Skill | Aim | Cover | Rate | Arrests |
|---|---|---|---|---|---|---|
| `Dirty_Cop` | Dirty cop | Average | Average | Usual | 1 |  |
| `Law` | Law enforcement | Average | Police | Careful | 2 | yes |
| `Law_Heli_Combat` | Police helicopter | Average | Police | Careful | 2 | yes |
| `Law_Heli_Combat_Missiles` | Police helicopter with missiles | Average | Police | Careful | 2 | yes |
| `Law_Surveil` | Law enforcement, on watch | Average | Police | Careful | 2 | yes |
| `Law_Swat` | SWAT | Average | Police | Bold | 2 | yes |
| `Law_Swat_Rappel` | SWAT, on a rope | Average | Police | Bold | 2 | yes |
| `MILITARY` | Army | Professional | Army | Bold | 2.25 |  |
| `Police` | Police | Average | Police | Careful | 2 | yes |
| `Police_Ambient` | Police on patrol | Average | Police | Careful | 2 | yes |
| `Police_Ambient_Schlubby` | Police on patrol, out of shape | Average | Police | Careful | 2 | yes |
| `Police_Tactical` | Tactical police | Average | Police | Bold | 2 | yes |
| `Roadblock` | Roadblock | Average | Police | Careful | 2 | yes |
| `Roadblock_Swat` | Roadblock, SWAT | Average | Police | Bold | 2 | yes |
| `Roadblock_Tactical` | Roadblock, tactical police | Average | Police | Bold | 2 | yes |

## Guards

| Name | Who | Skill | Aim | Cover | Rate | Arrests |
|---|---|---|---|---|---|---|
| `BOUNCER_STRONG` | Bouncer | Average | Usual | Bold | 1 |  |
| `GUARD` | Guard | Average | Usual | Careful | 1 |  |
| `GUARD_AMATEUR` | Guard, amateur | Average | Usual | Careful | 1 |  |
| `GUARD_PRO` | Guard, professional | Average | Usual | Careful | 1 | yes |
| `GUARD_TACTICAL` | Guard, tactical | Average | Police | Bold | 2 | yes |

## Gangs

| Name | Who | Skill | Aim | Cover | Rate | Arrests |
|---|---|---|---|---|---|---|
| `CRIMINAL_PED` | Criminal | Average | Average | Usual | 1 |  |
| `GANG_3AMCLUB` | 3AM Club | Poor | Average | Bold | 1 |  |
| `GANG_AVERAGE` | Gang, average | Average | Average | Bold | 1 |  |
| `GANG_FAP` | FAP | Professional | Average | Bold | 1 |  |
| `GANG_FINALCHAPTER` | Gang, Final Chapter | Professional | Good | Bold | 1 |  |
| `GANG_GUARDIA` | Guardia | Average | Good | Bold | 1 |  |
| `GANG_KINGFISHERS` | Kingfishers | Average | Good | Bold | 1 |  |
| `GANG_KOLTANDASSOC` | Kolt and Associates | Poor | Average | Bold | 1 |  |
| `GANG_M7MARA` | M7 Mara | Average | Good | Bold | 1 |  |
| `GANG_MAFIA` | Mafia | Average | Good | Bold | 1 |  |
| `GANG_POLILLANEGRA` | Polilla Negra | Professional | Good | Bold | 1 |  |
| `GANG_PTT` | PTT | Poor | Average | Bold | 1 |  |
| `GANG_RUSSIANMAFIA` | Russian mafia | Average | Good | Bold | 1 |  |
| `GANG_SAN4SAN` | San4San | Average | Good | Bold | 1 |  |
| `GANG_STANDARD` | Gang, usual | Average | Average | Bold | 1 |  |
| `GANG_STRONG` | Gang, strong | Average | Good | Bold | 1 |  |
| `GANG_WEAK` | Gang, weak | Average | Poor | Bold | 1 |  |

## Story

| Name | Who | Skill | Aim | Cover | Rate | Arrests |
|---|---|---|---|---|---|---|
| `BOSS_COKEHEAD` | Cokehead boss | Average | Usual | Usual | 1 |  |
| `BOSS_RAINA` | Raina | Average | Usual | Usual | 1 |  |
| `BOSS_SHACKFIGHT` | Shack fight boss | Average | Usual | Usual | 1 |  |
| `CONVINCE_LEGENDS_PED` | Convince Legends mission | Average | Usual | Usual | 1 |  |
| `Jason` | Jason, played by the game | Average | Usual | Careful | 2 |  |
| `Lucia` | Lucia, played by the game | Average | Usual | Careful | 2 |  |
| `PLAYER` | The player | Average | Usual |  | 2 |  |
| `Player_HitSquad` | Hit squad | Average | Usual |  | 2 |  |
| `Player_Jason` | Jason | Average | Usual | Careful | 2 |  |
| `Player_Lucia` | Lucia | Average | Usual | Careful | 2 |  |
| `Player_OpenWorld` | The player, in the open world | Average | Usual |  | 2 |  |
| `ST3_ENEMY_HEAVY` | Heavy enemy | Average | Usual | Usual | 1 |  |
| `ST3_ENEMY_LIGHT` | Light enemy | Average | Usual | Usual | 1 |  |
| `Story_BodyBuilder` | Bodybuilder | Average | Usual | Usual | 1 |  |
