-- Authors : Macca
-- Date    : 2026-12-23
-- Desc    : les armes telles que le jeu les habille : ses personnages, ses gangs, ses missions, ses boutiques

-- Par arme, ses préréglages sans « weaponpreset_ » (GetWeaponPresetComponents en donne les pièces).
Presets = {
    weaponspec_autorifle_assault_default = {
        'autorifle_assault_ambient_generic_02', 'autorifle_assault_ambient_generic_06', 'autorifle_assault_character_able_01',
        'autorifle_assault_character_dardan_01', 'autorifle_assault_mission_mnykidnp_flash_01', 'autorifle_assault_standard',
    },
    weaponspec_autorifle_assault_short = {
        'autorifle_assault_ambient_cashcity_short_01', 'autorifle_assault_ambient_cashcity_short_02', 'autorifle_assault_short_character_raymond_01',
        'autorifle_assault_short_ie_ccrash_01',
    },
    weaponspec_autorifle_battle_default = {
        'autorifle_battle_character_erjon_01', 'autorifle_battle_mission_mnykidnp_flash_01',
    },
    weaponspec_autorifle_bullpup_default = {
        'autorifle_bullpup_character_francisco_01', 'autorifle_bullpup_character_jasir_01', 'autorifle_bullpup_standard',
    },
    weaponspec_autorifle_carbine_default = {
        'autorifle_carbine_ambient_cashcity_01', 'autorifle_carbine_ambient_dirtycop_01', 'autorifle_carbine_ambient_fap_01',
        'autorifle_carbine_ambient_generic_02', 'autorifle_carbine_ambient_generic_09', 'autorifle_carbine_ambient_law_01',
        'autorifle_carbine_ambient_law_03', 'autorifle_carbine_ambient_law_04', 'autorifle_carbine_ambient_law_05', 'autorifle_carbine_ambient_military_01',
        'autorifle_carbine_character_liz_01', 'autorifle_carbine_character_liz_02', 'autorifle_carbine_character_raul_02',
        'autorifle_carbine_character_vinny_01', 'autorifle_carbine_character_vinny_02', 'autorifle_carbine_mission_steal_helis_01',
        'autorifle_carbine_standard',
    },
    weaponspec_autorifle_special_default = {
        'autorifle_special_ambient_generic_01', 'autorifle_special_mission_coa_raid_01', 'autorifle_special_mission_coa_ship_01',
    },
    weaponspec_heavy_combatmg_default = {
        'heavy_combatmg_character_kordell_01', 'heavy_combatmg_standard',
    },
    weaponspec_heavy_gpmg_default = {
        'heavy_gpmg_character_kordell_01', 'heavy_gpmg_standard',
    },
    weaponspec_launched_compactgl_default = {
        'launched_compactgl_standard',
    },
    weaponspec_launched_grenade_default = {
        'launched_grenade_standard',
    },
    weaponspec_launched_rpg_default = {
        'launched_rpg_homing',
    },
    weaponspec_melee_bat_default = {
        'melee_bat_character_baelux_01', 'melee_bat_character_roxy_01', 'melee_bat_wood_brand_eris_01', 'melee_bat_wood_brand_eris_02',
        'melee_bat_wood_brand_eris_03', 'melee_bat_wood_brand_eris_04', 'melee_bat_wood_brand_eris_05', 'melee_bat_wood_brand_eris_06',
        'melee_bat_wood_brand_eris_07', 'melee_bat_wood_brand_eris_08', 'melee_bat_wood_brand_eris_09', 'melee_bat_wood_brand_lowell_01',
        'melee_bat_wood_brand_lowell_02', 'melee_bat_wood_brand_lowell_03',
    },
    weaponspec_melee_bat_metal = {
        'melee_bat_metal_brand_eris_01', 'melee_bat_metal_brand_eris_02', 'melee_bat_metal_brand_eris_03', 'melee_bat_metal_brand_eris_04',
        'melee_bat_metal_brand_lowell_01', 'melee_bat_metal_brand_lowell_02',
    },
    weaponspec_pistol_civilian_default = {
        'pistol_civilian_ambient_generic_03', 'pistol_civilian_ambient_generic_05', 'pistol_civilian_character_dunk_01', 'pistol_civilian_standard',
    },
    weaponspec_pistol_military_default = {
        'pistol_military_ambient_dirtycop_01', 'pistol_military_ambient_fchapter_01', 'pistol_military_ambient_m7_01',
        'pistol_military_character_francisco_01', 'pistol_military_character_jason_01', 'pistol_military_mission_bil_final_b_01',
        'pistol_military_mission_mny_party_01', 'pistol_military_mission_mny_party_02', 'pistol_military_shop_pawn_01', 'pistol_military_standard',
    },
    weaponspec_pistol_polymer_auto = {
        'pistol_polymer_ambient_cashcity_auto_01', 'pistol_polymer_auto', 'pistol_polymer_auto_ie_dump_01',
    },
    weaponspec_pistol_polymer_default = {
        'pistol_polymer_ambient_cashcity_01', 'pistol_polymer_ambient_cashcity_02', 'pistol_polymer_ambient_fchapter_01', 'pistol_polymer_ambient_kolt_01',
        'pistol_polymer_ambient_law_01', 'pistol_polymer_ambient_law_02', 'pistol_polymer_ambient_law_03', 'pistol_polymer_ambient_law_05',
        'pistol_polymer_ambient_law_06', 'pistol_polymer_character_drequan_01', 'pistol_polymer_character_dwnply_01', 'pistol_polymer_character_jasir_01',
        'pistol_polymer_character_lucia_01', 'pistol_polymer_character_vinny_01', 'pistol_polymer_excon_discodca_01', 'pistol_polymer_mission_air_final_01',
        'pistol_polymer_mission_bil_boss_01', 'pistol_polymer_mission_coa_raid_01', 'pistol_polymer_standard',
    },
    weaponspec_pistol_service_default = {
        'pistol_service_ambient_dirtycop_01', 'pistol_service_ambient_fchapter_01', 'pistol_service_character_andrea_01',
        'pistol_service_character_bledar_01', 'pistol_service_character_gustavo_01', 'pistol_service_character_raul_01',
        'pistol_service_mission_mnykidnp_flash_01', 'pistol_service_mission_mnykidnp_suppressed_01', 'pistol_service_standard',
    },
    weaponspec_pistol_tactical_default = {
        'pistol_tactical_ambient_cashcity_01', 'pistol_tactical_ambient_cashcity_02', 'pistol_tactical_ambient_law_01',
        'pistol_tactical_character_dardan_01', 'pistol_tactical_character_liz_01', 'pistol_tactical_character_mendez_01',
        'pistol_tactical_character_nate_01', 'pistol_tactical_mission_bil_final_m_01', 'pistol_tactical_mission_coa_ship_01', 'pistol_tactical_standard',
    },
    weaponspec_revolver_civilian_default = {
        'revolver_civilian_character_donnie_01', 'revolver_civilian_standard',
    },
    weaponspec_revolver_compact_default = {
        'revolver_compact_character_andres_01', 'revolver_compact_ie_bkglf_01', 'revolver_compact_standard',
    },
    weaponspec_revolver_heavy_default = {
        'revolver_heavy_standard',
    },
    weaponspec_revolver_magnum_default = {
        'revolver_magnum_character_billionaire_01', 'revolver_magnum_character_kordell_01',
    },
    weaponspec_shotgun_assault_default = {
        'shotgun_assault_standard',
    },
    weaponspec_shotgun_auto_default = {
        'shotgun_auto_mission_bilmotel_01', 'shotgun_auto_mission_mny_escrt_01',
    },
    weaponspec_shotgun_combat_default = {
        'shotgun_combat_character_nate_01', 'shotgun_combat_mission_bil_final_02',
    },
    weaponspec_shotgun_double_default = {
        'shotgun_double_standard',
    },
    weaponspec_shotgun_pumpaction_default = {
        'shotgun_pumpaction_ambient_dirtycop_01', 'shotgun_pumpaction_ambient_kolt_01', 'shotgun_pumpaction_ambient_kolt_02',
        'shotgun_pumpaction_ambient_law_01', 'shotgun_pumpaction_ambient_law_02', 'shotgun_pumpaction_ambient_law_03', 'shotgun_pumpaction_standard',
    },
    weaponspec_shotgun_pumpaction_short = {
        'shotgun_pumpaction_mission_ban_final_short_01', 'shotgun_pumpaction_short',
    },
    weaponspec_shotgun_sbs_short = {
        'shotgun_sbs_short',
    },
    weaponspec_shotgun_semiauto_default = {
        'shotgun_semiauto_mission_mnykidnp_flash_01', 'shotgun_semiauto_standard',
    },
    weaponspec_shotgun_semiauto_short = {
        'shotgun_semiauto_short',
    },
    weaponspec_smg_assault_default = {
        'smg_assault_standard',
    },
    weaponspec_smg_combatpdw_default = {
        'smg_combatpdw_ambient_cashcity_01', 'smg_combatpdw_ambient_cashcity_02', 'smg_combatpdw_ambient_generic_02', 'smg_combatpdw_ambient_law_01',
        'smg_combatpdw_ie_furpt_01',
    },
    weaponspec_smg_compact_default = {
        'smg_compact_ambient_generic_01', 'smg_compact_ambient_kolt_01', 'smg_compact_ambient_law_01', 'smg_compact_bank_heist_04',
        'smg_compact_ie_psmug_01', 'smg_compact_standard',
    },
    weaponspec_smg_compact_short = {
        'smg_compact_short',
    },
    weaponspec_smg_heavy_default = {
        'smg_heavy_mission_mnykidnp_01',
    },
    weaponspec_smg_machine_default = {
        'smg_machine_character_marcel_01', 'smg_machine_mission_mny_escrt_01',
    },
    weaponspec_smg_micro_default = {
        'smg_micro_character_dimez_01', 'smg_micro_character_dimez_02', 'smg_micro_standard',
    },
    weaponspec_smg_tactical_default = {
        'smg_tactical_ambient_cashcity_01', 'smg_tactical_ambient_cashcity_02', 'smg_tactical_mission_coa_ship_01', 'smg_tactical_mission_mnykidnp_flash_01',
        'smg_tactical_standard',
    },
    weaponspec_sniper_country_default = {
        'sniper_country_standard',
    },
    weaponspec_sniper_heavy_default = {
        'sniper_heavy_mission_bil_pent_m_01',
    },
    weaponspec_sniper_hunter_default = {
        'sniper_hunter_ambient_kolt_01',
    },
    weaponspec_sniper_service_default = {
        'sniper_service_mission_bil_pent_b_01', 'sniper_service_mission_coa_ship_01',
    },
    weaponspec_tacrifle_carbine_default = {
        'tacrifle_carbine_standard',
    },
    weaponspec_tacrifle_hunting_default = {
        'tacrifle_hunting_mission_intchase_01',
    },
    weaponspec_tacrifle_marksman_adv = {
        'tacrifle_marksman_adv_mission_coa_raid_01', 'tacrifle_marksman_adv_mission_coa_raid_02',
    },
    weaponspec_tacrifle_marksman_default = {
        'tacrifle_marksman_ambient_kfish_01', 'tacrifle_marksman_ambient_prisontower_01',
    },
    weaponspec_tool_flashlight_default = {
        'tool_flashlight_standard', 'tool_flashlight_tactical',
    },
}
