# Weapons

The 109 weapons of the game, by the name that [GiveWeaponToPed](functions/GiveWeaponToPed.md) takes. Their pieces and their looks: [weapon-presets.md](weapon-presets.md).

```lua
-- client: a shotgun and twenty shells
GiveWeaponToPed(PlayerPedId(), 'weaponspec_shotgun_pumpaction_default', 20, false, true)
```

## Pistol

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_pistol_civilian_default` | Scorpio Nipper .38 | Compact Pistol | .380 Cal | Semi-Auto | 8 | Pistol Ammo |
| `weaponspec_pistol_fiftycal_default` | Fairview Kalinga .50 | .50 Cal Pistol | .50 Magnum | Semi-Auto | 7 | Pistol Ammo |
| `weaponspec_pistol_military_burst` | Girardi ES18 | Burst Pistol | 9mm | 3-Round Burst | 30 | Pistol Ammo |
| `weaponspec_pistol_military_default` | Girardi ES9 | Military Pistol | 9mm | Semi-Auto | 15 | Pistol Ammo |
| `weaponspec_pistol_polymer_auto` | Klose K17 MCD | Automatic Pistol | 9mm | Full Auto | 24 | Pistol Ammo |
| `weaponspec_pistol_polymer_default` | Klose K17 | Service Pistol | 9mm | Semi-Auto | 17 | Pistol Ammo |
| `weaponspec_pistol_service_default` | Duke 1922 | Heavy Pistol | .45 Cal | Semi-Auto | 8 | Pistol Ammo |
| `weaponspec_pistol_tactical_default` | Schlamm DRX | Tactical Pistol | 9mm | Semi-Auto | 17 | Pistol Ammo |

## Revolver

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_revolver_civilian_default` | Hawk & Little .38 | Double Action Revolver | .38 Special | Semi-Auto | 6 | Revolver Ammo |
| `weaponspec_revolver_compact_default` | Wortham WCR1 | Compact Revolver | .38 Special | Semi-Auto | 5 | Revolver Ammo |
| `weaponspec_revolver_heavy_default` | Scorpio Akulus | Heavy Revolver | .44 Magnum | Semi-Auto | 6 | Revolver Ammo |
| `weaponspec_revolver_long_default` | Hawk & Little Morgan | Special Revolver | .44 Magnum | Semi-Auto | 6 | Revolver Ammo |
| `weaponspec_revolver_magnum_default` | Duke Mustang .357 | Magnum Revolver | .357 Magnum | Semi-Auto | 6 | Revolver Ammo |

## Special pistol

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_special_flaregun_default` | Arras Flasher |  |  | Single Shot | 1 | Flare Gun Ammo |
| `weaponspec_special_stungun_default` | Coil Shocker |  |  | Single Shot | 12 | Coil Shocker Charge |

## Submachine gun

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_smg_assault_default` | AdB PD-90 | Assault SMG | 5.7×28mm | Full Auto | 30 | SMG Ammo |
| `weaponspec_smg_combatpdw_default` | Schlamm DW-9 | Combat SMG | 9mm | Full Auto | 30 | SMG Ammo |
| `weaponspec_smg_compact_default` | Vom Feuer VF5 | Military SMG | 9mm | Full Auto | 30 | SMG Ammo |
| `weaponspec_smg_compact_short` | Vom Feuer VF5C | Compact Military SMG | 9mm | Full Auto | 30 | SMG Ammo |
| `weaponspec_smg_heavy_default` | BZI Vatra | Heavy SMG | 9mm | Full Auto | 20 | SMG Ammo |
| `weaponspec_smg_machine_default` | Zhang Wu Type 9 | Machine Pistol | 9mm | Full Auto | 10 | SMG Ammo |
| `weaponspec_smg_micro_default` | Wortham W-10 | Micro SMG | 9mm | Full Auto | 20 | SMG Ammo |
| `weaponspec_smg_tactical_default` | Deever Tech DSG | Tactical SMG | 9mm | 3-Round Burst | 30 | SMG Ammo |

## Assault rifle

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_autorifle_assault_default` | Kozlov KZ-59 | Assault Rifle | 7.62×39mm | Full Auto | 30 | Assault Rifle Ammo |
| `weaponspec_autorifle_assault_short` | Kozlov Hind | Compact Assault Rifle | 7.62×39mm | Full Auto | 30 | Assault Rifle Ammo |
| `weaponspec_autorifle_battle_default` | AdB FRA | Battle Rifle | 7.62×51mm | Full Auto | 20 | Assault Rifle Ammo |
| `weaponspec_autorifle_bullpup_default` | Hillinger Heathen | Bullpup Rifle | 5.56×45mm | 3-Round Burst | 30 | Assault Rifle Ammo |
| `weaponspec_autorifle_carbine_default` | Duke 556 | Carbine Rifle | 5.56×45mm | Full Auto | 30 | Assault Rifle Ammo |
| `weaponspec_autorifle_special_default` | Vom Feuer VF-G1 | Special Carbine | 5.56×45mm | Full Auto | 30 | Assault Rifle Ammo |

## Tactical rifle

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_tacrifle_carbine_default` | Hawk & Little Mediator | Tactical Rifle | 9mm | Semi-Auto | 17 | Tactical Rifle Ammo |
| `weaponspec_tacrifle_hunting_default` | Wortham W-14 | Combat Rifle | 5.56×45mm | Semi-Auto | 20 | Tactical Rifle Ammo |
| `weaponspec_tacrifle_marksman_adv` | Hillinger M306 TMR | Marksman Elite Rifle | 7.62×51mm | Semi-Auto | 20 | Tactical Rifle Ammo |
| `weaponspec_tacrifle_marksman_default` | Hillinger M306 | Marksman Rifle | 7.62×51mm | Semi-Auto | 20 | Tactical Rifle Ammo |
| `weaponspec_tacrifle_sporting_default` | Wortham W-22 | Small Game Rifle | .22 LR | Semi-Auto | 15 | Small Game Rifle Ammo |

## Sniper rifle

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_sniper_country_default` | Fortune & Son Laird 350 | Sporting Sniper Rifle | 6.5mm | Bolt Action | 5 | Sniper Rifle Ammo |
| `weaponspec_sniper_heavy_default` | Fairview FF-50 | Heavy Sniper Rifle | .50 BFG | Semi-Auto | 5 | Sniper Rifle Ammo |
| `weaponspec_sniper_hunter_adv` | Shrewsbury SMS-01 | Advanced Sniper Rifle | 7.62×51mm | Bolt Action | 5 | Sniper Rifle Ammo |
| `weaponspec_sniper_hunter_default` | Shrewsbury SM-69 | Hunting Sniper Rifle | 7.62×51mm | Bolt Action | 5 | Sniper Rifle Ammo |
| `weaponspec_sniper_service_default` | Fairview FF-SR | Combat Sniper Rifle | .338 Magnum | Bolt Action | 10 | Sniper Rifle Ammo |

## Shotgun

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_shotgun_assault_default` | Goodwin Comshot 12 | Combat Shotgun | 12-Gauge | Semi-Auto | 7 | Shotgun Ammo |
| `weaponspec_shotgun_auto_default` | Kozlov KVGA-12 | Auto Shotgun | 12-Gauge | Full Auto | 8 | Shotgun Ammo |
| `weaponspec_shotgun_combat_default` | Girardi Super400 | Heavy Shotgun | 12-Gauge | Semi-Auto | 7 | Shotgun Ammo |
| `weaponspec_shotgun_double_default` | Mason & Keen Longshot | Sporting Shotgun | 12-Gauge | Break Action | 2 | Shotgun Ammo |
| `weaponspec_shotgun_double_short` | Mason & Keen Shortstraw | Sporting Sawed-Off | 12-Gauge | Break Action | 2 | Shotgun Ammo |
| `weaponspec_shotgun_pumpaction_default` | Fortune & Son Moreland 850 | Pump Action Shotgun | 12-Gauge | Pump Action | 5 |  |
| `weaponspec_shotgun_pumpaction_short` | Fortune & Son Gorse 425 | Stubby Shotgun | 12-Gauge | Pump Action | 5 |  |
| `weaponspec_shotgun_sbs_default` | Shrewsbury Drifter | Double Barrel Shotgun | 12-Gauge | Break Action | 2 | Shotgun Ammo |
| `weaponspec_shotgun_sbs_short` | Shrewsbury Hobo | Double Barrel Sawed-Off | 12-Gauge | Break Action | 2 | Shotgun Ammo |
| `weaponspec_shotgun_semiauto_default` | Girardi AZ1200 | Semi-Auto Shotgun | 12-Gauge | Semi-Auto | 5 | Shotgun Ammo |
| `weaponspec_shotgun_semiauto_short` | Girardi Verro | Semi-Auto Stubby Shotgun | 12-Gauge | Semi-Auto | 5 | Shotgun Ammo |

## Speargun

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_launched_speargun_default` | Arras Bullhead |  |  | Single Shot | 1 | Speargun Ammo |

## Heavy weapon

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_heavy_combatmg_default` | AdB M350 | Combat Machine Gun | 5.56×45mm | Full Auto | 100 | Machine Gun Ammo |
| `weaponspec_heavy_gpmg_default` | Goodwin LMG 6 | Assault Machine Gun | 7.62×51mm | Full Auto | 100 | Machine Gun Ammo |
| `weaponspec_launched_compactgl_default` | Hillinger Boomer | Compact Grenade Launcher | 40mm Grenade | Single Shot | 1 |  |
| `weaponspec_launched_grenade_default` | Deever Tech GLR40 | Rotary Grenade Launcher | 40mm Grenade | Semi-Auto | 6 | Grenade Launcher Ammo |
| `weaponspec_launched_rpg_default` | Hauners H-AT | Rocket Launcher | 66mm Rocket | Single Shot | 1 | RPG Ammo |

## Throwable

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_thrown_bomb_default` | Sticky Bomb |  |  |  |  | Sticky Bomb |
| `weaponspec_thrown_flashbang_default` | Flash Grenade |  |  |  |  | Flash Grenade |
| `weaponspec_thrown_grenade_default` | Frag Grenade |  |  |  |  | Frag Grenade |
| `weaponspec_thrown_molotov_default` | Molotov |  |  |  |  | Molotov |

## Melee weapon

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_melee_bat_default` | Baseball Bat |  |  |  |  |  |
| `weaponspec_melee_bat_metal` | Aluminum Bat |  |  |  |  |  |
| `weaponspec_melee_baton_default` | Baton |  |  |  |  |  |
| `weaponspec_melee_cleaver_01a` | Cleaver |  |  |  |  |  |
| `weaponspec_melee_crowbar_01a` | Crowbar |  |  |  |  |  |
| `weaponspec_melee_hammer_01a` | Claw Hammer |  |  |  |  |  |
| `weaponspec_melee_hammer_03a` | Claw Hammer |  |  |  |  |  |
| `weaponspec_melee_hammerlady_01` | Claw Hammer |  |  |  |  |  |
| `weaponspec_melee_knife_chef_01a` | Chef's Knife |  |  |  |  |  |
| `weaponspec_melee_knife_combat` | Combat Knife |  |  |  |  |  |
| `weaponspec_melee_knife_default` | Hunting Knife |  |  |  |  |  |
| `weaponspec_melee_knife_diver` | Diving Knife |  |  |  |  |  |
| `weaponspec_melee_knife_edc` | EDC Knife |  |  |  |  |  |
| `weaponspec_melee_knife_fillet` | Fillet Knife |  |  |  |  |  |
| `weaponspec_melee_knife_fixed` | Bushcraft Knife |  |  |  |  |  |
| `weaponspec_melee_knife_survival` | Survival Knife |  |  |  |  |  |
| `weaponspec_melee_knife_switchblade` | Switchblade |  |  |  |  |  |
| `weaponspec_melee_knife_vegetable_01a` | Vegetable Knife |  |  |  |  |  |
| `weaponspec_melee_knuckle_default` | Brass Knuckles |  |  |  |  |  |
| `weaponspec_melee_machete_default` | Machete |  |  |  |  |  |
| `weaponspec_melee_mallethammer_01a` | Mallet |  |  |  |  |  |
| `weaponspec_melee_pipe_01a` | Pipe |  |  |  |  |  |
| `weaponspec_melee_poolcue_default` | Pool Cue |  |  |  |  |  |
| `weaponspec_melee_shovel_01a` | Shovel |  |  |  |  |  |
| `weaponspec_melee_sledgehammer_01a` | Sledgehammer |  |  |  |  |  |
| `weaponspec_melee_spade_01a` | Spade |  |  |  |  |  |
| `weaponspec_melee_spanner_04a` | Wrench |  |  |  |  |  |
| `weaponspec_melee_spanner_04b` | Wrench |  |  |  |  |  |
| `weaponspec_melee_toolhammer_02a` | Club Hammer |  |  |  |  |  |
| `weaponspec_melee_torquewrench_01a` | Torque Wrench |  |  |  |  |  |
| `weaponspec_melee_wrench_01a` | Pipe Wrench |  |  |  |  |  |
| `weaponspec_melee_wrench_01b` | Pipe Wrench |  |  |  |  |  |

## Sports equipment

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_sports_american_football_default` | Football |  |  |  |  |  |
| `weaponspec_sports_american_football_mini` | Mini Football |  |  |  |  |  |
| `weaponspec_sports_basketball_default` | Basketball |  |  |  |  |  |
| `weaponspec_sports_flying_disc_default` | Wheee Disc |  |  |  |  |  |
| `weaponspec_sports_golf_driver_default` | Golf Club, driver |  |  |  |  |  |
| `weaponspec_sports_golf_iron_default` | Golf Club, iron |  |  |  |  |  |
| `weaponspec_sports_golf_putter_default` | Golf Club, putter |  |  |  |  |  |
| `weaponspec_sports_golf_putter_mini` | Golf Club, mini-golf putter |  |  |  |  |  |
| `weaponspec_sports_golf_wedge_default` | Golf Club, wedge |  |  |  |  |  |
| `weaponspec_sports_tennis_racket_default` | Tennis Racket |  |  |  |  |  |
| `weaponspec_sports_volleyball_default` | Volleyball |  |  |  |  |  |

## Tool

| Name | Weapon | Kind | Calibre | Fire | Magazine | Ammunition |
|---|---|---|---|---|---|---|
| `weaponspec_sports_fishingrod_default` | Fishing Rod |  |  |  |  |  |
| `weaponspec_tool_binoculars_default` | Binoculars |  |  |  |  |  |
| `weaponspec_tool_camera_default` | Camera |  |  |  |  |  |
| `weaponspec_tool_detector_default` | Metal Detector |  |  |  |  |  |
| `weaponspec_tool_flashlight_default` | Flashlight |  |  |  |  |  |
| `weaponspec_tool_fuelcan_default` | Gas Can |  |  |  |  |  |
