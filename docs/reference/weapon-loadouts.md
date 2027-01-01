# Weapon loadouts

What the characters of the game carry: 532 loadouts, by the name that [GiveWeaponCollectionToPed](natives/WEAPON/GiveWeaponCollectionToPed.md) takes, each one tried in the game. A percentage says how often
the game draws that weapon; without one, the character always gets it. The ammunition comes with it.

```lua
-- client: this guard is armed like a gangster of the game, a different weapon each time
GiveWeaponCollectionToPed(guard, 'LO_AMBIENT_AGGRESSIVE', 'loadout')
```

## Passers-by and shops

| Name | Weapons |
|---|---|
| `LO_AG_TSS_HEAVYMG` | Goodwin LMG 6 |
| `LO_AG_TSS_MACHETE` | Machete |
| `LO_AGRO_PED` | Klose K17 |
| `LO_AMBIENT_AGGRESSIVE` | Duke 1922 (25%), Girardi ES9 (25%), Hawk & Little .38 (25%), Klose K17 (25%) |
| `LO_AMBIENT_AGGRESSIVE_MODDED` | Duke 1922 (25%), Duke Mustang .357 (25%), Girardi ES9 (25%), Klose K17 (25%) |
| `LO_AMBIENT_AGGRESSIVE_OLD` | Duke 1922 (40%), Hawk & Little .38 (40%), Duke Mustang .357 (20%) |
| `LO_AMBIENT_AGGRESSIVE_OLD_MODDED` | Duke 1922 (50%), Duke Mustang .357 (25%), Girardi ES9 (25%) |
| `LO_AMBIENT_AGGRESSIVE_WORN` | Duke 1922 (25%), Girardi ES9 (25%), Hawk & Little .38 (25%), Wortham WCR1 (25%) |
| `LO_AMBIENT_AGRO_PED` | Klose K17 (50%) |
| `LO_AMBIENT_BOUNCER` | Klose K17 |
| `LO_AMBIENT_DEFENSIVE` | Klose K17 (30%), Scorpio Nipper .38 (30%), Wortham WCR1 (30%), Duke Mustang .357 (10%) |
| `LO_AMBIENT_DEFENSIVE_MODDED` | Duke 1922 (35%), Klose K17 (35%), Duke Mustang .357 (20%), Schlamm DRX (10%) |
| `LO_AMBIENT_DEFENSIVE_WORN` | Wortham WCR1 (40%), Duke 1922 (30%), Scorpio Nipper .38 (30%) |
| `LO_AMBIENT_GLADESFOLK_SHOTGUN` | Mason & Keen Longshot, Bushcraft Knife (50%), Hunting Knife (50%) |
| `LO_AMBIENT_GUN1H_LOWMID_FEMALE_DEFAULT` | Diving Knife (60%), Scorpio Nipper .38 (41%), Girardi ES9 (33%), Bushcraft Knife (20%), Hunting Knife (20%), Klose K17 (15%), Wortham WCR1 (10%) |
| `LO_AMBIENT_GUN1H_LOWMID_MALE_DEFAULT` | Diving Knife (60%), Girardi ES9 (40%), Duke 1922 (36%), Bushcraft Knife (20%), Hunting Knife (20%), Klose K17 (14%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_AMBIENT_GUN1H_MIDHIGH_FEMALE_DEFAULT` | Scorpio Nipper .38 (24%), Girardi ES9 (20%), Klose K17 (20%), Duke 1922 (13%), Schlamm DRX (13%), Duke Mustang .357 (7%), Wortham WCR1 (3%) |
| `LO_AMBIENT_GUN1H_MIDHIGH_MALE_DEFAULT` | Girardi ES9 (24%), Duke 1922 (22%), Klose K17 (19%), Schlamm DRX (13%), Scorpio Nipper .38 (13%), Duke Mustang .357 (8%), Hawk & Little .38 (2%) |
| `LO_AMBIENT_GUN1H_OLD_FEMALE_DEFAULT` | Scorpio Nipper .38 (33%), Girardi ES9 (27%), Klose K17 (18%), Wortham WCR1 (6%), Duke 1922 (6%), Schlamm DRX (6%), Duke Mustang .357 (4%) |
| `LO_AMBIENT_GUN1H_OLD_MALE_DEFAULT` | Girardi ES9 (32%), Duke 1922 (29%), Klose K17 (16%), Schlamm DRX (6%), Scorpio Nipper .38 (6%), Duke Mustang .357 (5%), Hawk & Little .38 (5%) |
| `LO_AMBIENT_GUN2H_LOWMID_FEMALE_DEFAULT` | Diving Knife (60%), Scorpio Nipper .38 (41%), Fortune & Son Gorse 425 (35%), Girardi ES9 (33%), Wortham W-22 (32%), Bushcraft Knife (20%), Hunting Knife (20%), Hawk & Little Mediator (16%), Wortham W-14 (16%), Klose K17 (15%), Wortham WCR1 (10%) |
| `LO_AMBIENT_GUN2H_LOWMID_MALE_DEFAULT` | Diving Knife (60%), Girardi ES9 (40%), Duke 1922 (36%), Fortune & Son Moreland 850 (27%), Wortham W-22 (23%), Bushcraft Knife (20%), Hunting Knife (20%), Klose K17 (14%), Duke 556 (13%), Girardi AZ1200 (13%), Hawk & Little Mediator (11%), Wortham W-14 (11%), Hawk & Little .38 (8%), Duke Mustang .357 (2%), Kozlov KZ-59 (2%) |
| `LO_AMBIENT_GUN2H_LOWMID_RANCHERS_DEFAULT` | Diving Knife (60%), Girardi ES9 (40%), Duke 1922 (36%), Shrewsbury Drifter (30%), Bushcraft Knife (20%), Fortune & Son Laird 350 (20%), Hunting Knife (20%), Wortham W-22 (18%), Mason & Keen Longshot (15%), Klose K17 (14%), Hawk & Little Mediator (9%), Wortham W-14 (9%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_AMBIENT_GUN2H_MIDHIGH_FEMALE_DEFAULT` | Wortham W-14 (32%), Wortham W-22 (25%), Scorpio Nipper .38 (24%), Girardi ES9 (20%), Klose K17 (20%), Fortune & Son Gorse 425 (17%), Duke 1922 (13%), Schlamm DRX (13%), Hawk & Little Mediator (12%), Hillinger M306 (10%), Duke Mustang .357 (7%), Girardi Verro (3%), Wortham WCR1 (3%) |
| `LO_AMBIENT_GUN2H_MIDHIGH_MALE_DEFAULT` | Girardi ES9 (24%), Wortham W-14 (22%), Duke 1922 (22%), Fortune & Son Moreland 850 (20%), Klose K17 (19%), Wortham W-22 (18%), Schlamm DRX (13%), Scorpio Nipper .38 (13%), Girardi AZ1200 (10%), Duke 556 (9%), Hawk & Little Mediator (9%), Duke Mustang .357 (8%), Hillinger M306 (7%), Kozlov KZ-59 (4%), Hawk & Little .38 (2%), Hillinger Heathen (1%) |
| `LO_AMBIENT_GUN2H_MIDHIGH_RANCHERS_DEFAULT` | Girardi ES9 (24%), Duke 1922 (22%), Mason & Keen Longshot (21%), Wortham W-14 (20%), Klose K17 (19%), Fortune & Son Laird 350 (19%), Shrewsbury Drifter (14%), Schlamm DRX (13%), Scorpio Nipper .38 (13%), Wortham W-22 (12%), Duke Mustang .357 (8%), Hillinger M306 (7%), Hawk & Little Mediator (6%), Hawk & Little .38 (2%), Shrewsbury SM-69 (1%) |
| `LO_AMBIENT_KNIFE` | Chef's Knife (20%), EDC Knife (20%), Fillet Knife (20%), Switchblade (20%), Vegetable Knife (20%) |
| `LO_AMBIENT_TIMID` | Klose K17 (33%), Scorpio Nipper .38 (33%), Wortham WCR1 (33%) |
| `LO_AMBIENT_TIMID_MODDED` | Klose K17 (65%), Duke Mustang .357 (35%) |
| `LO_AMBIENT_TIMID_WORN` | Hawk & Little .38 (33%), Scorpio Nipper .38 (33%), Wortham WCR1 (33%) |
| `LO_AMMUNATION` | Combat Knife (50%), Survival Knife (50%), Fortune & Son Moreland 850 (18%), Kozlov KZ-59 (14%), Fortune & Son Gorse 425 (6%), Girardi AZ1200 (4%), Hawk & Little Mediator (4%), Hillinger Heathen (2%), Girardi Verro (2%), Duke 1922 (0%), Duke Mustang .357 (0%), Girardi ES9 (0%), Klose K17 (0%), Schlamm DRX (0%) |
| `LO_FAT_CAT_PISTOL_DEFAULT` | Duke 1922 (18%), Girardi ES9 (18%), Klose K17 (18%), Schlamm DRX (18%), Scorpio Nipper .38 (18%), Duke Mustang .357 (10%) |
| `LO_FAT_CAT_SMG_DEFAULT` | BZI Vatra (34%), Deever Tech DSG (22%), Schlamm DW-9 (22%), Vom Feuer VF5 (22%) |
| `LO_MELEE_BAT` | Baseball Bat |
| `LO_MELEE_BAT_EQUIPPED` | Baseball Bat |
| `LO_SHOOTING_RANGE_INSTRUCTORS` | Klose K17, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_SHOOTER_AUTORIFLE_CARBINE` | Duke 556, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_SHOOTER_PISTOL_POLYMER` | Klose K17, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_SHOOTER_SHOTGUN_PUMP` | Fortune & Son Moreland 850, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_SHOOTER_SHOTGUN_SEMI` | Girardi AZ1200, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_SHOOTER_SNIPER` | Fortune & Son Laird 350, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_WORKERS` | Klose K17, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOOTING_RANGE_WORKERS_RIFLE` | Duke 556, Combat Knife (50%), Survival Knife (50%) |
| `LO_SHOPKEEPER_AGRO` | Fortune & Son Moreland 850 (22%), Fortune & Son Gorse 425 (14%), Scorpio Nipper .38 (14%), Duke 1922 (7%), Girardi ES9 (7%), Klose K17 (7%), Shrewsbury Drifter (7%), Baseball Bat (6%), Duke Mustang .357 (4%), Aluminum Bat (4%), Hawk & Little .38 (3%), Wortham WCR1 (3%), Girardi AZ1200 (2%) |
| `LO_SHOPKEEPER_BAT_AGRO` | Baseball Bat (60%), Aluminum Bat (40%) |
| `LO_SHOPKEEPER_SHOTGUN_AGRO` | Baseball Bat (60%), Aluminum Bat (40%), Scorpio Nipper .38 (30%), Fortune & Son Moreland 850 (25%), Duke 1922 (15%), Fortune & Son Gorse 425 (15%), Girardi ES9 (15%), Klose K17 (15%), Duke Mustang .357 (10%), Hawk & Little .38 (8%), Shrewsbury Drifter (8%), Wortham WCR1 (8%), Girardi AZ1200 (2%) |
| `LO_TOOLS_MELEE` | Pipe Wrench (29%), Claw Hammer (14%), Club Hammer (14%), Mallet (14%), Torque Wrench (14%), Wrench (14%) |
| `LO_TRUCK_DRIVER_DEFAULT` | Fortune & Son Gorse 425 (95%), Diving Knife (60%), Girardi ES9 (38%), Duke 1922 (33%), Bushcraft Knife (20%), Hunting Knife (20%), Klose K17 (15%), Hawk & Little .38 (7%), Girardi Verro (5%), Duke Mustang .357 (3%), Schlamm DRX (2%), Scorpio Nipper .38 (2%) |
| `PISTOL_CHANCE_FOR_KNIFE` | Klose K17, Hunting Knife (50%) |

## Police, army and guards

| Name | Weapons |
|---|---|
| `BIL_FINAL_BRIDGECOP1` | Klose K17, Duke 556 |
| `BIL_FINAL_BRIDGECOP3` | Klose K17, Duke 556 |
| `BIL_FINAL_BRIDGECOP4` | Klose K17, Girardi Super400 |
| `BIL_FINAL_BRIDGECOP5` | Klose K17, Duke 556 |
| `LO_AIR_FINAL_NOOSE` | Schlamm DRX, Duke 556 (60%), Vom Feuer VF5 (40%) |
| `LO_AIR_FINAL_NOOSE_SHOTGUN` | Schlamm DRX, Girardi Super400 |
| `LO_BAN_FINAL_LAW_HELI` | Duke 556, Klose K17 |
| `LO_BAN_FINAL_LAW_HELI_DRIVER` | Duke 556, Klose K17 |
| `LO_BAN_FINAL_LAW_HELI_HEAVY` | AdB M350, Vom Feuer VF5 |
| `LO_BAN_FINAL_LAW_RIFLE` | Duke 556, Schlamm DRX |
| `LO_BAN_FINAL_LAW_SHOTGUN` | Klose K17, Fortune & Son Moreland 850 |
| `LO_BAN_FINAL_LAW_SIDEARM_ONLY` | Klose K17 |
| `LO_BAN_FINAL_LAW_SMG` | Vom Feuer VF5 |
| `LO_BAN_FINAL_SECURITY_RIFLE` | Duke 556, Klose K17 |
| `LO_BAN_FINAL_SECURITY_SHOTGUN` | Fortune & Son Gorse 425, Klose K17 |
| `LO_BAN_FINAL_SECURITY_SIDEARM_ONLY` | Girardi ES9 |
| `LO_BAN_FINAL_SECURITY_SMG` | AdB PD-90, Vom Feuer VF5 |
| `LO_BAN_FINAL_SECURITY_SMG_ASSAULT` | Klose K17, AdB PD-90 |
| `LO_BAN_FINAL_SECURITY_SMG_SIDEARM` | Klose K17, Vom Feuer VF5 |
| `LO_BAN_FINAL_SECURITY_SNIPER` | Klose K17, Fairview FF-SR |
| `LO_BAN_FINAL_SWAT_RIFLE` | Duke 556, Klose K17, Flash Grenade |
| `LO_BAN_FINAL_SWAT_SHOTGUN` | Klose K17, Fortune & Son Moreland 850 |
| `LO_BAN_FINAL_SWAT_SIDEARM_ONLY` | Klose K17 |
| `LO_BAN_FINAL_SWAT_SMG` | Klose K17, Vom Feuer VF5 |
| `LO_BEAT_EM_UP_ENEMY_BAT_EQUIPPED` | Aluminum Bat |
| `LO_BEAT_EM_UP_ENEMY_POOLCUE_EQUIPPED` | Pool Cue |
| `LO_BIL_PICK_COPF01` | Klose K17 |
| `LO_BIL_PICK_DC_PISTOL_MILITARY` | Girardi ES9 |
| `LO_BIL_PRECI_SWAT_ASSAULT` | Duke 556 |
| `LO_BIL_PRECI_SWAT_SMG` | Vom Feuer VF5 |
| `LO_CELERICA_SECURITY` | Deever Tech DSG (34%), Schlamm DW-9 (33%), Vom Feuer VF-G1 (33%) |
| `LO_CLB_TOWER_DIRTYCOP_AUTORIFLE` | Duke 556 (100%) |
| `LO_CLB_TOWER_DIRTYCOP_PISTOL` | Duke 1922 (70%), Girardi ES9 (30%) |
| `LO_CLB_TOWER_DIRTYCOP_SHOTGUN` | Fortune & Son Moreland 850 |
| `LO_CLB_TOWER_GUARD_01` | Wortham W-10 |
| `LO_CLB_TOWER_GUARD_02` | Vom Feuer VF5 |
| `LO_CLB_TOWER_LAWCOP_AUTORIFLE` | Duke 556 (100%) |
| `LO_CLB_TOWER_LAWCOP_PISTOL` | Duke 1922 (70%), Girardi ES9 (30%) |
| `LO_CLB_TOWER_LAWCOP_SHOTGUN` | Fortune & Son Moreland 850 |
| `LO_CLB_TOWER_SWAT_AUTORIFLE` | Duke 556 (100%) |
| `LO_CLB_TOWER_SWAT_PISTOL` | Klose K17 (100%) |
| `LO_CLB_TOWER_SWAT_SHOTGUN` | Girardi Super400 |
| `LO_COA_RAID_COASTGUARD_DRIVE` | Girardi ES9, Duke 556 (80%), Vom Feuer VF-G1 (20%) |
| `LO_COA_RAID_COASTGUARD_FOOT` | Girardi ES9, Duke 556 (80%), Vom Feuer VF-G1 (10%), Vom Feuer VF5 (10%) |
| `LO_COA_RAID_COASTGUARD_FOOT_FLASHLIGHT` | Duke 556, Girardi ES9 |
| `LO_COASTGUARD_RIFLE` | Duke 556, Klose K17 |
| `LO_COP_BOAT` | Duke 556, Klose K17 |
| `LO_COP_COUNTY_MOTORCYCLE` | Coil Shocker, Flashlight, Duke Mustang .357 (50%), Klose K17 (50%) |
| `LO_COP_HELI` | Duke 556, Schlamm DRX |
| `LO_COP_HELI_SNIPER_HUNTER` | Schlamm DRX, Shrewsbury SM-69 |
| `LO_COP_MOTORCYCLE` | Coil Shocker, Flashlight, Klose K17 |
| `LO_COP_SHOTGUN` | Klose K17, Fortune & Son Moreland 850 |
| `LO_COP_SURVEIL_HELI` | Klose K17 |
| `LO_COP_TACTICAL` | Flash Grenade, Duke 556, Klose K17 (50%), Schlamm DRX (50%) |
| `LO_COP_TACTICAL_HANDSFREE` | Duke 556, Flash Grenade, Klose K17 (75%), Schlamm DRX (25%) |
| `LO_COP_TACTICAL_SHOTGUN` | Flash Grenade, Fortune & Son Moreland 850 (100%), Klose K17 (50%), Schlamm DRX (50%) |
| `LO_COP_VB_TACTICAL` | Flash Grenade, Schlamm DW-9, Klose K17 (50%), Schlamm DRX (50%) |
| `LO_GANG_FINALCHAPTER_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Duke 556, Girardi ES9 (42%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Zhang Wu Type 9 (15%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_GUARDIA_GUN1H_AUTO` | Wortham W-10, EDC Knife (45%), Switchblade (45%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN1H_AUTO_EQUIPPED` | Wortham W-10, EDC Knife (45%), Switchblade (45%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN1H_DEFAULT` | Girardi ES9 (54%), EDC Knife (45%), Switchblade (45%), Duke 1922 (21%), Wortham W-10 (15%), Duke Mustang .357 (10%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN1H_DEFAULT_EQUIPPED` | Girardi ES9 (54%), EDC Knife (45%), Switchblade (45%), Duke 1922 (21%), Wortham W-10 (15%), Duke Mustang .357 (10%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN1H_PISTOL_OR_REVOLVER` | Girardi ES9 (72%), EDC Knife (45%), Switchblade (45%), Duke 1922 (28%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN1H_PISTOL_OR_REVOLVER_EQUIPPED` | Girardi ES9 (72%), EDC Knife (45%), Switchblade (45%), Duke 1922 (28%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN2H_AUTO_EQUIPPED` | Kozlov KZ-59 (76%), Girardi ES9 (72%), EDC Knife (45%), Switchblade (45%), Duke 1922 (28%), BZI Vatra (15%), Hillinger Heathen (9%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN2H_DEFAULT_EQUIPPED` | Girardi ES9 (72%), Kozlov KZ-59 (68%), EDC Knife (45%), Switchblade (45%), Duke 1922 (28%), BZI Vatra (14%), Fortune & Son Moreland 850 (10%), Hillinger Heathen (8%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Kozlov KZ-59 (76%), Girardi ES9 (72%), EDC Knife (45%), Switchblade (45%), Duke 1922 (28%), BZI Vatra (15%), Hillinger Heathen (9%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_GUN2H_SHOTGUN_EQUIPPED` | Fortune & Son Moreland 850, Girardi ES9 (72%), EDC Knife (45%), Switchblade (45%), Duke 1922 (28%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUARDIA_MELEE` | EDC Knife (45%), Switchblade (45%), Combat Knife (5%), Survival Knife (5%) |
| `LO_GANG_GUN2H_GUARD_SCENARIO_EQUIPPED` | Duke 556 (62%), Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Kozlov KZ-59 (18%), Zhang Wu Type 9 (18%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%), BZI Vatra (2%) |
| `LO_GANG_KINGFISHER_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Wortham W-22 (40%), Duke 1922 (36%), Bushcraft Knife (30%), Hawk & Little Mediator (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Duke 556 (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%), Hillinger M306 (10%) |
| `LO_GANG_KOLT_GUARD` | Kozlov KZ-59 (71%), Brass Knuckles (60%), Duke 1922 (39%), Duke 556 (29%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (13%), Klose K17 (13%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Brass Knuckles (60%), Duke 1922 (39%), BZI Vatra (33%), Kozlov KZ-59 (28%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Vom Feuer VF5 (15%), Girardi ES9 (13%), Klose K17 (13%), Schlamm DW-9 (12%), Duke 556 (12%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_M7_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Kozlov KZ-59 (76%), Girardi ES9 (52%), Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%), Wortham W-10 (20%), Klose K17 (18%), BZI Vatra (15%), Duke 556 (9%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_GANG_POLILLANEGRA_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Duke 1922 (56%), Combat Knife (50%), Kozlov KZ-59 (50%), Survival Knife (50%), AdB PD-90 (25%), Duke 556 (17%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Fairview Kalinga .50 (14%), Vom Feuer VF-G1 (8%) |
| `LO_GANG_PTT_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Klose K17 (80%), Hawk & Little Mediator (56%), EDC Knife (50%), Switchblade (50%), BZI Vatra (30%), Wortham W-10 (8%), Zhang Wu Type 9 (8%), Duke 556 (7%), Kozlov KZ-59 (7%), Deever Tech DSG (5%) |
| `LO_GANG_SAN4SAN_GUN2H_GUARD_SCENARIOS_EQUIPPED` | Duke 556 (67%), Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Kozlov KZ-59 (22%), Brass Knuckles (20%), Klose K17 (14%), Hawk & Little Mediator (11%), Zhang Wu Type 9 (8%) |
| `LO_GUARD` | Flashlight, Klose K17 |
| `LO_IE_EMVDL_LAB_GUARD` | Vom Feuer VF5 |
| `LO_LAW` | Klose K17 (50%), Schlamm DRX (50%) |
| `LO_LAWDISPATCH` | Klose K17, Flashlight, Duke 556 |
| `LO_LAWSTUN` | Klose K17, Coil Shocker, Flashlight |
| `LO_MILITARY_PISTOL` | Klose K17 |
| `LO_MILITARY_RIFLE` | Duke 556, Klose K17 |
| `LO_NOOSE` | Schlamm DRX (60%), Duke 556 (40%), Girardi ES9 (40%), Vom Feuer VF5 (40%), Vom Feuer VF-G1 (20%) |
| `LO_NOOSE_GRENADIER` | Deever Tech GLR40 |
| `LO_NOOSE_MACHINE_GUN` | AdB M350, Flash Grenade |
| `LO_NOOSE_MACHINE_GUN_BASIC` | AdB M350, Klose K17 |
| `LO_NOOSE_PISTOL` | Schlamm DRX (60%), Girardi ES9 (40%) |
| `LO_NOOSE_SMG` | Klose K17, Vom Feuer VF5 |
| `LO_NOOSE_SNIPER` | Fairview FF-SR, Schlamm DRX (60%), Girardi ES9 (40%) |
| `LO_POLICE_OFFICER` | Coil Shocker, Flashlight, Klose K17 |
| `LO_POLICE_OFFICER_AIRPORT` | Klose K17, Schlamm DW-9, Coil Shocker |
| `LO_POLICE_OFFICER_CHANCE_REVOLVER` | Coil Shocker, Flashlight, Klose K17 (80%), Hawk & Little .38 (20%) |
| `LO_SECURITY_GUARD` | Flashlight, Klose K17 |
| `LO_SECURITY_GUARD_NON_LETHAL` | Coil Shocker |
| `LO_SECURITY_GUARD_PRO` | Klose K17, Duke 556 (70%), Fortune & Son Moreland 850 (30%) |
| `LO_SECURITY_GUARD_PRO_HIGHEND_SHORTARM` | Schlamm DRX |
| `LO_SECURITY_GUARD_PRO_NO_SHOTGUN` | Duke 556, Klose K17 |
| `LO_SECURITY_GUARD_TACTICAL` | Schlamm DRX, Vom Feuer VF5 (70%), Girardi Super400 (30%) |
| `LO_SECURITY_GUARD_ZOO` | Coil Shocker |
| `LO_SECURITY_PRISON_GUARD_PISTOL` | Flashlight, Klose K17 |
| `LO_SECURITY_PRISON_GUARD_SNIPER` | Hillinger M306, Flashlight, Klose K17 |
| `LO_SECURITY_PRISON_GUARD_STUN` | Flashlight, Klose K17 |
| `LO_SWAT` | Flash Grenade, Duke 556 (85%), Klose K17 (50%), Schlamm DRX (50%), Girardi Super400 (15%) |
| `LO_SWAT_HELI` | Duke 556, Schlamm DRX |
| `LO_SWAT_SNIPER` | Duke 556, Schlamm DRX |

## Gangs and criminals

| Name | Weapons |
|---|---|
| `LO_CRIM_ECSTASY_GARAGE_1H` | Scorpio Nipper .38, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIM_ECSTASY_GARAGE_2H` | BZI Vatra, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CARTHEFTRING_GUN1H` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CARTHEFTRING_GUN1H_EQUIPPED` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CARTHEFTRING_GUN2H_DEFAULT` | BZI Vatra, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CARTHEFTRING_WORKER_CAN` | Gas Can, Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CIGAR_GUN1H` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CIGAR_GUN1H_EQUIPPED` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CIGAR_GUN2H` | Kozlov KZ-59, Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_CIGAR_GUN2H_Equipped` | Kozlov KZ-59, Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_DRUGKINGPIN_GUN1H_DEFAULT` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_DRUGKINGPIN_GUN1H_EQUIPPED` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_DRUGKINGPIN_GUN2H_DEFAULT` | Vom Feuer VF5, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_DRUGKINGPIN_GUN2H_EQUIPPED` | Vom Feuer VF5, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_INDUSTRIALWEEDGROW_GUN1H_DEFAULT` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_INDUSTRIALWEEDGROW_GUN1H_EQUIPPED` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_INDUSTRIALWEEDGROW_GUN2H_DEFAULT` | BZI Vatra, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_INDUSTRIALWEEDGROW_GUN2H_DEFAULT_FLASHLIGHT` | Vom Feuer VF5, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_INDUSTRIALWEEDGROW_GUN2H_EQUIPPED` | BZI Vatra, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CRIMINAL_RIFLE` | Duke 556, Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_3AMCLUB_GUN1H_AUTO` | Zhang Wu Type 9, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_3AMCLUB_GUN1H_DEFAULT` | Klose K17 (80%), EDC Knife (30%), Switchblade (30%), Duke Mustang .357 (20%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_3AMCLUB_GUN1H_DEFAULT_EQUIPPED` | Klose K17 (80%), EDC Knife (30%), Switchblade (30%), Duke Mustang .357 (20%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_3AMCLUB_GUN2H_DEFAULT_EQUIPPED` | Hillinger Heathen (80%), EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Duke 556 (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_CASHCITY_GUN1H_DEFAULT` | Klose K17 (35%), Schlamm DRX (35%), Deever Tech DSG (20%), Klose K17 MCD (10%) |
| `LO_GANG_CASHCITY_GUN1H_DEFAULT_EQUIPPED` | Klose K17 (35%), Schlamm DRX (35%), Deever Tech DSG (20%), Klose K17 MCD (10%) |
| `LO_GANG_CASHCITY_GUN2H_DEFAULT_EQUIPPED` | Kozlov Hind (53%), Klose K17 (35%), Schlamm DRX (35%), Duke 556 (27%), Deever Tech DSG (20%), Schlamm DW-9 (20%), Klose K17 MCD (10%) |
| `LO_GANG_FAP_GUN1H_DEFAULT` | Duke 1922, Flashlight, Combat Knife (50%), Survival Knife (50%) |
| `LO_GANG_FAP_GUN1H_DEFAULT_UNEQUIPPED` | Duke 1922, Flashlight, Combat Knife (50%), Survival Knife (50%) |
| `LO_GANG_FAP_GUN1H_SUPPRESSED` | Girardi ES9, Flashlight, Combat Knife (50%), Survival Knife (50%) |
| `LO_GANG_FAP_GUN2H_DEFAULT` | Flashlight, Kozlov KZ-59 (70%), Combat Knife (50%), Survival Knife (50%), AdB FRA (30%) |
| `LO_GANG_FAP_SHOTGUN_DEFAULT` | Girardi Verro, Flashlight, Combat Knife (50%), Survival Knife (50%), Mason & Keen Longshot (0%) |
| `LO_GANG_FAP_SMG_DEFAULT` | Flashlight, Deever Tech DSG (70%), Combat Knife (50%), Survival Knife (50%), BZI Vatra (30%) |
| `LO_GANG_FINALCHAPTER_GUN1H_DEFAULT` | Girardi ES9 (42%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Zhang Wu Type 9 (15%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_FINALCHAPTER_GUN1H_DEFAULT_EQUIPPED` | Girardi ES9 (42%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Zhang Wu Type 9 (15%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_FINALCHAPTER_GUN1H_PISTOL` | Girardi ES9 (50%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (25%), Klose K17 (12%), Schlamm DRX (12%) |
| `LO_GANG_FINALCHAPTER_GUN1H_PISTOL_EQUIPPED` | Girardi ES9 (50%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (25%), Klose K17 (12%), Schlamm DRX (12%) |
| `LO_GANG_FINALCHAPTER_GUN2H_DEFAULT_EQUIPPED` | Girardi ES9 (42%), Brass Knuckles (40%), Fortune & Son Moreland 850 (33%), Duke 556 (30%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Zhang Wu Type 9 (15%), Girardi Verro (15%), Girardi Super400 (11%), Shrewsbury Drifter (11%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_FINALCHAPTER_GUN2H_SHOTGUN_EQUIPPED` | Fortune & Son Moreland 850 (47%), Girardi ES9 (42%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Girardi Verro (21%), Girardi Super400 (16%), Shrewsbury Drifter (16%), Zhang Wu Type 9 (15%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_FINALCHAPTER_GUN2H_SNIPER_EQUIPPED` | Fortune & Son Laird 350, Girardi ES9 (42%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Zhang Wu Type 9 (15%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_FINALCHAPTER_MELEE` | Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%) |
| `LO_GANG_FINALCHAPTER_MELEE_BAT_EQUIPPED` | Baseball Bat (60%), Aluminum Bat (40%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%) |
| `LO_GANG_FINALCHAPTER_MELEE_EQUIPPED` | Baseball Bat (40%), Aluminum Bat (27%), Crowbar (17%),  (8%), Pipe (8%) |
| `LO_GANG_FINALCHAPTER_MELEE_POOLCUE_EQUIPPED` | Pool Cue |
| `LO_GANG_FINALCHAPTER_RIFLE_EQUIPPED` | Duke 556, Girardi ES9 (42%), Brass Knuckles (40%), EDC Knife (30%), Switchblade (30%), Duke 1922 (21%), Zhang Wu Type 9 (15%), Klose K17 (11%), Schlamm DRX (11%) |
| `LO_GANG_GUN1H_AUTO` | Wortham W-10, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_GUN1H_AUTO_EQUIPPED` | Wortham W-10, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_GUN1H_DEFAULT` | Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_GANG_GUN1H_DEFAULT_EQUIPPED` | Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_GANG_GUN1H_PISTOL` | Scorpio Nipper .38 (54%), EDC Knife (30%), Switchblade (30%), Duke 1922 (18%), Girardi ES9 (18%), Combat Knife (10%), Survival Knife (10%), Klose K17 (9%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_GUN1H_PISTOL_EQUIPPED` | Scorpio Nipper .38 (54%), EDC Knife (30%), Switchblade (30%), Duke 1922 (18%), Girardi ES9 (18%), Combat Knife (10%), Survival Knife (10%), Klose K17 (9%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_GUN2H_DEFAULT_EQUIPPED` | Duke 556 (54%), Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Zhang Wu Type 9 (18%), Kozlov KZ-59 (16%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Fortune & Son Gorse 425 (4%), Duke Mustang .357 (3%), Fortune & Son Moreland 850 (2%), BZI Vatra (2%), Shrewsbury Hobo (2%), Shrewsbury Drifter (1%) |
| `LO_GANG_GUN2H_SHOTGUN_EQUIPPED` | Fortune & Son Gorse 425 (45%), Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Fortune & Son Moreland 850 (25%), Shrewsbury Hobo (20%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Shrewsbury Drifter (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_GANG_GUN2H_SNIPER_EQUIPPED` | Fortune & Son Laird 350 (100%), Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_GANG_KINGFISHER_GUN1H_DEFAULT` | Duke 1922 (36%), Bushcraft Knife (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%) |
| `LO_GANG_KINGFISHER_GUN1H_DEFAULT_EQUIPPED` | Bushcraft Knife (30%), Hunting Knife (30%), Hawk & Little .38 (24%), Scorpio Nipper .38 (24%), Wortham WCR1 (24%), Combat Knife (20%), Survival Knife (20%), Duke 1922 (16%), Scorpio Akulus (12%) |
| `LO_GANG_KINGFISHER_GUN2H_DEFAULT_EQUIPPED` | Shrewsbury Drifter (40%), Duke 1922 (36%), Bushcraft Knife (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Fortune & Son Moreland 850 (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%), Wortham W-22 (16%), Hawk & Little Mediator (12%), Duke 556 (8%), Hillinger M306 (4%) |
| `LO_GANG_KINGFISHER_GUN2H_RIFLE_EQUIPPED` | Wortham W-22 (40%), Duke 1922 (36%), Bushcraft Knife (30%), Hawk & Little Mediator (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Duke 556 (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%), Hillinger M306 (10%) |
| `LO_GANG_KINGFISHER_GUN2H_SHOTGUN_EQUIPPED` | Shrewsbury Drifter (67%), Duke 1922 (36%), Fortune & Son Moreland 850 (33%), Bushcraft Knife (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%) |
| `LO_GANG_KINGFISHER_GUN2H_SNIPER_EQUIPPED` | Fortune & Son Laird 350, Duke 1922 (36%), Bushcraft Knife (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%) |
| `LO_GANG_KINGFISHER_MELEE` | Bushcraft Knife (30%), Hunting Knife (30%), Combat Knife (20%), Survival Knife (20%) |
| `LO_GANG_KINGFISHER_PISTOL` | Scorpio Nipper .38 (60%), Duke 1922 (40%), Bushcraft Knife (30%), Hunting Knife (30%), Combat Knife (20%), Survival Knife (20%) |
| `LO_GANG_KOLT_GUN1H_AUTO_ONLY_EQUIPPED` | Wortham W-10, Brass Knuckles (60%), EDC Knife (18%), Switchblade (18%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN1H_DEFAULT` | Brass Knuckles (60%), Duke 1922 (43%), Scorpio Nipper .38 (29%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (14%), Klose K17 (14%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN1H_DEFAULT_EQUIPPED` | Brass Knuckles (60%), Duke 1922 (43%), Scorpio Nipper .38 (29%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (14%), Klose K17 (14%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN1H_INCLUDE_AUTO` | Brass Knuckles (60%), Duke 1922 (39%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (13%), Klose K17 (13%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN1H_INCLUDE_AUTO_EQUIPPED` | Brass Knuckles (60%), Duke 1922 (39%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (13%), Klose K17 (13%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN2H_AUTO_EQUIPPED` | Brass Knuckles (60%), Duke 1922 (39%), BZI Vatra (33%), Kozlov KZ-59 (28%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Vom Feuer VF5 (15%), Girardi ES9 (13%), Klose K17 (13%), Schlamm DW-9 (12%), Duke 556 (12%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN2H_DEFAULT_EQUIPPED` | Brass Knuckles (60%), Duke 1922 (39%), BZI Vatra (26%), Scorpio Nipper .38 (26%), Kozlov KZ-59 (23%), Fortune & Son Moreland 850 (20%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (13%), Klose K17 (13%), Vom Feuer VF5 (12%), Schlamm DW-9 (10%), Duke 556 (9%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN2H_SHOTGUN_EQUIPPED` | Fortune & Son Moreland 850 (100%), Brass Knuckles (60%), Duke 1922 (39%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (13%), Klose K17 (13%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_GUN2H_SNIPER_EQUIPPED` | Shrewsbury SM-69, Brass Knuckles (60%), Duke 1922 (39%), Scorpio Nipper .38 (26%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (13%), Klose K17 (13%), Wortham W-10 (5%), Wortham WCR1 (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_MELEE` | Brass Knuckles (60%), Duke 1922 (43%), Scorpio Nipper .38 (29%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (14%), Klose K17 (14%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_KOLT_MELEE_BAT` | Baseball Bat, Aluminum Bat (0%) |
| `LO_GANG_KOLT_MELEE_BAT_EQUIPPED` | Baseball Bat (60%), Aluminum Bat (40%) |
| `LO_GANG_KOLT_MELEE_BAT_EQUIPPED_PLUS_1H` | Baseball Bat (60%), Aluminum Bat (40%), Duke 1922 (39%), Scorpio Nipper .38 (26%), Girardi ES9 (13%), Klose K17 (13%), Wortham W-10 (5%), Wortham WCR1 (5%) |
| `LO_GANG_KOLT_MELEE_CLUB_EQUIPPED` | Pipe Wrench |
| `LO_GANG_KOLT_PISTOL` | Brass Knuckles (60%), Duke 1922 (43%), Scorpio Nipper .38 (29%), EDC Knife (18%), Switchblade (18%), Girardi ES9 (14%), Klose K17 (14%), Combat Knife (2%), Survival Knife (2%) |
| `LO_GANG_M7_GUN1H_DEFAULT` | Girardi ES9 (52%), Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%), Wortham W-10 (20%), Klose K17 (18%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_GANG_M7_GUN1H_DEFAULT_EQUIPPED` | Girardi ES9 (52%), Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%), Wortham W-10 (20%), Klose K17 (18%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_GANG_M7_GUN1H_PISTOL_EQUIPPED` | Girardi ES9 (75%), Brass Knuckles (50%), EDC Knife (25%), Klose K17 (25%), Switchblade (25%) |
| `LO_GANG_M7_GUN2H_DEFAULT_EQUIPPED` | Kozlov KZ-59 (72%), Girardi ES9 (52%), Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%), Wortham W-10 (20%), Klose K17 (18%), BZI Vatra (14%), Duke 556 (8%), Hawk & Little .38 (8%), Girardi AZ1200 (5%), Duke Mustang .357 (2%) |
| `LO_GANG_M7_GUN2H_RIFLE_EQUIPPED` | Kozlov KZ-59 (90%), Girardi ES9 (52%), Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%), Wortham W-10 (20%), Klose K17 (18%), Duke 556 (10%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_GANG_M7_GUN2H_SHOTGUN_EQUIPPED` | Girardi AZ1200, Girardi ES9 (52%), Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%), Wortham W-10 (20%), Klose K17 (18%), Hawk & Little .38 (8%), Duke Mustang .357 (2%) |
| `LO_GANG_M7_MELEE` | Brass Knuckles (50%), EDC Knife (25%), Switchblade (25%) |
| `LO_GANG_MELEE` | EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_GANG_MELEE_2H` | Baseball Bat (38%), Aluminum Bat (22%), Crowbar (15%), Pipe (12%),  (5%), Cleaver (2%), Machete (2%), Sledgehammer (2%) |
| `LO_GANG_MELEE_BAT` | Baseball Bat (63%), Aluminum Bat (37%) |
| `LO_GANG_POLILLANEGRA_GUN1H_DEFAULT` | Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Fairview Kalinga .50 (14%) |
| `LO_GANG_POLILLANEGRA_GUN1H_DEFAULT_EQUIPPED` | Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Fairview Kalinga .50 (14%) |
| `LO_GANG_POLILLANEGRA_GUN1H_PISTOL` | Duke 1922 (80%), Combat Knife (50%), Survival Knife (50%), Fairview Kalinga .50 (20%) |
| `LO_GANG_POLILLANEGRA_GUN2H_DEFAULT` | Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Kozlov KZ-59 (43%), Kozlov KVGA-12 (20%), AdB PD-90 (15%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Duke 556 (14%), Fairview Kalinga .50 (14%), Vom Feuer VF-G1 (7%) |
| `LO_GANG_POLILLANEGRA_GUN2H_DEFAULT_EQUIPPED` | Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Kozlov KZ-59 (43%), Kozlov KVGA-12 (20%), AdB PD-90 (15%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Duke 556 (14%), Fairview Kalinga .50 (14%), Vom Feuer VF-G1 (7%) |
| `LO_GANG_POLILLANEGRA_GUN2H_RIFLE_EQUIPPED` | Kozlov KZ-59 (67%), Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Duke 556 (22%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Fairview Kalinga .50 (14%), Vom Feuer VF-G1 (11%) |
| `LO_GANG_POLILLANEGRA_GUN2H_SHOTGUN_EQUIPPED` | Kozlov KVGA-12, Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Fairview Kalinga .50 (14%) |
| `LO_GANG_POLILLANEGRA_GUN2H_SNIPER_EQUIPPED` | Fairview FF-SR, Duke 1922 (56%), Combat Knife (50%), Survival Knife (50%), Duke Mustang .357 (15%), Scorpio Akulus (15%), Fairview Kalinga .50 (14%) |
| `LO_GANG_POLILLANEGRA_MELEE` | Combat Knife (50%), Survival Knife (50%) |
| `LO_GANG_PTT_GUN1H_DEFAULT` | Klose K17 (80%), EDC Knife (50%), Switchblade (50%), Wortham W-10 (8%), Zhang Wu Type 9 (8%), Deever Tech DSG (5%) |
| `LO_GANG_PTT_GUN1H_DEFAULT_EQUIPPED` | Klose K17 (80%), EDC Knife (50%), Switchblade (50%), Wortham W-10 (8%), Zhang Wu Type 9 (8%), Deever Tech DSG (5%) |
| `LO_GANG_PTT_GUN1H_PISTOL` | Klose K17, EDC Knife (50%), Switchblade (50%) |
| `LO_GANG_PTT_GUN2H_DEFAULT_EQUIPPED` | Klose K17 (80%), Hawk & Little Mediator (56%), EDC Knife (50%), Switchblade (50%), BZI Vatra (25%), Wortham W-10 (8%), Zhang Wu Type 9 (8%), Duke 556 (7%), Kozlov KZ-59 (7%), Deever Tech DSG (5%), Fortune & Son Moreland 850 (5%) |
| `LO_GANG_PTT_GUN2H_RIFLE_EQUIPPED` | Hawk & Little Mediator (80%), Klose K17 (80%), EDC Knife (50%), Switchblade (50%), Duke 556 (10%), Kozlov KZ-59 (10%), Wortham W-10 (8%), Zhang Wu Type 9 (8%), Deever Tech DSG (5%) |
| `LO_GANG_PTT_GUN2H_SHOTGUN_EQUIPPED` | Fortune & Son Moreland 850, Klose K17 (80%), EDC Knife (50%), Switchblade (50%), Wortham W-10 (8%), Zhang Wu Type 9 (8%), Deever Tech DSG (5%) |
| `LO_GANG_PTT_MELEE` | EDC Knife (50%), Switchblade (50%) |
| `LO_GANG_PTT_MELEE_BAT_EQUIPPED` | Aluminum Bat, EDC Knife (50%), Switchblade (50%) |
| `LO_GANG_RIFLE` | Duke 556 (78%), Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Kozlov KZ-59 (22%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_GANG_SAN4SAN_GUN1H_AUTO` | Wortham W-10 (75%), EDC Knife (40%), Switchblade (40%), Zhang Wu Type 9 (25%), Brass Knuckles (20%) |
| `LO_GANG_SAN4SAN_GUN1H_AUTO_EQUIPPED` | Wortham W-10 (75%), EDC Knife (40%), Switchblade (40%), Zhang Wu Type 9 (25%), Brass Knuckles (20%) |
| `LO_GANG_SAN4SAN_GUN1H_DEFAULT` | Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Brass Knuckles (20%), Klose K17 (14%), Zhang Wu Type 9 (8%) |
| `LO_GANG_SAN4SAN_GUN1H_DEFAULT_EQUIPPED` | Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Brass Knuckles (20%), Klose K17 (14%), Zhang Wu Type 9 (8%) |
| `LO_GANG_SAN4SAN_GUN1H_PISTOL` | Scorpio Nipper .38 (80%), EDC Knife (40%), Switchblade (40%), Brass Knuckles (20%), Klose K17 (20%) |
| `LO_GANG_SAN4SAN_GUN2H_AUTO_EQUIPPED` | Duke 556 (67%), Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Kozlov KZ-59 (22%), Brass Knuckles (20%), Klose K17 (14%), Hawk & Little Mediator (11%), Zhang Wu Type 9 (8%) |
| `LO_GANG_SAN4SAN_GUN2H_DEFAULT` | Duke 556 (57%), Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Brass Knuckles (20%), Kozlov KZ-59 (19%), Girardi Verro (15%), Klose K17 (14%), Hawk & Little Mediator (9%), Zhang Wu Type 9 (8%) |
| `LO_GANG_SAN4SAN_GUN2H_DEFAULT_EQUIPPED` | Duke 556 (57%), Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Brass Knuckles (20%), Kozlov KZ-59 (19%), Girardi Verro (15%), Klose K17 (14%), Hawk & Little Mediator (9%), Zhang Wu Type 9 (8%) |
| `LO_GANG_SAN4SAN_GUN2H_SHOTGUN_EQUIPPED` | Girardi Verro, Scorpio Nipper .38 (56%), EDC Knife (40%), Switchblade (40%), Wortham W-10 (22%), Brass Knuckles (20%), Klose K17 (14%), Zhang Wu Type 9 (8%) |
| `LO_GANG_SAN4SAN_MELEE` | EDC Knife (40%), Switchblade (40%), Brass Knuckles (20%) |
| `LO_GANG_SMG_EQUIPPED` | Zhang Wu Type 9 (90%), Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), BZI Vatra (10%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_GENERIC_CRIMINAL` | Scorpio Nipper .38 (54%), EDC Knife (30%), Switchblade (30%), Duke 1922 (18%), Girardi ES9 (18%), Combat Knife (10%), Survival Knife (10%), Klose K17 (9%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_REDNECK_FEMALE_DEFAULT` | Scorpio Nipper .38 (43%), Girardi ES9 (39%), Wortham W-22 (35%), Fortune & Son Gorse 425 (30%), Bushcraft Knife (25%), EDC Knife (25%), Hunting Knife (25%), Switchblade (25%), Hawk & Little Mediator (18%), Wortham W-14 (18%), Wortham WCR1 (10%), Klose K17 (8%) |
| `LO_REDNECK_MALE_DEFAULT` | Fortune & Son Moreland 850 (47%), Girardi ES9 (43%), Duke 1922 (40%), Girardi AZ1200 (23%), Brass Knuckles (20%), Bushcraft Knife (20%), EDC Knife (20%), Hunting Knife (20%), Switchblade (20%), Wortham W-22 (15%), Hawk & Little .38 (9%), Hawk & Little Mediator (8%), Wortham W-14 (8%), Klose K17 (7%), Duke Mustang .357 (1%) |

## Missions

| Name | Weapons |
|---|---|
| `FISTS_OR_KNIFE` | EDC Knife (20%), Switchblade (20%), Chef's Knife (13%), Fillet Knife (13%), Vegetable Knife (13%), Bushcraft Knife (5%), Diving Knife (5%), Hunting Knife (5%), Combat Knife (2%), Survival Knife (2%) |
| `LO_AIR_BEACH_BUYER` | Wortham WCR1 |
| `LO_AIR_BEACH_CONTACT` | Wortham WCR1 |
| `LO_AIR_BEACH_NATE` | Schlamm DRX |
| `LO_AIR_BEACH_NATE_EQUIP` | Schlamm DRX |
| `LO_AIR_BEACH_SYNTHOLFK_COMPOUND_BAT_EQUIP` | Aluminum Bat |
| `LO_AIR_BEACH_SYNTHOLFK_COMPOUND_HIGH_EQUIP` | Schlamm DRX, Vom Feuer VF5 |
| `LO_AIR_BEACH_SYNTHOLFK_COMPOUND_LOW_EQUIP` | Schlamm DRX, Shrewsbury Hobo |
| `LO_AIR_BEACH_SYNTHOLFK_ROOF_EQUIP` | Vom Feuer VF5C |
| `LO_AIR_BEACH_SYNTHOLFK_TRUNK_EQUIP` | Scorpio Nipper .38 |
| `LO_AIR_BUS_FRANCISCO` | Girardi ES9 |
| `LO_AIR_FINAL_BODYBUILDER_PISTOL` | Klose K17 |
| `LO_AIR_FINAL_JASON_PISTOL_SUPPRESSED` | Klose K17 |
| `LO_AIR_FINAL_KORDELL_HEAVY` | Goodwin LMG 6 |
| `LO_AIR_FINAL_KORDELL_MAGNUM` | Duke Mustang .357 |
| `LO_AIR_FINAL_LUCIA_PISTOL` | Klose K17 |
| `LO_AIR_FINAL_LUCIA_RIFLE` | Klose K17, Duke 556 |
| `LO_AIR_TAIL_FRANCISCO` | Girardi ES9 |
| `LO_AIR_TAIL_KORDELL` | Duke Mustang .357 |
| `LO_AIR_TAIL_NATE` | Schlamm DRX |
| `LO_AIR_TAIL_RAINA` | Klose K17 |
| `LO_AIR_TRUCK_FRANCISCO` | Hillinger Heathen |
| `LO_AIR_TRUCK_KORDELL` | AdB M350, Duke Mustang .357 |
| `LO_AIR_TRUCK_NATE` | Girardi Super400 |
| `LO_AIRFORCE_RIFLE` | Duke 556, Klose K17 |
| `LO_ANIM_BASIC` | Duke 556, Klose K17 |
| `LO_ANIM_COMPACTGL` | Hillinger Boomer |
| `LO_ANIM_GRENADE_LAUNCHER` | Deever Tech GLR40 |
| `LO_ANIM_SPEARGUN` | Arras Bullhead |
| `LO_BAN_CARTE_ANDREA` | Duke 1922 |
| `LO_BAN_FINAL_ANDREA` | Vom Feuer VF5 |
| `LO_BAN_FINAL_NICOLE` | Klose K17 |
| `LO_BAN_FINAL_RAUL` | Duke 556, Duke 1922 |
| `LO_BAN_FINAL_RAUL_SIDEARM_ONLY` | Duke 1922 |
| `LO_BIKINI_ROBBER_GOLF_CART_DRIVER` | Wortham WCR1 |
| `LO_BIL_BOSS_HITMAN` | Klose K17 |
| `LO_BIL_CONFR_BLEDAR` | Duke 1922 |
| `LO_BIL_CONFR_DARDAN` | Schlamm DRX |
| `LO_BIL_CONFR_ERJON` | AdB FRA |
| `LO_BIL_CONFR_GIORGIO` | Duke Mustang .357 |
| `LO_BIL_FINAL_JASON` | Girardi ES9 |
| `LO_BIL_MTL_COMPACT_SMG` | Vom Feuer VF5 (60%), Girardi ES9 (50%), Klose K17 (50%), Schlamm DW-9 (40%) |
| `LO_BIL_MTL_FLASHBANG` | Flash Grenade, Schlamm DW-9 |
| `LO_BIL_MTL_MICRO_SMG` | Girardi ES9, Wortham W-10 |
| `LO_BIL_MTL_PISTOL` | Girardi ES9 (50%), Klose K17 (50%) |
| `LO_BIL_MTL_RIFLE` | Vom Feuer VF-G1, Girardi ES9 (50%), Klose K17 (50%) |
| `LO_BIL_MTL_SHOTGUN_MINIBOSS` | Kozlov KVGA-12, Girardi ES9 (50%), Klose K17 (50%) |
| `LO_BIL_PENT_JASON` | Duke 556, Girardi ES9 |
| `LO_BIL_PENT_LUCIA_B` | Girardi ES9 |
| `LO_BIL_PENT_LUCIA_M` | Schlamm DRX |
| `LO_BIL_PENT_RIFLE` | Kozlov KZ-59 |
| `LO_BIL_PENT_RPG` | Duke 556, Hauners H-AT |
| `LO_BIL_PENT_SHOTGUN` | Girardi Super400 |
| `LO_BIL_PENT_SMG` | Schlamm DW-9 |
| `LO_BIL_PENT_SNIPER_BRIAN` | Girardi ES9, Fairview FF-SR |
| `LO_BIL_PENT_SNIPER_MENDEZ` | Schlamm DRX, Fairview FF-50 |
| `LO_BIL_PICK_CASTRO` | Girardi ES9 |
| `LO_BIL_PICK_DC_PISTOL_POLYMER` | Klose K17 |
| `LO_BIL_PICK_DC_PISTOL_SERVICE` | Duke 1922 |
| `LO_BIL_PICK_DC_PISTOL_TACTICAL` | Schlamm DRX |
| `LO_BIL_PICK_DC_REVOLVER` | Wortham WCR1 |
| `LO_BIL_PICK_GALECKI` | Klose K17 |
| `LO_BIL_PICK_UC_PISTOL` | Klose K17 |
| `LO_BIL_PRECI_DEPUTY` | Flashlight, Klose K17 |
| `LO_BIL_PRECI_DEPUTY_ARMOURY` | Goodwin Comshot 12, Flashlight, Klose K17 |
| `LO_BIL_PRECI_JASON_ARMOURY` | Duke 556 |
| `LO_CLB_DEAL_DRE` | Klose K17 |
| `LO_CLB_DEAL_DRE_NO_EQUIP` | Klose K17 |
| `LO_CLB_DEAL_DRUGTESTER` | BZI Vatra |
| `LO_CLB_DEAL_ENEMY_PISTOL` | Klose K17 |
| `LO_CLB_DEAL_ENEMY_SMG` | Wortham W-10 (40%), BZI Vatra (30%), Zhang Wu Type 9 (30%) |
| `LO_CLB_DEAL_KNIFE` | EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_CLB_DEAL_MARCEL` | Zhang Wu Type 9 |
| `LO_CLB_DEAL_WRENCH` | Pipe Wrench |
| `LO_CLB_HELI_CASHCITY_AUTORIFLE_ASSAULT_01` | Kozlov Hind |
| `LO_CLB_HELI_CASHCITY_AUTORIFLE_ASSAULT_02` | Kozlov Hind |
| `LO_CLB_HELI_CASHCITY_AUTORIFLE_CARBINE_01` | Duke 556 |
| `LO_CLB_HELI_CASHCITY_PISTOL_POLYMER_01` | Klose K17 |
| `LO_CLB_HELI_CASHCITY_PISTOL_POLYMER_01_EQUIPPED` | Klose K17 |
| `LO_CLB_HELI_CASHCITY_PISTOL_POLYMER_02` | Klose K17 |
| `LO_CLB_HELI_CASHCITY_PISTOL_POLYMER_AUTO_01` | Klose K17 MCD |
| `LO_CLB_HELI_CASHCITY_PISTOL_TACTICAL_01` | Schlamm DRX |
| `LO_CLB_HELI_CASHCITY_PISTOL_TACTICAL_02` | Schlamm DRX |
| `LO_CLB_HELI_CASHCITY_SHOTGUN_PUMP` | Fortune & Son Gorse 425 |
| `LO_CLB_HELI_CASHCITY_SMG_TACTICAL_01` | Deever Tech DSG |
| `LO_CLB_HELI_CASHCITY_SMG_TACTICAL_02` | Deever Tech DSG |
| `LO_CLB_HELI_SMG_BAELUX` | Wortham W-10 |
| `LO_CLB_HELI_SMG_ROXY` | Wortham W-10 |
| `LO_CLB_PARTY_BUSH_KNUCKLES` | Brass Knuckles |
| `LO_CLB_PARTY_DWNPLY_PISTOL` | Klose K17 |
| `LO_CLB_PARTY_LAVAUGHN_BAT` | Aluminum Bat |
| `LO_CLB_STEAL_BUSH_KNUCKLES_PISTOL_NO_EQUIP` | Brass Knuckles, Klose K17 |
| `LO_CLB_TOWER_ABEL` | Kozlov KZ-59 |
| `LO_CLB_TOWER_CARBINE` | Duke 556 |
| `LO_CLB_TOWER_CARBINE_FLASHLIGHT` | Duke 556 |
| `LO_CLB_TOWER_COMPACTSMG` | Vom Feuer VF5 |
| `LO_CLB_TOWER_LOBBY_01` | Fortune & Son Moreland 850 |
| `LO_CLB_TOWER_LOBBY_02` | Scorpio Nipper .38 |
| `LO_CLB_TOWER_MICROSMG` | Wortham W-10 |
| `LO_CLB_TOWER_PISTOL` | Klose K17 |
| `LO_CLB_TOWER_PISTOL_FLASHLIGHT` | Klose K17 |
| `LO_CLB_TOWER_RAYMOND` | Kozlov Hind |
| `LO_CLB_TOWER_S4S_AUTORIFLE` | Kozlov KZ-59 (40%), Duke 556 (30%), Hawk & Little Mediator (30%) |
| `LO_CLB_TOWER_S4S_PISTOL` | Scorpio Nipper .38 (70%), Klose K17 (30%) |
| `LO_CLB_TOWER_S4S_PISTOL_PANTS` | Scorpio Nipper .38 |
| `LO_CLB_TOWER_S4S_SMG` | Wortham W-10 (70%), Zhang Wu Type 9 (30%) |
| `LO_CLB_TOWER_SHOTGUN` | Fortune & Son Moreland 850 |
| `LO_CLB_TOWER_SHOTGUN_FLASHLIGHT` | Fortune & Son Moreland 850 |
| `LO_CLB_VIDEO_BAT_BAELUX` | Baseball Bat |
| `LO_CLB_VIDEO_BAT_LUCIA` | Baseball Bat, Klose K17 MCD |
| `LO_CLB_VIDEO_BAT_ROXY` | Baseball Bat |
| `LO_CMP_CHOP_GUN1H_DEFAULT` | Scorpio Nipper .38 (33%), EDC Knife (30%), Switchblade (30%), Hawk & Little .38 (13%), Wortham WCR1 (13%), Duke 1922 (11%), Girardi ES9 (11%), Combat Knife (10%), Survival Knife (10%), Wortham W-10 (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%), Klose K17 (5%), Duke Mustang .357 (3%) |
| `LO_CMP_GRLAB_GUN1H_DEFAULT` | Combat Knife, Schlamm DRX |
| `LO_CMP_GRLAB_GUN2H_RIFLE` | Combat Knife, Schlamm DRX, Hawk & Little Mediator |
| `LO_CMP_GRLAB_GUN2H_SHOTGUN` | Combat Knife, Schlamm DRX, Fortune & Son Gorse 425 |
| `LO_CMP_GRLAB_GUN_RANDOM` | Combat Knife, Schlamm DRX, Fortune & Son Gorse 425 (40%), Hawk & Little Mediator (40%), Schlamm DRX (20%) |
| `LO_CMP_KDOCK_BAT_CHARGE` | Baseball Bat, Combat Knife |
| `LO_COA_HELIS` | Duke 556, Baton, Binoculars, Klose K17 |
| `LO_COA_HELIS_ROCKET` | Duke 556, Hauners H-AT, Baton, Binoculars, Klose K17 |
| `LO_COA_RAID_DARDAN` | Kozlov KZ-59, Combat Knife, Schlamm DRX |
| `LO_COA_RAID_DARDAN_EQUIPPED` | Kozlov KZ-59, Combat Knife, Schlamm DRX |
| `LO_COA_RAID_DISPATCH_DRIVE` | Schlamm DRX, Duke 556 (100%) |
| `LO_COA_RAID_DISPATCH_FOOT` | Schlamm DRX, Duke 556 (80%), Girardi Super400 (10%), Vom Feuer VF5 (10%) |
| `LO_COA_RAID_DISPATCH_FOOT_FLASHLIGHT` | Duke 556, Girardi ES9 |
| `LO_COA_RAID_ERJON` | AdB FRA, Combat Knife, Girardi ES9 |
| `LO_COA_RAID_ERJON_EQUIPPED` | AdB FRA, Combat Knife, Girardi ES9 |
| `LO_COA_RAID_JASIR` | Hillinger Heathen, Combat Knife, Klose K17 |
| `LO_COA_RAID_JASIR_EQUIPPED` | Hillinger Heathen, Combat Knife, Klose K17 |
| `LO_COA_RAID_JASON` | Combat Knife, Schlamm DRX, Deever Tech DSG, Fairview FF-SR |
| `LO_COA_RAID_JASON_EQUIPPED` | Combat Knife, Schlamm DRX, Deever Tech DSG, Fairview FF-SR |
| `LO_COA_RAID_LIZ` | Duke 556, Combat Knife, Schlamm DRX |
| `LO_COA_RAID_LIZ_02` | Duke 556, Combat Knife, Schlamm DRX |
| `LO_COA_RAID_LIZ_02_EQUIPPED` | Duke 556, Combat Knife, Schlamm DRX |
| `LO_COA_RAID_LIZ_EQUIPPED` | Duke 556, Combat Knife, Schlamm DRX |
| `LO_COA_RAID_LUCIA` | Baton, Klose K17, Scorpio Akulus, Hillinger M306 TMR, Binoculars |
| `LO_COA_RAID_LUCIA_AKIMBO` | Vom Feuer VF-G1, Baton, Klose K17, Scorpio Akulus, Hillinger M306 TMR, Binoculars |
| `LO_COA_RAID_LUCIA_AKIMBO_EQUIPPED` | Vom Feuer VF-G1, Baton, Klose K17, Scorpio Akulus, Hillinger M306 TMR, Binoculars |
| `LO_COA_RAID_LUCIA_NET` | Vom Feuer VF-G1, Deever Tech GLR40, Baton, Klose K17, Scorpio Akulus, Binoculars |
| `LO_COA_RAID_LUCIA_NET_EQUIPPED` | Vom Feuer VF-G1, Deever Tech GLR40, Baton, Klose K17, Scorpio Akulus, Binoculars |
| `LO_COA_RAID_LUCIA_PISTOL_EQUIPPED` | Baton, Klose K17, Scorpio Akulus, Hillinger M306 TMR, Binoculars |
| `LO_COA_RAID_LUCIA_RIFLE_ALT_EQUIPPED` | Vom Feuer VF-G1, Baton, Klose K17, Scorpio Akulus, Binoculars |
| `LO_COA_RAID_LUCIA_RIFLE_EQUIPPED` | Baton, Klose K17, Scorpio Akulus, Hillinger M306 TMR, Binoculars |
| `LO_COA_RAID_RPG` | Hauners H-AT |
| `LO_COA_RAID_VINNY` | Duke 556, Combat Knife, Klose K17 |
| `LO_COA_RAID_VINNY_02` | Duke 556, Combat Knife, Klose K17 |
| `LO_COA_RAID_VINNY_02_EQUIPPED` | Duke 556, Combat Knife, Klose K17 |
| `LO_COA_RAID_VINNY_EQUIPPED` | Duke 556, Combat Knife, Klose K17 |
| `LO_COA_SHIP_DRUG_CARTEL` | Duke 556, Combat Knife, Duke 1922 |
| `LO_COA_SHIP_DRUG_CARTEL_BURST` | Hillinger Heathen, Combat Knife, Duke 1922 |
| `LO_COA_SHIP_DRUG_CARTEL_FIGHTER` | Combat Knife, Kozlov KZ-59, Fairview Kalinga .50 |
| `LO_COA_SHIP_DRUG_CARTEL_FLASHLIGHT` | Duke 556, Combat Knife, Duke 1922 |
| `LO_COA_SHIP_DRUG_CARTEL_PISTOL_FIFTYCAL` | Combat Knife, Fairview Kalinga .50 |
| `LO_COA_SHIP_DRUG_CARTEL_PISTOL_SERVICE` | Combat Knife, Duke 1922 |
| `LO_COA_SHIP_DRUG_CARTEL_SEMIAUTO` | Combat Knife, Hillinger M306 TMR, Duke 1922 |
| `LO_COA_SHIP_DRUG_CARTEL_SHOTGUN_AUTO` | Combat Knife, Fairview Kalinga .50, Kozlov KVGA-12 |
| `LO_COA_SHIP_DRUG_CARTEL_SMG_ASSAULT` | Combat Knife, AdB PD-90, Fairview Kalinga .50 |
| `LO_COA_SHIP_JASON` | Vom Feuer VF-G1, Combat Knife, Schlamm DRX, Deever Tech DSG, Sticky Bomb, Flashlight |
| `LO_COA_SHIP_LUCIA` | Baton, Klose K17, Scorpio Akulus, Hillinger M306 TMR, Binoculars |
| `LO_COA_SHIP_SNIPER` | Combat Knife, Schlamm DRX, Deever Tech DSG, Fairview FF-SR |
| `LO_COA_SHIP_VINNY` | AdB M350 |
| `LO_CONTACT_SHOWROOM_TRAILER_CAR_DELIVER` | Klose K17, Wortham W-10 (50%), Duke 556 (30%), Fortune & Son Moreland 850 (20%) |
| `LO_CSC_DRT_BILLY` | Girardi ES9 |
| `LO_CSC_DRT_BRITTNEY` | Scorpio Nipper .38 |
| `LO_CSC_DRT_EJ` | Klose K17 |
| `LO_CSC_DRT_IAN` | Klose K17 |
| `LO_CSC_DRT_RICKY` | Girardi ES9 |
| `LO_CSC_DRT_SAM` | Scorpio Nipper .38 |
| `LO_CSS_MMGMP_KIRK` | Klose K17, Flashlight |
| `LO_CSS_SKYMR_DR_MERLE` | Hunting Knife, Flashlight |
| `LO_DUMPSTER_PED_GUN` | Klose K17 MCD |
| `LO_ECO_FINALE_MUTANDIS_LOADOUT` | Deever Tech DSG (60%), Klose K17 (40%) |
| `LO_GOLF` | Golf Club, driver (20%), Golf Club, iron (20%), Golf Club, mini-golf putter (20%), Golf Club, putter (20%), Golf Club, wedge (20%) |
| `LO_HAMMER_LADY` | Claw Hammer |
| `LO_HOMELESS_DEFAULT` | EDC Knife (50%), Switchblade (50%) |
| `LO_HUNTER_GUN2H_SNIPER_EQUIPPED` | Fortune & Son Laird 350, Bushcraft Knife (50%), Hunting Knife (50%) |
| `LO_IE_CCRASH_REWARD_ASSAULT_SHORT` | Kozlov Hind |
| `LO_IE_HOPAM_BAT` | Baseball Bat, Combat Knife, Duke 1922 (43%), Scorpio Nipper .38 (29%), Girardi ES9 (14%), Klose K17 (14%) |
| `LO_IE_NTTUL_SHOTGUN` | Klose K17, Mason & Keen Longshot |
| `LO_IE_POLCC_SMG` | Schlamm DW-9 |
| `LO_IE_PSMUG_REWARD_RIFLE` | Vom Feuer VF5 |
| `LO_INT_CHASE_DONNIE` | Hawk & Little .38 |
| `LO_INT_CHASE_KF_PISTOL` | Scorpio Nipper .38 |
| `LO_INT_CHASE_KF_PISTOL_EQUIPPED` | Scorpio Nipper .38 |
| `LO_INT_CHASE_KF_RIFLE` | Scorpio Nipper .38, Wortham W-22 |
| `LO_INT_CHASE_KF_RIFLE_02_EQUIPPED` | Wortham W-14, Scorpio Nipper .38 |
| `LO_INT_CHASE_KF_RIFLE_EQUIPPED` | Scorpio Nipper .38, Wortham W-22 |
| `LO_INT_CHASE_KF_SHOTGUN` | Scorpio Nipper .38, Shrewsbury Drifter |
| `LO_INT_CHASE_KF_SHOTGUN_EQUIPPED` | Scorpio Nipper .38, Shrewsbury Drifter |
| `LO_INT_PROLO_PISTOL` | Klose K17 |
| `LO_INT_PROLO_PISTOL_HOLSTERED` | Klose K17 |
| `LO_ITG_KINGFISHER_EQUIPPED` | Wortham W-22 (50%), Hawk & Little Mediator (40%), Duke 1922 (36%), Bushcraft Knife (30%), Hunting Knife (30%), Scorpio Nipper .38 (24%), Combat Knife (20%), Hawk & Little .38 (20%), Survival Knife (20%), Wortham WCR1 (20%), Shrewsbury Drifter (10%) |
| `LO_JIMMY_SPEARGUN` | Arras Bullhead |
| `LO_MENDEZ` | Schlamm DRX |
| `LO_MISSION_DEFAULT_ASSAULT` | Kozlov KZ-59 |
| `LO_MISSION_DEFAULT_ASSAULT_NO_EQUIP` | Kozlov KZ-59 |
| `LO_MISSION_DEFAULT_BULLPUP_RIFLE` | Hillinger Heathen |
| `LO_MISSION_DEFAULT_BULLPUP_RIFLE_NO_EQUIP` | Hillinger Heathen |
| `LO_MISSION_DEFAULT_CARBINE` | Duke 556 |
| `LO_MISSION_DEFAULT_CARBINE_NO_EQUIP` | Duke 556 |
| `LO_MISSION_DEFAULT_PISTOL` | Klose K17 |
| `LO_MISSION_DEFAULT_PISTOL_NO_EQUIP` | Klose K17 |
| `LO_MISSION_DEFAULT_PISTOL_SERVICE` | Duke 1922 |
| `LO_MISSION_DEFAULT_PISTOL_SERVICE_NO_EQUIP` | Duke 1922 |
| `LO_MISSION_DEFAULT_REVOLVER_CIVILIAN` | Hawk & Little .38 |
| `LO_MISSION_DEFAULT_REVOLVER_CIVILIAN_NO_EQUIP` | Hawk & Little .38 |
| `LO_MISSION_DEFAULT_REVOLVER_COMPACT` | Wortham WCR1 |
| `LO_MISSION_DEFAULT_REVOLVER_COMPACT_NO_EQUIP` | Wortham WCR1 |
| `LO_MISSION_DEFAULT_SHOTGUN_DOUBLE` | Mason & Keen Longshot |
| `LO_MISSION_DEFAULT_SHOTGUN_DOUBLE_NO_EQUIP` | Mason & Keen Longshot |
| `LO_MISSION_DEFAULT_SHOTGUN_PUMP` | Fortune & Son Moreland 850 |
| `LO_MISSION_DEFAULT_SHOTGUN_PUMP_NO_EQUIP` | Fortune & Son Moreland 850 |
| `LO_MISSION_DEFAULT_SMG_MICRO` | Wortham W-10 |
| `LO_MISSION_DEFAULT_SMG_MICRO_NO_EQUIP` | Wortham W-10 |
| `LO_MISSION_DEFAULT_SMG_TACTICAL` | Deever Tech DSG |
| `LO_MISSION_DEFAULT_SMG_TACTICAL_NO_EQUIP` | Deever Tech DSG |
| `LO_MNY_ESCRT_FAP_ASSAULT` | Kozlov KZ-59 |
| `LO_MNY_ESCRT_FAP_ASSAULT_NO_EQUIP` | Kozlov KZ-59 |
| `LO_MNY_ESCRT_FAP_COMPACT_SHORT_SMG` | Vom Feuer VF5C |
| `LO_MNY_ESCRT_FAP_COMPACT_SHORT_SMG_NO_EQUIP` | Vom Feuer VF5C |
| `LO_MNY_ESCRT_FAP_COMPACT_SMG` | Vom Feuer VF5 |
| `LO_MNY_ESCRT_FAP_COMPACT_SMG_NO_EQUIP` | Vom Feuer VF5 |
| `LO_MNY_ESCRT_FAP_MICRO_SMG` | Wortham W-10 |
| `LO_MNY_ESCRT_FAP_MICRO_SMG_NO_EQUIP` | Wortham W-10 |
| `LO_MNY_ESCRT_FAP_PISTOL` | Girardi ES9 |
| `LO_MNY_ESCRT_FAP_PISTOL_NO_EQUIP` | Girardi ES9 |
| `LO_MNY_ESCRT_SHOTGUN_01` | Kozlov KVGA-12 |
| `LO_MNY_ESCRT_SMG_01` | Zhang Wu Type 9 |
| `LO_MNY_KIDNP_ALEJANDRO` | Combat Knife, Klose K17, Schlamm DW-9 |
| `LO_MNY_KIDNP_ANDRES` | Combat Knife, Wortham WCR1 |
| `LO_MNY_KIDNP_GUSTAVO` | Combat Knife, Duke 1922 |
| `LO_MNY_KIDNP_LUCIA` | Combat Knife, Duke 1922, Binoculars |
| `LO_MNY_KIDNP_MAX` | Vom Feuer VF-G1, Combat Knife, Klose K17 |
| `LO_MNY_PARTY_CARBINE` | Duke 556 |
| `LO_MNY_PARTY_CONSTRUCTION_BOSS` | Girardi ES9 |
| `LO_MNY_PARTY_EQUIP_ASSAULT` | Kozlov KZ-59 |
| `LO_MNY_PARTY_EQUIP_CARBINE` | Duke 556 |
| `LO_MNY_PARTY_EQUIP_PISTOL` | Girardi ES9 |
| `LO_MNY_PARTY_GOON01_STAYSTOFIGHT` | Girardi ES9 |
| `LO_MNY_PARTY_GUSTAVO` | Duke 1922 |
| `LO_MNY_PARTY_HEAVY_GPMG` | Duke 556 |
| `LO_MNY_PARTY_PISTOL` | Girardi ES9 |
| `LO_MNY_PARTY_SMG` | Vom Feuer VF5 |
| `LO_MNY_PARTY_SMG_SHORT` | Vom Feuer VF5 |
| `LO_MTL_DRIVE_KOLT_GUN_ONLY` | Wortham WCR1 |
| `LO_MTL_DRIVE_KOLT_HG_CROWBAR` | Crowbar, Wortham WCR1 |
| `LO_MTL_PAIN_DUNK` | Scorpio Nipper .38 |
| `LO_OPEN_CARRY_DEFAULT_EQUIPPED` | Duke 1922 (50%), Girardi ES9 (50%), Hawk & Little Mediator (50%), Kozlov KZ-59 (50%) |
| `LO_OPEN_CARRY_ONBACK_DEFAULT` | Wortham W-14 (33%), Duke 556 (28%), Duke 1922 (18%), Girardi ES9 (18%), Klose K17 (18%), Schlamm DRX (18%), Scorpio Nipper .38 (18%), Hillinger M306 (17%), Hillinger Heathen (11%), Kozlov KZ-59 (11%), Duke Mustang .357 (10%) |
| `LO_OPEN_CARRY_RURAL_EQUIPPED` | Duke 1922 (50%), Duke Mustang .357 (50%), Fortune & Son Laird 350 (50%), Wortham W-22 (50%) |
| `LO_PTT_ABANDONEDCOMMUNITYCENTER_GUN1H_DEFAULT` | Klose K17 |
| `LO_ROB_DRIVE_JASON_RIFLE` | Duke 556 |
| `LO_ROB_DRIVE_RAUL` | Klose K17 |
| `LO_UNSTABLE_DEFAULT` | EDC Knife (50%), Switchblade (50%) |
| `LO_VC_PHONY_DEFAULT` | Duke 1922 (40%), Girardi ES9 (40%), Brass Knuckles (20%) |
| `LO_WEAPONSEXPORT_1H_DEFAULT` | Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
| `LO_WEAPONSEXPORT_2H_DEFAULT` | Duke 556, Klose K17, EDC Knife (30%), Switchblade (30%), Combat Knife (10%), Survival Knife (10%), Chef's Knife (7%), Fillet Knife (7%), Vegetable Knife (7%) |
