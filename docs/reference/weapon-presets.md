# Weapon presets

The 181 presets of the game that have pieces: a weapon as a character, a gang, a mission or a shop of the game carries it. Barrel, magazine, sight, grip, stock, finish: the pieces only.

```lua
local pieces = GetWeaponPresetComponents('weaponpreset_pistol_polymer_ambient_cashcity_01')
GiveWeaponToPed(PlayerPedId(), 'weaponspec_pistol_polymer_default', 60, false, true, pieces)
```

- Each preset goes with the weapon of its title. On another weapon, the game leaves out what does not fit.
- Given with the weapon, the pieces stay. [GiveWeaponComponentsToWeaponObject](natives/WEAPON/GiveWeaponComponentsToWeaponObject.md) puts them on the weapon in hand, until it is put away.
- A preset with one piece is a whole look, which the game unfolds: the weapon then lists other pieces than the one asked for.
- To change the look of a weapon a ped has, give it again with other pieces: the new one takes its place, and the rounds stay.
- The other players see them.

## `weaponspec_autorifle_assault_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_autorifle_assault_ambient_generic_02` | 10 |
| `weaponpreset_autorifle_assault_ambient_generic_06` | 13 |
| `weaponpreset_autorifle_assault_character_able_01` | 10 |
| `weaponpreset_autorifle_assault_character_dardan_01` | 16 |
| `weaponpreset_autorifle_assault_mission_mnykidnp_flash_01` | 11 |
| `weaponpreset_autorifle_assault_standard` | 10 |

## `weaponspec_autorifle_assault_short`

| Preset | Pieces |
|---|---|
| `weaponpreset_autorifle_assault_ambient_cashcity_short_01` | 13 |
| `weaponpreset_autorifle_assault_ambient_cashcity_short_02` | 14 |
| `weaponpreset_autorifle_assault_short_character_raymond_01` | 11 |
| `weaponpreset_autorifle_assault_short_ie_ccrash_01` | 12 |

## `weaponspec_autorifle_battle_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_autorifle_battle_character_erjon_01` | 13 |
| `weaponpreset_autorifle_battle_mission_mnykidnp_flash_01` | 13 |

## `weaponspec_autorifle_bullpup_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_autorifle_bullpup_character_francisco_01` | 11 |
| `weaponpreset_autorifle_bullpup_character_jasir_01` | 14 |
| `weaponpreset_autorifle_bullpup_standard` | 10 |

## `weaponspec_autorifle_carbine_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_autorifle_carbine_ambient_cashcity_01` | 11 |
| `weaponpreset_autorifle_carbine_ambient_dirtycop_01` | 12 |
| `weaponpreset_autorifle_carbine_ambient_fap_01` | 16 |
| `weaponpreset_autorifle_carbine_ambient_generic_02` | 10 |
| `weaponpreset_autorifle_carbine_ambient_generic_09` | 12 |
| `weaponpreset_autorifle_carbine_ambient_law_01` | 10 |
| `weaponpreset_autorifle_carbine_ambient_law_03` | 12 |
| `weaponpreset_autorifle_carbine_ambient_law_04` | 12 |
| `weaponpreset_autorifle_carbine_ambient_law_05` | 13 |
| `weaponpreset_autorifle_carbine_ambient_military_01` | 20 |
| `weaponpreset_autorifle_carbine_character_liz_01` | 13 |
| `weaponpreset_autorifle_carbine_character_liz_02` | 13 |
| `weaponpreset_autorifle_carbine_character_raul_02` | 1 |
| `weaponpreset_autorifle_carbine_character_vinny_01` | 13 |
| `weaponpreset_autorifle_carbine_character_vinny_02` | 13 |
| `weaponpreset_autorifle_carbine_mission_steal_helis_01` | 14 |
| `weaponpreset_autorifle_carbine_standard` | 10 |

## `weaponspec_autorifle_special_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_autorifle_special_ambient_generic_01` | 11 |
| `weaponpreset_autorifle_special_mission_coa_raid_01` | 12 |
| `weaponpreset_autorifle_special_mission_coa_ship_01` | 13 |

## `weaponspec_heavy_combatmg_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_heavy_combatmg_character_kordell_01` | 13 |
| `weaponpreset_heavy_combatmg_standard` | 11 |

## `weaponspec_heavy_gpmg_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_heavy_gpmg_character_kordell_01` | 1 |
| `weaponpreset_heavy_gpmg_standard` | 10 |

## `weaponspec_launched_compactgl_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_launched_compactgl_standard` | 4 |

## `weaponspec_launched_grenade_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_launched_grenade_standard` | 4 |

## `weaponspec_launched_rpg_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_launched_rpg_homing` | 4 |

## `weaponspec_melee_bat_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_melee_bat_character_baelux_01` | 1 |
| `weaponpreset_melee_bat_character_roxy_01` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_01` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_02` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_03` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_04` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_05` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_06` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_07` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_08` | 1 |
| `weaponpreset_melee_bat_wood_brand_eris_09` | 1 |
| `weaponpreset_melee_bat_wood_brand_lowell_01` | 1 |
| `weaponpreset_melee_bat_wood_brand_lowell_02` | 1 |
| `weaponpreset_melee_bat_wood_brand_lowell_03` | 1 |

## `weaponspec_melee_bat_metal`

| Preset | Pieces |
|---|---|
| `weaponpreset_melee_bat_metal_brand_eris_01` | 1 |
| `weaponpreset_melee_bat_metal_brand_eris_02` | 1 |
| `weaponpreset_melee_bat_metal_brand_eris_03` | 1 |
| `weaponpreset_melee_bat_metal_brand_eris_04` | 1 |
| `weaponpreset_melee_bat_metal_brand_lowell_01` | 1 |
| `weaponpreset_melee_bat_metal_brand_lowell_02` | 1 |

## `weaponspec_pistol_civilian_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_pistol_civilian_ambient_generic_03` | 7 |
| `weaponpreset_pistol_civilian_ambient_generic_05` | 7 |
| `weaponpreset_pistol_civilian_character_dunk_01` | 8 |
| `weaponpreset_pistol_civilian_standard` | 7 |

## `weaponspec_pistol_military_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_pistol_military_ambient_dirtycop_01` | 12 |
| `weaponpreset_pistol_military_ambient_fchapter_01` | 9 |
| `weaponpreset_pistol_military_ambient_m7_01` | 12 |
| `weaponpreset_pistol_military_character_francisco_01` | 15 |
| `weaponpreset_pistol_military_character_jason_01` | 8 |
| `weaponpreset_pistol_military_mission_bil_final_b_01` | 11 |
| `weaponpreset_pistol_military_mission_mny_party_01` | 8 |
| `weaponpreset_pistol_military_mission_mny_party_02` | 12 |
| `weaponpreset_pistol_military_shop_pawn_01` | 8 |
| `weaponpreset_pistol_military_standard` | 7 |

## `weaponspec_pistol_polymer_auto`

| Preset | Pieces |
|---|---|
| `weaponpreset_pistol_polymer_ambient_cashcity_auto_01` | 12 |
| `weaponpreset_pistol_polymer_auto` | 7 |
| `weaponpreset_pistol_polymer_auto_ie_dump_01` | 1 |

## `weaponspec_pistol_polymer_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_pistol_polymer_ambient_cashcity_01` | 13 |
| `weaponpreset_pistol_polymer_ambient_cashcity_02` | 12 |
| `weaponpreset_pistol_polymer_ambient_fchapter_01` | 10 |
| `weaponpreset_pistol_polymer_ambient_kolt_01` | 10 |
| `weaponpreset_pistol_polymer_ambient_law_01` | 6 |
| `weaponpreset_pistol_polymer_ambient_law_02` | 6 |
| `weaponpreset_pistol_polymer_ambient_law_03` | 7 |
| `weaponpreset_pistol_polymer_ambient_law_05` | 9 |
| `weaponpreset_pistol_polymer_ambient_law_06` | 7 |
| `weaponpreset_pistol_polymer_character_drequan_01` | 7 |
| `weaponpreset_pistol_polymer_character_dwnply_01` | 1 |
| `weaponpreset_pistol_polymer_character_jasir_01` | 11 |
| `weaponpreset_pistol_polymer_character_lucia_01` | 6 |
| `weaponpreset_pistol_polymer_character_vinny_01` | 11 |
| `weaponpreset_pistol_polymer_excon_discodca_01` | 1 |
| `weaponpreset_pistol_polymer_mission_air_final_01` | 9 |
| `weaponpreset_pistol_polymer_mission_bil_boss_01` | 9 |
| `weaponpreset_pistol_polymer_mission_coa_raid_01` | 17 |
| `weaponpreset_pistol_polymer_standard` | 6 |

## `weaponspec_pistol_service_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_pistol_service_ambient_dirtycop_01` | 8 |
| `weaponpreset_pistol_service_ambient_fchapter_01` | 10 |
| `weaponpreset_pistol_service_character_andrea_01` | 13 |
| `weaponpreset_pistol_service_character_bledar_01` | 11 |
| `weaponpreset_pistol_service_character_gustavo_01` | 9 |
| `weaponpreset_pistol_service_character_raul_01` | 1 |
| `weaponpreset_pistol_service_mission_mnykidnp_flash_01` | 8 |
| `weaponpreset_pistol_service_mission_mnykidnp_suppressed_01` | 8 |
| `weaponpreset_pistol_service_standard` | 7 |

## `weaponspec_pistol_tactical_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_pistol_tactical_ambient_cashcity_01` | 13 |
| `weaponpreset_pistol_tactical_ambient_cashcity_02` | 13 |
| `weaponpreset_pistol_tactical_ambient_law_01` | 8 |
| `weaponpreset_pistol_tactical_character_dardan_01` | 12 |
| `weaponpreset_pistol_tactical_character_liz_01` | 16 |
| `weaponpreset_pistol_tactical_character_mendez_01` | 7 |
| `weaponpreset_pistol_tactical_character_nate_01` | 8 |
| `weaponpreset_pistol_tactical_mission_bil_final_m_01` | 10 |
| `weaponpreset_pistol_tactical_mission_coa_ship_01` | 9 |
| `weaponpreset_pistol_tactical_standard` | 6 |

## `weaponspec_revolver_civilian_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_revolver_civilian_character_donnie_01` | 1 |
| `weaponpreset_revolver_civilian_standard` | 5 |

## `weaponspec_revolver_compact_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_revolver_compact_character_andres_01` | 6 |
| `weaponpreset_revolver_compact_ie_bkglf_01` | 6 |
| `weaponpreset_revolver_compact_standard` | 5 |

## `weaponspec_revolver_heavy_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_revolver_heavy_standard` | 5 |

## `weaponspec_revolver_magnum_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_revolver_magnum_character_billionaire_01` | 6 |
| `weaponpreset_revolver_magnum_character_kordell_01` | 5 |

## `weaponspec_shotgun_assault_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_assault_standard` | 11 |

## `weaponspec_shotgun_auto_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_auto_mission_bilmotel_01` | 15 |
| `weaponpreset_shotgun_auto_mission_mny_escrt_01` | 13 |

## `weaponspec_shotgun_combat_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_combat_character_nate_01` | 15 |
| `weaponpreset_shotgun_combat_mission_bil_final_02` | 9 |

## `weaponspec_shotgun_double_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_double_standard` | 5 |

## `weaponspec_shotgun_pumpaction_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_pumpaction_ambient_dirtycop_01` | 11 |
| `weaponpreset_shotgun_pumpaction_ambient_kolt_01` | 10 |
| `weaponpreset_shotgun_pumpaction_ambient_kolt_02` | 13 |
| `weaponpreset_shotgun_pumpaction_ambient_law_01` | 9 |
| `weaponpreset_shotgun_pumpaction_ambient_law_02` | 10 |
| `weaponpreset_shotgun_pumpaction_ambient_law_03` | 11 |
| `weaponpreset_shotgun_pumpaction_standard` | 9 |

## `weaponspec_shotgun_pumpaction_short`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_pumpaction_mission_ban_final_short_01` | 10 |
| `weaponpreset_shotgun_pumpaction_short` | 9 |

## `weaponspec_shotgun_sbs_short`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_sbs_short` | 4 |

## `weaponspec_shotgun_semiauto_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_semiauto_standard` | 9 |

## `weaponspec_shotgun_semiauto_short`

| Preset | Pieces |
|---|---|
| `weaponpreset_shotgun_semiauto_mission_mnykidnp_flash_01` | 10 |
| `weaponpreset_shotgun_semiauto_short` | 9 |

## `weaponspec_smg_assault_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_assault_standard` | 9 |

## `weaponspec_smg_combatpdw_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_combatpdw_ambient_cashcity_01` | 13 |
| `weaponpreset_smg_combatpdw_ambient_cashcity_02` | 13 |
| `weaponpreset_smg_combatpdw_ambient_generic_02` | 9 |
| `weaponpreset_smg_combatpdw_ambient_law_01` | 11 |
| `weaponpreset_smg_combatpdw_ie_furpt_01` | 1 |

## `weaponspec_smg_compact_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_compact_ambient_generic_01` | 9 |
| `weaponpreset_smg_compact_ambient_kolt_01` | 9 |
| `weaponpreset_smg_compact_ambient_law_01` | 12 |
| `weaponpreset_smg_compact_bank_heist_04` | 9 |
| `weaponpreset_smg_compact_ie_psmug_01` | 1 |
| `weaponpreset_smg_compact_standard` | 9 |

## `weaponspec_smg_compact_short`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_compact_short` | 9 |

## `weaponspec_smg_heavy_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_heavy_mission_mnykidnp_01` | 10 |

## `weaponspec_smg_machine_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_machine_character_marcel_01` | 9 |
| `weaponpreset_smg_machine_mission_mny_escrt_01` | 10 |

## `weaponspec_smg_micro_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_micro_character_dimez_01` | 1 |
| `weaponpreset_smg_micro_character_dimez_02` | 1 |
| `weaponpreset_smg_micro_standard` | 7 |

## `weaponspec_smg_tactical_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_smg_tactical_ambient_cashcity_01` | 13 |
| `weaponpreset_smg_tactical_ambient_cashcity_02` | 11 |
| `weaponpreset_smg_tactical_mission_coa_ship_01` | 9 |
| `weaponpreset_smg_tactical_mission_mnykidnp_flash_01` | 8 |
| `weaponpreset_smg_tactical_standard` | 7 |

## `weaponspec_sniper_country_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_sniper_country_standard` | 6 |

## `weaponspec_sniper_heavy_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_sniper_heavy_mission_bil_pent_m_01` | 16 |

## `weaponspec_sniper_hunter_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_sniper_hunter_ambient_kolt_01` | 5 |

## `weaponspec_sniper_service_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_sniper_service_mission_bil_pent_b_01` | 22 |
| `weaponpreset_sniper_service_mission_coa_ship_01` | 21 |

## `weaponspec_tacrifle_carbine_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_tacrifle_carbine_standard` | 9 |

## `weaponspec_tacrifle_hunting_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_tacrifle_hunting_mission_intchase_01` | 11 |

## `weaponspec_tacrifle_marksman_adv`

| Preset | Pieces |
|---|---|
| `weaponpreset_tacrifle_marksman_adv_mission_coa_raid_01` | 13 |
| `weaponpreset_tacrifle_marksman_adv_mission_coa_raid_02` | 13 |

## `weaponspec_tacrifle_marksman_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_tacrifle_marksman_ambient_kfish_01` | 10 |
| `weaponpreset_tacrifle_marksman_ambient_prisontower_01` | 8 |

## `weaponspec_tool_flashlight_default`

| Preset | Pieces |
|---|---|
| `weaponpreset_tool_flashlight_standard` | 1 |
| `weaponpreset_tool_flashlight_tactical` | 1 |
