# Particle effects

The 3,440 effects of the game: smoke, sparks, fire, water, dust. Load the file, name it with [UseParticleFxAsset](natives/GRAPHICS/UseParticleFxAsset.md) just before each start, then start the
effect. One that loops goes on until you stop it: [StartParticleFxLoopedAtCoord](natives/GRAPHICS/StartParticleFxLoopedAtCoord.md), then [StopParticleFxLooped](natives/GRAPHICS/StopParticleFxLooped.md); all of these were tried
in the game. The others play once: [StartParticleFxNonLoopedAtCoord](natives/GRAPHICS/StartParticleFxNonLoopedAtCoord.md). Some show nothing on their own: they were made for one place or one animation.

```lua
-- client: sparks at my feet, once
CreateThread(function()
    RequestNamedPtfxAsset('scr_generic')
    while not HasNamedPtfxAssetLoaded('scr_generic') do Wait(0) end
    UseParticleFxAsset('scr_generic')
    StartParticleFxNonLoopedAtCoord('scr_generic_electric_sparks_switch', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), 1.0, false, false, false)
    RemoveNamedPtfxAsset('scr_generic')
end)
```

## World and objects

| Name | File | What it is | Loops |
|---|---|---|---|
| `blood_shark_attack` | `code_core` | Blood, shark attack |  |
| `blood_wheel` | `code_core` | Blood, wheel |  |
| `col_bang_ped_blood` | `code_core` | Impact, blood |  |
| `dye_pack_smk_ft` | `code_core` | Dye pack, smoke |  |
| `dye_pack_smk_veh` | `code_core` | Dye pack, smoke |  |
| `dye_pack_smk_veh_exit` | `code_core` | Dye pack, smoke, exit | yes |
| `env_cloud` | `code_core` | Cloud | yes |
| `env_fog` | `code_core` | Fog | yes |
| `env_rain_mist` | `code_core` | Rain, mist | yes |
| `gad_clifford_thrust` | `code_core` | Thrust | yes |
| `glass_shards` | `code_core` | Glass |  |
| `glass_side_window` | `code_core` | Glass, side, window |  |
| `glass_smash` | `code_core` | Glass, smashing |  |
| `glass_windscreen` | `code_core` | Glass, windscreen |  |
| `lens_blaze` | `code_core` | On the lens, blaze | yes |
| `lens_bug_dirt` | `code_core` | On the lens, dirt | yes |
| `lens_noir` | `code_core` | On the lens, dark | yes |
| `lens_rain` | `code_core` | On the lens, rain | yes |
| `lens_snow` | `code_core` | On the lens, snow | yes |
| `lens_water` | `code_core` | On the lens, water | yes |
| `lens_water_run` | `code_core` | On the lens, water | yes |
| `ped_blood_drips` | `code_core` | Blood, drips | yes |
| `ped_blood_drips_downed` | `code_core` | Blood, drips | yes |
| `ped_blood_pool_water` | `code_core` | Pool of blood, water | yes |
| `ped_blood_pour` | `code_core` | Blood, pouring | yes |
| `ped_horse_flaming_hoof` | `code_core` | Horse | yes |
| `sp_blood_drip_splash` | `code_core` | Blood, drip, splash |  |
| `water_cannon_jet` | `code_core` | Water, cannon, jet | yes |
| `water_cannon_spray` | `code_core` | Water, cannon, spray | yes |
| `water_heli_blades` | `code_core` | Water, helicopter, propeller |  |
| `water_splash_obj_in` | `code_core` | Water, splash |  |
| `water_splash_obj_out` | `code_core` | Water, splash |  |
| `water_splash_obj_trail` | `code_core` | Water, splash, trail | yes |
| `water_splash_obj_wade` | `code_core` | Wading, splash | yes |
| `water_splash_rope_in` | `code_core` | Water, splash, rope |  |
| `water_splash_rope_out` | `code_core` | Water, splash, rope |  |
| `water_splash_rope_wade` | `code_core` | Wading, splash, rope | yes |
| `_temp_rapid_splash` | `core` | Empty effect, splash | yes |
| `blood_compound_fracture` | `core` | Blood, open fracture |  |
| `blood_compound_fracture_left` | `core` | Blood, open fracture, left |  |
| `blood_compound_fracture_uw` | `core` | Blood, open fracture, underwater |  |
| `blood_dog_bite` | `core` | Blood, dog bite |  |
| `blood_drip_trail` | `core` | Blood, drip, trail | yes |
| `blood_entry` | `core` | Blood, bullet impact |  |
| `blood_entry_alien` | `core` | Blood, bullet impact, alien |  |
| `blood_entry_alien_enemy_veh` | `core` | Blood, bullet impact, alien, enemy |  |
| `blood_entry_alien_underwater` | `core` | Blood, bullet impact, alien, underwater |  |
| `blood_entry_enemy` | `core` | Blood, bullet impact, enemy |  |
| `blood_entry_enemy_veh` | `core` | Blood, bullet impact, enemy |  |
| `blood_entry_gun_turret` | `core` | Blood, bullet impact, turret |  |
| `blood_entry_melee_sharp` | `core` | Blood, melee hit |  |
| `blood_entry_melee_weapon_trail` | `core` | Blood, melee hit, trail |  |
| `blood_entry_rpg` | `core` | Blood, bullet impact, rocket launcher |  |
| `blood_entry_shotgun` | `core` | Blood, bullet impact, shotgun |  |
| `blood_entry_shotgun_enemy` | `core` | Blood, bullet impact, shotgun, enemy |  |
| `blood_entry_shotgun_veh` | `core` | Blood, bullet impact, shotgun |  |
| `blood_entry_underwater` | `core` | Blood, bullet impact, underwater |  |
| `blood_exit` | `core` | Blood, bullet going through |  |
| `blood_exit_shotgun` | `core` | Blood, bullet going through, shotgun |  |
| `blood_exit_veh` | `core` | Blood, bullet going through, vehicle |  |
| `blood_explosion` | `core` | Blood, explosion |  |
| `blood_explosion_deer` | `core` | Blood, explosion, deer |  |
| `blood_glancing` | `core` | Blood |  |
| `blood_impact_entry_bladed_weapon` | `core` | Blood, hit, blade |  |
| `blood_impact_entry_shovel` | `core` | Blood, hit, shovel |  |
| `blood_impact_melee_blunt_head` | `core` | Blood, impact, fighting, blunt object, head |  |
| `blood_impact_melee_blunt_metal` | `core` | Blood, impact, fighting, blunt object, metal |  |
| `blood_pulverize_animal` | `core` | Blood, animal |  |
| `blood_zombie_explosion` | `core` | Blood, zombie, explosion |  |
| `col_bang_ash` | `core` | Impact, ash |  |
| `col_bang_blood` | `core` | Impact, blood |  |
| `col_bang_blood_uw` | `core` | Impact, blood, underwater |  |
| `col_bang_brick` | `core` | Impact, brick |  |
| `col_bang_clay` | `core` | Impact, clay |  |
| `col_bang_cloth` | `core` | Impact, cloth |  |
| `col_bang_concrete` | `core` | Impact, concrete |  |
| `col_bang_concrete_uw` | `core` | Impact, concrete, underwater |  |
| `col_bang_dirt` | `core` | Impact, dirt |  |
| `col_bang_fibreglass` | `core` | Impact, fibreglass |  |
| `col_bang_fibreglass_uw` | `core` | Impact, fibreglass, underwater |  |
| `col_bang_generic` | `core` | Impact, plain |  |
| `col_bang_generic_dust` | `core` | Impact, plain, dust |  |
| `col_bang_generic_uw` | `core` | Impact, plain, underwater |  |
| `col_bang_grass` | `core` | Impact, grass |  |
| `col_bang_grass_dead` | `core` | Impact, dead grass |  |
| `col_bang_gravel` | `core` | Impact, gravel |  |
| `col_bang_gravel_uw` | `core` | Impact, gravel, underwater |  |
| `col_bang_heli_rotor_dust` | `core` | Impact, helicopter, rotor, dust |  |
| `col_bang_metal` | `core` | Impact, metal |  |
| `col_bang_mud` | `core` | Impact, mud |  |
| `col_bang_mud_uw` | `core` | Impact, mud, underwater |  |
| `col_bang_ped_blood_carmetal` | `core` | Impact, blood |  |
| `col_bang_ped_sand` | `core` | Impact, sand |  |
| `col_bang_ped_sand_wet` | `core` | Impact, sand, wet |  |
| `col_bang_ped_veg` | `core` | Impact, plants |  |
| `col_bang_ped_veg_bushes_dense` | `core` | Impact, plants, dense |  |
| `col_bang_ped_veg_caladium` | `core` | Impact, plants, caladium |  |
| `col_bang_ped_veg_crop` | `core` | Impact, crop |  |
| `col_bang_ped_veg_flowers` | `core` | Impact, plants, flowers |  |
| `col_bang_ped_veg_hay` | `core` | Impact, plants, hay |  |
| `col_bang_ped_veg_tropical` | `core` | Impact, plants, tropical |  |
| `col_bang_plastic` | `core` | Impact, plastic |  |
| `col_bang_sand` | `core` | Impact, sand |  |
| `col_bang_sand_compact` | `core` | Impact, sand |  |
| `col_bang_sand_uw` | `core` | Impact, sand, underwater |  |
| `col_bang_sand_wet` | `core` | Impact, sand, wet |  |
| `col_bang_stone` | `core` | Impact, stone |  |
| `col_bang_stone_lrg` | `core` | Impact, stone, large |  |
| `col_bang_veg` | `core` | Impact, plants |  |
| `col_bang_veg_bushes_dense` | `core` | Impact, plants, dense |  |
| `col_bang_veg_caladium` | `core` | Impact, plants, caladium |  |
| `col_bang_veg_crop` | `core` | Impact, crop |  |
| `col_bang_veg_flowers` | `core` | Impact, plants, flowers |  |
| `col_bang_veg_hay` | `core` | Impact, plants, hay |  |
| `col_bang_veg_leaves_tropical_red` | `core` | Impact, plants, leaves, tropical, red |  |
| `col_bang_veg_palm` | `core` | Impact, plants, palm |  |
| `col_bang_veg_pine_needles` | `core` | Impact, plants, pine, needles |  |
| `col_bang_veg_sapling_pine` | `core` | Impact, plants, young tree, pine |  |
| `col_bang_veg_tree_trunk` | `core` | Impact, tree trunk |  |
| `col_bang_veg_tree_trunk_bark` | `core` | Impact, tree trunk, bark |  |
| `col_bang_veg_tree_trunk_palm` | `core` | Impact, tree trunk, palm |  |
| `col_bang_veg_tropical` | `core` | Impact, plants, tropical |  |
| `col_bang_veg_twigs` | `core` | Impact, plants, twigs |  |
| `col_bang_veg_twigs_uw` | `core` | Impact, plants, twigs, underwater |  |
| `col_bang_veh_metal` | `core` | Impact, metal |  |
| `col_bang_wood` | `core` | Impact, wood |  |
| `col_bang_wood_uw` | `core` | Impact, wood, underwater |  |
| `col_scrape_ash` | `core` | Impact, scrape, ash | yes |
| `col_scrape_blood` | `core` | Impact, scrape, blood | yes |
| `col_scrape_blood_uw` | `core` | Impact, scrape, blood, underwater | yes |
| `col_scrape_clay` | `core` | Impact, scrape, clay | yes |
| `col_scrape_concrete` | `core` | Impact, scrape, concrete | yes |
| `col_scrape_concrete_uw` | `core` | Impact, scrape, concrete, underwater | yes |
| `col_scrape_dirt` | `core` | Impact, scrape, dirt | yes |
| `col_scrape_fibreglass` | `core` | Impact, scrape, fibreglass | yes |
| `col_scrape_fibreglass_uw` | `core` | Impact, scrape, fibreglass, underwater | yes |
| `col_scrape_generic_dust` | `core` | Impact, scrape, plain, dust | yes |
| `col_scrape_generic_uw` | `core` | Impact, scrape, plain, underwater | yes |
| `col_scrape_grass` | `core` | Impact, scrape, grass | yes |
| `col_scrape_grass_dead` | `core` | Impact, scrape, dead grass | yes |
| `col_scrape_gravel` | `core` | Impact, scrape, gravel | yes |
| `col_scrape_gravel_uw` | `core` | Impact, scrape, gravel, underwater | yes |
| `col_scrape_metal` | `core` | Impact, scrape, metal | yes |
| `col_scrape_mud` | `core` | Impact, scrape, mud | yes |
| `col_scrape_mud_uw` | `core` | Impact, scrape, mud, underwater | yes |
| `col_scrape_sand` | `core` | Impact, scrape, sand | yes |
| `col_scrape_sand_uw` | `core` | Impact, scrape, sand, underwater | yes |
| `col_scrape_sand_wet` | `core` | Impact, scrape, sand, wet | yes |
| `col_scrape_stone` | `core` | Impact, scrape, stone | yes |
| `col_scrape_veg` | `core` | Impact, scrape, plants | yes |
| `col_scrape_veg_tree_trunk` | `core` | Impact, scrape, tree trunk | yes |
| `col_scrape_veg_tree_trunk_bark` | `core` | Impact, scrape, tree trunk, bark | yes |
| `col_scrape_veg_tree_trunk_palm` | `core` | Impact, scrape, tree trunk, palm | yes |
| `col_scrape_veg_twigs_uw` | `core` | Impact, scrape, plants, twigs, underwater | yes |
| `col_scrape_veh_metal` | `core` | Impact, scrape, metal | yes |
| `col_scrape_veh_rotor_metal` | `core` | Impact, scrape, rotor, metal | yes |
| `col_scrape_wood` | `core` | Impact, scrape, wood | yes |
| `col_scrape_wood_uw` | `core` | Impact, scrape, wood, underwater | yes |
| `debris_dust` | `core` | Debris, dust |  |
| `door_kick_dust` | `core` | Door, kick, dust |  |
| `door_kick_dust_doorframe` | `core` | Door, kick, dust, door frame |  |
| `door_kick_success_lock_break` | `core` | Door, kick, open, lock, breaking |  |
| `door_kick_success_wood` | `core` | Door, kick, open, wood |  |
| `door_sht_success` | `core` | Door, bullet impact |  |
| `focus_mode_entity` | `core` | Focus mode | yes |
| `focus_mode_entity_veg` | `core` | Focus mode, plants | yes |
| `focus_mode_fishing_region` | `core` | Focus mode, fishing, background | yes |
| `focus_mode_player` | `core` | Focus mode | yes |
| `focus_mode_trail` | `core` | Focus mode, trail | yes |
| `int_dust` | `core` | Dust | yes |
| `int_smoke` | `core` | Smoke | yes |
| `liquid_leak_acid` | `core` | Leak, acid | yes |
| `liquid_leak_beer` | `core` | Leak, beer | yes |
| `liquid_leak_blood` | `core` | Leak, blood | yes |
| `liquid_leak_flour` | `core` | Leak, flour | yes |
| `liquid_leak_grain` | `core` | Leak, grain | yes |
| `liquid_leak_grain_sack` | `core` | Leak, grain, sack | yes |
| `liquid_leak_gunpowder` | `core` | Leak, gunpowder | yes |
| `liquid_leak_moonshine` | `core` | Leak, moonshine | yes |
| `liquid_leak_oil` | `core` | Leak, oil | yes |
| `liquid_leak_petrol` | `core` | Leak, petrol | yes |
| `liquid_leak_sand` | `core` | Leak, sand | yes |
| `liquid_leak_sugar` | `core` | Leak, sugar | yes |
| `liquid_leak_water` | `core` | Leak, water | yes |
| `liquid_leak_water_spout_up` | `core` | Leak, water, spout | yes |
| `liquid_spill_generic` | `core` | Spill, plain | yes |
| `liquid_splash_acid` | `core` | Splash, acid | yes |
| `liquid_splash_beer` | `core` | Splash, beer | yes |
| `liquid_splash_blood` | `core` | Splash, blood | yes |
| `liquid_splash_flour` | `core` | Splash, flour | yes |
| `liquid_splash_grain` | `core` | Splash, grain | yes |
| `liquid_splash_gunpowder` | `core` | Splash, gunpowder | yes |
| `liquid_splash_moonshine` | `core` | Splash, moonshine | yes |
| `liquid_splash_oil` | `core` | Splash, oil | yes |
| `liquid_splash_petrol` | `core` | Splash, petrol | yes |
| `liquid_splash_petrol_can` | `core` | Splash, petrol, can | yes |
| `liquid_splash_sand` | `core` | Splash, sand | yes |
| `liquid_splash_sugar` | `core` | Splash, sugar | yes |
| `liquid_splash_water` | `core` | Splash, water | yes |
| `liquid_submerge_generic` | `core` | Sinking, plain |  |
| `mtl_air_debris` | `core` | Debris | yes |
| `mtl_debris_gravel_heavy` | `core` | Debris, gravel, heavy | yes |
| `mtl_debris_gravel_light` | `core` | Debris, gravel, light | yes |
| `mtl_debris_gravel_medium` | `core` | Debris, gravel, medium | yes |
| `mtl_disturb_dust` | `core` | Disturbed air, dust | yes |
| `mtl_disturb_gravel` | `core` | Disturbed air, gravel | yes |
| `obj_splash_backjet` | `core` | Splash, jet thrown up |  |
| `obj_splash_drips` | `core` | Splash, drips | yes |
| `obj_splash_drips_weapon` | `core` | Splash, drips | yes |
| `obj_splash_in` | `core` | Splash, going into the water |  |
| `obj_splash_in_lod` | `core` | Splash, going into the water, distant version |  |
| `obj_splash_in_sm` | `core` | Splash, going into the water |  |
| `obj_splash_in_tethered` | `core` | Splash, going into the water |  |
| `obj_splash_in_thrown` | `core` | Splash, going into the water |  |
| `obj_splash_out` | `core` | Splash, coming out of the water |  |
| `obj_splash_trail` | `core` | Trail of splashes |  |
| `obj_splash_wade` | `core` | Splash, wading | yes |
| `ped_breath_fish_bubbles` | `core` | Breath, fish, bubbles | yes |
| `ped_breath_scuba` | `core` | Breath, scuba | yes |
| `ped_breath_water` | `core` | Breath, water | yes |
| `ped_foot_dirt` | `core` | Footstep, dirt |  |
| `ped_foot_dirt_animal` | `core` | Footstep, dirt, animal |  |
| `ped_foot_dirt_lift` | `core` | Footstep, dirt, foot lifting |  |
| `ped_foot_generic_dust` | `core` | Footstep, plain, dust |  |
| `ped_foot_generic_uw_lift` | `core` | Footstep, plain, underwater, foot lifting |  |
| `ped_foot_generic_wet` | `core` | Footstep, plain, wet |  |
| `ped_foot_generic_wet_animal` | `core` | Footstep, plain, wet, animal |  |
| `ped_foot_generic_wet_lift` | `core` | Footstep, plain, wet, foot lifting |  |
| `ped_foot_grass` | `core` | Footstep, grass |  |
| `ped_foot_grass_dead` | `core` | Footstep, dead grass |  |
| `ped_foot_gravel` | `core` | Footstep, gravel |  |
| `ped_foot_gravel_deep` | `core` | Footstep, gravel |  |
| `ped_foot_gravel_deep_lift` | `core` | Footstep, gravel, foot lifting |  |
| `ped_foot_gravel_lift` | `core` | Footstep, gravel, foot lifting |  |
| `ped_foot_leaves` | `core` | Footstep, leaves |  |
| `ped_foot_leaves_dead` | `core` | Footstep, dead leaves |  |
| `ped_foot_leaves_dead_lift` | `core` | Footstep, dead leaves, foot lifting |  |
| `ped_foot_leaves_lift` | `core` | Footstep, leaves, foot lifting |  |
| `ped_foot_liquid_blood` | `core` | Footstep, blood |  |
| `ped_foot_liquid_blood_lift` | `core` | Footstep, blood, foot lifting |  |
| `ped_foot_liquid_oil` | `core` | Footstep, oil |  |
| `ped_foot_liquid_oil_lift` | `core` | Footstep, oil, foot lifting |  |
| `ped_foot_liquid_petrol` | `core` | Footstep, petrol |  |
| `ped_foot_liquid_petrol_lift` | `core` | Footstep, petrol, foot lifting |  |
| `ped_foot_mud` | `core` | Footstep, mud |  |
| `ped_foot_mud_animal` | `core` | Footstep, mud, animal |  |
| `ped_foot_mud_lift` | `core` | Footstep, mud, foot lifting |  |
| `ped_foot_mud_scuff` | `core` | Footstep, mud | yes |
| `ped_foot_pine_needles` | `core` | Footstep, pine, needles |  |
| `ped_foot_puddle` | `core` | Footstep, puddle |  |
| `ped_foot_puddle_animal` | `core` | Footstep, puddle, animal |  |
| `ped_foot_puddle_lift` | `core` | Footstep, puddle, foot lifting |  |
| `ped_foot_sand` | `core` | Footstep, sand |  |
| `ped_foot_sand_animal` | `core` | Footstep, sand, animal |  |
| `ped_foot_sand_animal_lift` | `core` | Footstep, sand, animal, foot lifting |  |
| `ped_foot_sand_lift` | `core` | Footstep, sand, foot lifting |  |
| `ped_foot_sand_scuff` | `core` | Footstep, sand | yes |
| `ped_foot_sand_shell` | `core` | Footstep, sand, shell |  |
| `ped_foot_sand_uw_lift` | `core` | Footstep, sand, underwater, foot lifting |  |
| `ped_foot_sand_wet` | `core` | Footstep, sand, wet |  |
| `ped_foot_waste_pile` | `core` | Footstep, pile |  |
| `ped_foot_woodchips` | `core` | Footstep |  |
| `ped_foot_woodchips_lift` | `core` | Footstep, foot lifting |  |
| `ped_parachute_canopy_trail` | `core` | Parachute, canopy, trail | yes |
| `ped_parachute_deploy` | `core` | Parachute |  |
| `ped_parachute_ped_trail_foot` | `core` | Parachute, trail, footstep | yes |
| `ped_parachute_ped_trail_hand` | `core` | Parachute, trail, hand | yes |
| `ped_parachute_smoke_trail` | `core` | Parachute, smoke trail | yes |
| `ped_splash_in` | `core` | Splash, going into the water |  |
| `ped_splash_in_aquatic_huge` | `core` | Splash, going into the water, huge |  |
| `ped_splash_in_aquatic_large` | `core` | Splash, going into the water, large |  |
| `ped_splash_in_bird` | `core` | Splash, going into the water, bird |  |
| `ped_splash_in_bubbles` | `core` | Splash, going into the water, bubbles |  |
| `ped_splash_in_fish` | `core` | Splash, going into the water, fish |  |
| `ped_splash_in_fish_lrg` | `core` | Splash, going into the water, fish, large |  |
| `ped_splash_in_gator` | `core` | Splash, going into the water, alligator |  |
| `ped_splash_in_generic` | `core` | Splash, going into the water, plain |  |
| `ped_splash_in_huge` | `core` | Splash, going into the water, huge |  |
| `ped_splash_in_huge_head` | `core` | Splash, going into the water, huge, head |  |
| `ped_splash_in_large` | `core` | Splash, going into the water, large |  |
| `ped_splash_in_lower` | `core` | Splash, going into the water, lower body |  |
| `ped_splash_in_lower_bird` | `core` | Splash, going into the water, lower body, bird |  |
| `ped_splash_in_lower_generic` | `core` | Splash, going into the water, lower body, plain |  |
| `ped_splash_in_lower_large` | `core` | Splash, going into the water, lower body, large |  |
| `ped_splash_in_lower_small` | `core` | Splash, going into the water, lower body, small |  |
| `ped_splash_in_small` | `core` | Splash, going into the water, small |  |
| `ped_splash_lod_wade` | `core` | Splash, distant version, wading | yes |
| `ped_splash_lod_wade_generic` | `core` | Splash, distant version, wading, plain | yes |
| `ped_splash_out` | `core` | Splash, coming out of the water |  |
| `ped_splash_out_aquatic_huge` | `core` | Splash, coming out of the water, huge |  |
| `ped_splash_out_aquatic_large` | `core` | Splash, coming out of the water, large |  |
| `ped_splash_out_bird` | `core` | Splash, coming out of the water, bird |  |
| `ped_splash_out_bird_wing` | `core` | Splash, coming out of the water, bird, wing |  |
| `ped_splash_out_fish` | `core` | Splash, coming out of the water, fish |  |
| `ped_splash_out_gator` | `core` | Splash, coming out of the water, alligator |  |
| `ped_splash_out_gator_head` | `core` | Splash, coming out of the water, alligator, head |  |
| `ped_splash_out_generic` | `core` | Splash, coming out of the water, plain |  |
| `ped_splash_out_huge` | `core` | Splash, coming out of the water, huge |  |
| `ped_splash_out_huge_head` | `core` | Splash, coming out of the water, huge, head |  |
| `ped_splash_out_large` | `core` | Splash, coming out of the water, large |  |
| `ped_splash_out_lower` | `core` | Splash, coming out of the water, lower body |  |
| `ped_splash_out_lower_bird` | `core` | Splash, coming out of the water, lower body, bird |  |
| `ped_splash_out_lower_generic` | `core` | Splash, coming out of the water, lower body, plain |  |
| `ped_splash_out_lower_large` | `core` | Splash, coming out of the water, lower body, large |  |
| `ped_splash_out_lower_small` | `core` | Splash, coming out of the water, lower body, small |  |
| `ped_splash_out_small` | `core` | Splash, coming out of the water, small |  |
| `ped_splash_wade` | `core` | Splash, wading | yes |
| `ped_splash_wade_aquatic_huge` | `core` | Splash, wading, huge | yes |
| `ped_splash_wade_aquatic_large` | `core` | Splash, wading, large | yes |
| `ped_splash_wade_bird` | `core` | Splash, wading, bird | yes |
| `ped_splash_wade_critter` | `core` | Splash, wading | yes |
| `ped_splash_wade_gator` | `core` | Splash, wading, alligator | yes |
| `ped_splash_wade_gator_head` | `core` | Splash, wading, alligator, head | yes |
| `ped_splash_wade_generic` | `core` | Splash, wading, plain | yes |
| `ped_splash_wade_large` | `core` | Splash, wading, large | yes |
| `ped_splash_wade_lower` | `core` | Splash, wading, lower body | yes |
| `ped_splash_wade_lower_bird` | `core` | Splash, wading, lower body, bird | yes |
| `ped_splash_wade_lower_generic` | `core` | Splash, wading, lower body, plain | yes |
| `ped_splash_wade_lower_large` | `core` | Splash, wading, lower body, large | yes |
| `ped_splash_wade_lower_small` | `core` | Splash, wading, lower body, small | yes |
| `ped_splash_wade_small` | `core` | Splash, wading, small | yes |
| `ped_splash_wade_snake` | `core` | Splash, wading, snake | yes |
| `ped_td_blood_pool_pour` | `core` | Pool of blood, pouring |  |
| `ped_uw_disturb_default` | `core` | Underwater, disturbed air | yes |
| `ped_uw_disturb_dirt` | `core` | Underwater, disturbed air, dirt | yes |
| `ped_uw_disturb_foliage` | `core` | Underwater, disturbed air, foliage | yes |
| `ped_uw_disturb_sand` | `core` | Underwater, disturbed air, sand | yes |
| `ped_uw_disturb_wood` | `core` | Underwater, disturbed air, wood | yes |
| `ped_wade_dust` | `core` | Wading, dust | yes |
| `ped_wade_mud` | `core` | Wading, mud | yes |
| `ped_wade_sand` | `core` | Wading, sand | yes |
| `ped_wash_blood` | `core` | Washing, blood | yes |
| `ped_wash_mud` | `core` | Washing, mud | yes |
| `ped_water_drips` | `core` | Water, drips | yes |
| `ped_water_entry_backjet` | `core` | Going into the water, jet thrown up |  |
| `ped_water_entry_backjet_generic` | `core` | Going into the water, jet thrown up, plain |  |
| `ped_water_entry_backjet_large` | `core` | Going into the water, jet thrown up, large |  |
| `ped_water_entry_backjet_small` | `core` | Going into the water, jet thrown up, small |  |
| `ped_water_entry_submerge` | `core` | Going into the water, sinking |  |
| `ped_water_entry_submerge_generic` | `core` | Going into the water, sinking, plain |  |
| `ped_water_entry_submerge_large` | `core` | Going into the water, sinking, large |  |
| `ped_water_entry_submerge_small` | `core` | Going into the water, sinking, small |  |
| `ped_water_entry_surface` | `core` | Going into the water, surface |  |
| `ped_water_entry_surface_generic` | `core` | Going into the water, surface, plain |  |
| `ped_water_entry_surface_large` | `core` | Going into the water, surface, large |  |
| `ped_water_entry_surface_small` | `core` | Going into the water, surface, small |  |
| `ped_water_lod_wade` | `core` | Water, distant version, wading | yes |
| `ped_water_trail` | `core` | Water, trail | yes |
| `ped_water_trail_generic` | `core` | Water, trail, plain | yes |
| `ped_water_trail_large` | `core` | Water, trail, large | yes |
| `ped_water_wade_lod` | `core` | Water, wading, distant version | yes |
| `ped_water_wade_lod_bird` | `core` | Water, wading, distant version, bird | yes |
| `ped_water_wade_lod_generic` | `core` | Water, wading, distant version, plain | yes |
| `ped_water_wade_lod_huge` | `core` | Water, wading, distant version, huge | yes |
| `ped_water_wade_lod_large` | `core` | Water, wading, distant version, large | yes |
| `ped_water_wade_lod_small` | `core` | Water, wading, distant version, small | yes |
| `ped_whale_blood_pool_water` | `core` | Whale, pool of blood, water | yes |
| `region_debris_generic` | `core` | Background, debris, plain | yes |
| `region_debris_rooftop` | `core` | Background, debris, rooftop | yes |
| `region_debris_rooftop_hvy` | `core` | Background, debris, rooftop, heavy | yes |
| `region_dis_td_poison_fog` | `core` | Background, fog | yes |
| `region_embers` | `core` | Background, embers | yes |
| `region_flower_purple` | `core` | Background, flower, purple | yes |
| `region_flower_red` | `core` | Background, flower, red | yes |
| `region_flower_yellow` | `core` | Background, flower, yellow | yes |
| `region_pollen` | `core` | Background, pollen | yes |
| `region_smoke_thick` | `core` | Background, smoke, thick | yes |
| `region_smoke_whispy` | `core` | Background, smoke | yes |
| `region_swamp_flies` | `core` | Background, flies | yes |
| `region_uw_motes_default` | `core` | Background, underwater, specks | yes |
| `region_uw_motes_ocean` | `core` | Background, underwater, specks, ocean | yes |
| `region_uw_motes_river` | `core` | Background, underwater, specks, river | yes |
| `region_weather_hail` | `core` | Background, hail | yes |
| `region_wind_debris_city` | `core` | Background, blown debris | yes |
| `region_wind_debris_city_slum` | `core` | Background, blown debris | yes |
| `region_wind_debris_countryside` | `core` | Background, blown debris | yes |
| `region_wind_debris_dusty` | `core` | Background, blown debris, dust | yes |
| `region_wind_debris_dusty_veg` | `core` | Background, blown debris, dust, plants | yes |
| `region_wind_debris_mountain` | `core` | Background, blown debris | yes |
| `region_wind_debris_woodland` | `core` | Background, blown debris | yes |
| `region_wind_debris_woodland_pine` | `core` | Background, blown debris, pine | yes |
| `sp_blood_drop_trail` | `core` | Blood, trail | yes |
| `sp_blood_trail` | `core` | Trail of blood | yes |
| `sp_blood_trails` | `core` | Blood, trails |  |
| `sp_debris_dust_crawling` | `core` | Debris, dust |  |
| `sp_debris_grass_crawling` | `core` | Debris, grass |  |
| `sp_ent_concrete_trail` | `core` | Concrete, trail |  |
| `sp_ped_breath_scuba_surface` | `core` | Breath, scuba, surface |  |
| `sp_ped_td_blood_pool_pour` | `core` | Pool of blood, pouring |  |
| `sp_region_debris_dust` | `core` | Background, debris, dust |  |
| `sp_region_debris_dust_swirl` | `core` | Background, debris, dust, swirl |  |
| `sp_region_debris_dust_swirl_lighter` | `core` | Background, debris, dust, swirl, lighter |  |
| `sp_region_debris_dust_swirl_veg` | `core` | Background, debris, dust, swirl, plants |  |
| `sp_region_debris_swirl` | `core` | Background, debris, swirl |  |
| `sp_region_weather_hail` | `core` | Background, hail |  |
| `sp_region_wind_debris` | `core` | Background, blown debris |  |
| `sp_region_wind_debris_dust_gust` | `core` | Background, blown debris, dust |  |
| `veg_batch_col` | `core` | Plants, impact | yes |
| `water_sim_base` | `core` | Water, base | yes |
| `water_sim_spray` | `core` | Water, spray | yes |
| `water_splash_bobber_in` | `core` | Water, splash |  |
| `blood_dismemberment_foot` | `core_blood` | Blood, serious wound, foot |  |
| `blood_dismemberment_hand` | `core_blood` | Blood, serious wound, hand |  |
| `blood_dismemberment_hand_foot_uw` | `core_blood` | Blood, serious wound, hand, foot, underwater |  |
| `blood_dismemberment_head` | `core_blood` | Blood, serious wound, head |  |
| `blood_dismemberment_head_sniper` | `core_blood` | Blood, serious wound, head, sniper rifle |  |
| `blood_dismemberment_head_uw` | `core_blood` | Blood, serious wound, head, underwater |  |
| `blood_dismemberment_head_veh` | `core_blood` | Blood, serious wound, head |  |
| `blood_dismemberment_limb` | `core_blood` | Blood, serious wound, limb |  |
| `blood_dismemberment_limb_uw` | `core_blood` | Blood, serious wound, limb, underwater |  |
| `blood_mist_prop` | `core_blood` | Blood, mist | yes |
| `blood_mist_uw_sp` | `core_blood` | Blood, mist, underwater | yes |
| `sp_blood_trail` | `core_blood` | Trail of blood | yes |
| `sp_blood_trails` | `core_blood` | Blood, trails |  |
| `debris_dust` | `ent_core` | Debris, dust |  |
| `ent_anm_animal_eat_blood` | `ent_core` | Animal, food, blood | yes |
| `ent_anm_animal_eat_food_debris` | `ent_core` | Animal, food, debris | yes |
| `ent_anm_boiled_peanut_shell` | `ent_core` | Peanut shell |  |
| `ent_anm_breath_exhale_manatee` | `ent_core` | Breath, breathing out smoke, manatee |  |
| `ent_anm_dog_dig_sand` | `ent_core` | Dog digging, sand | yes |
| `ent_anm_electric_sparks_burst_loop` | `ent_core` | Electric sparks, burst, continuous | yes |
| `ent_anm_fire_blow_torch` | `ent_core` | Blowtorch, fire | yes |
| `ent_anm_fire_jet_seat_eject` | `ent_core` | Ejector seat, fire |  |
| `ent_anm_fire_lighter_flame` | `ent_core` | Fire, lighter, flame | yes |
| `ent_anm_fire_lighter_flame_downward` | `ent_core` | Fire, lighter, flame | yes |
| `ent_anm_fire_lighter_sparks` | `ent_core` | Fire, lighter, sparks |  |
| `ent_anm_fire_lighter_sparks_sm` | `ent_core` | Fire, lighter, sparks |  |
| `ent_anm_fire_match_flame` | `ent_core` | Fire, flame | yes |
| `ent_anm_food_bubblegum` | `ent_core` | Food | yes |
| `ent_anm_human_brush_sand_leg` | `ent_core` | Person, brush, sand, leg | yes |
| `ent_anm_human_foot_drag_sand` | `ent_core` | Person, footstep, sand | yes |
| `ent_anm_human_foot_kick_sand` | `ent_core` | Person, footstep, kick, sand |  |
| `ent_anm_human_foot_kick_sand_dust` | `ent_core` | Person, footstep, kick, sand, dust |  |
| `ent_anm_human_garden_weeding` | `ent_core` | Person, weeding |  |
| `ent_anm_human_garden_weeding_ped` | `ent_core` | Person, weeding | yes |
| `ent_anm_human_hand_disturb_sand` | `ent_core` | Person, hand, disturbed air, sand | yes |
| `ent_anm_human_hand_drips` | `ent_core` | Person, hand, drips |  |
| `ent_anm_human_uw_car_doorkick` | `ent_core` | Person, underwater, car |  |
| `ent_anm_human_uw_car_swim` | `ent_core` | Person, underwater, car, swimming | yes |
| `ent_anm_liquid_can_drips` | `ent_core` | Can, drips |  |
| `ent_anm_liquid_can_froth` | `ent_core` | Can, froth |  |
| `ent_anm_liquid_can_spray_md` | `ent_core` | Can, spray |  |
| `ent_anm_liquid_can_spray_shotgun` | `ent_core` | Can, spray, shotgun |  |
| `ent_anm_liquid_can_spray_sm` | `ent_core` | Can, spray |  |
| `ent_anm_liquid_dressing_hotdog` | `ent_core` | Liquid, hot dog | yes |
| `ent_anm_liquid_melee_drink_pour` | `ent_core` | Fighting, drink, pouring | yes |
| `ent_anm_liquid_melee_drink_splash` | `ent_core` | Fighting, drink, splash |  |
| `ent_anm_liquid_ped_urinate` | `ent_core` | Liquid, urine | yes |
| `ent_anm_liquid_pour_coffee_jug` | `ent_core` | Pouring, coffee, jug | yes |
| `ent_anm_liquid_pour_generic` | `ent_core` | Pouring, plain | yes |
| `ent_anm_liquid_pour_slush` | `ent_core` | Pouring, slush | yes |
| `ent_anm_liquid_puke` | `ent_core` | Vomit |  |
| `ent_anm_liquid_shower_beach` | `ent_core` | Shower, beach | yes |
| `ent_anm_liquid_wash_splash_contact` | `ent_core` | Washing, splash, contact | yes |
| `ent_anm_liquid_water_cooler` | `ent_core` | Water cooler | yes |
| `ent_anm_manatee_feed` | `ent_core` | Manatee, feed |  |
| `ent_anm_null` | `ent_core` | Empty effect |  |
| `ent_anm_null_looping` | `ent_core` | Empty effect | yes |
| `ent_anm_paper_cash_make_it_rain` | `ent_core` | Banknotes thrown in the air | yes |
| `ent_anm_paper_cash_make_it_rain_v2` | `ent_core` | Banknotes thrown in the air | yes |
| `ent_anm_paper_cash_make_it_rain_v3` | `ent_core` | Banknotes thrown in the air | yes |
| `ent_anm_paper_cash_make_it_rain_v3_no_obj_col` | `ent_core` | Banknotes thrown in the air, impact | yes |
| `ent_anm_ped_cig_throw` | `ent_core` | Cigarette, thrown |  |
| `ent_anm_ped_eye_red_flare` | `ent_core` | Red, flare | yes |
| `ent_anm_ped_land_mammal_poop_boar` | `ent_core` | Droppings, boar | yes |
| `ent_anm_ped_land_mammal_poop_cow` | `ent_core` | Droppings, cow | yes |
| `ent_anm_ped_land_mammal_poop_deer` | `ent_core` | Droppings, deer | yes |
| `ent_anm_ped_land_mammal_poop_horse` | `ent_core` | Droppings, horse | yes |
| `ent_anm_roll_cigarette` | `ent_core` | Rolling a cigarette | yes |
| `ent_anm_roll_cigarette_col` | `ent_core` | Rolling a cigarette, impact | yes |
| `ent_anm_smoking_bong` | `ent_core` | Smoking, bong | yes |
| `ent_anm_smoking_bong_bowl` | `ent_core` | Smoking, bong, bowl | yes |
| `ent_anm_smoking_bong_water_chamber_bubble` | `ent_core` | Smoking, bong, water, chamber, bubble | yes |
| `ent_anm_smoking_cig` | `ent_core` | Smoking, cigarette | yes |
| `ent_anm_smoking_cig_exhale_mth` | `ent_core` | Smoking, cigarette, smoke from the mouth |  |
| `ent_anm_smoking_cig_exhale_nse` | `ent_core` | Smoking, cigarette, smoke from the nose |  |
| `ent_anm_smoking_cig_fast` | `ent_core` | Smoking, cigarette | yes |
| `ent_anm_smoking_cigar` | `ent_core` | Smoking, cigar | yes |
| `ent_anm_smoking_cigar_exhale_mth_chug` | `ent_core` | Smoking, cigar, smoke from the mouth |  |
| `ent_anm_smoking_ecig_exhale_mth` | `ent_core` | Smoking, e-cigarette, smoke from the mouth |  |
| `ent_anm_smoking_ecig_exhale_nse` | `ent_core` | Smoking, e-cigarette, smoke from the nose |  |
| `ent_anm_smoking_generic_exhale_mth` | `ent_core` | Smoking, plain, smoke from the mouth | yes |
| `ent_anm_smoking_vape` | `ent_core` | Smoking, vape |  |
| `ent_anm_smoking_vape_exhale_mth` | `ent_core` | Smoking, vape, smoke from the mouth |  |
| `ent_anm_smoking_vape_exhale_nse` | `ent_core` | Smoking, vape, smoke from the nose |  |
| `ent_anm_spray_bottle` | `ent_core` | Spray, bottle | yes |
| `ent_anm_sprinkler_lawn_rotor` | `ent_core` | Sprinkler, lawn, rotor | yes |
| `ent_anm_steam_drink_hot` | `ent_core` | Steam, drink, hot | yes |
| `ent_anm_steam_grill` | `ent_core` | Steam, grill | yes |
| `ent_anm_tool_angle_grinder_sparks` | `ent_core` | Tool, grinder, sparks | yes |
| `ent_anm_tool_broom_dustpan` | `ent_core` | Tool, broom, dustpan |  |
| `ent_anm_tool_broom_sweep` | `ent_core` | Tool, broom, sweeping |  |
| `ent_anm_tool_crowbar_dust` | `ent_core` | Tool, crowbar, dust |  |
| `ent_anm_tool_crowbar_wood_splinter` | `ent_core` | Tool, crowbar, wood, splinters |  |
| `ent_anm_tool_cutoff_sparks` | `ent_core` | Tool, sparks | yes |
| `ent_anm_tool_drill` | `ent_core` | Tool, drill | yes |
| `ent_anm_tool_golfball` | `ent_core` | Tool |  |
| `ent_anm_tool_hedgeclippers` | `ent_core` | Tool |  |
| `ent_anm_tool_hedgetrimmer` | `ent_core` | Tool | yes |
| `ent_anm_tool_hoe_till` | `ent_core` | Tool, hoeing | yes |
| `ent_anm_tool_hoe_till_dust_falling` | `ent_core` | Tool, hoeing, dust, falling |  |
| `ent_anm_tool_hoe_till_ground_hit` | `ent_core` | Tool, hoeing, hit |  |
| `ent_anm_tool_hose_driveway` | `ent_core` | Tool, hose, driveway | yes |
| `ent_anm_tool_jackhammer` | `ent_core` | Tool, jackhammer | yes |
| `ent_anm_tool_leaf_blower` | `ent_core` | Tool, leaf blower | yes |
| `ent_anm_tool_pressure_washer` | `ent_core` | Tool, pressure washer | yes |
| `ent_anm_tool_rake` | `ent_core` | Tool, rake | yes |
| `ent_anm_tool_watering_can` | `ent_core` | Tool, can | yes |
| `ent_anm_tool_weed_whacker_grass` | `ent_core` | Tool, cannabis, grass | yes |
| `ent_anm_tool_welding_sparks` | `ent_core` | Tool, welding, sparks | yes |
| `ent_brk_barrier_impact_sand` | `ent_core` | Breaking, crash barrier, sand |  |
| `ent_brk_brick` | `ent_core` | Breaking, brick |  |
| `ent_brk_ceramic` | `ent_core` | Breaking, ceramic |  |
| `ent_brk_cigarette` | `ent_core` | Breaking, cigarette |  |
| `ent_brk_clay` | `ent_core` | Breaking, clay |  |
| `ent_brk_cloth` | `ent_core` | Breaking, cloth |  |
| `ent_brk_concrete` | `ent_core` | Breaking, concrete |  |
| `ent_brk_concrete_wall` | `ent_core` | Breaking, concrete, wall |  |
| `ent_brk_coral` | `ent_core` | Breaking, coral |  |
| `ent_brk_debris` | `ent_core` | Breaking, debris |  |
| `ent_brk_debris_large` | `ent_core` | Breaking, debris, large |  |
| `ent_brk_debris_metal_bolts` | `ent_core` | Breaking, debris, metal, bolts |  |
| `ent_brk_door_frame` | `ent_core` | Breaking, door, frame |  |
| `ent_brk_door_lock` | `ent_core` | Breaking, door, lock |  |
| `ent_brk_dust_trail` | `ent_core` | Breaking, dust trail |  |
| `ent_brk_electric_spark` | `ent_core` | Breaking, electric spark |  |
| `ent_brk_electric_sparking_loop` | `ent_core` | Breaking, electric, continuous |  |
| `ent_brk_farm_trough_water` | `ent_core` | Breaking, farm, water |  |
| `ent_brk_fire_barrel` | `ent_core` | Breaking, fire, barrel |  |
| `ent_brk_fire_petrol_pump` | `ent_core` | Breaking, fire, petrol, pump |  |
| `ent_brk_fire_petrol_pump_sm` | `ent_core` | Breaking, fire, petrol, pump |  |
| `ent_brk_food_debris_hotdog` | `ent_core` | Breaking, food, debris, hot dog |  |
| `ent_brk_food_steam` | `ent_core` | Breaking, food, steam |  |
| `ent_brk_grains` | `ent_core` | Breaking |  |
| `ent_brk_haybale` | `ent_core` | Breaking, hay bale |  |
| `ent_brk_honeycomb` | `ent_core` | Breaking |  |
| `ent_brk_leak_oil` | `ent_core` | Breaking, leak, oil |  |
| `ent_brk_light_panel` | `ent_core` | Breaking, light panel |  |
| `ent_brk_metal` | `ent_core` | Breaking, metal |  |
| `ent_brk_plastic_vending` | `ent_core` | Breaking, plastic, vending machine |  |
| `ent_brk_poop` | `ent_core` | Breaking, droppings |  |
| `ent_brk_rock` | `ent_core` | Breaking, rock |  |
| `ent_brk_soil_uprooted` | `ent_core` | Breaking, soil, uprooted plant |  |
| `ent_brk_tree_fall_oak` | `ent_core` | Breaking, falling tree, oak |  |
| `ent_brk_tree_fall_pine` | `ent_core` | Breaking, falling tree, pine |  |
| `ent_brk_tree_leaves` | `ent_core` | Breaking, tree, leaves |  |
| `ent_brk_tree_limb` | `ent_core` | Breaking, tree branch |  |
| `ent_brk_tree_trunk` | `ent_core` | Breaking, tree trunk |  |
| `ent_brk_tree_trunk_bark` | `ent_core` | Breaking, tree trunk, bark |  |
| `ent_brk_tree_trunk_dead` | `ent_core` | Breaking, tree trunk, dead |  |
| `ent_brk_veg_apple_crate` | `ent_core` | Breaking, plants, apple, crate |  |
| `ent_brk_veg_cactus` | `ent_core` | Breaking, cactus |  |
| `ent_brk_veg_cotton` | `ent_core` | Breaking, plants, cotton |  |
| `ent_brk_veg_flowers` | `ent_core` | Breaking, plants, flowers |  |
| `ent_brk_veg_husk` | `ent_core` | Breaking, plants |  |
| `ent_brk_veg_leaves` | `ent_core` | Breaking, plants, leaves |  |
| `ent_brk_veg_tobacco` | `ent_core` | Breaking, plants, tobacco |  |
| `ent_brk_veh_wing` | `ent_core` | Breaking, wing |  |
| `ent_brk_water_pipe` | `ent_core` | Breaking, water, pipe |  |
| `ent_brk_wood` | `ent_core` | Breaking, wood |  |
| `ent_brk_wood_planks` | `ent_core` | Breaking, wood, planks |  |
| `ent_brk_wood_splinter` | `ent_core` | Breaking, wood, splinters |  |
| `ent_brk_wtr_pipe_pressurized` | `ent_core` | Breaking, water, pipe, under pressure |  |
| `ent_col_debris_cardboard` | `ent_core` | Impact, debris, cardboard |  |
| `ent_col_debris_falling_metal` | `ent_core` | Impact, debris, falling, metal |  |
| `ent_col_debris_paper` | `ent_core` | Impact, debris, paper |  |
| `ent_col_debris_trash` | `ent_core` | Impact, washed-up trash |  |
| `ent_col_dust_falling_train` | `ent_core` | Impact, dust, falling, train |  |
| `ent_col_dust_gen` | `ent_core` | Impact, dust |  |
| `ent_col_impact_barrier` | `ent_core` | Impact, barrier |  |
| `ent_col_ped_bird_feathers` | `ent_core` | Impact, bird, feathers |  |
| `ent_col_rubbish_debris_pile` | `ent_core` | Impact, rubbish, debris, pile |  |
| `ent_col_tree_leaves_mangrove` | `ent_core` | Impact, tree, leaves, mangrove |  |
| `ent_col_veg_bush_flowering` | `ent_core` | Impact, bush |  |
| `ent_col_veg_bush_leaves` | `ent_core` | Impact, bush, leaves |  |
| `ent_col_veg_bush_leaves_lrg` | `ent_core` | Impact, bush, leaves, large |  |
| `ent_col_veg_bush_tropical` | `ent_core` | Impact, bush, tropical |  |
| `ent_col_veg_fern` | `ent_core` | Impact, plants, fern |  |
| `ent_col_veg_leaves_caladium` | `ent_core` | Impact, plants, leaves, caladium |  |
| `ent_col_veg_leaves_croton` | `ent_core` | Impact, plants, leaves, croton |  |
| `ent_col_veg_leaves_gen` | `ent_core` | Impact, plants, leaves |  |
| `ent_col_veg_palm_leaves` | `ent_core` | Impact, plants, palm, leaves |  |
| `ent_col_veg_palm_leaves_sharp` | `ent_core` | Impact, plants, palm, leaves |  |
| `ent_col_veg_sapling_leaves_dense_maple` | `ent_core` | Impact, plants, young tree, leaves, dense |  |
| `ent_col_veg_sapling_leaves_sparse_maple` | `ent_core` | Impact, plants, young tree, leaves, sparse |  |
| `ent_col_veg_tree_branches` | `ent_core` | Impact, tree, branches |  |
| `ent_col_veg_tree_branches_maple` | `ent_core` | Impact, maple, branches |  |
| `ent_col_veg_tree_branches_oak` | `ent_core` | Impact, tree, branches, oak |  |
| `ent_col_veg_tree_branches_palm` | `ent_core` | Impact, tree, branches, palm |  |
| `ent_col_veg_tree_branches_pine` | `ent_core` | Impact, tree, branches, pine |  |
| `ent_col_veg_tree_dust_generic` | `ent_core` | Impact, tree, dust, plain |  |
| `ent_col_veg_tree_juniper` | `ent_core` | Impact, tree |  |
| `ent_col_veg_tree_leaves` | `ent_core` | Impact, tree, leaves |  |
| `ent_col_veg_tree_leaves_birch` | `ent_core` | Impact, tree, leaves, birch |  |
| `ent_col_veg_tree_leaves_butternut` | `ent_core` | Impact, tree, leaves, butternut tree |  |
| `ent_col_veg_tree_leaves_ficus` | `ent_core` | Impact, fig tree, leaves |  |
| `ent_col_veg_tree_leaves_mangrove` | `ent_core` | Impact, tree, leaves, mangrove |  |
| `ent_col_veg_tree_leaves_maple` | `ent_core` | Impact, maple, leaves |  |
| `ent_col_veg_tree_leaves_mesquite` | `ent_core` | Impact, tree, leaves |  |
| `ent_col_veg_tree_leaves_oak` | `ent_core` | Impact, tree, leaves, oak |  |
| `ent_col_veg_tree_leaves_palm_thin` | `ent_core` | Impact, tree, leaves, palm, thin |  |
| `ent_col_veg_tree_leaves_pine` | `ent_core` | Impact, tree, leaves, pine |  |
| `ent_col_veg_tree_leaves_seagrape` | `ent_core` | Impact, tree, leaves, sea grape |  |
| `ent_col_veg_tree_lime` | `ent_core` | Impact, lime tree |  |
| `ent_col_veg_tree_lychee` | `ent_core` | Impact, lychee tree |  |
| `ent_col_veg_tree_mango` | `ent_core` | Impact, mango tree |  |
| `ent_col_veg_tree_orange` | `ent_core` | Impact, orange tree |  |
| `ent_col_veg_tree_twigs` | `ent_core` | Impact, tree, twigs |  |
| `ent_dst_aircon_exp` | `ent_core` | Breaking, air conditioner, explosion |  |
| `ent_dst_billiard_ball` | `ent_core` | Breaking, ball |  |
| `ent_dst_boiled_peanut` | `ent_core` | Breaking, peanut |  |
| `ent_dst_bullet` | `ent_core` | Breaking, bullet |  |
| `ent_dst_burnt_ash` | `ent_core` | Breaking, burnt, ash |  |
| `ent_dst_burnt_debris` | `ent_core` | Breaking, burnt, debris |  |
| `ent_dst_cash` | `ent_core` | Breaking, cash |  |
| `ent_dst_ceramic_gen` | `ent_core` | Breaking, ceramic |  |
| `ent_dst_clay` | `ent_core` | Breaking, clay |  |
| `ent_dst_cloth_banner` | `ent_core` | Breaking, cloth, banner |  |
| `ent_dst_cloth_banner_netting` | `ent_core` | Breaking, cloth, banner, netting |  |
| `ent_dst_cloth_netting` | `ent_core` | Breaking, cloth, netting |  |
| `ent_dst_cloth_parasol` | `ent_core` | Breaking, cloth, parasol |  |
| `ent_dst_compact_disc` | `ent_core` | Breaking |  |
| `ent_dst_concrete` | `ent_core` | Breaking, concrete |  |
| `ent_dst_coral` | `ent_core` | Breaking, coral |  |
| `ent_dst_coral_underwater` | `ent_core` | Breaking, coral, underwater |  |
| `ent_dst_drinking_straws` | `ent_core` | Breaking, straws |  |
| `ent_dst_drugs_cocaine` | `ent_core` | Breaking, drugs, cocaine |  |
| `ent_dst_drugs_pills` | `ent_core` | Breaking, drugs, pills |  |
| `ent_dst_drugs_weed` | `ent_core` | Breaking, drugs, cannabis |  |
| `ent_dst_dust` | `ent_core` | Breaking, dust |  |
| `ent_dst_dust_gen` | `ent_core` | Breaking, dust |  |
| `ent_dst_electric_atm` | `ent_core` | Breaking, electric, cash machine |  |
| `ent_dst_electric_atm_frame` | `ent_core` | Breaking, electric, cash machine, frame |  |
| `ent_dst_electric_device` | `ent_core` | Breaking, electric |  |
| `ent_dst_electric_spark` | `ent_core` | Breaking, electric spark |  |
| `ent_dst_food_bag_clear` | `ent_core` | Breaking, food bag |  |
| `ent_dst_food_bag_foil` | `ent_core` | Breaking, food bag |  |
| `ent_dst_food_bag_paper` | `ent_core` | Breaking, food bag, paper |  |
| `ent_dst_food_box_cardboard` | `ent_core` | Breaking, food, cardboard box |  |
| `ent_dst_food_box_plastic` | `ent_core` | Breaking, food box, plastic |  |
| `ent_dst_food_bread` | `ent_core` | Breaking, food, bread |  |
| `ent_dst_food_bread_generic` | `ent_core` | Breaking, food, bread, plain |  |
| `ent_dst_food_burger` | `ent_core` | Breaking, food, burger |  |
| `ent_dst_food_can` | `ent_core` | Breaking, food, can |  |
| `ent_dst_food_candy` | `ent_core` | Breaking, food, candy |  |
| `ent_dst_food_candybar` | `ent_core` | Breaking, food |  |
| `ent_dst_food_debris_dry` | `ent_core` | Breaking, food, debris, dry |  |
| `ent_dst_food_debris_pulp` | `ent_core` | Breaking, food, debris |  |
| `ent_dst_food_dry_beans` | `ent_core` | Breaking, food, dry, beans |  |
| `ent_dst_food_fries` | `ent_core` | Breaking, food, fries |  |
| `ent_dst_food_gen` | `ent_core` | Breaking, food |  |
| `ent_dst_food_gumball` | `ent_core` | Breaking, food, gumball machine |  |
| `ent_dst_food_label_tinted` | `ent_core` | Breaking, food |  |
| `ent_dst_food_meat` | `ent_core` | Breaking, food, meat |  |
| `ent_dst_food_meat_dry` | `ent_core` | Breaking, food, meat, dry |  |
| `ent_dst_food_popcorn` | `ent_core` | Breaking, food, popcorn |  |
| `ent_dst_food_round_sma` | `ent_core` | Breaking, food, round, small |  |
| `ent_dst_food_sandwich` | `ent_core` | Breaking, food, sandwich |  |
| `ent_dst_food_wrapper` | `ent_core` | Breaking, food |  |
| `ent_dst_glass_bottle` | `ent_core` | Breaking, glass, bottle |  |
| `ent_dst_glass_bottle_liquid` | `ent_core` | Breaking, glass, bottle |  |
| `ent_dst_glass_bottle_liquid_champagne` | `ent_core` | Breaking, glass, bottle, champagne |  |
| `ent_dst_glass_bulb` | `ent_core` | Breaking, glass, bulb |  |
| `ent_dst_glass_bulb_tube` | `ent_core` | Breaking, glass, bulb, tube |  |
| `ent_dst_glass_curved` | `ent_core` | Breaking, glass, curved |  |
| `ent_dst_glass_frosted` | `ent_core` | Breaking, glass, frosted |  |
| `ent_dst_glass_gen` | `ent_core` | Breaking, glass |  |
| `ent_dst_glass_neon` | `ent_core` | Breaking, glass, neon |  |
| `ent_dst_glass_solid` | `ent_core` | Breaking, glass |  |
| `ent_dst_haybale` | `ent_core` | Breaking, hay bale |  |
| `ent_dst_honeycomb` | `ent_core` | Breaking |  |
| `ent_dst_ice` | `ent_core` | Breaking, ice |  |
| `ent_dst_insect_cockroaches` | `ent_core` | Breaking, insect |  |
| `ent_dst_liquid_flammable` | `ent_core` | Breaking, flammable |  |
| `ent_dst_liquid_gen` | `ent_core` | Breaking, liquid |  |
| `ent_dst_liquid_oil` | `ent_core` | Breaking, oil |  |
| `ent_dst_liquid_oil_fresh` | `ent_core` | Breaking, oil |  |
| `ent_dst_liquid_paint` | `ent_core` | Breaking, paint |  |
| `ent_dst_liquid_portaloo` | `ent_core` | Breaking, portable toilet |  |
| `ent_dst_liquid_pressurized` | `ent_core` | Breaking, under pressure |  |
| `ent_dst_liquid_thick` | `ent_core` | Breaking, thick |  |
| `ent_dst_marble` | `ent_core` | Breaking, marble |  |
| `ent_dst_metal_frag` | `ent_core` | Breaking, metal, fragments |  |
| `ent_dst_metal_plate` | `ent_core` | Breaking, metal, plate |  |
| `ent_dst_misc_casino_chips` | `ent_core` | Breaking, casino chips |  |
| `ent_dst_misc_cig` | `ent_core` | Breaking, cigarette |  |
| `ent_dst_misc_cig_packet` | `ent_core` | Breaking, cigarette, packet |  |
| `ent_dst_paper` | `ent_core` | Breaking, paper |  |
| `ent_dst_paper_cardboard` | `ent_core` | Breaking, paper, cardboard |  |
| `ent_dst_paper_compressed` | `ent_core` | Breaking, paper |  |
| `ent_dst_paper_mail` | `ent_core` | Breaking, paper |  |
| `ent_dst_paper_news` | `ent_core` | Breaking, paper |  |
| `ent_dst_paper_office` | `ent_core` | Breaking, paper, office |  |
| `ent_dst_paper_tint50` | `ent_core` | Breaking, paper |  |
| `ent_dst_paper_toilet_roll_multi` | `ent_core` | Breaking, toilet roll |  |
| `ent_dst_pillar_frag` | `ent_core` | Breaking, pillar, fragments |  |
| `ent_dst_pillow` | `ent_core` | Breaking, pillow |  |
| `ent_dst_plastic_bottle` | `ent_core` | Breaking, plastic, bottle |  |
| `ent_dst_plastic_bottle_clear` | `ent_core` | Breaking, plastic, bottle |  |
| `ent_dst_plastic_bucket` | `ent_core` | Breaking, plastic, bucket |  |
| `ent_dst_plastic_card` | `ent_core` | Breaking, plastic card |  |
| `ent_dst_plastic_gen` | `ent_core` | Breaking, plastic |  |
| `ent_dst_polystyrene` | `ent_core` | Breaking, polystyrene |  |
| `ent_dst_poop` | `ent_core` | Breaking, droppings |  |
| `ent_dst_powder` | `ent_core` | Breaking, powder |  |
| `ent_dst_rubber` | `ent_core` | Breaking, rubber |  |
| `ent_dst_rubber_inflatable` | `ent_core` | Breaking, rubber, inflatable |  |
| `ent_dst_rubbish` | `ent_core` | Breaking, rubbish |  |
| `ent_dst_sand` | `ent_core` | Breaking, sand |  |
| `ent_dst_sand_castle` | `ent_core` | Breaking, sandcastle |  |
| `ent_dst_shingles` | `ent_core` | Breaking |  |
| `ent_dst_soil` | `ent_core` | Breaking, soil |  |
| `ent_dst_statue_metal_frag` | `ent_core` | Breaking, statue, metal, fragments |  |
| `ent_dst_terracotta` | `ent_core` | Breaking |  |
| `ent_dst_tree_trunk` | `ent_core` | Breaking, tree trunk |  |
| `ent_dst_tree_trunk_bamboo` | `ent_core` | Breaking, tree trunk, bamboo |  |
| `ent_dst_tree_trunk_bark` | `ent_core` | Breaking, tree trunk, bark |  |
| `ent_dst_tree_trunk_sapling` | `ent_core` | Breaking, tree trunk, young tree |  |
| `ent_dst_upholstery` | `ent_core` | Breaking |  |
| `ent_dst_veg_burnt_gen` | `ent_core` | Breaking, plants, burnt |  |
| `ent_dst_veg_bush` | `ent_core` | Breaking, bush |  |
| `ent_dst_veg_cabbage` | `ent_core` | Breaking, plants |  |
| `ent_dst_veg_cactus` | `ent_core` | Breaking, cactus |  |
| `ent_dst_veg_coconut` | `ent_core` | Breaking, plants, coconut |  |
| `ent_dst_veg_cotton` | `ent_core` | Breaking, plants, cotton |  |
| `ent_dst_veg_crop_husk` | `ent_core` | Breaking, crop |  |
| `ent_dst_veg_crop_muscadine` | `ent_core` | Breaking, crop, wild grape |  |
| `ent_dst_veg_debris_pile` | `ent_core` | Breaking, plant debris, pile |  |
| `ent_dst_veg_fruit_banana` | `ent_core` | Breaking, plants, banana |  |
| `ent_dst_veg_fruit_pineapple` | `ent_core` | Breaking, plants, fruit, pineapple |  |
| `ent_dst_veg_gen` | `ent_core` | Breaking, plants |  |
| `ent_dst_veg_gen_pulp` | `ent_core` | Breaking, plants |  |
| `ent_dst_veg_gen_sma` | `ent_core` | Breaking, plants, small |  |
| `ent_dst_veg_hedges` | `ent_core` | Breaking, plants |  |
| `ent_dst_veg_leaves` | `ent_core` | Breaking, plants, leaves |  |
| `ent_dst_veg_leaves_caladium` | `ent_core` | Breaking, plants, leaves, caladium |  |
| `ent_dst_veg_leaves_croton` | `ent_core` | Breaking, plants, leaves, croton |  |
| `ent_dst_veg_leaves_fern` | `ent_core` | Breaking, plants, leaves, fern |  |
| `ent_dst_veg_leaves_gen` | `ent_core` | Breaking, plants, leaves |  |
| `ent_dst_veg_leaves_palm_thin` | `ent_core` | Breaking, plants, leaves, palm, thin |  |
| `ent_dst_veg_leaves_pine` | `ent_core` | Breaking, plants, leaves, pine |  |
| `ent_dst_veg_leaves_sugar_cane` | `ent_core` | Breaking, plants, leaves, sugar |  |
| `ent_dst_veg_leaves_tomato` | `ent_core` | Breaking, plants, leaves, tomato |  |
| `ent_dst_veg_palm` | `ent_core` | Breaking, plants, palm |  |
| `ent_dst_veg_palm_leaf` | `ent_core` | Breaking, plants, palm |  |
| `ent_dst_veg_palm_leaf_banana` | `ent_core` | Breaking, plants, palm, banana |  |
| `ent_dst_veg_pampas` | `ent_core` | Breaking, plants, pampas grass |  |
| `ent_dst_veg_potted_plant` | `ent_core` | Breaking, plants, plant |  |
| `ent_dst_veg_sapling_twigs` | `ent_core` | Breaking, plants, young tree, twigs |  |
| `ent_dst_veg_succulent_large` | `ent_core` | Breaking, plants, succulent, large |  |
| `ent_dst_veg_tobacco` | `ent_core` | Breaking, plants, tobacco |  |
| `ent_dst_veg_tree_mangrove` | `ent_core` | Breaking, tree, mangrove |  |
| `ent_dst_veg_tree_stump` | `ent_core` | Breaking, tree stump |  |
| `ent_dst_veg_watermelon` | `ent_core` | Breaking, plants, watermelon |  |
| `ent_dst_veg_weed` | `ent_core` | Breaking, weeds |  |
| `ent_dst_veh_boat_debris` | `ent_core` | Breaking, boat, debris |  |
| `ent_dst_veh_boat_electronics` | `ent_core` | Breaking, boat |  |
| `ent_dst_veh_boat_engine_cover` | `ent_core` | Breaking, boat, engine, cover |  |
| `ent_dst_veh_boat_radar` | `ent_core` | Breaking, boat, radar |  |
| `ent_dst_veh_heli_tail_root` | `ent_core` | Breaking, helicopter, tail, root |  |
| `ent_dst_veh_metal_frag` | `ent_core` | Breaking, metal, fragments |  |
| `ent_dst_veh_metal_frag_attach` | `ent_core` | Breaking, metal, fragments |  |
| `ent_dst_veh_metal_frag_motorbike` | `ent_core` | Breaking, metal, fragments, motorbike |  |
| `ent_dst_veh_rotor_frag` | `ent_core` | Breaking, rotor, fragments |  |
| `ent_dst_veh_wheel_arch` | `ent_core` | Breaking, wheel, arch |  |
| `ent_dst_water_fountain` | `ent_core` | Breaking, water, fountain |  |
| `ent_dst_wax` | `ent_core` | Breaking, wax |  |
| `ent_dst_wood` | `ent_core` | Breaking, wood |  |
| `ent_dst_wood_chunky` | `ent_core` | Breaking, wood |  |
| `ent_dst_wood_scent_sticks` | `ent_core` | Breaking, wood, scent sticks |  |
| `ent_dst_wood_splinter` | `ent_core` | Breaking, wood, splinters |  |
| `ent_null` | `ent_core` | Empty effect |  |
| `ent_null_loop` | `ent_core` | Empty effect, continuous | yes |
| `ent_sht_air_deflate` | `ent_core` | Bullet impact |  |
| `ent_sht_air_tank` | `ent_core` | Bullet impact, air tank |  |
| `ent_sht_beer` | `ent_core` | Bullet impact, beer |  |
| `ent_sht_blood` | `ent_core` | Bullet impact, blood |  |
| `ent_sht_dir_flame` | `ent_core` | Bullet impact, flame |  |
| `ent_sht_dirt` | `ent_core` | Bullet impact, dirt |  |
| `ent_sht_drugs_pills` | `ent_core` | Bullet impact, drugs, pills |  |
| `ent_sht_dust_gen` | `ent_core` | Bullet impact, dust |  |
| `ent_sht_electric_sparks` | `ent_core` | Bullet impact, electric sparks |  |
| `ent_sht_embers` | `ent_core` | Bullet impact, embers |  |
| `ent_sht_feathers` | `ent_core` | Bullet impact, feathers |  |
| `ent_sht_food_box_cardboard` | `ent_core` | Bullet impact, food, cardboard box |  |
| `ent_sht_food_candybar` | `ent_core` | Bullet impact, food |  |
| `ent_sht_food_chips` | `ent_core` | Bullet impact, food, crisps |  |
| `ent_sht_fruit_apple_crate` | `ent_core` | Bullet impact, fruit, apple, crate |  |
| `ent_sht_fruit_generic_crate` | `ent_core` | Bullet impact, fruit, plain, crate |  |
| `ent_sht_fruit_grape_crate` | `ent_core` | Bullet impact, fruit, crate |  |
| `ent_sht_grain_sack` | `ent_core` | Bullet impact, grain, sack |  |
| `ent_sht_hay` | `ent_core` | Bullet impact, hay |  |
| `ent_sht_honeycomb` | `ent_core` | Bullet impact |  |
| `ent_sht_liquid_beer_container` | `ent_core` | Bullet impact, beer, container |  |
| `ent_sht_liquid_bottle` | `ent_core` | Bullet impact, bottle |  |
| `ent_sht_liquid_pressurized` | `ent_core` | Bullet impact, under pressure |  |
| `ent_sht_melon` | `ent_core` | Bullet impact |  |
| `ent_sht_oil` | `ent_core` | Bullet impact, oil |  |
| `ent_sht_oil_fresh` | `ent_core` | Bullet impact, oil |  |
| `ent_sht_paint` | `ent_core` | Bullet impact, paint |  |
| `ent_sht_paper` | `ent_core` | Bullet impact, paper |  |
| `ent_sht_petrol` | `ent_core` | Bullet impact, petrol |  |
| `ent_sht_pillar_frag` | `ent_core` | Bullet impact, pillar, fragments |  |
| `ent_sht_pillow` | `ent_core` | Bullet impact, pillow |  |
| `ent_sht_rubbish` | `ent_core` | Bullet impact, rubbish |  |
| `ent_sht_sack_feed` | `ent_core` | Bullet impact, sack, feed |  |
| `ent_sht_sandbag` | `ent_core` | Bullet impact, sandbag |  |
| `ent_sht_sparks` | `ent_core` | Bullet impact, sparks |  |
| `ent_sht_steam` | `ent_core` | Bullet impact, steam |  |
| `ent_sht_steam_plume` | `ent_core` | Bullet impact, steam, plume |  |
| `ent_sht_sugar_sack` | `ent_core` | Bullet impact, sugar, sack |  |
| `ent_sht_veg_flowers` | `ent_core` | Bullet impact, plants, flowers |  |
| `ent_sht_veg_pine` | `ent_core` | Bullet impact, plants, pine |  |
| `ent_sht_water` | `ent_core` | Bullet impact, water |  |
| `ent_sht_water_pipe` | `ent_core` | Bullet impact, water, pipe |  |
| `ent_wtr_shorewave_beforecrest` | `ent_core` | Water, wave on the shore | yes |
| `ent_wtr_shorewave_crest` | `ent_core` | Water, wave on the shore | yes |
| `ent_wtr_shorewave_slump` | `ent_core` | Water, wave on the shore | yes |
| `ent_wtr_shorewave_wash` | `ent_core` | Water, wave on the shore, washing | yes |
| `ent_wtr_splash_cliff` | `ent_core` | Water, splash |  |
| `ent_wtr_splash_cliff_hole` | `ent_core` | Water, splash, hole |  |
| `ent_wtr_splash_gen` | `ent_core` | Water, splash |  |
| `ent_wtr_splash_pole` | `ent_core` | Water, splash, pole |  |
| `ent_wtr_splash_pole_low` | `ent_core` | Water, splash, pole, low |  |
| `ent_wtr_splash_rock` | `ent_core` | Water, splash, rock |  |
| `ent_wtr_splash_rock_low` | `ent_core` | Water, splash, rock, low |  |
| `ent_wtr_splash_ship` | `ent_core` | Water, splash, ship |  |
| `ent_wtr_splash_wall` | `ent_core` | Water, splash, wall |  |
| `ent_wtr_splash_wall_low` | `ent_core` | Water, splash, wall, low |  |
| `ent_wtr_splash_wall_low_short` | `ent_core` | Water, splash, wall, low, short |  |
| `ent_wtr_splash_wall_short` | `ent_core` | Water, splash, wall, short |  |
| `sp_col_debris_apple` | `ent_core` | Impact, debris, apple |  |
| `sp_ent_amb_dust_falling` | `ent_core` | Dust, falling |  |
| `sp_ent_amb_electric_insect_zap` | `ent_core` | Electric, insect |  |
| `sp_ent_amb_fountain_jet_splash` | `ent_core` | Fountain, jet, splash |  |
| `sp_ent_amb_fountain_ring_splash` | `ent_core` | Fountain, ring, splash |  |
| `sp_ent_amb_fountain_splash` | `ent_core` | Fountain, splash |  |
| `sp_ent_amb_fountain_umbrella` | `ent_core` | Fountain, umbrella |  |
| `sp_ent_amb_liquid_water_bubbles` | `ent_core` | Water, bubbles |  |
| `sp_ent_amb_water_jacuzzi` | `ent_core` | Water, hot tub |  |
| `sp_ent_anm_electric_sparks` | `ent_core` | Electric sparks |  |
| `sp_ent_anm_liquid_melee_drink_splash` | `ent_core` | Fighting, drink, splash |  |
| `sp_ent_anm_liquid_splash` | `ent_core` | Liquid, splash |  |
| `sp_ent_col_insects_bees` | `ent_core` | Impact, insects, bees |  |
| `sp_ent_concrete_trail` | `ent_core` | Concrete, trail |  |
| `sp_ent_dst_haybale` | `ent_core` | Breaking, hay bale |  |
| `sp_ent_dst_insects_bees` | `ent_core` | Breaking, insects, bees | yes |
| `sp_ent_electric_smoke_trail` | `ent_core` | Electric, smoke trail |  |
| `sp_ent_electric_spark` | `ent_core` | Electric spark |  |
| `sp_ent_electric_spark_crackle` | `ent_core` | Electric spark, crackling |  |
| `sp_ent_electric_spark_faint` | `ent_core` | Electric spark, faint |  |
| `sp_ent_electric_spark_trail` | `ent_core` | Electric spark, trail | yes |
| `sp_ent_electric_spark_trail_wide` | `ent_core` | Electric spark, trail, wide |  |
| `sp_exp_smoke_spears` | `ent_core` | Explosion, smoke, spears |  |
| `sp_exp_spark_trails_ev` | `ent_core` | Explosion, spark, trails |  |
| `sp_exp_sparks_med` | `ent_core` | Explosion, sparks, medium |  |
| `sp_interaction_flame` | `ent_core` | Flame |  |
| `sp_interaction_ground_dust_med` | `ent_core` | Ground underfoot, dust, medium |  |
| `sp_interaction_ground_dust_small` | `ent_core` | Ground underfoot, dust, small |  |
| `sp_tool_leaf_blower` | `ent_core` | Tool, leaf blower |  |
| `sp_tool_pressure_washer` | `ent_core` | Tool, pressure washer |  |
| `sp_water_streaks_splash_small` | `ent_core` | Water, streaks, splash, small |  |
| `ent_amb_kit_amo_fire_linear` | `ent_kit` | Kit, fire, in a line | yes |
| `ent_amb_kit_amo_fire_radial` | `ent_kit` | Kit, fire, in a circle | yes |
| `ent_amb_kit_amo_fire_window` | `ent_kit` | Kit, fire, window | yes |
| `ent_amb_kit_amo_sugar_cane_field_fire` | `ent_kit` | Kit, sugar cane field, fire | yes |
| `ent_amb_kit_amo_sugar_cane_field_fire_var` | `ent_kit` | Kit, sugar cane field, fire, variant | yes |
| `ent_amb_kit_amo_sugar_cane_field_smoke` | `ent_kit` | Kit, sugar cane field, smoke | yes |
| `ent_amb_kit_amo_veh_wreck_fire` | `ent_kit` | Kit, wreck, fire | yes |
| `ent_amb_kit_river_converge_splash` | `ent_kit_river` | Kit, river, splash | yes |
| `ent_amb_kit_river_rock_splash_active` | `ent_kit_river` | Kit, river, rock, splash | yes |
| `ent_amb_kit_river_slosh` | `ent_kit_river` | Kit, river | yes |
| `ent_amb_kit_river_whitewater` | `ent_kit_river` | Kit, river | yes |
| `fire_extinguish` | `fire_core` | Fire | yes |
| `fire_ped_body` | `fire_core` | Fire, body | yes |
| `fire_ped_core` | `fire_core` | Fire, core | yes |
| `fire_ped_hip` | `fire_core` | Fire | yes |
| `fire_ped_limb` | `fire_core` | Fire, limb | yes |
| `fire_ped_smoulder` | `fire_core` | Fire, smouldering |  |
| `fire_petrol_pool` | `fire_core` | Burning pool of petrol | yes |
| `fire_petrol_pool_molotov` | `fire_core` | Burning pool of petrol, Molotov cocktail | yes |
| `fire_petrol_splash` | `fire_core` | Fire, petrol, splash | yes |
| `fire_petrol_trail` | `fire_core` | Fire, petrol, trail | yes |
| `fire_spread_generic` | `fire_core` | Spreading fire, plain | yes |
| `fire_spread_generic_obj` | `fire_core` | Spreading fire, plain | yes |
| `fire_spread_generic_smoulder_loop` | `fire_core` | Spreading fire, plain, smouldering, continuous | yes |
| `fire_spread_generic_smoulder_obj` | `fire_core` | Spreading fire, plain, smouldering | yes |
| `fire_spread_veh` | `fire_core` | Spreading fire, vehicle | yes |
| `fire_spread_veh_int` | `fire_core` | Spreading fire, car interior | yes |
| `sp_exp_grd_firebottle_fire_trail_spread_var` | `fire_core` | Explosion, on the ground, Molotov cocktail, trail of fire, spreading |  |
| `anm_story0_bh_cart_head_shot` | `story000_blood` | Cart, head |  |
| `anm_story0_coa_raid_deform_death` | `story000_blood` | Death, "Operation Savage Glory" |  |
| `anm_story0_int_air_airgator_blades_blood_dismemberment` | `story000_blood` | Propeller, blood, serious wound, "Swamped" |  |
| `anm_story0_int_air_flesh_blood` | `story000_blood` | Flesh, blood, "Swamped" | yes |
| `anm_story0_mny_ph_blood_dismemberment` | `story000_blood` | Blood, serious wound |  |
| `sp_blood_trail` | `story000_blood` | Trail of blood | yes |
| `sp_blood_trails` | `story000_blood` | Blood, trails |  |

## Ambience

| Name | File | What it is | Loops |
|---|---|---|---|
| `bulb_g_01` | `amb_lights` | Bulb | yes |
| `bulb_g_01_sign` | `amb_lights` | Bulb, sign | yes |
| `bulb_g_01_sign_frosted` | `amb_lights` | Bulb, sign, frosted | yes |
| `bulb_g_01_sign_frosted_mesh` | `amb_lights` | Bulb, sign, frosted, mesh | yes |
| `bulb_g_01_sign_frosted_unlit` | `amb_lights` | Bulb, sign, frosted, unlit | yes |
| `bulb_g_01_sign_mesh` | `amb_lights` | Bulb, sign, mesh | yes |
| `bulb_g_01_sign_unlit` | `amb_lights` | Bulb, sign, unlit | yes |
| `bulb_g_01_skin` | `amb_lights` | Bulb | yes |
| `bulb_g_01_skin_frosted` | `amb_lights` | Bulb, frosted | yes |
| `light_flame_candle` | `amb_lights` | Light, flame, candle | yes |
| `light_flame_chiminea` | `amb_lights` | Light, flame, chiminea | yes |
| `light_flame_fire_bonfire` | `amb_lights` | Light, flame, bonfire | yes |
| `light_flame_fire_campfire` | `amb_lights` | Light, flame, campfire | yes |
| `light_flame_fire_int_fireplace` | `amb_lights` | Light, flame, fire, fireplace | yes |
| `light_flame_fire_pit` | `amb_lights` | Light, flame, fire | yes |
| `light_flame_gas_lamp_narrow` | `amb_lights` | Light, flame, gas, lamp, narrow | yes |
| `light_flame_gas_lamp_wide` | `amb_lights` | Light, flame, gas, lamp, wide | yes |
| `light_flame_patio_heater` | `amb_lights` | Light, flame, patio heater | yes |
| `light_flame_patio_heater_2` | `amb_lights` | Light, flame, patio heater | yes |
| `light_flame_torch_tiki` | `amb_lights` | Light, flame, tiki torch | yes |
| `ent_amb_act_race_st_jumps_landing_flare` | `ent_core_amb` | Race, flare | yes |
| `ent_amb_balloon_fly` | `ent_core_amb` | Balloon | yes |
| `ent_amb_bath_bubbles` | `ent_core_amb` | Bath, bubbles | yes |
| `ent_amb_boiling_water` | `ent_core_amb` | Water | yes |
| `ent_amb_campfire_sma_nosmoke` | `ent_core_amb` | Campfire, small | yes |
| `ent_amb_cave_debris` | `ent_core_amb` | Cave, debris | yes |
| `ent_amb_cont_deal_tip_sll_beaker_smoke` | `ent_core_amb` | Beaker, smoke | yes |
| `ent_amb_conveyor_debris_dirt` | `ent_core_amb` | Conveyor, debris, dirt | yes |
| `ent_amb_conveyor_debris_gravel` | `ent_core_amb` | Conveyor, debris, gravel | yes |
| `ent_amb_conveyor_sugar_grain` | `ent_core_amb` | Conveyor, sugar, grain | yes |
| `ent_amb_conveyor_sugarcane_raw` | `ent_core_amb` | Conveyor | yes |
| `ent_amb_css_ape_dust_pollen_flower` | `ent_core_amb` | Dust, pollen, flower | yes |
| `ent_amb_css_ape_dust_pollen_nest` | `ent_core_amb` | Dust, pollen, nest | yes |
| `ent_amb_css_ape_dust_pollen_pit` | `ent_core_amb` | Dust, pollen | yes |
| `ent_amb_damage_bank_vault` | `ent_core_amb` | Damage, bank, vault | yes |
| `ent_amb_debris_hopper` | `ent_core_amb` | Debris, hopper | yes |
| `ent_amb_debris_hopper_round` | `ent_core_amb` | Debris, hopper, round | yes |
| `ent_amb_debris_hopper_wet` | `ent_core_amb` | Debris, hopper, wet | yes |
| `ent_amb_debris_jumping` | `ent_core_amb` | Debris | yes |
| `ent_amb_debris_sugarcane_hopper` | `ent_core_amb` | Debris, hopper | yes |
| `ent_amb_drips_blood` | `ent_core_amb` | Drips, blood | yes |
| `ent_amb_drips_gutter_splash` | `ent_core_amb` | Drips, gutter, splash |  |
| `ent_amb_drips_roof_splash` | `ent_core_amb` | Drips, roof, splash |  |
| `ent_amb_dust` | `ent_core_amb` | Dust | yes |
| `ent_amb_dust_falling` | `ent_core_amb` | Dust, falling | yes |
| `ent_amb_dust_motes` | `ent_core_amb` | Dust, specks | yes |
| `ent_amb_electric_crackle` | `ent_core_amb` | Electric, crackling | yes |
| `ent_amb_electric_insect_zap` | `ent_core_amb` | Electric, insect | yes |
| `ent_amb_electric_sparks` | `ent_core_amb` | Electric sparks | yes |
| `ent_amb_electric_sparks_lrg` | `ent_core_amb` | Electric sparks, large | yes |
| `ent_amb_fire_barrel` | `ent_core_amb` | Fire, barrel | yes |
| `ent_amb_fire_bonfire` | `ent_core_amb` | Bonfire | yes |
| `ent_amb_fire_campfire` | `ent_core_amb` | Campfire | yes |
| `ent_amb_fire_campfire_plume` | `ent_core_amb` | Campfire, plume | yes |
| `ent_amb_fire_candle_flame` | `ent_core_amb` | Fire, candle, flame | yes |
| `ent_amb_fire_embers` | `ent_core_amb` | Fire, embers | yes |
| `ent_amb_fire_falling_embers` | `ent_core_amb` | Fire, falling, embers | yes |
| `ent_amb_fire_firepit` | `ent_core_amb` | Fire, fire pit | yes |
| `ent_amb_fire_flare` | `ent_core_amb` | Fire, flare | yes |
| `ent_amb_fire_int_fireplace` | `ent_core_amb` | Fire, fireplace | yes |
| `ent_amb_fire_int_fireplace_curved` | `ent_core_amb` | Fire, fireplace, curved | yes |
| `ent_amb_fire_landfill` | `ent_core_amb` | Fire, landfill | yes |
| `ent_amb_fire_landfill_lod` | `ent_core_amb` | Fire, landfill, distant version | yes |
| `ent_amb_fire_patio_heater` | `ent_core_amb` | Fire, patio heater | yes |
| `ent_amb_fire_refinery_flare` | `ent_core_amb` | Refinery, gas flare | yes |
| `ent_amb_fire_refinery_flare_lod` | `ent_core_amb` | Refinery, gas flare, distant version | yes |
| `ent_amb_fire_refinery_stack` | `ent_core_amb` | Fire, refinery, chimney | yes |
| `ent_amb_fire_refinery_stack_fracking` | `ent_core_amb` | Fire, refinery, chimney | yes |
| `ent_amb_fire_smoke_plume` | `ent_core_amb` | Fire, smoke, plume | yes |
| `ent_amb_fire_sparkler` | `ent_core_amb` | Fire, sparkler | yes |
| `ent_amb_fire_tiki_torch` | `ent_core_amb` | Fire, tiki torch | yes |
| `ent_amb_fire_torch` | `ent_core_amb` | Fire, torch | yes |
| `ent_amb_fish` | `ent_core_amb` | Fish | yes |
| `ent_amb_fish_tadpoles` | `ent_core_amb` | Fish | yes |
| `ent_amb_fish_tropical` | `ent_core_amb` | Fish, tropical | yes |
| `ent_amb_fountain_deck_jet` | `ent_core_amb` | Fountain, deck, jet | yes |
| `ent_amb_fountain_floating_sphere` | `ent_core_amb` | Fountain, floating, sphere | yes |
| `ent_amb_fountain_jet` | `ent_core_amb` | Fountain, jet | yes |
| `ent_amb_fountain_jet_low` | `ent_core_amb` | Fountain, jet, low | yes |
| `ent_amb_fountain_jet_splash_pad` | `ent_core_amb` | Fountain, jet, splash | yes |
| `ent_amb_fountain_jet_thin` | `ent_core_amb` | Fountain, jet, thin | yes |
| `ent_amb_fountain_jumping` | `ent_core_amb` | Jumping fountain | yes |
| `ent_amb_fountain_jumping_initial` | `ent_core_amb` | Jumping fountain |  |
| `ent_amb_fountain_overflow` | `ent_core_amb` | Fountain | yes |
| `ent_amb_fountain_overflow_splash` | `ent_core_amb` | Fountain, splash |  |
| `ent_amb_fountain_ring` | `ent_core_amb` | Fountain, ring | yes |
| `ent_amb_fountain_shower` | `ent_core_amb` | Fountain, shower | yes |
| `ent_amb_fountain_shower_rock` | `ent_core_amb` | Fountain, shower, rock | yes |
| `ent_amb_fountain_splash` | `ent_core_amb` | Fountain, splash | yes |
| `ent_amb_fountain_spout` | `ent_core_amb` | Fountain, spout | yes |
| `ent_amb_fountain_sprinkler_field_rotating_lrg` | `ent_core_amb` | Fountain, sprinkler, large | yes |
| `ent_amb_fountain_sprinkler_lawn` | `ent_core_amb` | Fountain, sprinkler, lawn | yes |
| `ent_amb_fountain_sprinkler_lawn_360` | `ent_core_amb` | Fountain, sprinkler, lawn | yes |
| `ent_amb_fountain_sprinkler_lawn_arching` | `ent_core_amb` | Fountain, sprinkler, lawn | yes |
| `ent_amb_fountain_sprinkler_lawn_impact` | `ent_core_amb` | Fountain, sprinkler, lawn, impact | yes |
| `ent_amb_fountain_sprinkler_medium` | `ent_core_amb` | Fountain, sprinkler, medium | yes |
| `ent_amb_fountain_sprinkler_pond` | `ent_core_amb` | Fountain, sprinkler | yes |
| `ent_amb_fountain_sprinkler_pond_radial` | `ent_core_amb` | Fountain, sprinkler, in a circle | yes |
| `ent_amb_fountain_sprinkler_pond_splash` | `ent_core_amb` | Fountain, sprinkler, splash | yes |
| `ent_amb_fountain_sprinkler_radial` | `ent_core_amb` | Fountain, sprinkler, in a circle | yes |
| `ent_amb_fountain_sprinkler_rotor` | `ent_core_amb` | Fountain, sprinkler, rotor | yes |
| `ent_amb_haystack_debris` | `ent_core_amb` | Debris | yes |
| `ent_amb_haze_air_conditioner` | `ent_core_amb` | Haze, air conditioner | yes |
| `ent_amb_haze_air_conditioner_big` | `ent_core_amb` | Haze, air conditioner, big | yes |
| `ent_amb_haze_air_conditioner_wide` | `ent_core_amb` | Haze, air conditioner, wide | yes |
| `ent_amb_heathaze` | `ent_core_amb` | Heat haze | yes |
| `ent_amb_insects_bees` | `ent_core_amb` | Insects, bees | yes |
| `ent_amb_insects_bees_v2` | `ent_core_amb` | Insects, bees | yes |
| `ent_amb_insects_butterflies_v1` | `ent_core_amb` | Insects, butterflies | yes |
| `ent_amb_insects_butterflies_v2` | `ent_core_amb` | Insects, butterflies | yes |
| `ent_amb_insects_butterflies_v3` | `ent_core_amb` | Insects, butterflies | yes |
| `ent_amb_insects_butterflies_v4` | `ent_core_amb` | Insects, butterflies | yes |
| `ent_amb_insects_cockroaches` | `ent_core_amb` | Insects | yes |
| `ent_amb_insects_dragonflies` | `ent_core_amb` | Insects | yes |
| `ent_amb_insects_fireflies` | `ent_core_amb` | Insects | yes |
| `ent_amb_insects_flies` | `ent_core_amb` | Insects, flies | yes |
| `ent_amb_insects_gnats` | `ent_core_amb` | Insects | yes |
| `ent_amb_insects_grasshoppers` | `ent_core_amb` | Insects | yes |
| `ent_amb_insects_maggots` | `ent_core_amb` | Insects | yes |
| `ent_amb_insects_moths` | `ent_core_amb` | Insects, moths | yes |
| `ent_amb_insects_moths_night` | `ent_core_amb` | Insects, moths | yes |
| `ent_amb_insects_water_strider` | `ent_core_amb` | Insects, water | yes |
| `ent_amb_insects_whirligigs` | `ent_core_amb` | Insects | yes |
| `ent_amb_int_smoke` | `ent_core_amb` | Smoke | yes |
| `ent_amb_int_smoke_lights` | `ent_core_amb` | Smoke, lights | yes |
| `ent_amb_lava_lamp` | `ent_core_amb` | Lava, lamp | yes |
| `ent_amb_liq_oil_drips` | `ent_core_amb` | Oil, drips | yes |
| `ent_amb_liq_wtr_bubbles` | `ent_core_amb` | Water, bubbles | yes |
| `ent_amb_liq_wtr_bubbles_cooler` | `ent_core_amb` | Water cooler, bubbles | yes |
| `ent_amb_liq_wtr_bubbles_toxic` | `ent_core_amb` | Water, bubbles, toxic | yes |
| `ent_amb_liq_wtr_canalgates_leak` | `ent_core_amb` | Water, leak | yes |
| `ent_amb_liq_wtr_dredge_pipe` | `ent_core_amb` | Water, pipe | yes |
| `ent_amb_liq_wtr_drips_air_conditioner` | `ent_core_amb` | Water, drips, air conditioner | yes |
| `ent_amb_liq_wtr_drips_cave` | `ent_core_amb` | Water, drips, cave | yes |
| `ent_amb_liq_wtr_drips_faucet` | `ent_core_amb` | Water, drips, faucet | yes |
| `ent_amb_liq_wtr_drips_gutter` | `ent_core_amb` | Water, drips, gutter | yes |
| `ent_amb_liq_wtr_drips_interior` | `ent_core_amb` | Water, drips, interior | yes |
| `ent_amb_liq_wtr_drips_mesh` | `ent_core_amb` | Water, drips, mesh | yes |
| `ent_amb_liq_wtr_drips_mesh_alt` | `ent_core_amb` | Water, drips, mesh, variant | yes |
| `ent_amb_liq_wtr_drips_mesh_cloth` | `ent_core_amb` | Water, drips, mesh, cloth | yes |
| `ent_amb_liq_wtr_drips_pipe_hvy` | `ent_core_amb` | Water, drips, pipe, heavy | yes |
| `ent_amb_liq_wtr_drips_roof` | `ent_core_amb` | Water, drips, roof | yes |
| `ent_amb_liq_wtr_drips_roof_edge` | `ent_core_amb` | Water, drips, roof, edge | yes |
| `ent_amb_liq_wtr_drips_sewer` | `ent_core_amb` | Water, drips | yes |
| `ent_amb_liq_wtr_drips_slow` | `ent_core_amb` | Water, drips | yes |
| `ent_amb_liq_wtr_drips_veg_tree` | `ent_core_amb` | Water, drips, tree | yes |
| `ent_amb_liq_wtr_gutter` | `ent_core_amb` | Water, gutter | yes |
| `ent_amb_liq_wtr_gutter_overflow` | `ent_core_amb` | Water, gutter | yes |
| `ent_amb_liq_wtr_gutter_water` | `ent_core_amb` | Water, gutter | yes |
| `ent_amb_liq_wtr_leak` | `ent_core_amb` | Water, leak | yes |
| `ent_amb_liq_wtr_leak_faucet` | `ent_core_amb` | Water, leak, faucet | yes |
| `ent_amb_liq_wtr_leak_hose` | `ent_core_amb` | Water, leak, hose | yes |
| `ent_amb_liq_wtr_pipe_big` | `ent_core_amb` | Water, pipe, big | yes |
| `ent_amb_liq_wtr_pipe_big_splash` | `ent_core_amb` | Water, pipe, big splash | yes |
| `ent_amb_liq_wtr_pump_output` | `ent_core_amb` | Water, pump | yes |
| `ent_amb_liq_wtr_seawall_gutter` | `ent_core_amb` | Water, gutter | yes |
| `ent_amb_liq_wtr_sewer` | `ent_core_amb` | Water | yes |
| `ent_amb_liq_wtr_ship_wash_over` | `ent_core_amb` | Water, ship, washing | yes |
| `ent_amb_liq_wtr_splash_waterfall_base` | `ent_core_amb` | Water, splash, waterfall, base | yes |
| `ent_amb_liq_wtr_sprinkler_cooling_twr` | `ent_core_amb` | Water, sprinkler | yes |
| `ent_amb_liq_wtr_sprinkler_fire_on` | `ent_core_amb` | Water, sprinkler, fire | yes |
| `ent_amb_liq_wtr_sprinkler_hydroponic_ring` | `ent_core_amb` | Water, sprinkler, hydroponic, ring | yes |
| `ent_amb_liq_wtr_sprinkler_mill_pool` | `ent_core_amb` | Water, sprinkler, pool | yes |
| `ent_amb_liq_wtr_sprinkler_refinery` | `ent_core_amb` | Water, sprinkler, refinery | yes |
| `ent_amb_liq_wtr_sprinkler_refinery_fog` | `ent_core_amb` | Water, sprinkler, refinery, fog | yes |
| `ent_amb_liq_wtr_waterfall_col_lrg` | `ent_core_amb` | Water, waterfall, impact, large | yes |
| `ent_amb_liq_wtr_waterfall_col_med` | `ent_core_amb` | Water, waterfall, impact, medium | yes |
| `ent_amb_liq_wtr_waterfall_lrg` | `ent_core_amb` | Water, waterfall, large | yes |
| `ent_amb_liq_wtr_waterfall_med` | `ent_core_amb` | Water, waterfall, medium | yes |
| `ent_amb_liq_wtr_waterfall_sml` | `ent_core_amb` | Water, waterfall, small | yes |
| `ent_amb_liq_wtr_waterfall_stone` | `ent_core_amb` | Water, waterfall, stone | yes |
| `ent_amb_liquid_drips_water_air_conditioner_splash` | `ent_core_amb` | Drips, water, air conditioner, splash |  |
| `ent_amb_liquid_drips_water_faucet_splash` | `ent_core_amb` | Drips, water, faucet, splash |  |
| `ent_amb_mist_freezer` | `ent_core_amb` | Mist, freezer | yes |
| `ent_amb_ped_bird_poop` | `ent_core_amb` | Bird, droppings |  |
| `ent_amb_ped_fish_ripples` | `ent_core_amb` | Fish | yes |
| `ent_amb_pollen_int` | `ent_core_amb` | Pollen | yes |
| `ent_amb_pump_splash` | `ent_core_amb` | Pump, splash |  |
| `ent_amb_river_converge` | `ent_core_amb` | River | yes |
| `ent_amb_river_rock_front` | `ent_core_amb` | River, rock, front | yes |
| `ent_amb_river_rock_side` | `ent_core_amb` | River, rock, side | yes |
| `ent_amb_river_vertical` | `ent_core_amb` | River, upright | yes |
| `ent_amb_river_whitewater` | `ent_core_amb` | River | yes |
| `ent_amb_scrape_sparks_loop` | `ent_core_amb` | Scrape, sparks, continuous | yes |
| `ent_amb_secrelm_ghost_ship` | `ent_core_amb` | Ghost of the lighthouse, ghost, ship | yes |
| `ent_amb_shower_drops` | `ent_core_amb` | Shower, drops | yes |
| `ent_amb_smoke_bbq` | `ent_core_amb` | Smoke, barbecue | yes |
| `ent_amb_smoke_cig` | `ent_core_amb` | Smoke, cigarette | yes |
| `ent_amb_smoke_cigar` | `ent_core_amb` | Smoke, cigar | yes |
| `ent_amb_smoke_drug_beaker` | `ent_core_amb` | Smoke, drug, beaker | yes |
| `ent_amb_smoke_factory_generic` | `ent_core_amb` | Smoke, factory, plain | yes |
| `ent_amb_smoke_factory_stack_recycle` | `ent_core_amb` | Smoke, factory, chimney, recycling | yes |
| `ent_amb_smoke_factory_stack_thick_lrg` | `ent_core_amb` | Smoke, factory, chimney, thick, large | yes |
| `ent_amb_smoke_factory_stack_thick_med` | `ent_core_amb` | Smoke, factory, chimney, thick, medium | yes |
| `ent_amb_smoke_factory_stack_thick_sm` | `ent_core_amb` | Smoke, factory, chimney, thick | yes |
| `ent_amb_smoke_factory_stack_thin_lrg` | `ent_core_amb` | Smoke, factory, chimney, thin, large | yes |
| `ent_amb_smoke_factory_stack_thin_lrg_dual` | `ent_core_amb` | Smoke, factory, chimney, thin, large | yes |
| `ent_amb_smoke_factory_stack_thin_sm` | `ent_core_amb` | Smoke, factory, chimney, thin | yes |
| `ent_amb_smoke_incense` | `ent_core_amb` | Smoke, incense | yes |
| `ent_amb_smoke_pipe_base` | `ent_core_amb` | Smoke, pipe, base | yes |
| `ent_amb_smoke_pipe_round_sm` | `ent_core_amb` | Smoke, pipe, round | yes |
| `ent_amb_smoke_ship_exhaust_lrg` | `ent_core_amb` | Smoke, ship, exhaust, large | yes |
| `ent_amb_smoke_ship_exhaust_med` | `ent_core_amb` | Smoke, ship, exhaust, medium | yes |
| `ent_amb_smoke_ship_exhaust_sm` | `ent_core_amb` | Smoke, ship, exhaust | yes |
| `ent_amb_smoke_slash_pile` | `ent_core_amb` | Smoke, pile of cut branches | yes |
| `ent_amb_smoke_smoulder_hay` | `ent_core_amb` | Smoke, smouldering, hay | yes |
| `ent_amb_smoke_stack_crematorium` | `ent_core_amb` | Smoke, chimney | yes |
| `ent_amb_snowmachine` | `ent_core_amb` | Snow machine | yes |
| `ent_amb_soil_uprooted` | `ent_core_amb` | Soil, uprooted plant | yes |
| `ent_amb_steam_coffee` | `ent_core_amb` | Steam, coffee | yes |
| `ent_amb_steam_coffee_maker` | `ent_core_amb` | Steam, coffee |  |
| `ent_amb_steam_jet` | `ent_core_amb` | Steam jet | yes |
| `ent_amb_steam_manhole` | `ent_core_amb` | Steam, manhole | yes |
| `ent_amb_steam_pipe` | `ent_core_amb` | Steam, pipe | yes |
| `ent_amb_steam_pot` | `ent_core_amb` | Steam, pot | yes |
| `ent_amb_steam_vent` | `ent_core_amb` | Steam, vent | yes |
| `ent_amb_steam_vent_covered` | `ent_core_amb` | Steam, vent, under a cover | yes |
| `ent_amb_steam_vent_round` | `ent_core_amb` | Steam, vent, round | yes |
| `ent_amb_steam_vent_round_lrg` | `ent_core_amb` | Steam, vent, round, large | yes |
| `ent_amb_stove_gas_flame` | `ent_core_amb` | Stove, gas, flame | yes |
| `ent_amb_temp` | `ent_core_amb` | Empty effect | yes |
| `ent_amb_veg_duckweed_ped` | `ent_core_amb` | Plants | yes |
| `ent_amb_veg_falling_apple` | `ent_core_amb` | Plants, falling, apple | yes |
| `ent_amb_veg_falling_leaves_birch` | `ent_core_amb` | Plants, falling, leaves, birch | yes |
| `ent_amb_veg_falling_leaves_birch_l` | `ent_core_amb` | Plants, falling, leaves, birch | yes |
| `ent_amb_veg_falling_leaves_birch_s` | `ent_core_amb` | Plants, falling, leaves, birch | yes |
| `ent_amb_veg_falling_leaves_butternut` | `ent_core_amb` | Plants, falling, leaves, butternut tree | yes |
| `ent_amb_veg_falling_leaves_ficus` | `ent_core_amb` | Plants, falling, leaves, fig tree | yes |
| `ent_amb_veg_falling_leaves_ficus_l` | `ent_core_amb` | Plants, falling, leaves, fig tree | yes |
| `ent_amb_veg_falling_leaves_ficus_s` | `ent_core_amb` | Plants, falling, leaves, fig tree | yes |
| `ent_amb_veg_falling_leaves_flower_petals` | `ent_core_amb` | Plants, falling, leaves, flower | yes |
| `ent_amb_veg_falling_leaves_mangrove` | `ent_core_amb` | Plants, falling, leaves, mangrove | yes |
| `ent_amb_veg_falling_leaves_maple` | `ent_core_amb` | Plants, falling, leaves, maple | yes |
| `ent_amb_veg_falling_leaves_maple_l` | `ent_core_amb` | Plants, falling, leaves, maple | yes |
| `ent_amb_veg_falling_leaves_maple_s` | `ent_core_amb` | Plants, falling, leaves, maple | yes |
| `ent_amb_veg_falling_leaves_mesquite` | `ent_core_amb` | Plants, falling, leaves | yes |
| `ent_amb_veg_falling_leaves_moss` | `ent_core_amb` | Plants, falling, leaves, moss | yes |
| `ent_amb_veg_falling_leaves_oak` | `ent_core_amb` | Plants, falling, leaves, oak | yes |
| `ent_amb_veg_falling_leaves_oak_l` | `ent_core_amb` | Plants, falling, leaves, oak | yes |
| `ent_amb_veg_falling_leaves_oak_s` | `ent_core_amb` | Plants, falling, leaves, oak | yes |
| `ent_amb_veg_falling_leaves_palm` | `ent_core_amb` | Plants, falling, leaves, palm | yes |
| `ent_amb_veg_falling_leaves_palm_thin` | `ent_core_amb` | Plants, falling, leaves, palm, thin | yes |
| `ent_amb_veg_falling_leaves_pine` | `ent_core_amb` | Plants, falling, leaves, pine | yes |
| `ent_amb_veg_falling_lemon` | `ent_core_amb` | Plants, falling, lemon | yes |
| `ent_amb_veg_falling_lychee` | `ent_core_amb` | Plants, falling | yes |
| `ent_amb_veg_falling_mango` | `ent_core_amb` | Plants, falling, mango | yes |
| `ent_amb_veg_falling_orange` | `ent_core_amb` | Plants, falling, orange | yes |
| `ent_amb_water_bubble` | `ent_core_amb` | Water, bubble | yes |
| `ent_amb_water_jacuzzi` | `ent_core_amb` | Water, hot tub | yes |
| `ent_amb_wetness_volume` | `ent_core_amb` | Damp | yes |
| `ent_amb_wind_cloth_threads` | `ent_core_amb` | Wind, cloth | yes |
| `ent_amb_wind_dust_lrg` | `ent_core_amb` | Wind, dust, large | yes |
| `ent_amb_wind_dust_sm` | `ent_core_amb` | Wind, dust | yes |
| `ent_amb_wind_feathers` | `ent_core_amb` | Wind, feathers | yes |
| `ent_amb_wind_flower` | `ent_core_amb` | Wind, flower | yes |
| `ent_amb_wind_grass` | `ent_core_amb` | Wind, grass | yes |
| `ent_amb_wind_hay` | `ent_core_amb` | Wind, hay | yes |
| `ent_amb_wind_hedge` | `ent_core_amb` | Wind, hedge | yes |
| `ent_amb_wind_leave_bits` | `ent_core_amb` | Wind | yes |
| `ent_amb_wind_leaves` | `ent_core_amb` | Wind, leaves | yes |
| `ent_amb_wind_leaves_dry` | `ent_core_amb` | Wind, leaves, dry | yes |
| `ent_amb_wind_leaves_grd_dry` | `ent_core_amb` | Wind, leaves, on the ground, dry | yes |
| `ent_amb_wind_leaves_small` | `ent_core_amb` | Wind, leaves, small | yes |
| `ent_amb_wind_leaves_tropical` | `ent_core_amb` | Wind, leaves, tropical | yes |
| `ent_amb_wind_litter` | `ent_core_amb` | Wind, litter |  |
| `ent_amb_wind_pollen` | `ent_core_amb` | Wind, pollen | yes |
| `ent_amb_wind_sugarcane_sm` | `ent_core_amb` | Wind | yes |
| `ent_col_falling_dust_mesh` | `ent_core_amb` | Impact, falling, dust, mesh |  |
| `ent_dst_dust_gen` | `ent_core_amb` | Breaking, dust |  |
| `ent_dst_electric_spark` | `ent_core_amb` | Breaking, electric spark |  |
| `ent_dst_veh_boat_electronics` | `ent_core_amb` | Breaking, boat |  |
| `glass_breakable_tempered` | `ent_core_amb` | Glass, breakable, toughened |  |
| `glass_breakable_tempered_veh` | `ent_core_amb` | Glass, breakable, toughened |  |
| `glass_breakable_veh` | `ent_core_amb` | Glass, breakable |  |
| `sp_ent_amb_cave_debris` | `ent_core_amb` | Cave, debris | yes |
| `sp_ent_amb_dust_falling` | `ent_core_amb` | Dust, falling |  |
| `sp_ent_amb_electric_insect_zap` | `ent_core_amb` | Electric, insect |  |
| `sp_ent_amb_fire_data_volumes` | `ent_core_amb` | Fire | yes |
| `sp_ent_amb_fountain_jet_splash` | `ent_core_amb` | Fountain, jet, splash |  |
| `sp_ent_amb_fountain_jet_thin` | `ent_core_amb` | Fountain, jet, thin |  |
| `sp_ent_amb_fountain_ring_splash` | `ent_core_amb` | Fountain, ring, splash |  |
| `sp_ent_amb_fountain_splash` | `ent_core_amb` | Fountain, splash |  |
| `sp_ent_amb_insects_water_strider` | `ent_core_amb` | Insects, water | yes |
| `sp_ent_amb_liq_wtr_dredge_pipe` | `ent_core_amb` | Water, pipe |  |
| `sp_ent_amb_liq_wtr_sprinkler_cooling_twr` | `ent_core_amb` | Water, sprinkler |  |
| `sp_ent_amb_liquid_water_bubbles` | `ent_core_amb` | Water, bubbles |  |
| `sp_ent_amb_water_jacuzzi` | `ent_core_amb` | Water, hot tub |  |
| `sp_ent_electric_spark` | `ent_core_amb` | Electric spark |  |
| `sp_ent_electric_spark_crackle` | `ent_core_amb` | Electric spark, crackling |  |
| `sp_ent_electric_spark_trail` | `ent_core_amb` | Electric spark, trail | yes |
| `sp_ent_electric_spark_trail_wide` | `ent_core_amb` | Electric spark, trail, wide |  |
| `sp_exp_spark_trails_ev` | `ent_core_amb` | Explosion, spark, trails |  |
| `sp_insects_wings` | `ent_core_amb` | Insects |  |
| `sp_interaction_ground_dirt_dust_big` | `ent_core_amb` | Ground underfoot, dirt, dust, big |  |
| `sp_interaction_ground_gravel_dust_big` | `ent_core_amb` | Ground underfoot, gravel, dust, big |  |
| `sp_interaction_steam_small` | `ent_core_amb` | Steam, small |  |
| `sp_jumping_water_splash` | `ent_core_amb` | Water, splash |  |
| `sp_liq_wtr_drips_roof_edge` | `ent_core_amb` | Water, drips, roof, edge |  |
| `sp_liq_wtr_gutter` | `ent_core_amb` | Water, gutter |  |
| `sp_liq_wtr_gutter_water` | `ent_core_amb` | Water, gutter |  |
| `sp_liq_wtr_sewer` | `ent_core_amb` | Water |  |
| `sp_water_splashes_small` | `ent_core_amb` | Water, splashes, small |  |
| `sp_water_streaks_splash_small` | `ent_core_amb` | Water, streaks, splash, small |  |
| `sp_waterfall_med_col_splash` | `ent_core_amb` | Waterfall, medium, impact, splash |  |

## Vehicles

| Name | File | What it is | Loops |
|---|---|---|---|
| `sp_veh_damage_boat_console_exp` | `veh_core` | Damage, boat, console, explosion |  |
| `sp_veh_damage_console_electric_spark` | `veh_core` | Damage, console, electric spark |  |
| `sp_veh_engine_fire_grd` | `veh_core` | Engine, fire, on the ground |  |
| `sp_veh_light_smash_spark` | `veh_core` | Vehicle light breaking, spark |  |
| `sp_veh_plane_prop_exp` | `veh_core` | Plane, explosion |  |
| `sp_veh_rotor_break_sparks` | `veh_core` | Rotor breaking, sparks |  |
| `sp_veh_sub_leak` | `veh_core` | Submarine, leak |  |
| `sp_veh_wreck_fire_grd` | `veh_core` | Wreck, fire, on the ground |  |
| `veh_air_disturb` | `veh_core` | Vehicle, disturbed air | yes |
| `veh_air_downwash` | `veh_core` | Vehicle, rotor wind | yes |
| `veh_air_downwash_ash` | `veh_core` | Rotor wind, ash | yes |
| `veh_air_downwash_dirt` | `veh_core` | Rotor wind, dirt | yes |
| `veh_air_downwash_dirtwet` | `veh_core` | Vehicle, rotor wind | yes |
| `veh_air_downwash_foliage` | `veh_core` | Rotor wind, foliage | yes |
| `veh_air_downwash_grass` | `veh_core` | Rotor wind, grass | yes |
| `veh_air_downwash_grass_dry` | `veh_core` | Rotor wind, grass, dry | yes |
| `veh_air_downwash_mud_soft` | `veh_core` | Rotor wind, mud, soft | yes |
| `veh_air_downwash_sand` | `veh_core` | Rotor wind, sand | yes |
| `veh_air_downwash_sandwet` | `veh_core` | Vehicle, rotor wind | yes |
| `veh_air_downwash_water` | `veh_core` | Rotor wind, water | yes |
| `veh_air_downwash_wet` | `veh_core` | Rotor wind, wet | yes |
| `veh_attachment_splash_in` | `veh_core` | Vehicle, splash, going into the water |  |
| `veh_attachment_splash_out` | `veh_core` | Vehicle, splash, coming out of the water |  |
| `veh_attachment_splash_wade` | `veh_core` | Splash, wading | yes |
| `veh_boat_bow` | `veh_core` | Boat, bow wave | yes |
| `veh_boat_bow_airboat` | `veh_core` | Boat, bow wave, airboat | yes |
| `veh_boat_bow_catamaran` | `veh_core` | Boat, bow wave | yes |
| `veh_boat_bow_flat` | `veh_core` | Boat, bow wave, flat | yes |
| `veh_boat_bow_flatdeck` | `veh_core` | Boat, bow wave, flat deck | yes |
| `veh_boat_bow_generic_flat` | `veh_core` | Boat, bow wave, plain, flat | yes |
| `veh_boat_bow_generic_lrg` | `veh_core` | Boat, bow wave, plain, large | yes |
| `veh_boat_bow_generic_med` | `veh_core` | Boat, bow wave, plain, medium | yes |
| `veh_boat_bow_generic_sm` | `veh_core` | Boat, bow wave, plain | yes |
| `veh_boat_bow_highspeed` | `veh_core` | Boat, bow wave, full speed | yes |
| `veh_boat_bow_infltowring` | `veh_core` | Boat, bow wave | yes |
| `veh_boat_bow_jetski` | `veh_core` | Boat, bow wave, jet ski | yes |
| `veh_boat_bow_kayak` | `veh_core` | Kayak, bow wave | yes |
| `veh_boat_bow_mounted` | `veh_core` | Boat, bow wave | yes |
| `veh_boat_bow_plane_prop_water` | `veh_core` | Boat, bow wave, plane, water | yes |
| `veh_boat_bow_reverse` | `veh_core` | Boat, bow wave | yes |
| `veh_boat_bow_sharp` | `veh_core` | Boat, bow wave | yes |
| `veh_boat_entry` | `veh_core` | Boat |  |
| `veh_boat_entry_jetski` | `veh_core` | Boat, jet ski |  |
| `veh_boat_entry_med` | `veh_core` | Boat, medium |  |
| `veh_boat_exit_generic` | `veh_core` | Boat, exit, plain |  |
| `veh_boat_exit_jetski` | `veh_core` | Boat, exit, jet ski |  |
| `veh_boat_lodbow_airboat` | `veh_core` | Boat, bow wave, seen from afar, airboat | yes |
| `veh_boat_lodbow_catamaran` | `veh_core` | Boat, bow wave, seen from afar | yes |
| `veh_boat_lodbow_generic_lrg` | `veh_core` | Boat, bow wave, seen from afar, plain, large | yes |
| `veh_boat_lodbow_generic_med` | `veh_core` | Boat, bow wave, seen from afar, plain, medium | yes |
| `veh_boat_lodbow_jetski` | `veh_core` | Boat, bow wave, seen from afar, jet ski | yes |
| `veh_boat_lodwake_catamaran` | `veh_core` | Boat, wake, seen from afar | yes |
| `veh_boat_lodwake_generic_jetski` | `veh_core` | Boat, wake, seen from afar, plain, jet ski | yes |
| `veh_boat_lodwake_generic_lrg` | `veh_core` | Boat, wake, seen from afar, plain, large | yes |
| `veh_boat_lodwake_generic_med` | `veh_core` | Boat, wake, seen from afar, plain, medium | yes |
| `veh_boat_prop_highspeed` | `veh_core` | Boat, propeller at full speed | yes |
| `veh_boat_prop_jetski` | `veh_core` | Boat, jet ski | yes |
| `veh_boat_prop_lrg` | `veh_core` | Boat, large | yes |
| `veh_boat_prop_med` | `veh_core` | Boat, medium | yes |
| `veh_boat_prop_sm` | `veh_core` | Boat | yes |
| `veh_boat_spout_jetski` | `veh_core` | Boat, spout, jet ski | yes |
| `veh_boat_wash` | `veh_core` | Boat, washing | yes |
| `veh_boat_wash_airboat` | `veh_core` | Boat, washing, airboat | yes |
| `veh_boat_wash_generic_lrg` | `veh_core` | Boat, washing, plain, large | yes |
| `veh_boat_wash_generic_med` | `veh_core` | Boat, washing, plain, medium | yes |
| `veh_boat_wash_generic_sm` | `veh_core` | Boat, washing, plain | yes |
| `veh_boat_wash_highspeed` | `veh_core` | Boat, washing, full speed | yes |
| `veh_boat_wash_jetski` | `veh_core` | Boat, washing, jet ski | yes |
| `veh_boat_wash_kayak` | `veh_core` | Kayak, washing | yes |
| `veh_damage_boat_bow_fire` | `veh_core` | Damage, boat, bow wave, fire |  |
| `veh_damage_boat_console_exp` | `veh_core` | Damage, boat, console, explosion |  |
| `veh_damage_boat_console_fire` | `veh_core` | Damage, boat, console, fire | yes |
| `veh_damage_boat_console_smoke` | `veh_core` | Damage, boat, console, smoke | yes |
| `veh_damage_boat_fueltank_exp` | `veh_core` | Damage, boat, fuel tank, explosion |  |
| `veh_damage_boat_fueltank_fire` | `veh_core` | Damage, boat, fuel tank, fire |  |
| `veh_damage_boat_fueltank_smoke` | `veh_core` | Damage, boat, fuel tank, smoke | yes |
| `veh_damage_boat_hull` | `veh_core` | Damage, boat, hull | yes |
| `veh_damage_boat_hull_fire` | `veh_core` | Damage, boat, hull, fire | yes |
| `veh_damage_boat_hull_smoke` | `veh_core` | Damage, boat, hull, smoke | yes |
| `veh_damage_console_electric_sparks` | `veh_core` | Damage, console, electric sparks | yes |
| `veh_damage_heli_console` | `veh_core` | Damage, helicopter, console | yes |
| `veh_damage_heli_console_exp` | `veh_core` | Damage, helicopter, console, explosion |  |
| `veh_damage_heli_fueltank` | `veh_core` | Damage, helicopter, fuel tank | yes |
| `veh_damage_heli_fueltank_exp` | `veh_core` | Damage, helicopter, fuel tank, explosion |  |
| `veh_damage_yacht_fueltank_fire` | `veh_core` | Damage, yacht, fuel tank, fire | yes |
| `veh_debris_trail` | `veh_core` | Debris, trail |  |
| `veh_engine_damage_exp` | `veh_core` | Engine, damage, explosion |  |
| `veh_engine_damage_exp_bottom` | `veh_core` | Engine, damage, explosion |  |
| `veh_engine_damage_plane_exp` | `veh_core` | Engine, damage, plane, explosion |  |
| `veh_engine_fire_bonnet` | `veh_core` | Engine, fire, bonnet | yes |
| `veh_engine_fire_bonnet_truck` | `veh_core` | Engine, fire, bonnet, truck | yes |
| `veh_engine_fire_falling_embers` | `veh_core` | Engine, fire, falling, embers | yes |
| `veh_engine_fire_jetski` | `veh_core` | Engine, fire, jet ski | yes |
| `veh_engine_fire_jetski_plume` | `veh_core` | Engine, fire, jet ski, plume | yes |
| `veh_engine_fire_plane` | `veh_core` | Engine, fire, plane | yes |
| `veh_engine_fire_plane_prop` | `veh_core` | Engine, fire, plane | yes |
| `veh_engine_fire_wrecked` | `veh_core` | Engine, fire, wrecked | yes |
| `veh_engine_fire_wrecked_int` | `veh_core` | Engine, fire, wrecked | yes |
| `veh_engine_fire_wrecked_plume` | `veh_core` | Engine, fire, wrecked, plume | yes |
| `veh_engine_fire_wrecked_plume_truck` | `veh_core` | Engine, fire, wrecked, plume, truck | yes |
| `veh_engine_fire_wrecked_truck` | `veh_core` | Engine, fire, wrecked, truck | yes |
| `veh_engine_fire_wrecked_window` | `veh_core` | Engine, fire, wrecked, window | yes |
| `veh_engine_leak_fluid_brake` | `veh_core` | Engine, leak | yes |
| `veh_engine_leak_fluid_steering` | `veh_core` | Engine, leak | yes |
| `veh_engine_leak_fluid_transmission` | `veh_core` | Engine, leak | yes |
| `veh_engine_leak_oil` | `veh_core` | Engine, leak, oil | yes |
| `veh_engine_leak_oil_water` | `veh_core` | Engine, leak, oil, water |  |
| `veh_engine_leak_rad` | `veh_core` | Engine, leak, radiator | yes |
| `veh_engine_overturned` | `veh_core` | Vehicle, engine | yes |
| `veh_engine_smoke_ev` | `veh_core` | Engine, smoke | yes |
| `veh_engine_smoke_grille` | `veh_core` | Engine, smoke, grille | yes |
| `veh_engine_smoke_heli` | `veh_core` | Engine, smoke, helicopter | yes |
| `veh_engine_smoke_heli_grille` | `veh_core` | Engine, smoke, helicopter, grille | yes |
| `veh_engine_smoke_jetski` | `veh_core` | Engine, smoke, jet ski | yes |
| `veh_engine_smoke_motorbike` | `veh_core` | Engine, smoke, motorbike | yes |
| `veh_engine_smoke_motorboat` | `veh_core` | Engine, smoke, motorboat | yes |
| `veh_engine_smoke_nopanel` | `veh_core` | Engine, smoke | yes |
| `veh_engine_smoke_open_to_shut` | `veh_core` | Engine, smoke, bonnet closing |  |
| `veh_engine_smoke_panelopen` | `veh_core` | Engine, smoke | yes |
| `veh_engine_smoke_panelshut` | `veh_core` | Engine, smoke, bonnet closed | yes |
| `veh_engine_smoke_panelshut_front` | `veh_core` | Engine, smoke, bonnet closed, front | yes |
| `veh_engine_smoke_panelshut_van` | `veh_core` | Engine, smoke, bonnet closed, van | yes |
| `veh_engine_smoke_plane` | `veh_core` | Engine, smoke, plane | yes |
| `veh_engine_smoke_plane_jet` | `veh_core` | Engine, smoke, plane, jet | yes |
| `veh_engine_smoke_plane_jet_fighter` | `veh_core` | Engine, smoke, plane, jet | yes |
| `veh_engine_smoke_plane_prop` | `veh_core` | Engine, smoke, plane | yes |
| `veh_engine_smoke_rad_dir` | `veh_core` | Engine, smoke, radiator | yes |
| `veh_engine_smoke_rad_pop` | `veh_core` | Engine, smoke, radiator, pop |  |
| `veh_engine_smoke_rear` | `veh_core` | Engine, smoke, rear | yes |
| `veh_engine_smoke_shut_to_open` | `veh_core` | Engine, smoke, bonnet opening |  |
| `veh_engine_smoke_speedboat` | `veh_core` | Engine, smoke, speedboat | yes |
| `veh_engine_smoke_tracked_grille` | `veh_core` | Engine, smoke, grille | yes |
| `veh_engine_smoke_truck_grille` | `veh_core` | Engine, smoke, truck, grille | yes |
| `veh_engine_smoke_under_arch` | `veh_core` | Engine, smoke, under the arch | yes |
| `veh_engine_smoke_under_platform` | `veh_core` | Engine, smoke, under the platform | yes |
| `veh_engine_sparks_battery` | `veh_core` | Engine, sparks, battery | yes |
| `veh_engine_sparks_battery_ev` | `veh_core` | Engine, sparks, battery | yes |
| `veh_engine_sparks_battery_ev_var` | `veh_core` | Engine, sparks, battery, variant |  |
| `veh_engine_sparks_battery_scooter` | `veh_core` | Engine, sparks, battery, scooter | yes |
| `veh_exhaust` | `veh_core` | Vehicle, exhaust | yes |
| `veh_exhaust_backfire` | `veh_core` | Exhaust, backfire |  |
| `veh_exhaust_backfire_tint` | `veh_core` | Exhaust, backfire |  |
| `veh_exhaust_coal_roll` | `veh_core` | Exhaust, black smoke | yes |
| `veh_exhaust_ignition_biplane` | `veh_core` | Exhaust, catching fire | yes |
| `veh_exhaust_ignition_car` | `veh_core` | Exhaust, catching fire, car | yes |
| `veh_exhaust_ignition_coal_roll` | `veh_core` | Exhaust, black smoke | yes |
| `veh_exhaust_ignition_plane_prop` | `veh_core` | Exhaust, catching fire, plane | yes |
| `veh_exhaust_industrial_stack` | `veh_core` | Exhaust, industrial, chimney | yes |
| `veh_exhaust_misfire` | `veh_core` | Vehicle, exhaust | yes |
| `veh_exhaust_nitrous` | `veh_core` | Vehicle, exhaust | yes |
| `veh_exhaust_quickshift` | `veh_core` | Vehicle, exhaust |  |
| `veh_exhaust_sports` | `veh_core` | Exhaust, sports | yes |
| `veh_exhaust_stall` | `veh_core` | Exhaust, engine stalling |  |
| `veh_exhaust_startup_biplane` | `veh_core` | Vehicle, exhaust |  |
| `veh_exhaust_startup_car` | `veh_core` | Exhaust, car |  |
| `veh_exhaust_startup_plane_prop` | `veh_core` | Exhaust, plane |  |
| `veh_exhaust_truck_monster` | `veh_core` | Exhaust, truck, monster | yes |
| `veh_exhaust_truck_stack` | `veh_core` | Exhaust, truck, chimney | yes |
| `veh_fire_petrol` | `veh_core` | Fire, petrol | yes |
| `veh_fire_petrol_motorbike` | `veh_core` | Fire, petrol, motorbike | yes |
| `veh_fire_wheel` | `veh_core` | Fire, wheel | yes |
| `veh_fire_wheel_motorbike` | `veh_core` | Fire, wheel, motorbike | yes |
| `veh_grd_disturb_airboat` | `veh_core` | On the ground, disturbed air, airboat | yes |
| `veh_grd_disturb_dust` | `veh_core` | On the ground, disturbed air, dust | yes |
| `veh_grd_disturb_dust_airboat` | `veh_core` | On the ground, disturbed air, dust, airboat | yes |
| `veh_grd_disturb_dust_plane` | `veh_core` | On the ground, disturbed air, dust, plane | yes |
| `veh_grd_disturb_dust_plane_dual` | `veh_core` | On the ground, disturbed air, dust, plane, double | yes |
| `veh_grd_disturb_dust_plane_jet` | `veh_core` | On the ground, disturbed air, dust, plane, jet | yes |
| `veh_grd_disturb_foliage_airboat` | `veh_core` | On the ground, disturbed air, foliage, airboat | yes |
| `veh_grd_disturb_foliage_plane` | `veh_core` | On the ground, disturbed air, foliage, plane | yes |
| `veh_grd_disturb_foliage_plane_dual` | `veh_core` | On the ground, disturbed air, foliage, plane, double | yes |
| `veh_grd_disturb_foliage_plane_jet` | `veh_core` | On the ground, disturbed air, foliage, plane, jet | yes |
| `veh_grd_disturb_grass_airboat` | `veh_core` | On the ground, disturbed air, grass, airboat | yes |
| `veh_grd_disturb_grass_plane` | `veh_core` | On the ground, disturbed air, grass, plane | yes |
| `veh_grd_disturb_grass_plane_dual` | `veh_core` | On the ground, disturbed air, grass, plane, double | yes |
| `veh_grd_disturb_grass_plane_jet` | `veh_core` | On the ground, disturbed air, grass, plane, jet | yes |
| `veh_grd_disturb_mud_soft_airboat` | `veh_core` | On the ground, disturbed air, mud, soft, airboat | yes |
| `veh_grd_disturb_mud_soft_plane` | `veh_core` | On the ground, disturbed air, mud, soft, plane | yes |
| `veh_grd_disturb_mud_soft_plane_dual` | `veh_core` | On the ground, disturbed air, mud, soft, plane | yes |
| `veh_grd_disturb_mud_soft_plane_jet` | `veh_core` | On the ground, disturbed air, mud, soft, plane | yes |
| `veh_grd_disturb_plane` | `veh_core` | On the ground, disturbed air, plane | yes |
| `veh_grd_disturb_plane_dual` | `veh_core` | On the ground, disturbed air, plane, double | yes |
| `veh_grd_disturb_plane_jet` | `veh_core` | On the ground, disturbed air, plane, jet | yes |
| `veh_grd_disturb_plane_jet_passenger` | `veh_core` | On the ground, disturbed air, plane, jet | yes |
| `veh_grd_disturb_sand_plane` | `veh_core` | On the ground, disturbed air, sand, plane | yes |
| `veh_grd_disturb_sand_plane_dual` | `veh_core` | On the ground, disturbed air, sand, plane, double | yes |
| `veh_grd_disturb_sand_plane_jet` | `veh_core` | On the ground, disturbed air, sand, plane, jet | yes |
| `veh_grd_disturb_water_airboat` | `veh_core` | On the ground, disturbed air, water, airboat | yes |
| `veh_grd_disturb_water_plane_jet` | `veh_core` | On the ground, disturbed air, water, plane, jet | yes |
| `veh_grd_disturb_water_plane_prop` | `veh_core` | On the ground, disturbed air, water, plane | yes |
| `veh_heli_exhaust` | `veh_core` | Helicopter, exhaust | yes |
| `veh_leak_petrol` | `veh_core` | Leak, petrol | yes |
| `veh_light_red_trail` | `veh_core` | Tail light, red trail | yes |
| `veh_light_smash_amber` | `veh_core` | Vehicle light breaking, orange |  |
| `veh_light_smash_clear` | `veh_core` | Vehicle light breaking, clear glass |  |
| `veh_light_smash_red` | `veh_core` | Vehicle light breaking, red |  |
| `veh_light_trail` | `veh_core` | Vehicle light, trail | yes |
| `veh_oar_splash_in` | `veh_core` | Oar, splash, going into the water |  |
| `veh_oar_splash_out` | `veh_core` | Oar, splash, coming out of the water |  |
| `veh_oar_splash_wade` | `veh_core` | Oar, splash, wading | yes |
| `veh_plane_afterburner` | `veh_core` | Plane, afterburner | yes |
| `veh_plane_eject` | `veh_core` | Plane, ejected shell |  |
| `veh_plane_exhaust` | `veh_core` | Plane, exhaust | yes |
| `veh_plane_exhaust_jet` | `veh_core` | Plane, exhaust, jet | yes |
| `veh_plane_exhaust_jet_lrg` | `veh_core` | Plane, exhaust, jet, large | yes |
| `veh_plane_prop_exp` | `veh_core` | Plane, explosion |  |
| `veh_plane_prop_flames` | `veh_core` | Plane, flames | yes |
| `veh_plane_wing_vapor` | `veh_core` | Plane, wing | yes |
| `veh_plane_wingtip` | `veh_core` | Plane | yes |
| `veh_respray_smoke` | `veh_core` | Vehicle, smoke |  |
| `veh_rotor_break` | `veh_core` | Vehicle, rotor breaking |  |
| `veh_rotor_break_tail` | `veh_core` | Rotor breaking, tail |  |
| `veh_rotor_exp` | `veh_core` | Rotor, explosion |  |
| `veh_rotor_flames` | `veh_core` | Rotor, flames | yes |
| `veh_rotor_main_smoke` | `veh_core` | Rotor, smoke | yes |
| `veh_rotor_rear_smoke` | `veh_core` | Rotor, rear, smoke | yes |
| `veh_slipstream` | `veh_core` | Vehicle | yes |
| `veh_splash_backjet` | `veh_core` | Splash, jet thrown up |  |
| `veh_splash_drips` | `veh_core` | Splash, drips | yes |
| `veh_splash_in` | `veh_core` | Vehicle, splash, going into the water |  |
| `veh_splash_in_aircraft` | `veh_core` | Splash, going into the water, aircraft |  |
| `veh_splash_in_aircraft_jumbo` | `veh_core` | Splash, going into the water, aircraft |  |
| `veh_splash_in_aircraft_multi` | `veh_core` | Splash, going into the water, aircraft |  |
| `veh_splash_in_large` | `veh_core` | Splash, going into the water, large |  |
| `veh_splash_in_lod` | `veh_core` | Splash, going into the water, distant version |  |
| `veh_splash_in_lod_aircraft` | `veh_core` | Splash, going into the water, distant version, aircraft |  |
| `veh_splash_in_lod_forward` | `veh_core` | Splash, going into the water, distant version |  |
| `veh_splash_in_lod_mid` | `veh_core` | Splash, going into the water, distant version |  |
| `veh_splash_in_lod_small` | `veh_core` | Splash, going into the water, distant version, small |  |
| `veh_splash_in_lowspeed` | `veh_core` | Splash, going into the water, low speed |  |
| `veh_splash_out` | `veh_core` | Vehicle, splash, coming out of the water |  |
| `veh_splash_out_large` | `veh_core` | Splash, coming out of the water, large |  |
| `veh_splash_out_lod` | `veh_core` | Splash, coming out of the water, distant version |  |
| `veh_splash_out_lod_mid` | `veh_core` | Splash, coming out of the water, distant version |  |
| `veh_splash_out_lowspeed` | `veh_core` | Splash, coming out of the water, low speed |  |
| `veh_splash_trail` | `veh_core` | Vehicle, trail of splashes | yes |
| `veh_splash_trail_lod` | `veh_core` | Trail of splashes, distant version | yes |
| `veh_splash_wade` | `veh_core` | Splash, wading | yes |
| `veh_splash_wade_large` | `veh_core` | Splash, wading, large | yes |
| `veh_splash_wade_lod` | `veh_core` | Splash, wading, distant version | yes |
| `veh_splash_wade_lod_forward` | `veh_core` | Splash, wading, distant version | yes |
| `veh_splash_wade_lod_mid` | `veh_core` | Splash, wading, distant version | yes |
| `veh_splash_wade_lod_thin` | `veh_core` | Splash, wading, distant version, thin | yes |
| `veh_splash_wade_lowspeed` | `veh_core` | Splash, wading, low speed | yes |
| `veh_splash_wheel_mud_open` | `veh_core` | Splash from a wheel, mud, open wheel | yes |
| `veh_splash_wheel_mud_quad` | `veh_core` | Splash from a wheel, mud | yes |
| `veh_splash_wheel_water` | `veh_core` | Splash from a wheel, water | yes |
| `veh_splash_wheel_water_open` | `veh_core` | Splash from a wheel, water, open wheel | yes |
| `veh_splash_wheel_water_quad` | `veh_core` | Splash from a wheel, water | yes |
| `veh_stunt_crash_roll_burst` | `veh_core` | Crash, rolling over, burst |  |
| `veh_stunt_crash_roll_debris` | `veh_core` | Crash, rolling over, debris | yes |
| `veh_stunt_crash_roll_exp` | `veh_core` | Crash, rolling over, explosion |  |
| `veh_sub_crush` | `veh_core` | Vehicle, submarine |  |
| `veh_sub_dive` | `veh_core` | Vehicle, submarine diving | yes |
| `veh_sub_leak` | `veh_core` | Submarine, leak | yes |
| `veh_sub_prop` | `veh_core` | Vehicle, submarine | yes |
| `veh_trailer_petrol_spray` | `veh_core` | Trailer, petrol, spray | yes |
| `veh_train_sparks` | `veh_core` | Train, sparks | yes |
| `veh_wheel_burst` | `veh_core` | Wheel, burst |  |
| `veh_wheel_burst_bike` | `veh_core` | Wheel, burst, bike |  |
| `veh_wheel_disc_brake_sparks` | `veh_core` | Wheel, sparks | yes |
| `veh_wheel_puncture` | `veh_core` | Vehicle, wheel |  |
| `veh_wheel_shred` | `veh_core` | Vehicle, wheel | yes |
| `veh_wreck_fire` | `veh_core` | Wreck, fire | yes |
| `veh_wreck_fire_ev` | `veh_core` | Wreck, fire | yes |
| `veh_wreck_fire_heli` | `veh_core` | Wreck, fire, helicopter | yes |
| `veh_wreck_fire_heli_plume` | `veh_core` | Wreck, fire, helicopter, plume | yes |
| `veh_wreck_fire_heli_tail` | `veh_core` | Wreck, fire, helicopter, tail | yes |
| `veh_wreck_fire_heli_var` | `veh_core` | Wreck, fire, helicopter, variant | yes |
| `veh_wreck_fire_int` | `veh_core` | Wreck, fire | yes |
| `veh_wreck_fire_jetski` | `veh_core` | Wreck, fire, jet ski | yes |
| `veh_wreck_fire_motorbike` | `veh_core` | Wreck, fire, motorbike | yes |
| `veh_wreck_fire_motorboat` | `veh_core` | Wreck, fire, motorboat | yes |
| `veh_wreck_fire_motorboat_deck` | `veh_core` | Wreck, fire, motorboat, deck | yes |
| `veh_wreck_fire_motorboat_var` | `veh_core` | Wreck, fire, motorboat, variant | yes |
| `veh_wreck_fire_plane` | `veh_core` | Wreck, fire, plane | yes |
| `veh_wreck_fire_plane_lrg_plume` | `veh_core` | Wreck, fire, plane, large, plume | yes |
| `veh_wreck_fire_plane_med_plume` | `veh_core` | Wreck, fire, plane, medium, plume | yes |
| `veh_wreck_fire_plane_plume` | `veh_core` | Wreck, fire, plane, plume | yes |
| `veh_wreck_fire_plane_var` | `veh_core` | Wreck, fire, plane, variant | yes |
| `veh_wreck_fire_plume` | `veh_core` | Wreck, fire, plume | yes |
| `veh_wreck_fire_speedboat` | `veh_core` | Wreck, fire, speedboat | yes |
| `veh_wreck_fire_speedboat_deck` | `veh_core` | Wreck, fire, speedboat, deck | yes |
| `veh_wreck_fire_speedboat_var` | `veh_core` | Wreck, fire, speedboat, variant | yes |
| `veh_wreck_fire_tanker` | `veh_core` | Wreck, fire, tanker | yes |
| `veh_wreck_fire_tanker_var` | `veh_core` | Wreck, fire, tanker, variant | yes |
| `veh_wreck_fire_truck` | `veh_core` | Wreck, fire, truck | yes |
| `veh_wreck_fire_truck_plume` | `veh_core` | Wreck, fire, truck, plume | yes |
| `veh_wreck_fire_var` | `veh_core` | Wreck, fire, variant | yes |
| `veh_wreck_fire_yacht` | `veh_core` | Wreck, fire, yacht | yes |
| `veh_wreck_fire_yacht_deck` | `veh_core` | Wreck, fire, yacht, deck | yes |
| `veh_wreck_fire_yacht_var` | `veh_core` | Wreck, fire, yacht, variant | yes |
| `veh_wrecked_fire_smoulder` | `veh_core` | Wrecked, fire, smouldering |  |
| `veh_wrecked_fire_smoulder_plane` | `veh_core` | Wrecked, fire, smouldering, plane |  |
| `veh_wrecked_fire_smoulder_truck` | `veh_core` | Wrecked, fire, smouldering, truck |  |
| `rim_fric_hard` | `wheel_core` | Rim, friction, hard | yes |
| `rim_fric_hard_bike` | `wheel_core` | Rim, friction, hard, bike | yes |
| `rim_fric_hard_bike_dusty` | `wheel_core` | Rim, friction, hard, bike, dust | yes |
| `rim_fric_hard_dusty` | `wheel_core` | Rim, friction, hard, dust | yes |
| `rim_fric_hard_open_lrg` | `wheel_core` | Rim, friction, hard, open wheel, large | yes |
| `rim_fric_hard_open_lrg_dusty` | `wheel_core` | Rim, friction, hard, open wheel, large | yes |
| `wheel_burnout_hard` | `wheel_core` | Wheel, burnout, hard | yes |
| `wheel_burnout_hard_bike` | `wheel_core` | Wheel, burnout, hard, bike | yes |
| `wheel_burnout_hard_open` | `wheel_core` | Wheel, burnout, hard, open wheel | yes |
| `wheel_burnout_hard_open_lrg` | `wheel_core` | Wheel, burnout, hard, open wheel, large | yes |
| `wheel_disp_dirt_dry` | `wheel_core` | Thrown up by a wheel, dirt, dry | yes |
| `wheel_disp_dirt_dry_bike` | `wheel_core` | Thrown up by a wheel, dirt, dry, bike | yes |
| `wheel_disp_dirt_open_lrg` | `wheel_core` | Thrown up by a wheel, dirt, open wheel, large | yes |
| `wheel_disp_generic_hard_tracked` | `wheel_core` | Thrown up by a wheel, plain, hard | yes |
| `wheel_disp_generic_hard_wet` | `wheel_core` | Thrown up by a wheel, plain, hard, wet | yes |
| `wheel_disp_generic_hard_wet_bike` | `wheel_core` | Thrown up by a wheel, plain, hard, wet, bike | yes |
| `wheel_disp_generic_hard_wet_open` | `wheel_core` | Thrown up by a wheel, plain, hard, wet, open wheel | yes |
| `wheel_disp_grass_dry` | `wheel_core` | Thrown up by a wheel, grass, dry | yes |
| `wheel_disp_grass_dry_bike` | `wheel_core` | Thrown up by a wheel, grass, dry, bike | yes |
| `wheel_disp_grass_short` | `wheel_core` | Thrown up by a wheel, grass, short | yes |
| `wheel_disp_grass_wet` | `wheel_core` | Thrown up by a wheel, grass, wet | yes |
| `wheel_disp_grass_wet_bike` | `wheel_core` | Thrown up by a wheel, grass, wet, bike | yes |
| `wheel_disp_gravel_dry` | `wheel_core` | Thrown up by a wheel, gravel, dry | yes |
| `wheel_disp_gravel_dry_bike` | `wheel_core` | Thrown up by a wheel, gravel, dry, bike | yes |
| `wheel_disp_gravel_open_lrg` | `wheel_core` | Thrown up by a wheel, gravel, open wheel, large | yes |
| `wheel_disp_gravel_trap` | `wheel_core` | Thrown up by a wheel, gravel trap | yes |
| `wheel_disp_gravel_trap_bike` | `wheel_core` | Thrown up by a wheel, gravel trap, bike | yes |
| `wheel_disp_gravel_trap_bike_wet` | `wheel_core` | Thrown up by a wheel, gravel trap, bike, wet | yes |
| `wheel_disp_gravel_trap_open` | `wheel_core` | Thrown up by a wheel, gravel trap, open wheel | yes |
| `wheel_disp_gravel_trap_wet` | `wheel_core` | Thrown up by a wheel, gravel trap, wet | yes |
| `wheel_disp_gravel_wet` | `wheel_core` | Thrown up by a wheel, gravel, wet | yes |
| `wheel_disp_gravel_wet_bike` | `wheel_core` | Thrown up by a wheel, gravel, wet, bike | yes |
| `wheel_disp_gravel_wet_open_lrg` | `wheel_core` | Thrown up by a wheel, gravel, wet, open wheel, large | yes |
| `wheel_disp_leaves_dry` | `wheel_core` | Thrown up by a wheel, leaves, dry | yes |
| `wheel_disp_leaves_wet` | `wheel_core` | Thrown up by a wheel, leaves, wet | yes |
| `wheel_disp_liquid_generic` | `wheel_core` | Thrown up by a wheel, plain | yes |
| `wheel_disp_liquid_generic_bike` | `wheel_core` | Thrown up by a wheel, plain, bike | yes |
| `wheel_disp_liquid_generic_open` | `wheel_core` | Thrown up by a wheel, plain, open wheel | yes |
| `wheel_disp_liquid_generic_open_lrg` | `wheel_core` | Thrown up by a wheel, plain, open wheel, large | yes |
| `wheel_disp_liquid_mud_uw` | `wheel_core` | Thrown up by a wheel, mud, underwater | yes |
| `wheel_disp_liquid_mud_uw_open` | `wheel_core` | Thrown up by a wheel, mud, underwater, open wheel | yes |
| `wheel_disp_liquid_mud_uw_open_lrg` | `wheel_core` | Thrown up by a wheel, mud, underwater, open wheel, large | yes |
| `wheel_disp_liquid_water_uw` | `wheel_core` | Thrown up by a wheel, water, underwater | yes |
| `wheel_disp_liquid_water_uw_bike` | `wheel_core` | Thrown up by a wheel, water, underwater, bike | yes |
| `wheel_disp_liquid_water_uw_open_lrg` | `wheel_core` | Thrown up by a wheel, water, underwater, open wheel, large | yes |
| `wheel_disp_liquid_water_uw_puddle` | `wheel_core` | Thrown up by a wheel, water, underwater, puddle | yes |
| `wheel_disp_liquid_water_uw_puddle_bike` | `wheel_core` | Thrown up by a wheel, water, underwater, puddle, bike | yes |
| `wheel_disp_mud_hard` | `wheel_core` | Thrown up by a wheel, mud, hard | yes |
| `wheel_disp_mud_hard_bike` | `wheel_core` | Thrown up by a wheel, mud, hard, bike | yes |
| `wheel_disp_mud_hard_open` | `wheel_core` | Thrown up by a wheel, mud, hard, open wheel | yes |
| `wheel_disp_mud_soft` | `wheel_core` | Thrown up by a wheel, mud, soft | yes |
| `wheel_disp_mud_soft_bike` | `wheel_core` | Thrown up by a wheel, mud, soft, bike | yes |
| `wheel_disp_mud_soft_open` | `wheel_core` | Thrown up by a wheel, mud, soft, open wheel | yes |
| `wheel_disp_mud_soft_open_lrg` | `wheel_core` | Thrown up by a wheel, mud, soft, open wheel, large | yes |
| `wheel_disp_sand` | `wheel_core` | Thrown up by a wheel, sand | yes |
| `wheel_disp_sand_bike` | `wheel_core` | Thrown up by a wheel, sand, bike | yes |
| `wheel_disp_sand_open` | `wheel_core` | Thrown up by a wheel, sand, open wheel | yes |
| `wheel_disp_sand_open_lrg` | `wheel_core` | Thrown up by a wheel, sand, open wheel, large | yes |
| `wheel_disp_sand_shell` | `wheel_core` | Thrown up by a wheel, sand, shell | yes |
| `wheel_disp_sand_wet` | `wheel_core` | Thrown up by a wheel, sand, wet | yes |
| `wheel_disp_sand_wet_bike` | `wheel_core` | Thrown up by a wheel, sand, wet, bike | yes |
| `wheel_disp_sand_wet_open` | `wheel_core` | Thrown up by a wheel, sand, wet, open wheel | yes |
| `wheel_disp_sand_wet_open_lrg` | `wheel_core` | Thrown up by a wheel, sand, wet, open wheel, large | yes |
| `wheel_disp_snow` | `wheel_core` | Thrown up by a wheel, snow | yes |
| `wheel_disp_snow_bike` | `wheel_core` | Thrown up by a wheel, snow, bike | yes |
| `wheel_disp_snow_open` | `wheel_core` | Thrown up by a wheel, snow, open wheel | yes |
| `wheel_displod_dust_dirt` | `wheel_core` | Wheel, dust, dirt | yes |
| `wheel_displod_dust_dirt_bike` | `wheel_core` | Wheel, dust, dirt, bike | yes |
| `wheel_fric_dirt_dry` | `wheel_core` | Tyre smoke, dirt, dry | yes |
| `wheel_fric_dirt_dry_bike` | `wheel_core` | Tyre smoke, dirt, dry, bike | yes |
| `wheel_fric_dirt_dry_open` | `wheel_core` | Tyre smoke, dirt, dry, open wheel | yes |
| `wheel_fric_dirt_dry_open_lrg` | `wheel_core` | Tyre smoke, dirt, dry, open wheel, large | yes |
| `wheel_fric_generic_hard` | `wheel_core` | Tyre smoke, plain, hard | yes |
| `wheel_fric_generic_hard_dusty` | `wheel_core` | Tyre smoke, plain, hard, dust | yes |
| `wheel_fric_generic_hard_wet` | `wheel_core` | Tyre smoke, plain, hard, wet | yes |
| `wheel_fric_generic_hard_wet_bike` | `wheel_core` | Tyre smoke, plain, hard, wet, bike | yes |
| `wheel_fric_generic_hard_wet_open` | `wheel_core` | Tyre smoke, plain, hard, wet, open wheel | yes |
| `wheel_fric_grass_dry` | `wheel_core` | Tyre smoke, grass, dry | yes |
| `wheel_fric_grass_dry_bike` | `wheel_core` | Tyre smoke, grass, dry, bike | yes |
| `wheel_fric_grass_wet` | `wheel_core` | Tyre smoke, grass, wet | yes |
| `wheel_fric_grass_wet_bike` | `wheel_core` | Tyre smoke, grass, wet, bike | yes |
| `wheel_fric_gravel_dry` | `wheel_core` | Tyre smoke, gravel, dry | yes |
| `wheel_fric_gravel_dry_bike` | `wheel_core` | Tyre smoke, gravel, dry, bike | yes |
| `wheel_fric_gravel_dry_open` | `wheel_core` | Tyre smoke, gravel, dry, open wheel | yes |
| `wheel_fric_gravel_trap` | `wheel_core` | Tyre smoke, gravel trap | yes |
| `wheel_fric_gravel_trap_bike` | `wheel_core` | Tyre smoke, gravel trap, bike | yes |
| `wheel_fric_gravel_trap_bike_wet` | `wheel_core` | Tyre smoke, gravel trap, bike, wet | yes |
| `wheel_fric_gravel_trap_open` | `wheel_core` | Tyre smoke, gravel trap, open wheel | yes |
| `wheel_fric_gravel_trap_wet` | `wheel_core` | Tyre smoke, gravel trap, wet | yes |
| `wheel_fric_gravel_trap_wet_open` | `wheel_core` | Tyre smoke, gravel trap, wet, open wheel | yes |
| `wheel_fric_gravel_wet` | `wheel_core` | Tyre smoke, gravel, wet | yes |
| `wheel_fric_gravel_wet_bike` | `wheel_core` | Tyre smoke, gravel, wet, bike | yes |
| `wheel_fric_gravel_wet_open` | `wheel_core` | Tyre smoke, gravel, wet, open wheel | yes |
| `wheel_fric_leaves_dry` | `wheel_core` | Tyre smoke, leaves, dry | yes |
| `wheel_fric_leaves_wet` | `wheel_core` | Tyre smoke, leaves, wet | yes |
| `wheel_fric_liquid_blood` | `wheel_core` | Tyre smoke, blood | yes |
| `wheel_fric_liquid_blood_bike` | `wheel_core` | Tyre smoke, blood, bike | yes |
| `wheel_fric_liquid_blood_open` | `wheel_core` | Tyre smoke, blood, open wheel | yes |
| `wheel_fric_liquid_blood_open_lrg` | `wheel_core` | Tyre smoke, blood, open wheel, large | yes |
| `wheel_fric_liquid_generic` | `wheel_core` | Tyre smoke, plain | yes |
| `wheel_fric_liquid_generic_bike` | `wheel_core` | Tyre smoke, plain, bike | yes |
| `wheel_fric_liquid_generic_open` | `wheel_core` | Tyre smoke, plain, open wheel | yes |
| `wheel_fric_liquid_generic_open_lrg` | `wheel_core` | Tyre smoke, plain, open wheel, large | yes |
| `wheel_fric_mud_hard` | `wheel_core` | Tyre smoke, mud, hard | yes |
| `wheel_fric_mud_hard_bike` | `wheel_core` | Tyre smoke, mud, hard, bike | yes |
| `wheel_fric_mud_hard_open` | `wheel_core` | Tyre smoke, mud, hard, open wheel | yes |
| `wheel_fric_mud_soft` | `wheel_core` | Tyre smoke, mud, soft | yes |
| `wheel_fric_mud_soft_bike` | `wheel_core` | Tyre smoke, mud, soft, bike | yes |
| `wheel_fric_mud_soft_bike_uw` | `wheel_core` | Tyre smoke, mud, soft, bike, underwater | yes |
| `wheel_fric_mud_soft_open` | `wheel_core` | Tyre smoke, mud, soft, open wheel | yes |
| `wheel_fric_mud_soft_open_uw` | `wheel_core` | Tyre smoke, mud, soft, open wheel, underwater | yes |
| `wheel_fric_mud_soft_uw` | `wheel_core` | Tyre smoke, mud, soft, underwater | yes |
| `wheel_fric_sand` | `wheel_core` | Tyre smoke, sand | yes |
| `wheel_fric_sand_bike` | `wheel_core` | Tyre smoke, sand, bike | yes |
| `wheel_fric_sand_open` | `wheel_core` | Tyre smoke, sand, open wheel | yes |
| `wheel_fric_sand_open_lrg` | `wheel_core` | Tyre smoke, sand, open wheel, large | yes |
| `wheel_fric_sand_shell` | `wheel_core` | Tyre smoke, sand, shell | yes |
| `wheel_fric_sand_wet` | `wheel_core` | Tyre smoke, sand, wet | yes |
| `wheel_fric_sand_wet_bike` | `wheel_core` | Tyre smoke, sand, wet, bike | yes |
| `wheel_fric_sand_wet_open` | `wheel_core` | Tyre smoke, sand, wet, open wheel | yes |
| `wheel_fric_sand_wet_open_lrg` | `wheel_core` | Tyre smoke, sand, wet, open wheel, large | yes |
| `wheel_fric_snow` | `wheel_core` | Tyre smoke, snow | yes |
| `wheel_fric_snow_bike` | `wheel_core` | Tyre smoke, snow, bike | yes |
| `wheel_fric_snow_open` | `wheel_core` | Tyre smoke, snow, open wheel | yes |
| `wheel_spray_mud_soft` | `wheel_core` | Spray from a wheel, mud, soft | yes |
| `wheel_spray_mud_soft_bike` | `wheel_core` | Spray from a wheel, mud, soft, bike | yes |
| `wheel_spray_mud_soft_open` | `wheel_core` | Spray from a wheel, mud, soft, open wheel | yes |
| `wheel_spray_mud_soft_open_uw` | `wheel_core` | Spray from a wheel, mud, soft, open wheel, underwater | yes |
| `wheel_spray_mud_soft_uw` | `wheel_core` | Spray from a wheel, mud, soft, underwater | yes |
| `wheel_spray_water` | `wheel_core` | Spray from a wheel, water | yes |
| `wheel_spray_water_bike` | `wheel_core` | Spray from a wheel, water, bike | yes |
| `wheel_spray_water_open_lrg` | `wheel_core` | Spray from a wheel, water, open wheel, large | yes |
| `wheel_susp_damage` | `wheel_core` | Wheel, damage | yes |
| `wheel_touchdown_jet_hard` | `wheel_core` | Wheel, jet, hard | yes |

## Weapons and explosions

| Name | File | What it is | Loops |
|---|---|---|---|
| `debris_dust` | `exp_core` | Debris, dust |  |
| `exp_air_barrel` | `exp_core` | Explosion in the air, barrel |  |
| `exp_air_canister_lrg` | `exp_core` | Explosion in the air, canister, large |  |
| `exp_air_canister_med` | `exp_core` | Explosion in the air, canister, medium |  |
| `exp_air_canister_sm` | `exp_core` | Explosion in the air, canister |  |
| `exp_air_dynamite` | `exp_core` | Explosion in the air, dynamite |  |
| `exp_air_dynamite_lod` | `exp_core` | Explosion in the air, dynamite, distant version |  |
| `exp_air_firebottle` | `exp_core` | Explosion in the air, Molotov cocktail |  |
| `exp_air_flashbang` | `exp_core` | Explosion in the air, flashbang |  |
| `exp_air_generic_lrg` | `exp_core` | Explosion in the air, plain, large |  |
| `exp_air_generic_med` | `exp_core` | Explosion in the air, plain, medium |  |
| `exp_air_generic_med_lod` | `exp_core` | Explosion in the air, plain, medium, distant version |  |
| `exp_air_generic_sm` | `exp_core` | Explosion in the air, plain |  |
| `exp_air_grenade` | `exp_core` | Explosion in the air, grenade |  |
| `exp_air_oil_container` | `exp_core` | Explosion in the air, oil, container |  |
| `exp_air_rpg` | `exp_core` | Explosion in the air, rocket launcher |  |
| `exp_air_rpg_ped` | `exp_core` | Explosion in the air, rocket launcher |  |
| `exp_air_rpg_veg` | `exp_core` | Explosion in the air, rocket launcher, plants |  |
| `exp_air_rpg_veh` | `exp_core` | Explosion in the air, rocket launcher |  |
| `exp_air_veh_boat` | `exp_core` | Explosion in the air, boat |  |
| `exp_air_veh_boat_lod` | `exp_core` | Explosion in the air, boat, distant version |  |
| `exp_air_veh_boat_lrg` | `exp_core` | Explosion in the air, boat, large |  |
| `exp_air_veh_boat_sm` | `exp_core` | Explosion in the air, boat |  |
| `exp_air_veh_car` | `exp_core` | Explosion in the air, car |  |
| `exp_air_veh_generic` | `exp_core` | Explosion in the air, plain |  |
| `exp_air_veh_generic_lod` | `exp_core` | Explosion in the air, plain, distant version |  |
| `exp_air_veh_heli` | `exp_core` | Explosion in the air, helicopter |  |
| `exp_air_veh_heli_lod` | `exp_core` | Explosion in the air, helicopter, distant version |  |
| `exp_air_veh_motorbike` | `exp_core` | Explosion in the air, motorbike |  |
| `exp_air_veh_motorbike_lod` | `exp_core` | Explosion in the air, motorbike, distant version |  |
| `exp_air_veh_plane` | `exp_core` | Explosion in the air, plane |  |
| `exp_air_veh_plane_lod` | `exp_core` | Explosion in the air, plane, distant version |  |
| `exp_air_veh_train` | `exp_core` | Explosion in the air, train |  |
| `exp_air_veh_train_lod` | `exp_core` | Explosion in the air, train, distant version |  |
| `exp_air_veh_truck` | `exp_core` | Explosion in the air, truck |  |
| `exp_extinguisher_powder` | `exp_core` | Explosion, fire extinguisher, powder |  |
| `exp_grd_air_tank` | `exp_core` | Explosion, on the ground, air tank |  |
| `exp_grd_barrel` | `exp_core` | Explosion, on the ground, barrel |  |
| `exp_grd_barrel_lod` | `exp_core` | Explosion, on the ground, barrel, distant version |  |
| `exp_grd_breach` | `exp_core` | Explosion, on the ground, breach |  |
| `exp_grd_breach_cash` | `exp_core` | Explosion, on the ground, breach, cash |  |
| `exp_grd_canister_fire` | `exp_core` | Explosion, on the ground, canister, fire |  |
| `exp_grd_canister_lrg` | `exp_core` | Explosion, on the ground, canister, large |  |
| `exp_grd_canister_lrg_lod` | `exp_core` | Explosion, on the ground, canister, large, distant version |  |
| `exp_grd_canister_med` | `exp_core` | Explosion, on the ground, canister, medium |  |
| `exp_grd_canister_med_lod` | `exp_core` | Explosion, on the ground, canister, medium, distant version |  |
| `exp_grd_canister_sm` | `exp_core` | Explosion, on the ground, canister |  |
| `exp_grd_dynamite` | `exp_core` | Explosion, on the ground, dynamite |  |
| `exp_grd_dynamite_lod` | `exp_core` | Explosion, on the ground, dynamite, distant version |  |
| `exp_grd_fire_hydrant` | `exp_core` | Explosion, on the ground, hydrant | yes |
| `exp_grd_fire_hydrant_side` | `exp_core` | Explosion, on the ground, hydrant, side | yes |
| `exp_grd_firebottle` | `exp_core` | Explosion, on the ground, Molotov cocktail |  |
| `exp_grd_firework` | `exp_core` | Firework |  |
| `exp_grd_flashbang` | `exp_core` | Explosion, on the ground, flashbang |  |
| `exp_grd_generic_lrg` | `exp_core` | Explosion, on the ground, plain, large |  |
| `exp_grd_generic_med` | `exp_core` | Explosion, on the ground, plain, medium |  |
| `exp_grd_generic_med_lod` | `exp_core` | Explosion, on the ground, plain, medium, distant version |  |
| `exp_grd_generic_sm` | `exp_core` | Explosion, on the ground, plain |  |
| `exp_grd_grenade` | `exp_core` | Explosion, on the ground, grenade |  |
| `exp_grd_grenade_lod` | `exp_core` | Explosion, on the ground, grenade, distant version |  |
| `exp_grd_mine` | `exp_core` | Explosion, on the ground, mine |  |
| `exp_grd_oil_container` | `exp_core` | Explosion, on the ground, oil, container |  |
| `exp_grd_petrol_pump` | `exp_core` | Explosion, on the ground, petrol, pump |  |
| `exp_grd_petrol_pump_lod` | `exp_core` | Explosion, on the ground, petrol, pump, distant version |  |
| `exp_grd_pipebomb` | `exp_core` | Explosion, on the ground |  |
| `exp_grd_rpg` | `exp_core` | Explosion, on the ground, rocket launcher |  |
| `exp_grd_rpg_dirt` | `exp_core` | Explosion, on the ground, rocket launcher, dirt |  |
| `exp_grd_rpg_grass` | `exp_core` | Explosion, on the ground, rocket launcher, grass |  |
| `exp_grd_rpg_lod` | `exp_core` | Explosion, on the ground, rocket launcher, distant version |  |
| `exp_grd_rpg_mud` | `exp_core` | Explosion, on the ground, rocket launcher, mud |  |
| `exp_grd_rpg_sand` | `exp_core` | Explosion, on the ground, rocket launcher, sand |  |
| `exp_grd_rpg_veh` | `exp_core` | Explosion, on the ground, rocket launcher |  |
| `exp_grd_rubber_inflatable` | `exp_core` | Explosion, on the ground, rubber, inflatable |  |
| `exp_grd_smoke_grenade` | `exp_core` | Smoke grenade | yes |
| `exp_grd_stickybomb` | `exp_core` | Explosion, on the ground, sticky bomb |  |
| `exp_grd_stickybomb_lod` | `exp_core` | Explosion, on the ground, sticky bomb, distant version |  |
| `exp_grd_tannerite` | `exp_core` | Explosion, on the ground |  |
| `exp_grd_veh_boat` | `exp_core` | Explosion, on the ground, boat |  |
| `exp_grd_veh_boat_lod` | `exp_core` | Explosion, on the ground, boat, distant version |  |
| `exp_grd_veh_boat_lrg` | `exp_core` | Explosion, on the ground, boat, large |  |
| `exp_grd_veh_boat_sm` | `exp_core` | Explosion, on the ground, boat |  |
| `exp_grd_veh_car` | `exp_core` | Explosion, on the ground, car |  |
| `exp_grd_veh_car_ev` | `exp_core` | Explosion, on the ground, car |  |
| `exp_grd_veh_car_lod` | `exp_core` | Explosion, on the ground, car, distant version |  |
| `exp_grd_veh_engine_boat` | `exp_core` | Explosion, on the ground, engine, boat |  |
| `exp_grd_veh_engine_boat_console` | `exp_core` | Explosion, on the ground, engine, boat, console |  |
| `exp_grd_veh_engine_gen` | `exp_core` | Explosion, on the ground, engine |  |
| `exp_grd_veh_fuel` | `exp_core` | Explosion, on the ground, fuel |  |
| `exp_grd_veh_generic` | `exp_core` | Explosion, on the ground, plain |  |
| `exp_grd_veh_generic_lod` | `exp_core` | Explosion, on the ground, plain, distant version |  |
| `exp_grd_veh_heli` | `exp_core` | Explosion, on the ground, helicopter |  |
| `exp_grd_veh_heli_lod` | `exp_core` | Explosion, on the ground, helicopter, distant version |  |
| `exp_grd_veh_motorbike` | `exp_core` | Explosion, on the ground, motorbike |  |
| `exp_grd_veh_motorbike_lod` | `exp_core` | Explosion, on the ground, motorbike, distant version |  |
| `exp_grd_veh_plane` | `exp_core` | Explosion, on the ground, plane |  |
| `exp_grd_veh_plane_lod` | `exp_core` | Explosion, on the ground, plane, distant version |  |
| `exp_grd_veh_tanker` | `exp_core` | Explosion, on the ground, tanker |  |
| `exp_grd_veh_train` | `exp_core` | Explosion, on the ground, train |  |
| `exp_grd_veh_train_lod` | `exp_core` | Explosion, on the ground, train, distant version |  |
| `exp_grd_veh_truck` | `exp_core` | Explosion, on the ground, truck |  |
| `exp_grd_veh_truck_lod` | `exp_core` | Explosion, on the ground, truck, distant version |  |
| `exp_post_generic_lrg` | `exp_core` | Explosion, afterwards, plain, large |  |
| `exp_post_generic_med` | `exp_core` | Explosion, afterwards, plain, medium |  |
| `exp_post_generic_sm` | `exp_core` | Explosion, afterwards, plain |  |
| `exp_sht_air_tank` | `exp_core` | Explosion, bullet impact, air tank | yes |
| `exp_sht_extinguisher_foam` | `exp_core` | Explosion, bullet impact, fire extinguisher, foam | yes |
| `exp_sht_extinguisher_powder` | `exp_core` | Explosion, bullet impact, fire extinguisher, powder | yes |
| `exp_sht_extinguisher_water` | `exp_core` | Explosion, bullet impact, fire extinguisher, water | yes |
| `exp_sht_flame` | `exp_core` | Explosion, bullet impact, flame | yes |
| `exp_sht_rocket_trail` | `exp_core` | Explosion, bullet impact, rocket, trail | yes |
| `exp_sht_spray_paint_can` | `exp_core` | Explosion, bullet impact, spray, paint, can | yes |
| `exp_sht_steam` | `exp_core` | Explosion, bullet impact, steam | yes |
| `exp_underwater` | `exp_core` | Explosion, underwater |  |
| `exp_water` | `exp_core` | Explosion, water |  |
| `hydrant_col_ped` | `exp_core` | Hydrant, impact | yes |
| `hydrant_col_vehicle` | `exp_core` | Hydrant, impact | yes |
| `mtl_exp_concrete` | `exp_core` | Explosion, concrete |  |
| `mtl_exp_dirt` | `exp_core` | Explosion, dirt |  |
| `mtl_exp_glass` | `exp_core` | Explosion, glass |  |
| `mtl_exp_grass` | `exp_core` | Explosion, grass |  |
| `mtl_exp_leaves` | `exp_core` | Explosion, leaves |  |
| `mtl_exp_mud` | `exp_core` | Explosion, mud |  |
| `mtl_exp_sand` | `exp_core` | Explosion, sand |  |
| `mtl_exp_wood` | `exp_core` | Explosion, wood |  |
| `sp_ent_electric_smoke_trail` | `exp_core` | Electric, smoke trail |  |
| `sp_exp_canister_sm_smoke_trail` | `exp_core` | Explosion, canister, smoke trail |  |
| `sp_exp_extinguisher_powder_spears` | `exp_core` | Explosion, fire extinguisher, powder, spears |  |
| `sp_exp_extinguisher_smoke` | `exp_core` | Explosion, fire extinguisher, smoke |  |
| `sp_exp_grd_canister_fire_core_spread` | `exp_core` | Explosion, on the ground, canister, fire, core |  |
| `sp_exp_grd_fire_hydrant_drops` | `exp_core` | Explosion, on the ground, hydrant, drops |  |
| `sp_exp_grd_firebottle_fire_core_spread` | `exp_core` | Explosion, on the ground, Molotov cocktail, fire, core |  |
| `sp_exp_grd_firebottle_fire_trail` | `exp_core` | Explosion, on the ground, Molotov cocktail, trail of fire |  |
| `sp_exp_grd_firebottle_fire_trail_spread` | `exp_core` | Explosion, on the ground, Molotov cocktail, trail of fire, spreading |  |
| `sp_exp_grd_firebottle_fire_trail_spread_var` | `exp_core` | Explosion, on the ground, Molotov cocktail, trail of fire, spreading |  |
| `sp_exp_grd_firebottle_fire_trail_var` | `exp_core` | Explosion, on the ground, Molotov cocktail, trail of fire, variant |  |
| `sp_exp_grd_firework` | `exp_core` | Explosion, on the ground, firework |  |
| `sp_exp_grd_firework_burst` | `exp_core` | Explosion, on the ground, firework, burst |  |
| `sp_exp_grd_firework_lead` | `exp_core` | Explosion, on the ground, firework |  |
| `sp_exp_grd_firework_trail` | `exp_core` | Explosion, on the ground, firework, trail |  |
| `sp_exp_grd_veh_boat_splash` | `exp_core` | Explosion, on the ground, boat, splash |  |
| `sp_exp_heli_smoke_thick_trail` | `exp_core` | Explosion, helicopter, smoke, thick, trail |  |
| `sp_exp_smoke_spark_trails` | `exp_core` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_spears` | `exp_core` | Explosion, smoke, spears |  |
| `sp_exp_smoke_thick_trail` | `exp_core` | Explosion, smoke, thick, trail |  |
| `sp_exp_smoke_trail` | `exp_core` | Explosion, smoke trail |  |
| `sp_exp_smoke_trail_ev` | `exp_core` | Explosion, smoke trail |  |
| `sp_exp_smoke_trail_sm` | `exp_core` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `exp_core` | Explosion, spark, trails |  |
| `sp_exp_spark_trails_ev` | `exp_core` | Explosion, spark, trails |  |
| `sp_exp_sparks_med` | `exp_core` | Explosion, sparks, medium |  |
| `sp_exp_sparks_sm` | `exp_core` | Explosion, sparks |  |
| `sp_fire_trail_large` | `exp_core` | Trail of fire, large |  |
| `sp_flame_trails` | `exp_core` | Flame, trails |  |
| `sp_foam_splash` | `exp_core` | Foam, splash |  |
| `sp_interaction_flame` | `exp_core` | Flame |  |
| `sp_interaction_ground_dust_med` | `exp_core` | Ground underfoot, dust, medium |  |
| `sp_mtl_exp_concrete_collision_dust` | `exp_core` | Explosion, concrete, collision, dust |  |
| `sp_water_streaks_splash_small` | `exp_core` | Water, streaks, splash, small |  |
| `blood_entry_non_lethal` | `weap_core` | Blood, bullet impact |  |
| `bul_stungun` | `weap_core` | Bullet, taser |  |
| `debris_dust` | `weap_core` | Debris, dust |  |
| `melee_impact_blunt` | `weap_core` | Fighting, impact, blunt object |  |
| `proj_fuse_dynamite` | `weap_core` | Projectile, fuse, dynamite | yes |
| `proj_fuse_molotov` | `weap_core` | Projectile, fuse, Molotov cocktail | yes |
| `proj_trail_dynamite` | `weap_core` | Projectile, trail, dynamite | yes |
| `proj_trail_flare` | `weap_core` | Projectile, trail, flare | yes |
| `proj_trail_generic` | `weap_core` | Projectile, trail, plain | yes |
| `proj_trail_launched_spear` | `weap_core` | Projectile, trail, spear | yes |
| `proj_trail_launched_spear_uw` | `weap_core` | Projectile, trail, spear, underwater | yes |
| `proj_trail_mgl` | `weap_core` | Projectile, trail | yes |
| `proj_trail_missile` | `weap_core` | Projectile, trail, missile | yes |
| `proj_trail_molotov` | `weap_core` | Projectile, trail, Molotov cocktail | yes |
| `proj_trail_nail` | `weap_core` | Projectile, trail | yes |
| `proj_trail_rocket` | `weap_core` | Projectile, trail, rocket | yes |
| `proj_trail_rpg` | `weap_core` | Projectile, trail, rocket launcher | yes |
| `sp_exp_extinguisher_smoke` | `weap_core` | Explosion, fire extinguisher, smoke |  |
| `sp_manure_water` | `weap_core` | Water |  |
| `sp_petrol_splash` | `weap_core` | Petrol, splash |  |
| `sp_weap_bul_entry_water_splash` | `weap_core` | Bullet impact, water, splash |  |
| `sp_weap_muz_fuel_can_ped_petrol_splash` | `weap_core` | Fuel can, petrol poured, splash |  |
| `weap_arc_tj_muz_handgun` | `weap_core` | Arcade game, Time Jackers, muzzle flash, handgun |  |
| `weap_arc_tj_muz_rifle` | `weap_core` | Arcade game, Time Jackers, muzzle flash, rifle |  |
| `weap_arc_tj_muz_shotgun` | `weap_core` | Arcade game, Time Jackers, muzzle flash, shotgun |  |
| `weap_arc_tj_tracer` | `weap_core` | Arcade game, Time Jackers, tracer | yes |
| `weap_arc_tj_tracer_handgun` | `weap_core` | Arcade game, Time Jackers, tracer, handgun | yes |
| `weap_arc_tj_tracer_shotgun` | `weap_core` | Arcade game, Time Jackers, tracer, shotgun | yes |
| `weap_barrel_smoke_handgun` | `weap_core` | Barrel, smoke, handgun | yes |
| `weap_barrel_smoke_hmg` | `weap_core` | Barrel, smoke | yes |
| `weap_barrel_smoke_rifle` | `weap_core` | Barrel, smoke, rifle | yes |
| `weap_barrel_smoke_rpg` | `weap_core` | Barrel, smoke, rocket launcher | yes |
| `weap_barrel_smoke_shotgun` | `weap_core` | Barrel, smoke, shotgun | yes |
| `weap_bul_entry_body_armor_heavy` | `weap_core` | Bullet impact, body armour, heavy |  |
| `weap_bul_entry_body_armor_med` | `weap_core` | Bullet impact, body armour, medium |  |
| `weap_bul_entry_brick` | `weap_core` | Bullet impact, brick |  |
| `weap_bul_entry_brick_mg` | `weap_core` | Bullet impact, brick |  |
| `weap_bul_entry_brick_sg` | `weap_core` | Bullet impact, brick |  |
| `weap_bul_entry_cardboard` | `weap_core` | Bullet impact, cardboard |  |
| `weap_bul_entry_ceiling_tile` | `weap_core` | Bullet impact, ceiling, tile |  |
| `weap_bul_entry_ceramic` | `weap_core` | Bullet impact, ceramic |  |
| `weap_bul_entry_cloth` | `weap_core` | Bullet impact, cloth |  |
| `weap_bul_entry_concrete` | `weap_core` | Bullet impact, concrete |  |
| `weap_bul_entry_concrete_mg` | `weap_core` | Bullet impact, concrete |  |
| `weap_bul_entry_concrete_mg_alt` | `weap_core` | Bullet impact, concrete, variant |  |
| `weap_bul_entry_concrete_sg` | `weap_core` | Bullet impact, concrete |  |
| `weap_bul_entry_concrete_wet` | `weap_core` | Bullet impact, concrete, wet |  |
| `weap_bul_entry_dirt` | `weap_core` | Bullet impact, dirt |  |
| `weap_bul_entry_dirt_mg` | `weap_core` | Bullet impact, dirt |  |
| `weap_bul_entry_dirt_sg` | `weap_core` | Bullet impact, dirt |  |
| `weap_bul_entry_dirt_wet` | `weap_core` | Bullet impact, dirt, wet |  |
| `weap_bul_entry_dry_meat` | `weap_core` | Bullet impact, dry, meat |  |
| `weap_bul_entry_embers` | `weap_core` | Bullet impact, embers |  |
| `weap_bul_entry_fiberglass` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_fiberglass_alt` | `weap_core` | Bullet impact, variant |  |
| `weap_bul_entry_fresh_meat` | `weap_core` | Bullet impact, meat |  |
| `weap_bul_entry_generic` | `weap_core` | Bullet impact, plain |  |
| `weap_bul_entry_generic_uw` | `weap_core` | Bullet impact, plain, underwater |  |
| `weap_bul_entry_glass` | `weap_core` | Bullet impact, glass |  |
| `weap_bul_entry_glass_mg` | `weap_core` | Bullet impact, glass |  |
| `weap_bul_entry_glass_sg` | `weap_core` | Bullet impact, glass |  |
| `weap_bul_entry_glass_tempered` | `weap_core` | Bullet impact, glass, toughened |  |
| `weap_bul_entry_glass_tempered_sg` | `weap_core` | Bullet impact, glass, toughened |  |
| `weap_bul_entry_grass` | `weap_core` | Bullet impact, grass |  |
| `weap_bul_entry_grass_mg` | `weap_core` | Bullet impact, grass |  |
| `weap_bul_entry_grass_sg` | `weap_core` | Bullet impact, grass |  |
| `weap_bul_entry_grass_wet` | `weap_core` | Bullet impact, grass, wet |  |
| `weap_bul_entry_gravel` | `weap_core` | Bullet impact, gravel |  |
| `weap_bul_entry_gravel_mg` | `weap_core` | Bullet impact, gravel |  |
| `weap_bul_entry_gravel_sg` | `weap_core` | Bullet impact, gravel |  |
| `weap_bul_entry_gravel_wet` | `weap_core` | Bullet impact, gravel, wet |  |
| `weap_bul_entry_hemp` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_ice` | `weap_core` | Bullet impact, ice |  |
| `weap_bul_entry_leaves` | `weap_core` | Bullet impact, leaves |  |
| `weap_bul_entry_leaves_tropical` | `weap_core` | Bullet impact, leaves, tropical |  |
| `weap_bul_entry_leaves_tropical_red` | `weap_core` | Bullet impact, leaves, tropical, red |  |
| `weap_bul_entry_linoleum` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_metal` | `weap_core` | Bullet impact, metal |  |
| `weap_bul_entry_metal_alt` | `weap_core` | Bullet impact, metal, variant |  |
| `weap_bul_entry_metal_mg` | `weap_core` | Bullet impact, metal |  |
| `weap_bul_entry_metal_sg` | `weap_core` | Bullet impact, metal |  |
| `weap_bul_entry_metal_sma` | `weap_core` | Bullet impact, metal, small |  |
| `weap_bul_entry_metal_veh` | `weap_core` | Bullet impact, metal |  |
| `weap_bul_entry_metal_veh_mg` | `weap_core` | Bullet impact, metal |  |
| `weap_bul_entry_mud` | `weap_core` | Bullet impact, mud |  |
| `weap_bul_entry_mud_mg` | `weap_core` | Bullet impact, mud |  |
| `weap_bul_entry_mud_sg` | `weap_core` | Bullet impact, mud |  |
| `weap_bul_entry_mud_wet` | `weap_core` | Bullet impact, mud, wet |  |
| `weap_bul_entry_nail_dust` | `weap_core` | Bullet impact, dust |  |
| `weap_bul_entry_non_lethal` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_non_lethal_soft` | `weap_core` | Bullet impact, soft |  |
| `weap_bul_entry_paper` | `weap_core` | Bullet impact, paper |  |
| `weap_bul_entry_paper_alt` | `weap_core` | Bullet impact, paper, variant |  |
| `weap_bul_entry_petrol` | `weap_core` | Bullet impact, petrol |  |
| `weap_bul_entry_plaster` | `weap_core` | Bullet impact, plaster |  |
| `weap_bul_entry_plastic` | `weap_core` | Bullet impact, plastic |  |
| `weap_bul_entry_plastic_sma` | `weap_core` | Bullet impact, plastic, small |  |
| `weap_bul_entry_plastic_veh` | `weap_core` | Bullet impact, plastic |  |
| `weap_bul_entry_powder` | `weap_core` | Bullet impact, powder |  |
| `weap_bul_entry_rubber` | `weap_core` | Bullet impact, rubber |  |
| `weap_bul_entry_sand` | `weap_core` | Bullet impact, sand |  |
| `weap_bul_entry_sand_mg` | `weap_core` | Bullet impact, sand |  |
| `weap_bul_entry_sand_sg` | `weap_core` | Bullet impact, sand |  |
| `weap_bul_entry_sand_wet` | `weap_core` | Bullet impact, sand, wet |  |
| `weap_bul_entry_stone` | `weap_core` | Bullet impact, stone |  |
| `weap_bul_entry_stone_marble` | `weap_core` | Bullet impact, stone, marble |  |
| `weap_bul_entry_tarmac` | `weap_core` | Bullet impact, tarmac |  |
| `weap_bul_entry_tarmac_mg` | `weap_core` | Bullet impact, tarmac |  |
| `weap_bul_entry_tarmac_sg` | `weap_core` | Bullet impact, tarmac |  |
| `weap_bul_entry_tarmac_wet` | `weap_core` | Bullet impact, tarmac, wet |  |
| `weap_bul_entry_tarpaulin` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_terracotta` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_tile_ceramic` | `weap_core` | Bullet impact, tile, ceramic |  |
| `weap_bul_entry_upholstery` | `weap_core` | Weapon, bullet impact |  |
| `weap_bul_entry_veg` | `weap_core` | Bullet impact, plants |  |
| `weap_bul_entry_veg_burn` | `weap_core` | Bullet impact, plants |  |
| `weap_bul_entry_veg_cactus` | `weap_core` | Bullet impact, cactus |  |
| `weap_bul_entry_veg_caladium` | `weap_core` | Bullet impact, plants, caladium |  |
| `weap_bul_entry_veg_crop_husk` | `weap_core` | Bullet impact, crop |  |
| `weap_bul_entry_veg_flower` | `weap_core` | Bullet impact, flower |  |
| `weap_bul_entry_veg_hay` | `weap_core` | Bullet impact, plants, hay |  |
| `weap_bul_entry_veg_palm` | `weap_core` | Bullet impact, plants, palm |  |
| `weap_bul_entry_veg_sapling_pine` | `weap_core` | Bullet impact, plants, young tree, pine |  |
| `weap_bul_entry_veg_tree_trunk` | `weap_core` | Bullet impact, tree trunk |  |
| `weap_bul_entry_veg_tree_trunk_bark` | `weap_core` | Bullet impact, tree trunk, bark |  |
| `weap_bul_entry_veg_twigs` | `weap_core` | Bullet impact, plants, twigs |  |
| `weap_bul_entry_veh_body_vinyl` | `weap_core` | Bullet impact, body, vinyl record |  |
| `weap_bul_entry_waste_pile` | `weap_core` | Bullet impact, pile |  |
| `weap_bul_entry_water` | `weap_core` | Bullet impact, water |  |
| `weap_bul_entry_water_alt` | `weap_core` | Bullet impact, water, variant |  |
| `weap_bul_entry_water_mg` | `weap_core` | Bullet impact, water |  |
| `weap_bul_entry_water_sg` | `weap_core` | Bullet impact, water |  |
| `weap_bul_entry_wicker` | `weap_core` | Bullet impact, wicker |  |
| `weap_bul_entry_wood` | `weap_core` | Bullet impact, wood |  |
| `weap_bul_entry_wood_alt` | `weap_core` | Bullet impact, wood, variant |  |
| `weap_bul_entry_wood_mg` | `weap_core` | Bullet impact, wood |  |
| `weap_bul_entry_wood_sg` | `weap_core` | Bullet impact, wood |  |
| `weap_bul_entry_wood_sma` | `weap_core` | Bullet impact, wood, small |  |
| `weap_eject_gpmg_link` | `weap_core` | Weapon, ejected shell |  |
| `weap_eject_heli_minigun` | `weap_core` | Ejected shell, helicopter |  |
| `weap_eject_launcher_40` | `weap_core` | Weapon, ejected shell |  |
| `weap_eject_mg_556` | `weap_core` | Weapon, ejected shell |  |
| `weap_eject_pistol_380` | `weap_core` | Ejected shell, pistol |  |
| `weap_eject_pistol_45` | `weap_core` | Ejected shell, pistol |  |
| `weap_eject_pistol_50` | `weap_core` | Ejected shell, pistol |  |
| `weap_eject_pistol_9` | `weap_core` | Ejected shell, pistol |  |
| `weap_eject_revolver_357` | `weap_core` | Ejected shell, revolver |  |
| `weap_eject_revolver_380` | `weap_core` | Ejected shell, revolver |  |
| `weap_eject_revolver_44` | `weap_core` | Ejected shell, revolver |  |
| `weap_eject_rifle_22` | `weap_core` | Ejected shell, rifle |  |
| `weap_eject_rifle_338` | `weap_core` | Ejected shell, rifle |  |
| `weap_eject_rifle_556` | `weap_core` | Ejected shell, rifle |  |
| `weap_eject_rifle_762x39_ak` | `weap_core` | Ejected shell, rifle |  |
| `weap_eject_rifle_762x51_nato` | `weap_core` | Ejected shell, rifle |  |
| `weap_eject_shotgun` | `weap_core` | Ejected shell, shotgun |  |
| `weap_eject_shotgun_var` | `weap_core` | Ejected shell, shotgun, variant |  |
| `weap_eject_smg_570` | `weap_core` | Ejected shell, submachine gun |  |
| `weap_eject_smg_9` | `weap_core` | Ejected shell, submachine gun |  |
| `weap_eject_sniper_50cal` | `weap_core` | Ejected shell, sniper rifle |  |
| `weap_eject_sniper_65creedmoor` | `weap_core` | Ejected shell, sniper rifle |  |
| `weap_eject_veh_gun_turret` | `weap_core` | Ejected shell, turret |  |
| `weap_exhaust_rpg` | `weap_core` | Exhaust, rocket launcher |  |
| `weap_grd_disturb_generic` | `weap_core` | On the ground, disturbed air, plain | yes |
| `weap_hammer_revolver` | `weap_core` | Hammer, revolver |  |
| `weap_mel_ceramic` | `weap_core` | Melee hit, ceramic |  |
| `weap_mel_generic` | `weap_core` | Melee hit, plain |  |
| `weap_mel_generic_dust` | `weap_core` | Melee hit, plain, dust |  |
| `weap_mel_glass` | `weap_core` | Melee hit, glass |  |
| `weap_mel_glass_blood` | `weap_core` | Melee hit, glass, blood |  |
| `weap_mel_grass` | `weap_core` | Melee hit, grass |  |
| `weap_mel_metal` | `weap_core` | Melee hit, metal |  |
| `weap_mel_plaster` | `weap_core` | Melee hit, plaster |  |
| `weap_mel_wood` | `weap_core` | Melee hit, wood |  |
| `weap_muz_electric_fence_shock` | `weap_core` | Muzzle flash, electric, fence, shock |  |
| `weap_muz_fire_extinguisher` | `weap_core` | Fire extinguisher, spray | yes |
| `weap_muz_fuel_can` | `weap_core` | Fuel can, petrol poured | yes |
| `weap_muz_fuel_can_splash` | `weap_core` | Fuel can, petrol poured, splash |  |
| `weap_muz_grenade_launcher` | `weap_core` | Muzzle flash, grenade |  |
| `weap_muz_handgun` | `weap_core` | Muzzle flash, handgun |  |
| `weap_muz_handgun_alt` | `weap_core` | Muzzle flash, handgun, variant |  |
| `weap_muz_handgun_brake` | `weap_core` | Muzzle flash, handgun, muzzle brake |  |
| `weap_muz_handgun_compensator` | `weap_core` | Muzzle flash, handgun, muzzle brake |  |
| `weap_muz_handgun_compensator_2` | `weap_core` | Muzzle flash, handgun, muzzle brake |  |
| `weap_muz_handgun_compensator_3` | `weap_core` | Muzzle flash, handgun, muzzle brake |  |
| `weap_muz_handgun_compensator_4` | `weap_core` | Muzzle flash, handgun, muzzle brake |  |
| `weap_muz_heli_minigun` | `weap_core` | Muzzle flash, helicopter |  |
| `weap_muz_heli_missile` | `weap_core` | Muzzle flash, helicopter, missile |  |
| `weap_muz_mg_compensator` | `weap_core` | Muzzle flash, muzzle brake |  |
| `weap_muz_mg_compensator_2` | `weap_core` | Muzzle flash, muzzle brake |  |
| `weap_muz_mg_compensator_3` | `weap_core` | Muzzle flash, muzzle brake |  |
| `weap_muz_rifle` | `weap_core` | Muzzle flash, rifle |  |
| `weap_muz_rifle_alt` | `weap_core` | Muzzle flash, rifle, variant |  |
| `weap_muz_rifle_brake` | `weap_core` | Muzzle flash, rifle |  |
| `weap_muz_rifle_brake_2` | `weap_core` | Muzzle flash, rifle |  |
| `weap_muz_rifle_compensator` | `weap_core` | Muzzle flash, rifle, muzzle brake |  |
| `weap_muz_rifle_compensator_2` | `weap_core` | Muzzle flash, rifle, muzzle brake |  |
| `weap_muz_rifle_suppressor` | `weap_core` | Muzzle flash, rifle, silencer |  |
| `weap_muz_rifle_suppressor_alt` | `weap_core` | Muzzle flash, rifle, silencer, variant |  |
| `weap_muz_rpg` | `weap_core` | Muzzle flash, rocket launcher |  |
| `weap_muz_shotgun` | `weap_core` | Muzzle flash, shotgun |  |
| `weap_muz_shotgun_alt` | `weap_core` | Muzzle flash, shotgun, variant |  |
| `weap_muz_smg_compensator` | `weap_core` | Muzzle flash, submachine gun, muzzle brake |  |
| `weap_muz_smg_compensator_2` | `weap_core` | Muzzle flash, submachine gun, muzzle brake |  |
| `weap_muz_speargun` | `weap_core` | Muzzle flash, speargun |  |
| `weap_muz_spray_plane_duster` | `weap_core` | Crop duster, spray | yes |
| `weap_muz_spray_plane_duster_1a` | `weap_core` | Crop duster, spray | yes |
| `weap_muz_spray_plane_duster_1b` | `weap_core` | Crop duster, spray | yes |
| `weap_muz_spray_plane_duster_1c` | `weap_core` | Crop duster, spray | yes |
| `weap_muz_spray_plane_duster_1d` | `weap_core` | Crop duster, spray | yes |
| `weap_muz_spray_sprayer_1a` | `weap_core` | Sprayer, spray | yes |
| `weap_muz_spray_sprayer_1e` | `weap_core` | Sprayer, spray | yes |
| `weap_muz_spray_spreader_manure` | `weap_core` | Manure spreader, spray | yes |
| `weap_muz_stungun` | `weap_core` | Muzzle flash, taser |  |
| `weap_muz_tank` | `weap_core` | Muzzle flash, tank |  |
| `weap_muz_underwater` | `weap_core` | Muzzle flash, underwater |  |
| `weap_muz_veh_apc_missile` | `weap_core` | Muzzle flash, armoured vehicle, missile |  |
| `weap_muz_veh_apc_rocket` | `weap_core` | Muzzle flash, armoured vehicle, rocket |  |
| `weap_muz_veh_turret` | `weap_core` | Weapon, muzzle flash, vehicle |  |
| `weap_tracer` | `weap_core` | Weapon, tracer | yes |
| `weap_tracer_blood` | `weap_core` | Tracer, blood | yes |
| `weap_tracer_buzzard` | `weap_core` | Weapon, tracer | yes |
| `weap_tracer_sniper` | `weap_core` | Tracer, sniper rifle | yes |
| `weap_tracer_stungun` | `weap_core` | Tracer, taser | yes |
| `weap_tracer_uw` | `weap_core` | Tracer, underwater | yes |

## With an animation

| Name | File | What it is | Loops |
|---|---|---|---|
| `ent_anm_arc_st_graffiti_super_paint_cloud` | `anm_arc_st` | Arcade game, Street Trash, graffiti, paint, cloud | yes |
| `ent_anm_arc_st_graffiti_super_paint_spray` | `anm_arc_st` | Arcade game, Street Trash, graffiti, paint, spray | yes |
| `ent_anm_arc_st_homeless_super_toxic_belch` | `anm_arc_st` | Arcade game, Street Trash, homeless man, toxic | yes |
| `ent_anm_arc_st_wrestler_super_charge_flame` | `anm_arc_st` | Arcade game, Street Trash, wrestler, flame | yes |
| `anm_blood_animal_bite` | `anm_blood` | Blood, animal, bite |  |
| `anm_blood_arterial_spray` | `anm_blood` | Blood, spray | yes |
| `anm_blood_drips` | `anm_blood` | Blood, drips | yes |
| `anm_blood_entry_melee_bladed_weapon` | `anm_blood` | Blood, melee hit, blade |  |
| `anm_blood_impact_bladed_weapon` | `anm_blood` | Blood, impact, blade |  |
| `anm_blood_impact_melee_blunt_metal` | `anm_blood` | Blood, impact, fighting, blunt object, metal |  |
| `anm_blood_neck_bite` | `anm_blood` | Blood, bite |  |
| `anm_blood_ped_splash_drips` | `anm_blood` | Blood, splash, drips | yes |
| `anm_blood_ped_splash_in` | `anm_blood` | Blood, splash, going into the water |  |
| `anm_blood_ped_splash_out` | `anm_blood` | Blood, splash, coming out of the water |  |
| `anm_blood_ped_splash_wade` | `anm_blood` | Blood, splash, wading | yes |
| `anm_blood_splash_loop` | `anm_blood` | Blood, splash, continuous | yes |
| `anm_blood_tiger_bite` | `anm_blood` | Blood, bite |  |
| `anm_blood_tiger_bite_blood_splash` | `anm_blood` | Blood, bite, splash |  |
| `anm_blood_underwater_blood_sharkbite` | `anm_blood` | Blood, underwater | yes |
| `anm_blood_water_struggle` | `anm_blood` | Blood, water, struggle | yes |
| `anm_blood_water_struggle_near` | `anm_blood` | Blood, water, struggle | yes |
| `anm_blood_water_struggle_wide` | `anm_blood` | Blood, water, struggle, wide | yes |
| `ent_anm_blood_impact_melee_blunt_head` | `anm_blood` | Blood, impact, fighting, blunt object, head |  |
| `anm_car_crash_debris` | `anm_car_crash` | Car, crash, debris |  |
| `anm_car_crash_impact` | `anm_car_crash` | Car, crash, impact |  |
| `anm_car_crash_metal_scrape` | `anm_car_crash` | Car, crash, metal, scrape | yes |
| `anm_car_crash_metal_scrape_trigger` | `anm_car_crash` | Car, crash, metal, scrape |  |
| `anm_car_crash_veh` | `anm_car_crash` | Car, crash | yes |
| `anm_car_crash_wheel_drift` | `anm_car_crash` | Car, crash, wheel | yes |
| `anm_car_wash_roller_spray` | `anm_car_wash` | Car wash, roller, spray | yes |
| `anm_car_wash_spray_foam` | `anm_car_wash` | Car wash, spray, foam | yes |
| `anm_car_wash_spray_rinse` | `anm_car_wash` | Car wash, spray | yes |
| `sp_anm_car_wash_roller_foam_splash` | `anm_car_wash` | Car wash, roller, foam, splash |  |
| `sp_anm_car_wash_spray_foam_splash` | `anm_car_wash` | Car wash, spray, foam, splash |  |
| `sp_anm_car_wash_water_drips` | `anm_car_wash` | Car wash, water, drips | yes |
| `anm_cec_vcs_grinder_sparks` | `anm_cec_vcs` | Grinder, sparks | yes |
| `anm_ci_safe_cracking_spray` | `anm_ci_sc` | Safe, spray | yes |
| `anm_clb_heli_downwash_dirt` | `anm_clb_heli` | Rotor wind, dirt, "Photo/Shoot" | yes |
| `anm_clb_heli_downwash_post` | `anm_clb_heli` | Rotor wind, afterwards, "Photo/Shoot" | yes |
| `anm_coll_kth_burried_chest_bubble` | `anm_coll_kth` | Bubble |  |
| `anm_coll_kth_burried_sand` | `anm_coll_kth` | Sand | yes |
| `anm_coll_proj_cars_bang_metal` | `anm_coll_proj_cars` | Projectile, impact, metal |  |
| `anm_com_deal_tunnel_exit_blast` | `anm_com_deal` | Tunnel, exit |  |
| `anm_com_deal_tunnel_exit_fire` | `anm_com_deal` | Tunnel, exit, fire | yes |
| `anm_com_deal_tunnel_exit_postblast` | `anm_com_deal` | Tunnel, exit | yes |
| `anm_com_deal_tunnel_exit_smolder` | `anm_com_deal` | Tunnel, exit, smouldering | yes |
| `anm_com_deal_tunnel_fireball` | `anm_com_deal` | Tunnel, fireball | yes |
| `anm_com_deal_tunnel_firepan` | `anm_com_deal` | Tunnel | yes |
| `sp_exp_smoke_trail` | `anm_com_deal` | Explosion, smoke trail |  |
| `anm_com_kbos_drugs_splash_drips` | `anm_com_kbos` | Drugs, splash, drips | yes |
| `anm_com_kbos_drugs_splash_out` | `anm_com_kbos` | Drugs, splash, coming out of the water |  |
| `anm_com_kbos_flare` | `anm_com_kbos` | Flare |  |
| `anm_com_kbos_jacuzzi_steam` | `anm_com_kbos` | Hot tub, steam | yes |
| `anm_com_kbos_power_washer` | `anm_com_kbos` | Pressure washer | yes |
| `anm_com_kbos_water_jacuzzi` | `anm_com_kbos` | Water, hot tub | yes |
| `anm_com_kbos_water_jacuzzi_surface` | `anm_com_kbos` | Water, hot tub, surface | yes |
| `anm_story0_com_kbos_bottle_drip` | `anm_com_kbos` | Bottle, drip | yes |
| `anm_story0_com_kbos_bottle_splash` | `anm_com_kbos` | Bottle, splash |  |
| `proj_trail_flare` | `anm_com_kbos` | Projectile, trail, flare | yes |
| `sp_anm_com_kbos_water_jacuzzi` | `anm_com_kbos` | Water, hot tub |  |
| `sp_tool_pressure_washer` | `anm_com_kbos` | Tool, pressure washer |  |
| `anm_cont_deal_lab_exp_lrg` | `anm_cont_deal` | Laboratory, explosion, large |  |
| `anm_cont_deal_lab_exp_sm` | `anm_cont_deal` | Laboratory, explosion |  |
| `anm_cont_deal_miss_beam_break` | `anm_cont_deal` | Beam, breaking |  |
| `anm_cont_deal_miss_ped_fall` | `anm_cont_deal` | Falling character |  |
| `anm_cont_deal_miss_ped_fall_debris` | `anm_cont_deal` | Falling character, debris |  |
| `sp_exp_smoke_trail` | `anm_cont_deal` | Explosion, smoke trail |  |
| `sp_exp_sparks_sm` | `anm_cont_deal` | Explosion, sparks |  |
| `anm_cont_kbos_nr_sink_pipe_drips` | `anm_cont_kbos_nr` | Sink, pipe, drips | yes |
| `anm_cont_kbos_nr_sink_pipe_runoff` | `anm_cont_kbos_nr` | Sink, pipe | yes |
| `anm_cont_kbos_nr_sink_plunge_drips` | `anm_cont_kbos_nr` | Sink, plunger, drips | yes |
| `anm_cont_kbos_nr_sink_plunge_splash` | `anm_cont_kbos_nr` | Sink, plunger, splash |  |
| `anm_csc_bdb_cr_smoke` | `anm_csc_bdb_cr` | Smoke | yes |
| `anm_csc_dreg_brk_valve_flames` | `anm_csc_dreg` | Breaking, valve, flames |  |
| `anm_csc_dreg_fire_container` | `anm_csc_dreg` | Fire, container | yes |
| `anm_csc_dreg_fire_container_broken` | `anm_csc_dreg` | Fire, container, broken | yes |
| `anm_csc_dreg_fire_container_intact` | `anm_csc_dreg` | Fire, container | yes |
| `anm_csc_dreg_fire_grd` | `anm_csc_dreg` | Fire, on the ground | yes |
| `anm_csc_dreg_fire_lrg` | `anm_csc_dreg` | Fire, large | yes |
| `anm_csc_dreg_fire_radial` | `anm_csc_dreg` | Fire, in a circle | yes |
| `anm_csc_dreg_fire_surface_wall` | `anm_csc_dreg` | Fire, surface, wall | yes |
| `anm_csc_dreg_fire_tyler_core` | `anm_csc_dreg` | Fire, core |  |
| `anm_csc_dreg_fire_tyler_limb` | `anm_csc_dreg` | Fire, limb |  |
| `anm_csc_dreg_fire_valve_shot` | `anm_csc_dreg` | Fire, valve | yes |
| `anm_csc_dreg_wrecked_fracking_tower` | `anm_csc_dreg` | Wrecked, tower | yes |
| `anm_csc_drt_cnvy_crash_dust` | `anm_csc_drt_cnvy` | Crash, dust, "Twist Wrist, Smash, Grab" | yes |
| `anm_csc_drt_cnvy_veg_debris_random` | `anm_csc_drt_cnvy` | Plant debris, "Twist Wrist, Smash, Grab" | yes |
| `anm_csc_dirt_final_blood_bul_exit` | `anm_csc_drt_final` | Dirt, blood, bullet going through |  |
| `anm_csc_drt_blood_gut_slash_loop` | `anm_csc_drt_final` | Blood, continuous | yes |
| `anm_csc_drt_final_blood_entry_knife` | `anm_csc_drt_final` | Blood, bullet impact, knife, "Hometown Heroes" |  |
| `anm_csc_drt_final_blood_impact_bladed_weapon` | `anm_csc_drt_final` | Blood, impact, blade, "Hometown Heroes" |  |
| `anm_csc_drt_final_dust_impact` | `anm_csc_drt_final` | Dust, impact, "Hometown Heroes" |  |
| `anm_csc_eco_final_sprunk_pour` | `anm_csc_eco_final` | Sprunk, pouring, "Dodo, Rise!" | yes |
| `anm_csc_eco_final_sprunk_splash` | `anm_csc_eco_final` | Sprunk, splash, "Dodo, Rise!" | yes |
| `anm_csc_eco_frack_post_smoke_column` | `anm_csc_eco_frack` | Smoke afterwards, column, "Twin Flames" | yes |
| `anm_csc_eco_frack_tank_exp` | `anm_csc_eco_frack` | Tank, explosion, "Twin Flames" |  |
| `anm_csc_eco_frack_tower_collision_sparks` | `anm_csc_eco_frack` | Tower, collision, sparks, "Twin Flames" |  |
| `anm_csc_eco_frack_tower_dust_impact` | `anm_csc_eco_frack` | Tower, dust, impact, "Twin Flames" |  |
| `anm_csc_eco_frack_tower_dust_trail` | `anm_csc_eco_frack` | Tower, dust trail, "Twin Flames" | yes |
| `anm_csc_eco_frack_tower_mud_burst_loop` | `anm_csc_eco_frack` | Tower, mud, burst, continuous, "Twin Flames" | yes |
| `anm_csc_eco_frack_tower_mud_exp` | `anm_csc_eco_frack` | Tower, mud, explosion, "Twin Flames" |  |
| `anm_story0_csc_eco_frack_portaloo` | `anm_csc_eco_frack` | Portable toilet, "Twin Flames" |  |
| `anm_story0_csc_eco_frack_portaloo_dust_fall` | `anm_csc_eco_frack` | Portable toilet, falling dust, "Twin Flames" |  |
| `anm_story0_csc_eco_frack_portaloo_foot_drip` | `anm_csc_eco_frack` | Portable toilet, footstep, drip, "Twin Flames" |  |
| `anm_story0_csc_eco_frack_portaloo_outer` | `anm_csc_eco_frack` | Portable toilet, outside, "Twin Flames" |  |
| `anm_story0_csc_eco_frack_portaloo_ped_drip` | `anm_csc_eco_frack` | Portable toilet, drip, "Twin Flames" |  |
| `sp_anm_csc_eco_frack_tank_exp_smoke_spark_trails` | `anm_csc_eco_frack` | Tank, explosion, smoke, spark, trails, "Twin Flames" |  |
| `sp_anm_csc_eco_frack_tank_exp_smoke_trail` | `anm_csc_eco_frack` | Tank, explosion, smoke trail, "Twin Flames" |  |
| `sp_anm_csc_eco_frack_tank_exp_spark_trails` | `anm_csc_eco_frack` | Tank, explosion, spark, trails, "Twin Flames" |  |
| `anm_csc_eco_monk_substance_contact` | `anm_csc_eco_monk` | Substance, contact, "Bring Out the Chimp" |  |
| `anm_csc_eco_monk_substance_drips` | `anm_csc_eco_monk` | Substance, drips, "Bring Out the Chimp" | yes |
| `anm_csc_eco_monk_substance_throw` | `anm_csc_eco_monk` | Substance, thrown, "Bring Out the Chimp" |  |
| `anm_csc_eco_fish_slap_guard` | `anm_csc_eco_whale` | Fish |  |
| `anm_csc_eco_whale_blood_drips` | `anm_csc_eco_whale` | Blood, drips, "Sisters of the Sea" | yes |
| `anm_csc_eco_whale_blood_splash` | `anm_csc_eco_whale` | Blood, splash, "Sisters of the Sea" |  |
| `anm_csc_eco_whale_manatee_vomit` | `anm_csc_eco_whale` | Manatee, vomit, "Sisters of the Sea" | yes |
| `anm_csc_eco_whale_ped_splash_out_bloody` | `anm_csc_eco_whale` | Splash, coming out of the water, blood, "Sisters of the Sea" |  |
| `anm_csc_eco_whale_ped_splash_out_huge_bloody` | `anm_csc_eco_whale` | Splash, coming out of the water, huge, blood, "Sisters of the Sea" |  |
| `anm_csc_eco_whale_ped_water_entry_surface_bloody` | `anm_csc_eco_whale` | Going into the water, surface, blood, "Sisters of the Sea" |  |
| `anm_csc_eco_whale_splash_in_aquatic_huge_bloody` | `anm_csc_eco_whale` | Splash, going into the water, huge, blood, "Sisters of the Sea" |  |
| `anm_csc_eco_whale_splash_out_aquatic_huge_bloody` | `anm_csc_eco_whale` | Splash, coming out of the water, huge, blood, "Sisters of the Sea" |  |
| `anm_css_eco_whale_fish_liquid_drip` | `anm_csc_eco_whale` | Whale, fish, drip | yes |
| `anm_csc_kth_chart_blood_uw` | `anm_csc_kth_chart` | Blood, underwater | yes |
| `anm_csc_kth_chart_disturb_plume_lrg` | `anm_csc_kth_chart` | Disturbed air, plume, large |  |
| `anm_csc_kth_chart_disturb_plume_sma` | `anm_csc_kth_chart` | Disturbed air, plume, small |  |
| `anm_csc_kth_chart_grate_disturb_edge_aft` | `anm_csc_kth_chart` | Grate, disturbed air, edge, at the stern |  |
| `anm_csc_kth_chart_grate_disturb_edge_forward` | `anm_csc_kth_chart` | Grate, disturbed air, edge |  |
| `anm_csc_kth_chart_grate_disturb_edge_port` | `anm_csc_kth_chart` | Grate, disturbed air, port edge |  |
| `anm_csc_kth_chart_grate_disturb_edge_starboard` | `anm_csc_kth_chart` | Grate, disturbed air, edge, starboard |  |
| `anm_csc_kth_chart_grate_disturb_primary` | `anm_csc_kth_chart` | Grate, disturbed air |  |
| `anm_csc_kth_chart_grate_disturb_secondary` | `anm_csc_kth_chart` | Grate, disturbed air, secondary |  |
| `anm_csc_kth_chart_grate_shifting` | `anm_csc_kth_chart` | Grate | yes |
| `anm_csc_kth_chart_ped_water_drips_contact` | `anm_csc_kth_chart` | Water, drips, contact | yes |
| `anm_csc_kth_chart_ped_water_drips_hands` | `anm_csc_kth_chart` | Water, drips | yes |
| `anm_csc_kth_chart_ped_water_drips_limbs` | `anm_csc_kth_chart` | Water, drips | yes |
| `anm_csc_kth_chart_ped_water_drips_tank` | `anm_csc_kth_chart` | Water, drips, tank | yes |
| `anm_csc_kth_chart_speargun_drop` | `anm_csc_kth_chart` | Speargun |  |
| `anm_csc_kth_chart_wood_splinter` | `anm_csc_kth_chart` | Wood, splinters |  |
| `anm_csc_kth_chart_wood_splinter_strong` | `anm_csc_kth_chart` | Wood, splinters |  |
| `anm_csc_kth_dp_container_splash` | `anm_csc_kth_dp` | Container, splash |  |
| `anm_csc_kth_dp_container_splash_alt` | `anm_csc_kth_dp` | Container, splash, variant |  |
| `anm_csc_kth_dp_container_splash_contact` | `anm_csc_kth_dp` | Container, splash, contact |  |
| `anm_csc_kth_dp_container_splash_secondary` | `anm_csc_kth_dp` | Container, splash, secondary | yes |
| `anm_csc_kth_dp_door_leak` | `anm_csc_kth_dp` | Door, leak | yes |
| `anm_csc_kth_dp_exp_underwater` | `anm_csc_kth_dp` | Explosion, underwater |  |
| `anm_csc_kth_dp_flames_lod` | `anm_csc_kth_dp` | Flames, distant version | yes |
| `anm_csc_kth_dp_flames_overhead` | `anm_csc_kth_dp` | Flames, overhead | yes |
| `anm_csc_kth_dp_flames_plume` | `anm_csc_kth_dp` | Flames, plume | yes |
| `anm_csc_kth_dp_flames_plume_alt` | `anm_csc_kth_dp` | Flames, plume, variant | yes |
| `anm_csc_kth_dp_flames_surface` | `anm_csc_kth_dp` | Flames, surface | yes |
| `anm_csc_kth_dp_ship_exp` | `anm_csc_kth_dp` | Ship, explosion |  |
| `anm_csc_kth_dp_smoke_lod` | `anm_csc_kth_dp` | Smoke, distant version | yes |
| `anm_csc_kth_dp_smoke_plume_lod` | `anm_csc_kth_dp` | Smoke, plume, distant version | yes |
| `sp_anm_csc_kth_dp_door_leak_splash` | `anm_csc_kth_dp` | Door, leak, splash |  |
| `sp_anm_story0_coa_ship_exp_splsh` | `anm_csc_kth_dp` | Explosion, "Operation Savage Glory" |  |
| `sp_exp_smoke_spark_trails` | `anm_csc_kth_dp` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `anm_csc_kth_dp` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `anm_csc_kth_dp` | Explosion, spark, trails |  |
| `anm_csc_mlm_wrhs_manifeststick` | `anm_csc_mlm_wrhs` | "Puff Puff Pass" |  |
| `anm_csc_mom_flip_blood_alligator_bite` | `anm_csc_mom_flip` | Blood, alligator, bite, "Mami Knows Best" |  |
| `anm_csc_mom_flip_blood_drip_loop` | `anm_csc_mom_flip` | Blood, drip, continuous, "Mami Knows Best" | yes |
| `anm_csc_mom_flip_blood_water_struggle` | `anm_csc_mom_flip` | Blood, water, struggle, "Mami Knows Best" | yes |
| `anm_csc_mom_flip_dust_tidy_stuff` | `anm_csc_mom_flip` | Dust, "Mami Knows Best" |  |
| `anm_csc_mom_flip_mia_water_struggle` | `anm_csc_mom_flip` | Water, struggle, "Mami Knows Best" | yes |
| `anm_csc_mom_flip_water_splash_out_aquatic` | `anm_csc_mom_flip` | Water, splash, coming out of the water, "Mami Knows Best" |  |
| `anm_csc_mom_msevn_dust_falling` | `anm_csc_mom_msven` | Dust, falling, "South Leonida Real Estate" |  |
| `anm_csc_mom_msevn_ground_dust` | `anm_csc_mom_msven` | Dust, "South Leonida Real Estate" |  |
| `anm_csc_mom_msevn_top_dust` | `anm_csc_mom_msven` | Top, dust, "South Leonida Real Estate" |  |
| `anm_csc_mom_msven_blood_impact_entry_machete` | `anm_csc_mom_msven` | Blood, hit |  |
| `anm_csc_mom_msven_dog_barking` | `anm_csc_mom_msven` | Dog barking |  |
| `anm_csc_mom_msven_dog_drool_trail` | `anm_csc_mom_msven` | Dog drool, trail | yes |
| `anm_csc_psp_launch_ramp_pyro` | `anm_csc_psp` | Launch ramp, stage fireworks | yes |
| `anm_csc_psp_launch_ramp_pyro_points` | `anm_csc_psp` | Launch ramp, stage fireworks | yes |
| `anm_csc_psp_launch_ramp_pyro_points_lead` | `anm_csc_psp` | Launch ramp, stage fireworks |  |
| `anm_csc_psp_pitch_bike_exp` | `anm_csc_psp` | Bike, explosion |  |
| `anm_csc_psp_pitch_bike_exp_post` | `anm_csc_psp` | Bike, explosion, afterwards |  |
| `anm_csc_psp_pitch_exhaust_flames` | `anm_csc_psp` | Exhaust, flames | yes |
| `anm_csc_psp_pitch_fire_water` | `anm_csc_psp` | Flames on the pitch, water | yes |
| `sp_exp_smoke_spears` | `anm_csc_psp` | Explosion, smoke, spears |  |
| `sp_exp_sparks_med` | `anm_csc_psp` | Explosion, sparks, medium |  |
| `sp_exp_sparks_sm` | `anm_csc_psp` | Explosion, sparks |  |
| `anm_csc_stu_party_ped_water_entry_submerge_bone` | `anm_csc_stu_party` | Going into the water, "The AudaCity" | yes |
| `anm_csc_stu_party_veh_water_entry_submerge_chassis` | `anm_csc_stu_party` | Going into the water, sinking, "The AudaCity" | yes |
| `anm_csc_stu_party_veh_water_entry_submerge_wheel` | `anm_csc_stu_party` | Going into the water, sinking, wheel, "The AudaCity" | yes |
| `anm_csc_stu_plane_bowl_cocaine` | `anm_csc_stu_plane` | Bowl, cocaine, "Catching a Whale" |  |
| `anm_csc_stu_plane_nose_cocaine` | `anm_csc_stu_plane` | Cocaine, "Catching a Whale" |  |
| `anm_csc_ysr_dbb_engine_leak_oil` | `anm_csc_ysr` | Engine, leak, oil | yes |
| `anm_csc_ysr_dbb_exp_grd_veh` | `anm_csc_ysr` | Explosion, on the ground |  |
| `anm_csc_ysr_dbb_exp_under_arch` | `anm_csc_ysr` | Explosion, under the arch |  |
| `anm_csc_ysr_dbb_fire_distortion` | `anm_csc_ysr` | Fire | yes |
| `anm_csc_ysr_dbb_fire_ignition` | `anm_csc_ysr` | Fire, catching fire |  |
| `anm_csc_ysr_dbb_fire_reflect` | `anm_csc_ysr` | Fire | yes |
| `anm_csc_ysr_dbb_fire_surface` | `anm_csc_ysr` | Fire, surface | yes |
| `anm_csc_ysr_dbb_fire_wreck_veh` | `anm_csc_ysr` | Fire, wreck | yes |
| `anm_csc_ysr_dbb_fire_wreck_veh_plume` | `anm_csc_ysr` | Fire, wreck, plume | yes |
| `anm_csc_ysr_dbb_smoke_int_car` | `anm_csc_ysr` | Smoke, car | yes |
| `anm_csc_ysr_dbb_smoke_under_arch` | `anm_csc_ysr` | Smoke, under the arch | yes |
| `exp_post_generic_med` | `anm_csc_ysr` | Explosion, afterwards, plain, medium |  |
| `sp_exp_smoke_spark_trails` | `anm_csc_ysr` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `anm_csc_ysr` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `anm_csc_ysr` | Explosion, spark, trails |  |
| `sp_petrol_splash` | `anm_csc_ysr` | Petrol, splash |  |
| `anm_css_ape_dust_pollen_boar_breathe` | `anm_css_ape` | Dust, pollen, boar | yes |
| `anm_css_ape_dust_pollen_breathe` | `anm_css_ape` | Dust, pollen | yes |
| `anm_css_ape_dust_pollen_linger` | `anm_css_ape` | Dust, pollen, lingering | yes |
| `anm_css_fmm_acid` | `anm_css_fmm` | Acid | yes |
| `anm_css_fmm_berry_drool` | `anm_css_fmm` | Drool | yes |
| `anm_css_fmm_berry_gore` | `anm_css_fmm` | Blood | yes |
| `anm_css_fmm_dust_door` | `anm_css_fmm` | Dust, door |  |
| `anm_css_fmm_dust_trail` | `anm_css_fmm` | Dust trail |  |
| `anm_css_fmm_grd_disturb_door` | `anm_css_fmm` | On the ground, disturbed air, door |  |
| `anm_css_fmm_grd_disturb_jump` | `anm_css_fmm` | On the ground, disturbed air |  |
| `anm_css_fmm_seagull_drool_trail` | `anm_css_fmm` | Drool, trail | yes |
| `anm_css_mistv_dust_wood_plank_fall` | `anm_css_mistv` | Dust, wood, plank, autumn leaves, "Trailer Park Photo" |  |
| `anm_css_mistv_dust_wood_plank_open` | `anm_css_mistv` | Dust, wood, plank coming away, "Trailer Park Photo" |  |
| `anm_css_mt_scv_window_schmutz` | `anm_css_mt_scv` | Window, Schmutz | yes |
| `anm_css_rmbdp_saliva_spit` | `anm_css_rmbdp` | Saliva, spit |  |
| `anm_css_sm_raid_chamber_body_bubbles` | `anm_css_sm_raid` | Chamber, body, bubbles | yes |
| `anm_css_sm_raid_chamber_breath_bubbles` | `anm_css_sm_raid` | Chamber, breath, bubbles | yes |
| `anm_css_sm_raid_chamber_flush` | `anm_css_sm_raid` | Chamber, flushing water | yes |
| `anm_css_sm_raid_chamber_surface` | `anm_css_sm_raid` | Chamber, surface | yes |
| `anm_css_surcrd_door_open_debris` | `anm_css_surcrd` | Door opening, debris, "Breaking and Entering Vol II" |  |
| `anm_css_surcrd_door_open_dust` | `anm_css_surcrd` | Door opening, dust, "Breaking and Entering Vol II" |  |
| `anm_css_surcrd_door_open_dust_ground` | `anm_css_surcrd` | Door opening, dust, "Breaking and Entering Vol II" |  |
| `anm_css_ufo_fire_ped_core` | `anm_css_ufo` | UFO, fire, core | yes |
| `anm_css_ufo_fire_ped_limb` | `anm_css_ufo` | UFO, fire, limb | yes |
| `anm_css_ufoara_ig3_bad_end_disinte` | `anm_css_ufo` | UFO, bad ending, disintegration |  |
| `anm_dis_bml_whale_exp` | `anm_dis` | Whale exploding | yes |
| `anm_dis_foy_face_drips` | `anm_dis` | Face, drips | yes |
| `anm_dis_foy_fountain` | `anm_dis` | Fountain | yes |
| `anm_dis_merman_spray` | `anm_dis` | Spray | yes |
| `anm_dis_srh_stash_dustfall` | `anm_dis` | Stash | yes |
| `anm_dis_srh_stash_ground_dust` | `anm_dis` | Stash, dust | yes |
| `anm_dis_ufo_electric_sparks` | `anm_dis` | UFO, electric sparks | yes |
| `sp_anm_dis_bml_whale_flesh` | `anm_dis` | Whale, flesh |  |
| `sp_anm_dis_bml_whale_int` | `anm_dis` | Whale |  |
| `sp_anm_dis_bml_whale_int_b` | `anm_dis` | Whale |  |
| `sp_anm_dis_foy_fountain_splash` | `anm_dis` | Fountain, splash |  |
| `sp_anm_dis_foy_mouth_splash` | `anm_dis` | Mouth, splash |  |
| `sp_anm_dis_ufo_electric_sparks` | `anm_dis` | UFO, electric sparks | yes |
| `sp_anm_dis_ufo_electric_sparks_trail_wide` | `anm_dis` | UFO, electric sparks, trail, wide |  |
| `sp_ent_electric_spark_trail` | `anm_dis` | Electric spark, trail | yes |
| `sp_ent_electric_spark_trail_wide` | `anm_dis` | Electric spark, trail, wide |  |
| `anm_discofav_van_shimmering` | `anm_discofav` | Van, shimmer | yes |
| `anm_discofav_van_shimmering_burst` | `anm_discofav` | Van, shimmer, burst |  |
| `anm_discofav_van_shimmering_post` | `anm_discofav` | Van, shimmer, afterwards |  |
| `anm_discomsd_ghost_dissipate` | `anm_discomsd` | Ghost, ghost |  |
| `anm_discomsd_ghost_haze` | `anm_discomsd` | Ghost, ghost, haze | yes |
| `anm_discowc_cannon_smoke` | `anm_discowc` | Cannon, smoke | yes |
| `anm_discowc_cannon_smoke_back` | `anm_discowc` | Cannon, smoke | yes |
| `anm_fire_arson_spread_lrg` | `anm_fire` | Fire, arson, spreading, large | yes |
| `anm_fire_arson_spread_sm` | `anm_fire` | Fire, arson, spreading | yes |
| `anm_fire_curtain_spread` | `anm_fire` | Fire, curtain, spreading | yes |
| `anm_fire_dj_pyro` | `anm_fire` | Fire, DJ, stage fireworks | yes |
| `anm_fire_dsl_condo_door` | `anm_fire` | Fire, flat, door | yes |
| `anm_fire_dsl_condo_floor` | `anm_fire` | Fire, flat, floor | yes |
| `anm_fire_dsl_condo_plume_crosstown` | `anm_fire` | Fire, flat, plume | yes |
| `anm_fire_dsl_condo_plume_littlecuba` | `anm_fire` | Fire, flat, plume | yes |
| `anm_fire_dsl_condo_plume_rockridge` | `anm_fire` | Fire, flat, plume | yes |
| `anm_fire_dsl_condo_plume_salton` | `anm_fire` | Fire, flat, plume | yes |
| `anm_fire_dsl_condo_plume_tequesta` | `anm_fire` | Fire, flat, plume | yes |
| `anm_fire_dsl_condo_win` | `anm_fire` | Fire, flat, window | yes |
| `anm_fire_dsl_condo_win_plume` | `anm_fire` | Fire, flat, window, plume | yes |
| `anm_fire_dsl_lockup_gate` | `anm_fire` | Fire, gate | yes |
| `anm_fire_dsl_lockup_gate_plume` | `anm_fire` | Fire, gate, plume | yes |
| `anm_fire_dsl_smoulder` | `anm_fire` | Fire, smouldering | yes |
| `anm_fire_dsl_trailer_win` | `anm_fire` | Fire, trailer, window | yes |
| `anm_fire_dsl_trailer_win_plume` | `anm_fire` | Fire, trailer, window, plume | yes |
| `anm_fire_dsl_trailer_win_plume_lrg` | `anm_fire` | Fire, trailer, window, plume, large | yes |
| `anm_fire_dtg_bonfire` | `anm_fire` | Bonfire | yes |
| `anm_fire_dtg_hand` | `anm_fire` | Fire, hand | yes |
| `anm_fire_dtg_linear` | `anm_fire` | Fire, in a line | yes |
| `anm_fire_dtg_pentagram` | `anm_fire` | Fire | yes |
| `anm_fire_dtg_tree` | `anm_fire` | Fire, tree | yes |
| `anm_fire_firecrackers_fuse` | `anm_fire` | Firecrackers, fuse | yes |
| `anm_fire_firework_burst` | `anm_fire` | Fire, firework, burst |  |
| `anm_fire_generic_area` | `anm_fire` | Fire, plain | yes |
| `anm_fire_generic_area_linear` | `anm_fire` | Fire, plain, in a line | yes |
| `anm_fire_generic_bottle_flair` | `anm_fire` | Fire, plain, bottle |  |
| `anm_fire_generic_bottle_flair_fuse` | `anm_fire` | Fire, plain, bottle, fuse | yes |
| `anm_fire_generic_falling_ember` | `anm_fire` | Fire, plain, falling, ember | yes |
| `anm_fire_generic_frame` | `anm_fire` | Fire, plain, frame | yes |
| `anm_fire_generic_lrg` | `anm_fire` | Fire, plain, large | yes |
| `anm_fire_generic_med` | `anm_fire` | Fire, plain, medium | yes |
| `anm_fire_generic_sma` | `anm_fire` | Fire, plain, small | yes |
| `anm_fire_generic_spread_linear` | `anm_fire` | Fire, plain, spreading, in a line | yes |
| `anm_fire_generic_spread_overhead` | `anm_fire` | Fire, plain, spreading, overhead | yes |
| `anm_fire_generic_spread_radial` | `anm_fire` | Fire, plain, spreading, in a circle | yes |
| `anm_fire_generic_spread_water` | `anm_fire` | Fire, plain, spreading, water | yes |
| `anm_fire_generic_surface` | `anm_fire` | Fire, plain, surface | yes |
| `anm_fire_generic_surface_wall` | `anm_fire` | Fire, plain, surface, wall | yes |
| `anm_fire_generic_tny` | `anm_fire` | Fire, plain | yes |
| `anm_fire_generic_tree` | `anm_fire` | Fire, plain, tree | yes |
| `anm_fire_generic_tree_falling_ember` | `anm_fire` | Fire, plain, tree, falling, ember | yes |
| `anm_fire_generic_win` | `anm_fire` | Fire, plain, window | yes |
| `anm_fire_glow` | `anm_fire` | Fire, glow | yes |
| `anm_fire_int_smoke` | `anm_fire` | Fire, smoke | yes |
| `anm_fire_landfill` | `anm_fire` | Fire, landfill | yes |
| `anm_fire_landfill_lod` | `anm_fire` | Fire, landfill, distant version | yes |
| `anm_fire_match_flame` | `anm_fire` | Fire, flame | yes |
| `anm_fire_smoke_bbq` | `anm_fire` | Fire, smoke, barbecue | yes |
| `anm_fire_smoke_plume` | `anm_fire` | Fire, smoke, plume | yes |
| `anm_fire_smoke_plume_arson` | `anm_fire` | Fire, smoke, plume, arson | yes |
| `anm_fire_sparkler` | `anm_fire` | Fire, sparkler | yes |
| `anm_fire_sugar_cane_field_linear` | `anm_fire` | Fire, sugar cane field, in a line | yes |
| `anm_fire_sugar_cane_field_smoke` | `anm_fire` | Fire, sugar cane field, smoke | yes |
| `anm_fog_volume` | `anm_fire` | Bank of fog | yes |
| `anm_fog_volume_area` | `anm_fire` | Bank of fog | yes |
| `anm_fog_volume_arson` | `anm_fire` | Bank of fog, arson | yes |
| `anm_fog_cooler` | `anm_fog` | Fog, cooler | yes |
| `anm_fog_cooler_pull` | `anm_fog` | Fog, cooler | yes |
| `anm_fog_machine_dir` | `anm_fog` | Fog, machine | yes |
| `anm_dst_food_egg` | `anm_food` | Breaking, food, egg |  |
| `anm_food_mixed_animal_feed` | `anm_food` | Food, animal, feed | yes |
| `anm_food_spill_fried_food_debris` | `anm_food` | Food, spill, debris | yes |
| `anm_animal_fight_dirt_dust` | `anm_generic` | Animal, dirt, dust | yes |
| `anm_animal_fight_fur_debris` | `anm_generic` | Animal, fur, debris | yes |
| `anm_blood_alligator_water_bite` | `anm_generic` | Blood, alligator, water, bite | yes |
| `anm_col_bang_generic_dust` | `anm_generic` | Impact, plain, dust |  |
| `anm_col_bang_veh_metal` | `anm_generic` | Impact, metal |  |
| `anm_crash_dust_trail` | `anm_generic` | Crash, dust trail | yes |
| `anm_dog_poop` | `anm_generic` | Dog mess |  |
| `anm_door_kick_dust` | `anm_generic` | Door, kick, dust |  |
| `anm_door_kick_wood_debris` | `anm_generic` | Door, kick, wood, debris |  |
| `anm_electric_spark` | `anm_generic` | Electric spark |  |
| `anm_electric_spark_light_switch` | `anm_generic` | Electric spark, light switch |  |
| `anm_gen_porto_exp` | `anm_generic` | Explosion |  |
| `anm_gen_tool_welding_sparks` | `anm_generic` | Tool, welding, sparks | yes |
| `anm_gen_veh_boat_bow_jetski` | `anm_generic` | Boat, bow wave, jet ski | yes |
| `anm_gen_veh_boat_bow_kayak` | `anm_generic` | Kayak, bow wave | yes |
| `anm_gen_veh_stunt_crash_roll_debris` | `anm_generic` | Crash, rolling over, debris | yes |
| `anm_generic_int_smoke` | `anm_generic` | Plain, smoke | yes |
| `anm_generic_null` | `anm_generic` | Plain, empty effect |  |
| `anm_generic_null_loop` | `anm_generic` | Plain, empty effect, continuous | yes |
| `anm_generic_wood_debris_dust` | `anm_generic` | Plain, wood, debris, dust |  |
| `anm_glass_shatter` | `anm_generic` | Glass, shattering |  |
| `anm_metal_friction_sparks` | `anm_generic` | Metal, sparks |  |
| `anm_pigeon_feed` | `anm_generic` | Pigeon, feed |  |
| `anm_pigeon_feed_dust` | `anm_generic` | Pigeon, feed, dust |  |
| `anm_scrape_sparks_loop` | `anm_generic` | Scrape, sparks, continuous | yes |
| `anm_veh_air_downwash` | `anm_generic` | Vehicle, rotor wind | yes |
| `anm_veh_boat_bow` | `anm_generic` | Boat, bow wave | yes |
| `anm_veh_debris_random` | `anm_generic` | Vehicle, debris | yes |
| `anm_veh_scrape_sparks_loop` | `anm_generic` | Scrape, sparks, continuous | yes |
| `anm_weap_muz_mg_amplified` | `anm_generic` | Weapon, muzzle flash |  |
| `anm_weap_tracer_stungun` | `anm_generic` | Tracer, taser | yes |
| `anm_wheel_skid` | `anm_generic` | Wheel, skid | yes |
| `anm_wheel_skid_dense` | `anm_generic` | Wheel, skid, dense | yes |
| `anm_wheel_smoke_bike` | `anm_generic` | Wheel, smoke, bike | yes |
| `sp_ent_electric_spark_trail` | `anm_generic` | Electric spark, trail | yes |
| `anm_hangouts_serve_seasoning` | `anm_hangouts` | Seasoning |  |
| `anm_hangouts_serve_seasoning_loop` | `anm_hangouts` | Seasoning, continuous | yes |
| `anm_hangouts_smoke_bbq` | `anm_hangouts` | Smoke, barbecue | yes |
| `anm_hangouts_smoke_bbq_flip` | `anm_hangouts` | Smoke, barbecue |  |
| `anm_hangouts_smoke_bbq_press` | `anm_hangouts` | Smoke, pressing meat on the barbecue |  |
| `anm_ie_atmrob_bang_dust` | `anm_ie_atmrob` | Cash machine torn out, impact, dust |  |
| `anm_ie_atmrob_engine_smoke` | `anm_ie_atmrob` | Cash machine torn out, engine, smoke | yes |
| `anm_ie_atmrob_sparks` | `anm_ie_atmrob` | Cash machine torn out, sparks | yes |
| `anm_ie_atmrob_wheel_smoke` | `anm_ie_atmrob` | Cash machine torn out, wheel, smoke | yes |
| `anm_ie_bb_digging` | `anm_ie_bb` | Digging |  |
| `anm_ie_bb_digging_dust` | `anm_ie_bb` | Digging, dust | yes |
| `anm_ie_veh_win_brk` | `anm_ie_bw` | Vehicle, window breaking |  |
| `anm_ie_veh_win_brk_interior` | `anm_ie_bw` | Window breaking, interior |  |
| `anm_ie_crmfl_door_break` | `anm_ie_crmfl` | Floor giving way, door, breaking |  |
| `anm_ie_crmfl_dust_falling` | `anm_ie_crmfl` | Floor giving way, dust, falling | yes |
| `anm_ie_crmfl_falling_impact` | `anm_ie_crmfl` | Floor giving way, falling, impact |  |
| `sp_anm_ie_crmfl_dust_falling` | `anm_ie_crmfl` | Floor giving way, dust, falling |  |
| `anm_ie_crr_smoking_vape_exhale` | `anm_ie_crr` | Smoking, vape, breathing out smoke |  |
| `anm_ie_db_burnout` | `anm_ie_db` | Burnout | yes |
| `anm_ie_db_tire_smoke` | `anm_ie_db` | Tyre, smoke | yes |
| `anm_ie_dt_glass_smash` | `anm_ie_dt` | Glass, smashing |  |
| `anm_ie_dt_glass_smash_delayed` | `anm_ie_dt` | Glass, smashing |  |
| `anm_ie_dt_wheel_smoke` | `anm_ie_dt` | Wheel, smoke | yes |
| `anm_ie_dtmel_drink_spill` | `anm_ie_dtmel` | Drunk looking for a fight, drink, spill |  |
| `anm_ie_el_engine_fire` | `anm_ie_el` | Engine, fire | yes |
| `anm_ie_el_plane_crash` | `anm_ie_el` | Plane, crash |  |
| `anm_ie_geocacher_sand_dig` | `anm_ie_geocache` | Sand | yes |
| `anm_ie_gfu_ped_fire` | `anm_ie_gfu` | Petrol pump accident, fire |  |
| `anm_ie_gfu_petrol_pool` | `anm_ie_gfu` | Petrol pump accident, pool of petrol | yes |
| `anm_ie_gfu_petrol_spray_nozzle` | `anm_ie_gfu` | Petrol pump accident, petrol, spray, nozzle | yes |
| `anm_ie_gfu_petrol_spray_nozzle_spawner_splash` | `anm_ie_gfu` | Petrol pump accident, petrol, spray, nozzle, splash |  |
| `sp_anm_ie_gfu_petrol_spray_nozzle_data_volume` | `anm_ie_gfu` | Petrol pump accident, petrol, spray, nozzle | yes |
| `anm_ie_haufw_dissipation` | `anm_ie_haufw` | Haunted motorway, fading away |  |
| `anm_ie_hauwh_atk_appear_smoke_burst` | `anm_ie_hauwh` | Haunted warehouse, appearing, smoke, burst |  |
| `anm_ie_hauwh_atk_appear_smoke_burst_crouch` | `anm_ie_hauwh` | Haunted warehouse, appearing, smoke, burst |  |
| `anm_ie_hauwh_atk_disappear_smoke_burst_j` | `anm_ie_hauwh` | Haunted warehouse, vanishing, smoke, burst |  |
| `anm_ie_hauwh_atk_disappear_smoke_burst_l` | `anm_ie_hauwh` | Haunted warehouse, vanishing, smoke, burst |  |
| `anm_ie_hauwh_blackflies` | `anm_ie_hauwh` | Haunted warehouse, black flies | yes |
| `anm_ie_hauwh_blackflies_room` | `anm_ie_hauwh` | Haunted warehouse, black flies | yes |
| `anm_ie_hauwh_blood_impact` | `anm_ie_hauwh` | Haunted warehouse, blood, impact |  |
| `anm_ie_hauwh_brk_brick` | `anm_ie_hauwh` | Haunted warehouse, breaking, brick |  |
| `anm_ie_hauwh_demon_explode_head` | `anm_ie_hauwh` | Haunted warehouse, demon, exploding, head |  |
| `anm_ie_hauwh_demon_explode_limb` | `anm_ie_hauwh` | Haunted warehouse, demon, exploding, limb |  |
| `anm_ie_hauwh_demon_explode_splatter` | `anm_ie_hauwh` | Haunted warehouse, demon, exploding |  |
| `anm_ie_hauwh_demon_explode_torso` | `anm_ie_hauwh` | Haunted warehouse, demon, exploding, torso |  |
| `anm_ie_hauwh_fire_circle` | `anm_ie_hauwh` | Haunted warehouse, fire | yes |
| `anm_ie_hauwh_fire_circle_trigger` | `anm_ie_hauwh` | Haunted warehouse, fire | yes |
| `anm_ie_hauwh_fire_linear` | `anm_ie_hauwh` | Haunted warehouse, fire, in a line | yes |
| `anm_ie_hauwh_fire_linear_trigger` | `anm_ie_hauwh` | Haunted warehouse, fire, in a line |  |
| `anm_ie_hauwh_fire_ped` | `anm_ie_hauwh` | Haunted warehouse, fire | yes |
| `anm_ie_hauwh_glowing_eyes_proj` | `anm_ie_hauwh` | Haunted warehouse, glowing eyes, projectile | yes |
| `anm_ie_hauwh_glowing_eyes_sprite` | `anm_ie_hauwh` | Haunted warehouse, glowing eyes | yes |
| `anm_ie_hauwh_liquid_puke` | `anm_ie_hauwh` | Haunted warehouse, vomit |  |
| `anm_ie_hauwh_poping_eyes_blood_loop` | `anm_ie_hauwh` | Haunted warehouse, blood, continuous | yes |
| `anm_ie_hha_dye_smk_bag` | `anm_ie_hha` | Dye pack going off, dye, smoke, bag | yes |
| `anm_ie_hha_dye_smk_ped` | `anm_ie_hha` | Dye pack going off, dye, smoke | yes |
| `anm_ie_hha_dye_smk_veh_exterior` | `anm_ie_hha` | Dye pack going off, dye, smoke, exterior | yes |
| `anm_ie_hha_dye_smk_veh_interior` | `anm_ie_hha` | Dye pack going off, dye, smoke, interior | yes |
| `anm_dust_drugs_cocaine_snort` | `anm_ie_lgtow` | Dust, drugs, cocaine | yes |
| `anm_dust_drugs_cocaine_snort_falling` | `anm_ie_lgtow` | Dust, drugs, cocaine, falling | yes |
| `anm_ie_ndp_liquid_puke` | `anm_ie_ndp` | Drunk party-goers, vomit |  |
| `anm_ie_ndp_liquid_puke_spit` | `anm_ie_ndp` | Drunk party-goers, vomit, spit |  |
| `anm_ie_od_liquid_puke` | `anm_ie_od` | Vomit |  |
| `anm_ie_pa_bong_water_pour` | `anm_ie_pa` | Bong, water, pouring | yes |
| `sp_anm_ie_pa_bong_water_pour` | `anm_ie_pa` | Bong, water, pouring |  |
| `anm_ie_sepco_speaker_short_circuit_spark` | `anm_ie_sepco` | Quarrelling couple, speaker, short, spark |  |
| `anm_ie_sexrb_ped_fire` | `anm_ie_sexrb` | Robots breaking loose, fire |  |
| `anm_ie_sexrb_spark_crackle` | `anm_ie_sexrb` | Robots breaking loose, spark, crackling | yes |
| `sp_ent_electric_spark_crackle` | `anm_ie_sexrb` | Electric spark, crackling |  |
| `anm_ie_snatcher_smoke_bomb_poof` | `anm_ie_snatcher` | Snatch thief, smoke, bomb |  |
| `anm_ie_sr_door_dust` | `anm_ie_sr` | Door, dust |  |
| `anm_ie_sr_garage_grd_dust` | `anm_ie_sr` | Garage, on the ground, dust | yes |
| `anm_ie_sr_garage_sparks` | `anm_ie_sr` | Garage, sparks |  |
| `anm_ie_bear_slash_attack` | `anm_ie_stahk` | Bear attack, attack |  |
| `anm_ie_sthak_blood_bear_bite` | `anm_ie_stahk` | Hiker attacked by a bear, blood, bear, bite |  |
| `anm_ie_trapf_fire_bonnet` | `anm_ie_trapf` | Driver trapped in a fire, fire, bonnet | yes |
| `anm_ie_trapf_fire_int` | `anm_ie_trapf` | Driver trapped in a fire, fire | yes |
| `anm_ie_trapf_fire_panel` | `anm_ie_trapf` | Driver trapped in a fire, fire, panel | yes |
| `anm_ie_trapf_fire_win` | `anm_ie_trapf` | Driver trapped in a fire, fire, window | yes |
| `anm_ie_trapf_fire_windshield` | `anm_ie_trapf` | Driver trapped in a fire, fire, windscreen | yes |
| `anm_ie_trapf_fire_wrecked_window` | `anm_ie_trapf` | Driver trapped in a fire, fire, wrecked, window | yes |
| `anm_ie_trapf_leak_oil` | `anm_ie_trapf` | Driver trapped in a fire, leak, oil | yes |
| `anm_ie_trapf_leak_rad` | `anm_ie_trapf` | Driver trapped in a fire, leak, radiator | yes |
| `anm_ie_trapf_smoke_grille` | `anm_ie_trapf` | Driver trapped in a fire, smoke, grille | yes |
| `anm_ie_trapf_smoke_panelshut` | `anm_ie_trapf` | Driver trapped in a fire, smoke, bonnet closed | yes |
| `anm_ie_trapf_under_arch` | `anm_ie_trapf` | Driver trapped in a fire, under the arch | yes |
| `anm_ie_trapf_under_arch_fire` | `anm_ie_trapf` | Driver trapped in a fire, under the arch, fire | yes |
| `sp_veh_wreck_fire_grd` | `anm_ie_trapf` | Wreck, fire, on the ground |  |
| `anm_ie_trnkp_python_blood_drip` | `anm_ie_trnkp` | Python in the boot, python, blood, drip | yes |
| `anm_ie_trnkp_python_blood_drip_loop` | `anm_ie_trnkp` | Python in the boot, python, blood, drip, continuous | yes |
| `anm_ie_trnkp_python_blood_splash` | `anm_ie_trnkp` | Python in the boot, python, blood, splash |  |
| `anm_ie_ufo_crash` | `anm_ie_ufo` | UFO, crash | yes |
| `anm_ie_ufo_crash_exp` | `anm_ie_ufo` | UFO, crash, explosion |  |
| `anm_ie_ufo_electric_fire` | `anm_ie_ufo` | UFO, electric, fire |  |
| `anm_ie_ufo_electric_shock` | `anm_ie_ufo` | UFO, electric, shock | yes |
| `anm_ie_ufo_electric_shock_smoke` | `anm_ie_ufo` | UFO, electric, shock, smoke | yes |
| `anm_ie_ufo_fire_wreck` | `anm_ie_ufo` | UFO, fire, wreck | yes |
| `sp_anm_ie_ufo_electric_shock` | `anm_ie_ufo` | UFO, electric, shock | yes |
| `sp_exp_smoke_thick_trail` | `anm_ie_ufo` | Explosion, smoke, thick, trail |  |
| `sp_exp_smoke_trail` | `anm_ie_ufo` | Explosion, smoke trail |  |
| `anm_igm_blood_entry` | `anm_ig_media` | Blood, bullet impact |  |
| `anm_igm_coldroom_breath` | `anm_ig_media` | Cold room, breath |  |
| `anm_igm_confetti` | `anm_ig_media` | Confetti | yes |
| `anm_igm_debris` | `anm_ig_media` | Debris |  |
| `anm_igm_glass_shatter` | `anm_ig_media` | Glass, shattering |  |
| `anm_igm_impact_flowers` | `anm_ig_media` | Impact, flowers |  |
| `anm_igm_saliva_spit` | `anm_ig_media` | Saliva, spit |  |
| `anm_igm_smoke_int_car` | `anm_ig_media` | Smoke, car | yes |
| `anm_igm_smoking_vape` | `anm_ig_media` | Smoking, vape |  |
| `anm_igm_smoking_vape_exhale_mth` | `anm_ig_media` | Smoking, vape, smoke from the mouth |  |
| `anm_igm_smoking_vape_exhale_nse` | `anm_ig_media` | Smoking, vape, smoke from the nose |  |
| `anm_igm_soap_spray` | `anm_ig_media` | Soap, spray |  |
| `anm_igm_sunscreen_spray` | `anm_ig_media` | Sunscreen, spray |  |
| `anm_igm_water_pour` | `anm_ig_media` | Water, pouring | yes |
| `anm_igm_water_splash` | `anm_ig_media` | Water, splash | yes |
| `anm_bathing_bubbles_forearm` | `anm_liquid` | Bathing, bubbles | yes |
| `anm_bathing_bubbles_head` | `anm_liquid` | Bathing, bubbles, head | yes |
| `anm_bathing_bubbles_torso` | `anm_liquid` | Bathing, bubbles, torso | yes |
| `anm_bathing_bubbles_upperarm` | `anm_liquid` | Bathing, bubbles | yes |
| `anm_liquid_blood_spit` | `anm_liquid` | Blood, spit |  |
| `anm_liquid_drip_generic` | `anm_liquid` | Drip, plain | yes |
| `anm_liquid_faucet_bath` | `anm_liquid` | Faucet, bath | yes |
| `anm_liquid_faucet_sink` | `anm_liquid` | Faucet, sink | yes |
| `anm_liquid_faucet_sink_bubbles` | `anm_liquid` | Faucet, sink, bubbles | yes |
| `anm_liquid_froth_bottle_beer` | `anm_liquid` | Froth, bottle, beer |  |
| `anm_liquid_froth_bottle_champagne_open` | `anm_liquid` | Froth, bottle, opening champagne | yes |
| `anm_liquid_froth_can` | `anm_liquid` | Froth, can |  |
| `anm_liquid_leak_acid` | `anm_liquid` | Leak, acid | yes |
| `anm_liquid_mist_bottle` | `anm_liquid` | Mist, bottle |  |
| `anm_liquid_pour_generic` | `anm_liquid` | Pouring, plain | yes |
| `anm_liquid_pour_generic_high` | `anm_liquid` | Pouring, plain, high | yes |
| `anm_liquid_puke` | `anm_liquid` | Vomit |  |
| `anm_liquid_puke_cat` | `anm_liquid` | Vomit, cat |  |
| `anm_liquid_puke_dog` | `anm_liquid` | Liquid, dog vomit |  |
| `anm_liquid_puke_spit` | `anm_liquid` | Vomit, spit |  |
| `anm_liquid_puke_splash` | `anm_liquid` | Vomit, splash |  |
| `anm_liquid_sink_pipe_drips` | `anm_liquid` | Sink, pipe, drips | yes |
| `anm_liquid_sink_pipe_runoff` | `anm_liquid` | Sink, pipe | yes |
| `anm_liquid_sink_plunge_bubbles` | `anm_liquid` | Sink, plunger, bubbles |  |
| `anm_liquid_sink_plunge_drips` | `anm_liquid` | Sink, plunger, drips | yes |
| `anm_liquid_sink_plunge_gunk` | `anm_liquid` | Sink, plunger | yes |
| `anm_liquid_sink_plunge_jet` | `anm_liquid` | Sink, plunger, jet |  |
| `anm_liquid_sink_plunge_splash` | `anm_liquid` | Sink, plunger, splash |  |
| `anm_liquid_slush_pour_generic` | `anm_liquid` | Slush, pouring, plain | yes |
| `anm_liquid_spill_bottle_beer` | `anm_liquid` | Spill, bottle, beer |  |
| `anm_liquid_spill_generic_cup` | `anm_liquid` | Spill, plain, cup | yes |
| `anm_liquid_spill_ketchup_cup` | `anm_liquid` | Spill, ketchup, cup | yes |
| `anm_liquid_splash_in_can` | `anm_liquid` | Splash, going into the water, can |  |
| `anm_liquid_spray_bottle_champagne` | `anm_liquid` | Spray of liquid, bottle, champagne | yes |
| `anm_liquid_spray_bottle_champagne_open` | `anm_liquid` | Spray of liquid, bottle, opening champagne |  |
| `anm_liquid_spray_bottle_champagne_shake` | `anm_liquid` | Spray of liquid, bottle, champagne | yes |
| `anm_liquid_spray_hose` | `anm_liquid` | Spray of liquid, hose | yes |
| `anm_liquid_spurt` | `anm_liquid` | Liquid, spurt |  |
| `anm_liquid_wash_drips_face_female` | `anm_liquid` | Washing, drips, face | yes |
| `anm_liquid_wash_drips_face_male` | `anm_liquid` | Washing, drips, face | yes |
| `anm_liquid_wash_drips_hand_left` | `anm_liquid` | Washing, drips, hand, left | yes |
| `anm_liquid_wash_drips_hand_right` | `anm_liquid` | Washing, drips, hand, right | yes |
| `anm_liquid_wash_spit` | `anm_liquid` | Washing, spit |  |
| `anm_liquid_wash_splash_contact` | `anm_liquid` | Washing, splash, contact | yes |
| `anm_liquid_water_shower` | `anm_liquid` | Water, shower | yes |
| `anm_liquid_water_splash` | `anm_liquid` | Water, splash | yes |
| `anm_ped_human_urinate` | `anm_liquid` | Person, urine | yes |
| `anm_ped_human_urinate_bubbles` | `anm_liquid` | Person, urine, bubbles | yes |
| `sp_anm_liquid_splash` | `anm_liquid` | Liquid, splash |  |
| `sp_anm_liquid_spray_bottle_champagne` | `anm_liquid` | Spray of liquid, bottle, champagne |  |
| `sp_water_streaks_splash_small` | `anm_liquid` | Water, streaks, splash, small |  |
| `anm_nie_pbf_fire_pallet_embers` | `anm_nie_pbf` | Fire, pallet, embers |  |
| `anm_nie_pi_sunscreen_spray` | `anm_nie_pi` | Sunscreen, spray | yes |
| `anm_nie_pm_ssw_fire_extinguisher` | `anm_nie_pm` | Fire extinguisher | yes |
| `sp_anm_nie_pm_ssw_fire_extinguisher` | `anm_nie_pm` | Fire extinguisher |  |
| `anm_nie_sho_dbr_engine_fire` | `anm_nie_sho` | Engine, fire | yes |
| `anm_nie_sho_dbr_engine_fire_ignition` | `anm_nie_sho` | Engine, fire, catching fire |  |
| `anm_nie_sho_dbr_engine_smoke` | `anm_nie_sho` | Engine, smoke | yes |
| `anm_nie_tjp_cup_beer_spill` | `anm_nie_tjp` | Cup, beer, spill |  |
| `anm_paper_cash_falling` | `anm_paper` | Paper, cash, falling | yes |
| `anm_paper_cash_make_it_rain` | `anm_paper` | Banknotes thrown in the air | yes |
| `anm_paper_cash_make_it_rain_v2` | `anm_paper` | Banknotes thrown in the air | yes |
| `anm_paper_cash_make_it_rain_v3` | `anm_paper` | Banknotes thrown in the air | yes |
| `anm_paper_cash_thrown` | `anm_paper` | Paper, cash |  |
| `anm_puz_bw_sh_sparks_light` | `anm_puz` | Mini-game, sparks, light |  |
| `anm_puz_bw_sh_sparks_monitor` | `anm_puz` | Mini-game, sparks, monitor |  |
| `sp_ent_electric_spark_faint` | `anm_puz` | Electric spark, faint |  |
| `anm_puz_coh_dt_boss_explo` | `anm_puz_coh_dt` | Mini-game, boss, explosion |  |
| `anm_puz_coh_dt_boss_lava_drips` | `anm_puz_coh_dt` | Mini-game, boss, lava, drips | yes |
| `anm_puz_coh_dt_boss_lava_spurt` | `anm_puz_coh_dt` | Mini-game, boss, lava, spurt |  |
| `sp_anm_puz_coh_dt_boss_explo_trails` | `anm_puz_coh_dt` | Mini-game, boss, explosion, trails |  |
| `sp_anm_puz_coh_dt_boss_lava_spurts` | `anm_puz_coh_dt` | Mini-game, boss, lava, spurt | yes |
| `sp_exp_smoke_trail` | `anm_puz_coh_dt` | Explosion, smoke trail |  |
| `anm_puz_kk_pepper_spray` | `anm_puz_kk` | Pepper spray | yes |
| `anm_puzz_substn_lightning` | `anm_puzz_substn` | Mini-game, electrical substation, lightning | yes |
| `anm_puzz_substn_lightning_arc` | `anm_puzz_substn` | Mini-game, electrical substation, lightning, electric arc | yes |
| `anm_puzz_substn_lightning_single` | `anm_puzz_substn` | Mini-game, electrical substation, lightning, single | yes |
| `anm_puzz_substn_lightning_static` | `anm_puzz_substn` | Mini-game, electrical substation, lightning | yes |
| `anm_puzz_substn_malibu_clb_lightning_static` | `anm_puzz_substn` | Mini-game, electrical substation, lightning | yes |
| `anm_puzz_substn_malibu_clb_portal_start` | `anm_puzz_substn` | Mini-game, electrical substation, portal, start | yes |
| `anm_puzz_substn_portal` | `anm_puzz_substn` | Mini-game, electrical substation, portal | yes |
| `anm_puzz_substn_portal_lightning` | `anm_puzz_substn` | Mini-game, electrical substation, portal, lightning | yes |
| `anm_puzz_substn_portal_malibu_clb` | `anm_puzz_substn` | Mini-game, electrical substation, portal | yes |
| `anm_puzz_substn_region_wind_debris` | `anm_puzz_substn` | Mini-game, electrical substation, background, blown debris | yes |
| `anm_puzz_substn_swirling_debris` | `anm_puzz_substn` | Mini-game, electrical substation, debris | yes |
| `sp_lightning_branches_trail` | `anm_puzz_substn` | Lightning, branches, trail |  |
| `sp_lightning_branches_trail_small` | `anm_puzz_substn` | Lightning, branches, trail, small |  |
| `sp_lightning_core` | `anm_puzz_substn` | Lightning, core |  |
| `sp_lightning_sparks` | `anm_puzz_substn` | Lightning, sparks |  |
| `sp_region_debris_dust_swirl_lighter` | `anm_puzz_substn` | Background, debris, dust, swirl, lighter |  |
| `anm_sec_lm_ghost_haze` | `anm_sec_lm` | Ghost, haze | yes |
| `anm_short1_merc_st_fire` | `anm_short1_merc_st` | Short, fire | yes |
| `anm_short1_merc_st_fire_lrg` | `anm_short1_merc_st` | Short, fire, large | yes |
| `anm_short1_merc_st_fire_main` | `anm_short1_merc_st` | Short, fire | yes |
| `anm_short1_merc_st_fire_wall` | `anm_short1_merc_st` | Short, fire, wall | yes |
| `anm_dust_int` | `anm_smoke` | Dust | yes |
| `anm_dust_motes` | `anm_smoke` | Dust, specks | yes |
| `anm_smoke_drug_cooking` | `anm_smoke` | Smoke, drug | yes |
| `anm_smoking_cig` | `anm_smoke` | Smoking, cigarette | yes |
| `anm_smoking_cigar` | `anm_smoke` | Smoking, cigar | yes |
| `anm_solder_smoke` | `anm_smoke` | Smoke | yes |
| `anm_steam_drink_hot` | `anm_smoke` | Steam, drink, hot | yes |
| `anm_steam_food_hot` | `anm_smoke` | Steam, food, hot | yes |
| `anm_steam_shower` | `anm_smoke` | Steam, shower | yes |
| `anm_steam_vent_round_timelapse` | `anm_smoke` | Steam, vent, round | yes |
| `anm_wheel_burnout_hard` | `anm_smoke` | Wheel, burnout, hard | yes |
| `anm_wheel_burnout_hard_custom` | `anm_smoke` | Wheel, burnout, hard | yes |
| `anm_wheel_skid_hard` | `anm_smoke` | Wheel, skid, hard | yes |
| `anm_story0_ah_at_bang_concrete` | `anm_story0_ah_at` | Impact, concrete |  |
| `anm_story0_ah_at_col_bang_looped_concrete` | `anm_story0_ah_at` | Impact, concrete | yes |
| `anm_story0_ah_at_col_bang_veh` | `anm_story0_ah_at` | Impact, vehicle |  |
| `anm_story0_ah_at_col_filler_dust` | `anm_story0_ah_at` | Impact, dust | yes |
| `anm_story0_ah_at_col_scrape_metal` | `anm_story0_ah_at` | Impact, scrape, metal | yes |
| `anm_story0_ah_at_dog_urinate` | `anm_story0_ah_at` | Dog, urine |  |
| `anm_story0_ah_at_dog_urinate_splash` | `anm_story0_ah_at` | Dog, urine, splash | yes |
| `anm_story0_ah_at_dumpster_dust` | `anm_story0_ah_at` | Dumpster, dust |  |
| `anm_story0_ah_at_dust_falling` | `anm_story0_ah_at` | Dust, falling |  |
| `anm_story0_ah_at_pileup_smoke_plume` | `anm_story0_ah_at` | Smoke, plume | yes |
| `anm_story0_ah_at_swat_col_scrape_debris` | `anm_story0_ah_at` | SWAT team, impact, scrape, debris | yes |
| `anm_story0_ah_at_swat_col_scrape_metal` | `anm_story0_ah_at` | SWAT team, impact, scrape, metal | yes |
| `anm_story0_ah_at_swat_dust_collision` | `anm_story0_ah_at` | SWAT team, dust, collision |  |
| `anm_story0_ah_at_swat_dust_impact` | `anm_story0_ah_at` | SWAT team, dust, impact |  |
| `anm_story0_ah_at_swat_dust_trail` | `anm_story0_ah_at` | SWAT team, dust trail | yes |
| `anm_story0_ah_at_swat_wood_debris` | `anm_story0_ah_at` | SWAT team, wood, debris |  |
| `anm_story0_ah_at_tanker_fire_dir` | `anm_story0_ah_at` | Tanker, fire | yes |
| `anm_story0_ah_at_tanker_fire_ignition` | `anm_story0_ah_at` | Tanker, fire, catching fire | yes |
| `anm_story0_ah_at_tanker_fire_radial` | `anm_story0_ah_at` | Tanker, fire, in a circle | yes |
| `anm_story0_ah_at_tanker_smoke_plume` | `anm_story0_ah_at` | Tanker, smoke, plume | yes |
| `sp_anm_liquid_splash` | `anm_story0_ah_at` | Liquid, splash |  |
| `anm_story0_ah_fin_boss_death` | `anm_story0_ah_fin` | Boss, death |  |
| `anm_story0_ah_fin_bul_entry_glass` | `anm_story0_ah_fin` | Bullet impact, glass |  |
| `anm_story0_ah_fin_coffee_spill` | `anm_story0_ah_fin` | Coffee, spill |  |
| `anm_story0_ah_fin_col_filler_dust` | `anm_story0_ah_fin` | Impact, dust | yes |
| `anm_story0_ah_fin_crash_dust` | `anm_story0_ah_fin` | Crash, dust | yes |
| `anm_story0_ah_fin_crate_open` | `anm_story0_ah_fin` | Crate opening |  |
| `anm_story0_ah_fin_crowbar_wood_splinter` | `anm_story0_ah_fin` | Crowbar, wood, splinters |  |
| `anm_story0_ah_fin_door_burst` | `anm_story0_ah_fin` | Door, burst |  |
| `anm_story0_ah_fin_plane_cabin_debris` | `anm_story0_ah_fin` | Plane, cabin, debris | yes |
| `anm_story0_ah_fin_plane_cabin_debris_climb` | `anm_story0_ah_fin` | Plane, cabin, debris | yes |
| `anm_story0_ah_fin_plane_engine_exp` | `anm_story0_ah_fin` | Plane, engine, explosion |  |
| `anm_story0_ah_fin_plane_engine_fire` | `anm_story0_ah_fin` | Plane, engine, fire | yes |
| `anm_story0_ah_fin_plane_engine_plume` | `anm_story0_ah_fin` | Plane, engine, plume | yes |
| `anm_story0_ah_fin_plane_splash_cu` | `anm_story0_ah_fin` | Plane, splash | yes |
| `anm_story0_ah_fin_plane_splash_engine` | `anm_story0_ah_fin` | Plane, splash, engine | yes |
| `anm_story0_ah_fin_plane_splash_foam` | `anm_story0_ah_fin` | Plane, splash, foam | yes |
| `anm_story0_ah_fin_plane_splash_nose` | `anm_story0_ah_fin` | Plane, splash | yes |
| `anm_story0_ah_fin_plane_splash_wide` | `anm_story0_ah_fin` | Plane, splash, wide | yes |
| `anm_story0_ah_fin_plane_splash_win_front_left` | `anm_story0_ah_fin` | Plane, splash, window, front, left |  |
| `anm_story0_ah_fin_plane_splash_win_front_right` | `anm_story0_ah_fin` | Plane, splash, window, front, right |  |
| `anm_story0_ah_fin_protein_powder` | `anm_story0_ah_fin` | Protein, powder |  |
| `anm_story0_ah_fin_saliva_impact_melee` | `anm_story0_ah_fin` | Saliva, impact, fighting |  |
| `anm_story0_ah_fin_scrape_sparks` | `anm_story0_ah_fin` | Scrape, sparks | yes |
| `anm_story0_ah_fin_sht_air` | `anm_story0_ah_fin` | Bullet impact | yes |
| `anm_story0_ah_fin_veh_debris_random` | `anm_story0_ah_fin` | Vehicle, debris | yes |
| `anm_story0_ah_fin_windscreen_shatter` | `anm_story0_ah_fin` | Windscreen shattering |  |
| `anm_story0_air_fin_nate_cough_blood` | `anm_story0_ah_fin` | Cough, blood |  |
| `sp_anm_story0_ah_fin_coffee_spill` | `anm_story0_ah_fin` | Coffee, spill |  |
| `anm_story0_air_recru_ped_slam_dust` | `anm_story0_air_recru` | Dust, "Team Building" |  |
| `anm_story0_air_tail_liquid_water_shower` | `anm_story0_air_tail` | Water, shower, "Heavy Lifting" | yes |
| `anm_story0_air_tail_protein_powder_scoop` | `anm_story0_air_tail` | Protein, powder, scoop, "Heavy Lifting" |  |
| `anm_story0_ant_chase_grd_dust` | `anm_story0_ant_chase` | On the ground, dust, "Dubious Provenance" |  |
| `anm_story0_ban_safe_drill` | `anm_story0_ban_safe` | Drill, "Safe Word" | yes |
| `anm_story0_bh_cart_chkn_crumbs` | `anm_story0_bh_cart` | Cart |  |
| `anm_story0_bh_cart_chkn_feather` | `anm_story0_bh_cart` | Cart, feather |  |
| `anm_story0_bh_cart_chkn_sand_bang` | `anm_story0_bh_cart` | Cart, sand, impact |  |
| `anm_story0_bh_cart_croc_bite` | `anm_story0_bh_cart` | Cart, bite |  |
| `anm_story0_bh_cart_croc_deathroll` | `anm_story0_bh_cart` | Cart, death roll | yes |
| `anm_story0_bh_cart_drink_spiking` | `anm_story0_bh_cart` | Cart, drink | yes |
| `anm_story0_bh_cart_liquid_drip` | `anm_story0_bh_cart` | Cart, drip | yes |
| `anm_story0_bh_cart_liquid_splash` | `anm_story0_bh_cart` | Cart, splash | yes |
| `anm_story0_bh_explo_disturb_plane_dual` | `anm_story0_bh_explo` | Explosion, disturbed air, plane, double | yes |
| `anm_story0_bh_explo_wheel_fric` | `anm_story0_bh_explo` | Explosion, tyre smoke | yes |
| `anm_story0_bh_explo_wheel_touchdwn_dust` | `anm_story0_bh_explo` | Explosion, wheel, dust | yes |
| `anm_story0_bh_fin_apc_bang` | `anm_story0_bh_fin` | Armoured vehicle, impact |  |
| `anm_story0_bh_fin_apc_bang_looped` | `anm_story0_bh_fin` | Armoured vehicle, impact | yes |
| `anm_story0_bh_fin_apc_crash` | `anm_story0_bh_fin` | Armoured vehicle, crash |  |
| `anm_story0_bh_fin_apc_glass_smash` | `anm_story0_bh_fin` | Armoured vehicle, glass, smashing |  |
| `anm_story0_bh_fin_apc_scrape` | `anm_story0_bh_fin` | Armoured vehicle, scrape | yes |
| `anm_story0_bh_fin_apc_wheel_fric` | `anm_story0_bh_fin` | Armoured vehicle, tyre smoke | yes |
| `anm_story0_bh_fin_apc_wreck_trails` | `anm_story0_bh_fin` | Armoured vehicle, wreck, trails | yes |
| `anm_story0_bh_fin_bang_concrete` | `anm_story0_bh_fin` | Impact, concrete |  |
| `anm_story0_bh_fin_bus_col_debris_sparks` | `anm_story0_bh_fin` | Bus, impact, debris, sparks | yes |
| `anm_story0_bh_fin_bus_glass_shatter` | `anm_story0_bh_fin` | Bus, glass, shattering |  |
| `anm_story0_bh_fin_bus_glass_smash` | `anm_story0_bh_fin` | Bus, glass, smashing |  |
| `anm_story0_bh_fin_bus_harp_dust` | `anm_story0_bh_fin` | Bus, harpoon, dust | yes |
| `anm_story0_bh_fin_bus_harp_imp` | `anm_story0_bh_fin` | Bus, harpoon |  |
| `anm_story0_bh_fin_bus_rip_sparks` | `anm_story0_bh_fin` | Bus, sparks |  |
| `anm_story0_bh_fin_busroof_rip_debris` | `anm_story0_bh_fin` | Bus roof torn off, debris | yes |
| `anm_story0_bh_fin_busroof_rip_metal` | `anm_story0_bh_fin` | Bus roof torn off, metal |  |
| `anm_story0_bh_fin_cash_fluttering` | `anm_story0_bh_fin` | Cash, fluttering | yes |
| `anm_story0_bh_fin_col_sparks` | `anm_story0_bh_fin` | Impact, sparks |  |
| `anm_story0_bh_fin_crash_debris_glass` | `anm_story0_bh_fin` | Crash, debris, glass |  |
| `anm_story0_bh_fin_crash_dust` | `anm_story0_bh_fin` | Crash, dust | yes |
| `anm_story0_bh_fin_door_cash_flying` | `anm_story0_bh_fin` | Door, cash | yes |
| `anm_story0_bh_fin_door_dust` | `anm_story0_bh_fin` | Door, dust |  |
| `anm_story0_bh_fin_door_int_smoke` | `anm_story0_bh_fin` | Door, smoke | yes |
| `anm_story0_bh_fin_door_smoke` | `anm_story0_bh_fin` | Door, smoke | yes |
| `anm_story0_bh_fin_exp_c4` | `anm_story0_bh_fin` | Explosion |  |
| `anm_story0_bh_fin_exp_heli` | `anm_story0_bh_fin` | Explosion, helicopter |  |
| `anm_story0_bh_fin_exp_post` | `anm_story0_bh_fin` | Explosion, afterwards |  |
| `anm_story0_bh_fin_exp_thermite` | `anm_story0_bh_fin` | Explosion, thermite | yes |
| `anm_story0_bh_fin_fire_front` | `anm_story0_bh_fin` | Fire, front | yes |
| `anm_story0_bh_fin_fire_plume` | `anm_story0_bh_fin` | Fire, plume | yes |
| `anm_story0_bh_fin_fire_rear` | `anm_story0_bh_fin` | Fire, rear | yes |
| `anm_story0_bh_fin_fire_underarch` | `anm_story0_bh_fin` | Fire | yes |
| `anm_story0_bh_fin_glass_smash` | `anm_story0_bh_fin` | Glass, smashing |  |
| `anm_story0_bh_fin_grd_debris_impact` | `anm_story0_bh_fin` | On the ground, debris, impact |  |
| `anm_story0_bh_fin_grd_dust_impact` | `anm_story0_bh_fin` | On the ground, dust, impact |  |
| `anm_story0_bh_fin_gren_exp` | `anm_story0_bh_fin` | Explosion |  |
| `anm_story0_bh_fin_gren_int_exp` | `anm_story0_bh_fin` | Explosion |  |
| `anm_story0_bh_fin_grenade_explode` | `anm_story0_bh_fin` | Grenade, exploding |  |
| `anm_story0_bh_fin_impact_dust` | `anm_story0_bh_fin` | Impact, dust |  |
| `anm_story0_bh_fin_int_smoke` | `anm_story0_bh_fin` | Smoke | yes |
| `anm_story0_bh_fin_lobby_glass_explode` | `anm_story0_bh_fin` | Lobby, glass, exploding |  |
| `anm_story0_bh_fin_melee_impact` | `anm_story0_bh_fin` | Fighting, impact |  |
| `anm_story0_bh_fin_off_smoke` | `anm_story0_bh_fin` | Smoke | yes |
| `anm_story0_bh_fin_post_exp_ash` | `anm_story0_bh_fin` | Afterwards, explosion, ash | yes |
| `anm_story0_bh_fin_scrape_concrete` | `anm_story0_bh_fin` | Scrape, concrete | yes |
| `anm_story0_bh_fin_scrape_sparks` | `anm_story0_bh_fin` | Scrape, sparks | yes |
| `anm_story0_bh_fin_smoke_grenade` | `anm_story0_bh_fin` | Smoke grenade | yes |
| `anm_story0_bh_fin_sp_flame_trails` | `anm_story0_bh_fin` | Flame, trails |  |
| `anm_story0_bh_fin_tc_veh_crash` | `anm_story0_bh_fin` | Vehicle, crash | yes |
| `anm_story0_bh_fin_tc_weap_bul_entry` | `anm_story0_bh_fin` | Weapon, bullet impact |  |
| `anm_story0_bh_fin_tower_afterburn` | `anm_story0_bh_fin` | Tower |  |
| `anm_story0_bh_fin_tower_debris_random` | `anm_story0_bh_fin` | Tower, debris | yes |
| `anm_story0_bh_fin_tower_dust_trail` | `anm_story0_bh_fin` | Tower, dust trail | yes |
| `anm_story0_bh_fin_tower_electric_sparking_loop` | `anm_story0_bh_fin` | Tower, electric, continuous |  |
| `anm_story0_bh_fin_tower_exp` | `anm_story0_bh_fin` | Tower, explosion |  |
| `anm_story0_bh_fin_tower_exp_closeup` | `anm_story0_bh_fin` | Tower, explosion, close-up |  |
| `anm_story0_bh_fin_tower_impact_dust` | `anm_story0_bh_fin` | Tower, impact, dust |  |
| `anm_story0_bh_fin_veh_debris_random` | `anm_story0_bh_fin` | Vehicle, debris |  |
| `anm_story0_bh_fin_wheel_skid` | `anm_story0_bh_fin` | Wheel, skid | yes |
| `anm_story0_bh_fin_wheel_smoke` | `anm_story0_bh_fin` | Wheel, smoke | yes |
| `anm_story0_bh_fin_wheel_smoke_alt` | `anm_story0_bh_fin` | Wheel, smoke, variant | yes |
| `anm_story0_bh_fin_wheel_smoke_closeup` | `anm_story0_bh_fin` | Wheel, smoke, close-up | yes |
| `anm_story0_bil_pent_exp_rpg_smoke_spark_trails` | `anm_story0_bh_fin` | Explosion, rocket launcher, smoke, spark, trails, "The End of the Road" |  |
| `sp_anm_story0_bh_fin_apc_crash_concrete_trails` | `anm_story0_bh_fin` | Armoured vehicle, crash, concrete, trails |  |
| `sp_anm_story0_bh_fin_gren_int_exp_sparks` | `anm_story0_bh_fin` | Explosion, sparks |  |
| `sp_anm_story0_bh_fin_tower_electric_spark` | `anm_story0_bh_fin` | Tower, electric spark |  |
| `sp_anm_story0_bil_pent_exp_rpg_smoke_trail` | `anm_story0_bh_fin` | Explosion, rocket launcher, smoke trail, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_exp_rpg_spark_trails` | `anm_story0_bh_fin` | Explosion, rocket launcher, spark, trails, "The End of the Road" |  |
| `sp_ent_electric_spark_trail_wide` | `anm_story0_bh_fin` | Electric spark, trail, wide |  |
| `sp_exp_heli_smoke_thick_trail` | `anm_story0_bh_fin` | Explosion, helicopter, smoke, thick, trail |  |
| `sp_exp_smoke_spark_trails` | `anm_story0_bh_fin` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `anm_story0_bh_fin` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `anm_story0_bh_fin` | Explosion, spark, trails |  |
| `anm_story0_bh_prep_bang_tree_leaves` | `anm_story0_bh_prep` | Impact, tree, leaves |  |
| `anm_story0_bh_prep_debris_crumbling` | `anm_story0_bh_prep` | Debris, crumbling | yes |
| `anm_story0_bh_prep_debris_dust_trail` | `anm_story0_bh_prep` | Debris, dust trail | yes |
| `anm_story0_bh_prep_debris_glass` | `anm_story0_bh_prep` | Debris, glass |  |
| `anm_story0_bh_prep_dust_crumbling` | `anm_story0_bh_prep` | Dust, crumbling | yes |
| `anm_story0_bh_prep_dust_makeup` | `anm_story0_bh_prep` | Dust, make-up |  |
| `anm_story0_bh_prep_exhaust_coal_roll` | `anm_story0_bh_prep` | Exhaust, black smoke | yes |
| `anm_story0_bh_prep_fric_grass_dry` | `anm_story0_bh_prep` | Friction, grass, dry | yes |
| `anm_story0_bh_prep_grd_decal_scrape` | `anm_story0_bh_prep` | On the ground, stain, scrape | yes |
| `anm_story0_bh_prep_grd_decals` | `anm_story0_bh_prep` | On the ground |  |
| `anm_story0_bh_prep_grd_dust_burst` | `anm_story0_bh_prep` | On the ground, dust, burst |  |
| `anm_story0_bh_prep_grd_dust_impact` | `anm_story0_bh_prep` | On the ground, dust, impact |  |
| `anm_story0_bh_prep_grd_dust_impact_lrg` | `anm_story0_bh_prep` | On the ground, dust, impact, large |  |
| `anm_story0_bh_prep_grd_dust_impact_lrg_dense` | `anm_story0_bh_prep` | On the ground, dust, impact, large, dense |  |
| `anm_story0_bh_prep_grd_dust_impact_rising` | `anm_story0_bh_prep` | On the ground, dust, impact |  |
| `anm_story0_bh_prep_impact_bricks` | `anm_story0_bh_prep` | Impact, bricks |  |
| `anm_story0_bh_prep_safe_pull_dust` | `anm_story0_bh_prep` | Safe, dust |  |
| `anm_story0_bh_prep_scrape_grass` | `anm_story0_bh_prep` | Scrape, grass | yes |
| `anm_story0_bh_prep_scrape_sparks` | `anm_story0_bh_prep` | Scrape, sparks | yes |
| `anm_story0_bh_prep_scrape_sparks_var` | `anm_story0_bh_prep` | Scrape, sparks, variant | yes |
| `anm_story0_bh_prep_tree_bang` | `anm_story0_bh_prep` | Tree, impact |  |
| `anm_story0_bil_boss_ig1_steam` | `anm_story0_bil_boss_meet` | Steam, "Taking Liberties" | yes |
| `anm_story0_bil_boss_meet_ped_water_drips` | `anm_story0_bil_boss_meet` | Water, drips, "Taking Liberties" | yes |
| `anm_story0_bil_confr_int_bird_dust` | `anm_story0_bil_confr` | Bird, dust, "Starting From Zero" |  |
| `anm_story0_bil_confr_int_dust` | `anm_story0_bil_confr` | Dust, "Starting From Zero" |  |
| `anm_story0_bil_confr_int_dust_motes` | `anm_story0_bil_confr` | Dust, specks, "Starting From Zero" | yes |
| `anm_story0_bil_confr_int_flies` | `anm_story0_bil_confr` | Flies, "Starting From Zero" | yes |
| `anm_story0_bil_confr_int_trash` | `anm_story0_bil_confr` | Trash, "Starting From Zero" |  |
| `anm_story0_bil_confr_spit` | `anm_story0_bil_confr` | Spit, "Starting From Zero" |  |
| `anm_story0_bil_fin_airdebris` | `anm_story0_bil_fin` | Debris in the air | yes |
| `anm_story0_bil_fin_blood_entry` | `anm_story0_bil_fin` | Blood, bullet impact |  |
| `anm_story0_bil_fin_blood_entry_car` | `anm_story0_bil_fin` | Blood, bullet impact, car |  |
| `anm_story0_bil_fin_foam_aftermath` | `anm_story0_bil_fin` | Foam | yes |
| `anm_story0_bil_fin_glass_smash` | `anm_story0_bil_fin` | Glass, smashing |  |
| `anm_story0_bil_fin_jason_dust_impact` | `anm_story0_bil_fin` | Jason, dust, impact |  |
| `anm_story0_bil_fin_lucia_splash` | `anm_story0_bil_fin` | Lucia, splash |  |
| `anm_story0_bil_fin_lucia_splash_arms` | `anm_story0_bil_fin` | Lucia, splash |  |
| `anm_story0_bil_fun_champagne_open` | `anm_story0_bil_fun` | Opening champagne, "Day Release" |  |
| `anm_story0_bil_fun_champagne_open_froth` | `anm_story0_bil_fun` | Opening champagne, froth, "Day Release" |  |
| `anm_story0_bil_fun_entry_submerge` | `anm_story0_bil_fun` | Sinking, "Day Release" | yes |
| `anm_story0_bil_fun_entry_submerge_preroll` | `anm_story0_bil_fun` | Sinking, "Day Release" | yes |
| `anm_story0_bil_fun_entry_surface` | `anm_story0_bil_fun` | Surface, "Day Release" |  |
| `anm_story0_bil_fun_liquid_beer` | `anm_story0_bil_fun` | Liquid, beer, "Day Release" | yes |
| `anm_story0_bil_fun_rising_bubbles` | `anm_story0_bil_fun` | Bubbles, "Day Release" | yes |
| `anm_story0_bil_fun_splash_emerge` | `anm_story0_bil_fun` | Splash, "Day Release" |  |
| `anm_story0_bil_fun_wade_top_far` | `anm_story0_bil_fun` | Wading, top, "Day Release" | yes |
| `anm_story0_bil_ha_afterglow` | `anm_story0_bil_ha` | Afterglow |  |
| `anm_story0_bil_ha_blastwave` | `anm_story0_bil_ha` | Blast wave |  |
| `anm_story0_bil_ha_coffee_table_break` | `anm_story0_bil_ha` | Coffee table, breaking |  |
| `anm_story0_bil_ha_debris_frame` | `anm_story0_bil_ha` | Debris, frame |  |
| `anm_story0_bil_ha_debris_interior` | `anm_story0_bil_ha` | Debris, interior |  |
| `anm_story0_bil_ha_debris_roof` | `anm_story0_bil_ha` | Debris, roof |  |
| `anm_story0_bil_ha_debris_window_glass` | `anm_story0_bil_ha` | Debris, window, glass |  |
| `anm_story0_bil_ha_debris_wood` | `anm_story0_bil_ha` | Debris, wood |  |
| `anm_story0_bil_ha_exp_bld_center` | `anm_story0_bil_ha` | Explosion |  |
| `anm_story0_bil_ha_exp_grd_generic_med` | `anm_story0_bil_ha` | Explosion, on the ground, plain, medium |  |
| `anm_story0_bil_ha_exp_grd_post_lrg` | `anm_story0_bil_ha` | Explosion, on the ground, afterwards, large |  |
| `anm_story0_bil_ha_exp_grd_post_med` | `anm_story0_bil_ha` | Explosion, on the ground, afterwards, medium |  |
| `anm_story0_bil_ha_fire_grd` | `anm_story0_bil_ha` | Fire, on the ground | yes |
| `anm_story0_bil_ha_fire_ignition_linear` | `anm_story0_bil_ha` | Fire, catching fire, in a line | yes |
| `anm_story0_bil_ha_fire_ignition_pool` | `anm_story0_bil_ha` | Fire, pool catching fire |  |
| `anm_story0_bil_ha_fire_ignition_radial` | `anm_story0_bil_ha` | Fire, catching fire, in a circle |  |
| `anm_story0_bil_ha_fire_lrg` | `anm_story0_bil_ha` | Fire, large | yes |
| `anm_story0_bil_ha_fire_wall` | `anm_story0_bil_ha` | Fire, wall | yes |
| `anm_story0_bil_ha_fog_volume` | `anm_story0_bil_ha` | Bank of fog | yes |
| `anm_story0_bil_ha_glass_side_window` | `anm_story0_bil_ha` | Glass, side, window |  |
| `anm_story0_bil_ha_ped_pour_gas` | `anm_story0_bil_ha` | Pouring, gas |  |
| `anm_story0_bil_ha_region_embers` | `anm_story0_bil_ha` | Background, embers | yes |
| `anm_story0_bil_ha_snake_tank` | `anm_story0_bil_ha` | Snake tank |  |
| `anm_story0_bil_ha_snake_tank_break` | `anm_story0_bil_ha` | Snake tank, breaking |  |
| `anm_story0_bil_ha_wash_drips_face` | `anm_story0_bil_ha` | Washing, drips, face |  |
| `anm_story0_bil_ha_wash_drips_hand_left` | `anm_story0_bil_ha` | Washing, drips, hand, left | yes |
| `anm_story0_bil_ha_wash_drips_hand_right` | `anm_story0_bil_ha` | Washing, drips, hand, right | yes |
| `anm_story0_bil_ha_wash_drips_hands` | `anm_story0_bil_ha` | Washing, drips |  |
| `sp_exp_sparks_med` | `anm_story0_bil_ha` | Explosion, sparks, medium |  |
| `anm_story0_bil_ms_bike_crash_dust` | `anm_story0_bil_ms` | Bike, crash, dust | yes |
| `anm_story0_bil_ms_veh_dust` | `anm_story0_bil_ms` | Vehicle, dust | yes |
| `anm_story0_bil_pa_sparks` | `anm_story0_bil_pa` | Sparks |  |
| `anm_story0_bh_fin_sp_flame_trails` | `anm_story0_bil_pent` | Flame, trails |  |
| `anm_story0_bil_pent_balc_glass_smash` | `anm_story0_bil_pent` | Glass, smashing, "The End of the Road" |  |
| `anm_story0_bil_pent_bucket_sand` | `anm_story0_bil_pent` | Bucket, sand, "The End of the Road" | yes |
| `anm_story0_bil_pent_bul_impact_wood` | `anm_story0_bil_pent` | Bullet, impact, wood, "The End of the Road" |  |
| `anm_story0_bil_pent_cafeteria` | `anm_story0_bil_pent` | "The End of the Road" |  |
| `anm_story0_bil_pent_cafeteria_mouth_blood` | `anm_story0_bil_pent` | Mouth, blood, "The End of the Road" |  |
| `anm_story0_bil_pent_car_crash_exp` | `anm_story0_bil_pent` | Car, crash, explosion, "The End of the Road" |  |
| `anm_story0_bil_pent_car_debris_random` | `anm_story0_bil_pent` | Car, debris, "The End of the Road" | yes |
| `anm_story0_bil_pent_car_dust_trail` | `anm_story0_bil_pent` | Car, dust trail, "The End of the Road" | yes |
| `anm_story0_bil_pent_car_filler_dust` | `anm_story0_bil_pent` | Car, dust, "The End of the Road" | yes |
| `anm_story0_bil_pent_carwreck_fire` | `anm_story0_bil_pent` | Fire, "The End of the Road" | yes |
| `anm_story0_bil_pent_cash_fluttering` | `anm_story0_bil_pent` | Cash, fluttering, "The End of the Road" | yes |
| `anm_story0_bil_pent_col_sparks` | `anm_story0_bil_pent` | Impact, sparks, "The End of the Road" |  |
| `anm_story0_bil_pent_concrete_brk` | `anm_story0_bil_pent` | Concrete, breaking, "The End of the Road" |  |
| `anm_story0_bil_pent_conf_ribbon` | `anm_story0_bil_pent` | "The End of the Road" |  |
| `anm_story0_bil_pent_crane_crack_dust` | `anm_story0_bil_pent` | Crane, crack in the ground, dust, "The End of the Road" | yes |
| `anm_story0_bil_pent_crane_crash` | `anm_story0_bil_pent` | Crane, crash, "The End of the Road" | yes |
| `anm_story0_bil_pent_crane_crash_exp_post_smoke` | `anm_story0_bil_pent` | Crane, crash, explosion, smoke afterwards, "The End of the Road" |  |
| `anm_story0_bil_pent_crane_debris_crumbling` | `anm_story0_bil_pent` | Crane, debris, crumbling, "The End of the Road" | yes |
| `anm_story0_bil_pent_crane_jump_fog` | `anm_story0_bil_pent` | Jump from the crane, fog, "The End of the Road" |  |
| `anm_story0_bil_pent_debris_crumbling` | `anm_story0_bil_pent` | Debris, crumbling, "The End of the Road" | yes |
| `anm_story0_bil_pent_debris_dust` | `anm_story0_bil_pent` | Debris, dust, "The End of the Road" | yes |
| `anm_story0_bil_pent_debris_wall` | `anm_story0_bil_pent` | Debris, wall, "The End of the Road" | yes |
| `anm_story0_bil_pent_dst_ceramic` | `anm_story0_bil_pent` | Breaking, ceramic, "The End of the Road" |  |
| `anm_story0_bil_pent_dst_concrete` | `anm_story0_bil_pent` | Breaking, concrete, "The End of the Road" |  |
| `anm_story0_bil_pent_dst_flowers` | `anm_story0_bil_pent` | Breaking, flowers, "The End of the Road" |  |
| `anm_story0_bil_pent_dst_leaves` | `anm_story0_bil_pent` | Breaking, leaves, "The End of the Road" |  |
| `anm_story0_bil_pent_dst_paper_office` | `anm_story0_bil_pent` | Breaking, paper, office, "The End of the Road" |  |
| `anm_story0_bil_pent_dust_crumbling` | `anm_story0_bil_pent` | Dust, crumbling, "The End of the Road" | yes |
| `anm_story0_bil_pent_dust_ext_linger` | `anm_story0_bil_pent` | Dust, outside, lingering, "The End of the Road" | yes |
| `anm_story0_bil_pent_dust_fall_loop` | `anm_story0_bil_pent` | Falling dust, continuous, "The End of the Road" | yes |
| `anm_story0_bil_pent_dust_fall_oneshot` | `anm_story0_bil_pent` | Falling dust, "The End of the Road" |  |
| `anm_story0_bil_pent_dust_impact_lrg_dense` | `anm_story0_bil_pent` | Dust, impact, large, dense, "The End of the Road" |  |
| `anm_story0_bil_pent_dust_impact_sml` | `anm_story0_bil_pent` | Dust, impact, small, "The End of the Road" |  |
| `anm_story0_bil_pent_dust_smolder` | `anm_story0_bil_pent` | Dust, smouldering, "The End of the Road" | yes |
| `anm_story0_bil_pent_dust_snap` | `anm_story0_bil_pent` | Dust, "The End of the Road" |  |
| `anm_story0_bil_pent_dust_trail` | `anm_story0_bil_pent` | Dust trail, "The End of the Road" | yes |
| `anm_story0_bil_pent_edge_fallingdust` | `anm_story0_bil_pent` | Edge, falling dust, "The End of the Road" |  |
| `anm_story0_bil_pent_elevator_corner_dust` | `anm_story0_bil_pent` | Lift, corner, dust, "The End of the Road" |  |
| `anm_story0_bil_pent_elevator_dust` | `anm_story0_bil_pent` | Lift, dust, "The End of the Road" |  |
| `anm_story0_bil_pent_elevator_sparks` | `anm_story0_bil_pent` | Lift, sparks, "The End of the Road" | yes |
| `anm_story0_bil_pent_elevator_sparks_lurch` | `anm_story0_bil_pent` | Lift, sparks, "The End of the Road" |  |
| `anm_story0_bil_pent_establisher_miss_exp` | `anm_story0_bil_pent` | Explosion, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_filler_dust` | `anm_story0_bil_pent` | Explosion, dust, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_gym` | `anm_story0_bil_pent` | Explosion, gym, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_interior` | `anm_story0_bil_pent` | Explosion, interior, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_rpg` | `anm_story0_bil_pent` | Explosion, rocket launcher, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_rpg_smoke_spark_trails` | `anm_story0_bil_pent` | Explosion, rocket launcher, smoke, spark, trails, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_tv` | `anm_story0_bil_pent` | Explosion, TV, "The End of the Road" |  |
| `anm_story0_bil_pent_exp_tv_post` | `anm_story0_bil_pent` | Explosion, TV, afterwards, "The End of the Road" |  |
| `anm_story0_bil_pent_fire_ceiling` | `anm_story0_bil_pent` | Fire, ceiling, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_elevator` | `anm_story0_bil_pent` | Fire, lift, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_elevator_overhead` | `anm_story0_bil_pent` | Fire, lift, overhead, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_elevator_smolder` | `anm_story0_bil_pent` | Fire, lift, smouldering, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_elevator_smolder_gap` | `anm_story0_bil_pent` | Fire, lift, smouldering, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_ext_ceiling` | `anm_story0_bil_pent` | Fire, outside, ceiling, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_ext_linear` | `anm_story0_bil_pent` | Fire, outside, in a line, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_ext_plume` | `anm_story0_bil_pent` | Fire, outside, plume, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_ext_plume_lod` | `anm_story0_bil_pent` | Fire, outside, plume, distant version, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_ext_radial` | `anm_story0_bil_pent` | Fire, outside, in a circle, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_glow` | `anm_story0_bil_pent` | Fire, glow, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_grd` | `anm_story0_bil_pent` | Fire, on the ground, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_lrg` | `anm_story0_bil_pent` | Fire, large, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_pillar` | `anm_story0_bil_pent` | Fire, pillar, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_radial` | `anm_story0_bil_pent` | Fire, in a circle, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_smoke` | `anm_story0_bil_pent` | Fire, smoke, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_smoke_plume` | `anm_story0_bil_pent` | Fire, smoke, plume, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_smolder` | `anm_story0_bil_pent` | Smouldering fire, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_smolder_gym` | `anm_story0_bil_pent` | Smouldering fire, gym, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_tree_branch` | `anm_story0_bil_pent` | Fire, tree, branch, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_tree_leaves` | `anm_story0_bil_pent` | Fire, tree, leaves, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_tree_smoke` | `anm_story0_bil_pent` | Fire, tree, smoke, "The End of the Road" | yes |
| `anm_story0_bil_pent_fire_wall` | `anm_story0_bil_pent` | Fire, wall, "The End of the Road" | yes |
| `anm_story0_bil_pent_flame_cannon` | `anm_story0_bil_pent` | Flame, cannon, "The End of the Road" |  |
| `anm_story0_bil_pent_fog_volume` | `anm_story0_bil_pent` | Bank of fog, "The End of the Road" | yes |
| `anm_story0_bil_pent_garage_missile_exp` | `anm_story0_bil_pent` | Garage, missile, explosion, "The End of the Road" |  |
| `anm_story0_bil_pent_glass_smash` | `anm_story0_bil_pent` | Glass, smashing, "The End of the Road" |  |
| `anm_story0_bil_pent_heli_imp` | `anm_story0_bil_pent` | Helicopter, "The End of the Road" |  |
| `anm_story0_bil_pent_heli_imp_glass_smash` | `anm_story0_bil_pent` | Helicopter, glass, smashing, "The End of the Road" |  |
| `anm_story0_bil_pent_heli_imp_smoke_trail` | `anm_story0_bil_pent` | Helicopter, smoke trail, "The End of the Road" |  |
| `anm_story0_bil_pent_heli_smoke` | `anm_story0_bil_pent` | Helicopter, smoke, "The End of the Road" | yes |
| `anm_story0_bil_pent_heli_weap_tracer` | `anm_story0_bil_pent` | Helicopter, tracer, "The End of the Road" | yes |
| `anm_story0_bil_pent_int_lingersmoke` | `anm_story0_bil_pent` | "The End of the Road" | yes |
| `anm_story0_bil_pent_jason_glass_smash` | `anm_story0_bil_pent` | Jason, glass, smashing, "The End of the Road" |  |
| `anm_story0_bil_pent_lrg_dust_impact_side` | `anm_story0_bil_pent` | Large, dust, impact, side, "The End of the Road" |  |
| `anm_story0_bil_pent_lrg_dust_smolder` | `anm_story0_bil_pent` | Large, dust, smouldering, "The End of the Road" | yes |
| `anm_story0_bil_pent_lrg_dust_snap` | `anm_story0_bil_pent` | Large, dust, "The End of the Road" |  |
| `anm_story0_bil_pent_lrg_dust_trail` | `anm_story0_bil_pent` | Large, dust trail, "The End of the Road" | yes |
| `anm_story0_bil_pent_lrg_exp_rpg` | `anm_story0_bil_pent` | Large, explosion, rocket launcher, "The End of the Road" |  |
| `anm_story0_bil_pent_railing_glass_smash` | `anm_story0_bil_pent` | Railing, glass, smashing, "The End of the Road" |  |
| `anm_story0_bil_pent_rear_dust_impact_lrg_dense` | `anm_story0_bil_pent` | Rear, dust, impact, large, dense, "The End of the Road" |  |
| `anm_story0_bil_pent_rim_fric_hard` | `anm_story0_bil_pent` | Rim, friction, hard, "The End of the Road" | yes |
| `anm_story0_bil_pent_rstr_coffee` | `anm_story0_bil_pent` | Coffee, "The End of the Road" | yes |
| `anm_story0_bil_pent_rstr_coffee_steam` | `anm_story0_bil_pent` | Coffee, steam, "The End of the Road" | yes |
| `anm_story0_bil_pent_rstr_falling_leaves` | `anm_story0_bil_pent` | Falling, leaves, "The End of the Road" | yes |
| `anm_story0_bil_pent_rstr_falling_leaves_sml` | `anm_story0_bil_pent` | Falling, leaves, small, "The End of the Road" | yes |
| `anm_story0_bil_pent_ship_bow` | `anm_story0_bil_pent` | Ship, bow wave, "The End of the Road" | yes |
| `anm_story0_bil_pent_ship_prop` | `anm_story0_bil_pent` | Ship, "The End of the Road" | yes |
| `anm_story0_bil_pent_side_dust_impact_lrg_dense` | `anm_story0_bil_pent` | Side, dust, impact, large, dense, "The End of the Road" |  |
| `anm_story0_bil_pent_side_exp_rpg` | `anm_story0_bil_pent` | Side, explosion, rocket launcher, "The End of the Road" |  |
| `anm_story0_bil_pent_water_jacuzzi` | `anm_story0_bil_pent` | Water, hot tub, "The End of the Road" | yes |
| `anm_story0_bil_pent_water_splash` | `anm_story0_bil_pent` | Water, splash, "The End of the Road" |  |
| `anm_story0_bil_pent_weap_eject_shell` | `anm_story0_bil_pent` | Ejected shell, "The End of the Road" | yes |
| `anm_story0_bil_pent_weap_muz` | `anm_story0_bil_pent` | Weapon, muzzle flash, "The End of the Road" | yes |
| `anm_story0_bil_pent_wheel_smoke_bike` | `anm_story0_bil_pent` | Wheel, smoke, bike, "The End of the Road" | yes |
| `sp_anm_story0_bil_pent_concrete_trails` | `anm_story0_bil_pent` | Concrete, trails, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_conf_ribbon` | `anm_story0_bil_pent` | "The End of the Road" |  |
| `sp_anm_story0_bil_pent_dst_concr` | `anm_story0_bil_pent` | Breaking, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_dst_concr_trail` | `anm_story0_bil_pent` | Breaking, trail, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_exp_rpg_smoke_trail` | `anm_story0_bil_pent` | Explosion, rocket launcher, smoke trail, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_exp_rpg_spark_trails` | `anm_story0_bil_pent` | Explosion, rocket launcher, spark, trails, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_heli_imp_conc_trails` | `anm_story0_bil_pent` | Helicopter, trails, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_water_jacuzzi` | `anm_story0_bil_pent` | Water, hot tub, "The End of the Road" |  |
| `sp_exp_smoke_spark_trails` | `anm_story0_bil_pent` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `anm_story0_bil_pent` | Explosion, smoke trail |  |
| `sp_exp_smoke_trail_sm` | `anm_story0_bil_pent` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `anm_story0_bil_pent` | Explosion, spark, trails |  |
| `sp_exp_sparks_med` | `anm_story0_bil_pent` | Explosion, sparks, medium |  |
| `anm_story0_bil_preci_armory_exp` | `anm_story0_bil_preci` | Explosion, "Protective Custody" |  |
| `anm_story0_bil_preci_barrier_crash_debris` | `anm_story0_bil_preci` | Barrier, crash, debris, "Protective Custody" | yes |
| `anm_story0_bil_preci_barrier_crash_debris_dust_trail` | `anm_story0_bil_preci` | Barrier, crash, debris, dust trail, "Protective Custody" | yes |
| `anm_story0_bil_preci_barrier_crash_dust` | `anm_story0_bil_preci` | Barrier, crash, dust, "Protective Custody" | yes |
| `anm_story0_bil_preci_barrier_crash_dust_attach` | `anm_story0_bil_preci` | Barrier, crash, dust, "Protective Custody" | yes |
| `anm_story0_bil_preci_barrier_crash_dust_spears` | `anm_story0_bil_preci` | Barrier, crash, dust, spears, "Protective Custody" |  |
| `anm_story0_bil_preci_barrier_crash_dust_trail` | `anm_story0_bil_preci` | Barrier, crash, dust trail, "Protective Custody" | yes |
| `anm_story0_bil_preci_bike_exhaust` | `anm_story0_bil_preci` | Bike, exhaust, "Protective Custody" | yes |
| `anm_story0_bil_preci_convoy_electric_sparks` | `anm_story0_bil_preci` | Convoy, electric sparks, "Protective Custody" | yes |
| `anm_story0_bil_preci_convoy_glass_shatter` | `anm_story0_bil_preci` | Convoy, glass, shattering, "Protective Custody" |  |
| `anm_story0_bil_preci_dust_impact` | `anm_story0_bil_preci` | Dust, impact, "Protective Custody" |  |
| `anm_story0_bil_preci_dust_impact_quick` | `anm_story0_bil_preci` | Dust, impact, "Protective Custody" |  |
| `anm_story0_bil_preci_dust_linger` | `anm_story0_bil_preci` | Dust, lingering, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_embers` | `anm_story0_bil_preci` | Fire, embers, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_garage_lrg` | `anm_story0_bil_preci` | Fire, garage, large, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_office_radial` | `anm_story0_bil_preci` | Fire, office, in a circle, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_ped_core` | `anm_story0_bil_preci` | Fire, core, "Protective Custody" |  |
| `anm_story0_bil_preci_fire_ped_core_kill` | `anm_story0_bil_preci` | Fire, core, kill, "Protective Custody" |  |
| `anm_story0_bil_preci_fire_ped_limb` | `anm_story0_bil_preci` | Fire, limb, "Protective Custody" |  |
| `anm_story0_bil_preci_fire_plume` | `anm_story0_bil_preci` | Fire, plume, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_reception_lrg` | `anm_story0_bil_preci` | Fire, reception, large, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_stairway_lrg` | `anm_story0_bil_preci` | Fire, stairs, large, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_win` | `anm_story0_bil_preci` | Fire, window, "Protective Custody" | yes |
| `anm_story0_bil_preci_fire_win_int` | `anm_story0_bil_preci` | Fire, window, "Protective Custody" | yes |
| `anm_story0_bil_preci_post_rpg_dust_fall` | `anm_story0_bil_preci` | After a rocket, falling dust, "Protective Custody" |  |
| `anm_story0_bil_preci_post_rpg_fire_glow` | `anm_story0_bil_preci` | After a rocket, fire, glow, "Protective Custody" | yes |
| `anm_story0_bil_preci_post_rpg_fire_sma` | `anm_story0_bil_preci` | After a rocket, fire, small, "Protective Custody" | yes |
| `anm_story0_bil_preci_post_rpg_fog_volume` | `anm_story0_bil_preci` | After a rocket, bank of fog, "Protective Custody" | yes |
| `anm_story0_bil_preci_post_rpg_smoulder` | `anm_story0_bil_preci` | After a rocket, smouldering, "Protective Custody" | yes |
| `anm_story0_bil_preci_smoke_stairway` | `anm_story0_bil_preci` | Smoke, stairs, "Protective Custody" | yes |
| `anm_story0_bil_preci_wheel_smoke_bike` | `anm_story0_bil_preci` | Wheel, smoke, bike, "Protective Custody" | yes |
| `sp_anm_story0_bil_preci_convoy_electric_sparks` | `anm_story0_bil_preci` | Convoy, electric sparks, "Protective Custody" |  |
| `sp_exp_sparks_med` | `anm_story0_bil_preci` | Explosion, sparks, medium |  |
| `anm_story0_bil_pu_ped_crawl_concrete_dusty` | `anm_story0_bil_pu` | Concrete, dust |  |
| `anm_story0_bil_red_break_door` | `anm_story0_bil_red` | Breaking, door, "Caught Slipping" |  |
| `anm_story0_bil_red_debris_jump_dumpster` | `anm_story0_bil_red` | Debris, dumpster, "Caught Slipping" |  |
| `anm_story0_bil_wce_exp_oxygen` | `anm_story0_bil_wce` | Explosion, oxygen |  |
| `anm_story0_bil_wce_exp_post` | `anm_story0_bil_wce` | Explosion, afterwards | yes |
| `anm_story0_clb_party_blood_impact_melee` | `anm_story0_clb_party` | Blood, impact, fighting, "Headliners" |  |
| `anm_story0_club_boss_sweep` | `anm_story0_club_boss` | Boss, sweeping |  |
| `anm_story0_club_heli_cash_flutter` | `anm_story0_club_heli` | Helicopter, cash | yes |
| `anm_confetti_cannon_dir` | `anm_story0_club_lp` | Confetti cannon | yes |
| `anm_confetti_cannon_dir_preupdate` | `anm_story0_club_lp` | Confetti cannon | yes |
| `anm_story0_club_prom_coffee_decal` | `anm_story0_club_prom` | Coffee, stain |  |
| `anm_story0_club_prom_coffee_splash` | `anm_story0_club_prom` | Coffee, splash |  |
| `anm_story0_club_prom_coffee_splash_impact` | `anm_story0_club_prom` | Coffee, splash, impact |  |
| `anm_story0_club_tb_debris_ac` | `anm_story0_club_tb` | Debris |  |
| `anm_story0_club_tb_dust_powder_drugs` | `anm_story0_club_tb` | Dust, powder, drugs | yes |
| `anm_story0_club_tb_exp_barricade` | `anm_story0_club_tb` | Explosion |  |
| `anm_story0_club_tb_exp_post` | `anm_story0_club_tb` | Explosion, afterwards |  |
| `anm_story0_club_tb_liquid_spray_bottle_beer` | `anm_story0_club_tb` | Spray of liquid, bottle, beer |  |
| `anm_story0_club_tb_spoon_powder_drugs` | `anm_story0_club_tb` | Spoon, powder, drugs | yes |
| `anm_story0_club_tb_steam_pot` | `anm_story0_club_tb` | Steam, pot | yes |
| `anm_story0_club_tb_wall_collapse` | `anm_story0_club_tb` | Wall, collapsing |  |
| `anm_story0_club_tb_wall_smash` | `anm_story0_club_tb` | Wall, smashing |  |
| `sp_exp_sparks_sm` | `anm_story0_club_tb` | Explosion, sparks |  |
| `anm_story0_club_vv_blush_makeup` | `anm_story0_club_vv` | Make-up | yes |
| `anm_story0_club_vv_bronze_makeup` | `anm_story0_club_vv` | Bronze, make-up | yes |
| `anm_story0_club_vv_car_smash` | `anm_story0_club_vv` | Car, smashing |  |
| `anm_story0_club_vv_dust_makeup` | `anm_story0_club_vv` | Dust, make-up |  |
| `anm_story0_club_vv_glass_smash` | `anm_story0_club_vv` | Glass, smashing |  |
| `anm_story0_club_vv_paint_spray` | `anm_story0_club_vv` | Paint, spray | yes |
| `anm_story0_club_vv_smoke_burnout_linger` | `anm_story0_club_vv` | Smoke, burnout, lingering | yes |
| `anm_story0_coa_raid_airdebris` | `anm_story0_coa_raid` | Debris in the air, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_airdebris_closeup` | `anm_story0_coa_raid` | Debris in the air, close-up, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_barrier_crash` | `anm_story0_coa_raid` | Barrier, crash, "Operation Savage Glory" |  |
| `anm_story0_coa_raid_barrier_spot_crash` | `anm_story0_coa_raid` | Barrier, spot, crash, "Operation Savage Glory" |  |
| `anm_story0_coa_raid_car_dust_trail` | `anm_story0_coa_raid` | Car, dust trail, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_coke_bundle_wade` | `anm_story0_coa_raid` | Cocaine, bundle, wading, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_conta_imp` | `anm_story0_coa_raid` | "Operation Savage Glory" |  |
| `anm_story0_coa_raid_heli_coke_bag_trail` | `anm_story0_coa_raid` | Helicopter, cocaine, bag, trail, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_heli_glass_smash` | `anm_story0_coa_raid` | Helicopter, glass, smashing, "Operation Savage Glory" |  |
| `anm_story0_coa_raid_heli_win_smash_post` | `anm_story0_coa_raid` | Helicopter, window, smashing, afterwards, "Operation Savage Glory" |  |
| `anm_story0_coa_raid_ped_water_drips` | `anm_story0_coa_raid` | Water, drips, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_truck_debris_impact` | `anm_story0_coa_raid` | Truck, debris, impact, "Operation Savage Glory" |  |
| `anm_story0_coa_raid_truck_dust_impact` | `anm_story0_coa_raid` | Truck, dust, impact, "Operation Savage Glory" |  |
| `anm_story0_coa_raid_truck_dust_trail` | `anm_story0_coa_raid` | Truck, dust trail, "Operation Savage Glory" | yes |
| `anm_story0_coa_raid_weap_tracer` | `anm_story0_coa_raid` | Weapon, tracer, "Operation Savage Glory" | yes |
| `anm_story0_coa_ship_exp` | `anm_story0_coa_ship` | Explosion, "Operation Savage Glory" |  |
| `anm_story0_coa_ship_flames_lod` | `anm_story0_coa_ship` | Flames, distant version, "Operation Savage Glory" | yes |
| `anm_story0_coa_ship_smoke_lod` | `anm_story0_coa_ship` | Smoke, distant version, "Operation Savage Glory" | yes |
| `sp_anm_story0_coa_ship_exp_spark_trails` | `anm_story0_coa_ship` | Explosion, spark, trails, "Operation Savage Glory" |  |
| `sp_anm_story0_coa_ship_exp_splsh` | `anm_story0_coa_ship` | Explosion, "Operation Savage Glory" |  |
| `sp_exp_smoke_spark_trails` | `anm_story0_coa_ship` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `anm_story0_coa_ship` | Explosion, smoke trail |  |
| `anm_story0_com_sfh_mvfn_cig` | `anm_story0_com_sfh_mvfn` | Cigarette, "Feng Shui" | yes |
| `anm_story0_com_sfh_mvfn_heathaze` | `anm_story0_com_sfh_mvfn` | Heat haze, "Feng Shui" | yes |
| `anm_story0_com_sfh_mvfn_lighter_flame` | `anm_story0_com_sfh_mvfn` | Lighter, flame, "Feng Shui" | yes |
| `anm_story0_com_sfh_mvfn_liquid_pour` | `anm_story0_com_sfh_mvfn` | Liquid, pouring, "Feng Shui" | yes |
| `anm_story0_csc_trh_plane_bubble` | `anm_story0_csc_trh` | Bubble, "Maritime Disputes" | yes |
| `anm_story0_csc_trh_plane_bubble_exitgate` | `anm_story0_csc_trh` | Bubble, "Maritime Disputes" | yes |
| `anm_story0_csc_trh_plane_bubble_exitgate_loop` | `anm_story0_csc_trh` | Bubble, continuous, "Maritime Disputes" | yes |
| `anm_story0_csc_trh_plane_splash` | `anm_story0_csc_trh` | Splash, "Maritime Disputes" | yes |
| `anm_story0_csc_trh_plane_splash_foam` | `anm_story0_csc_trh` | Splash, foam, "Maritime Disputes" | yes |
| `anm_story0_fb_jl_freezer_fog` | `anm_story0_fb_jl` | Freezer, fog | yes |
| `anm_story0_fb_jl_freezer_fog_icecream` | `anm_story0_fb_jl` | Freezer, fog, ice cream | yes |
| `anm_story0_fbk_blood_impact_melee` | `anm_story0_fbk` | Blood, impact, fighting |  |
| `anm_story0_fbk_ped_water_entry_submerge_bone` | `anm_story0_fbk` | Going into the water | yes |
| `anm_story0_fbk_ped_water_entry_surface` | `anm_story0_fbk` | Going into the water, surface |  |
| `anm_story0_fbk_uw_motes` | `anm_story0_fbk` | Underwater, specks | yes |
| `anm_story0_ho_par_cocaine_chucnks_falling` | `anm_story0_ho_par` | Cocaine, falling | yes |
| `anm_story0_ho_par_cough_mouth_cocaine` | `anm_story0_ho_par` | Cough, mouth, cocaine | yes |
| `anm_story0_ho_par_dust_falling` | `anm_story0_ho_par` | Dust, falling |  |
| `anm_story0_int_air_dust_flop_couch` | `anm_story0_int_air` | Dust, "Swamped" |  |
| `anm_story0_int_air_firebottle` | `anm_story0_int_air` | Molotov cocktail, "Swamped" |  |
| `anm_story0_int_air_maggots` | `anm_story0_int_air` | "Swamped" | yes |
| `anm_story0_int_air_pig_eating_human` | `anm_story0_int_air` | Pig, person, "Swamped" | yes |
| `anm_story0_int_air_splash_entry_gator` | `anm_story0_int_air` | Splash, going into the water, alligator, "Swamped" |  |
| `anm_story0_int_air_truck_exp` | `anm_story0_int_air` | Truck, explosion, "Swamped" |  |
| `anm_story0_int_air_veh_downwash` | `anm_story0_int_air` | Vehicle, rotor wind, "Swamped" | yes |
| `anm_story0_int_air_veh_wreck_fire` | `anm_story0_int_air` | Wreck, fire, "Swamped" | yes |
| `anm_story0_int_air_veh_wreck_plume` | `anm_story0_int_air` | Wreck, plume, "Swamped" | yes |
| `sp_anm_story0_int_air_truck_exp_smoke_trail` | `anm_story0_int_air` | Truck, explosion, smoke trail, "Swamped" |  |
| `sp_anm_story0_int_air_truck_exp_spark_trails` | `anm_story0_int_air` | Truck, explosion, spark, trails, "Swamped" |  |
| `anm_story0_int_bc_anchor_drips` | `anm_story0_int_bc` | Anchor, drips |  |
| `anm_story0_int_bc_anchor_drips_contact` | `anm_story0_int_bc` | Anchor, drips, contact |  |
| `anm_story0_int_bc_anchor_splash_out` | `anm_story0_int_bc` | Anchor, splash, coming out of the water |  |
| `anm_story0_int_bc_cocaine_box` | `anm_story0_int_bc` | Cocaine, box |  |
| `anm_story0_int_bc_cocaine_dust` | `anm_story0_int_bc` | Cocaine, dust |  |
| `anm_story0_int_bc_dog_dig_sand` | `anm_story0_int_bc` | Dog digging, sand |  |
| `anm_story0_int_bc_fish_splash_in` | `anm_story0_int_bc` | Fish, splash, going into the water |  |
| `anm_story0_int_bc_fish_splash_out` | `anm_story0_int_bc` | Fish, splash, coming out of the water |  |
| `anm_story0_int_bc_grinder_dust` | `anm_story0_int_bc` | Grinder, dust | yes |
| `anm_story0_int_bc_knife_cocaine` | `anm_story0_int_bc` | Knife, cocaine |  |
| `anm_story0_int_bc_knife_falling_cocaine` | `anm_story0_int_bc` | Knife, falling, cocaine | yes |
| `anm_story0_int_bc_liquid_froth_can_flick` | `anm_story0_int_bc` | Froth, can |  |
| `anm_story0_int_bc_liquid_spray_can` | `anm_story0_int_bc` | Spray of liquid, can |  |
| `anm_story0_int_bc_mouth_cocaine` | `anm_story0_int_bc` | Mouth, cocaine |  |
| `anm_story0_int_bc_nose_blood` | `anm_story0_int_bc` | Nosebleed | yes |
| `anm_story0_int_bc_nose_cocaine` | `anm_story0_int_bc` | Cocaine | yes |
| `anm_story0_int_bc_ped_splash_in` | `anm_story0_int_bc` | Splash, going into the water |  |
| `anm_story0_int_bc_ped_water_entry_backjet` | `anm_story0_int_bc` | Going into the water, jet thrown up |  |
| `anm_story0_int_bc_ped_water_entry_surface` | `anm_story0_int_bc` | Going into the water, surface |  |
| `anm_story0_int_bc_plane_air_water_drips_floats` | `anm_story0_int_bc` | Plane, water, drips, floats | yes |
| `anm_story0_int_bc_plane_air_water_drips_tail` | `anm_story0_int_bc` | Plane, water, drips, tail | yes |
| `anm_story0_int_bc_plane_air_water_drips_wings` | `anm_story0_int_bc` | Plane, water, drips | yes |
| `anm_story0_int_bc_plane_engine_burst` | `anm_story0_int_bc` | Plane, engine, burst |  |
| `anm_story0_int_bc_plane_engine_smoke` | `anm_story0_int_bc` | Plane, engine, smoke | yes |
| `anm_story0_int_bc_plane_water_drips` | `anm_story0_int_bc` | Plane, water, drips | yes |
| `anm_story0_int_bc_plane_water_drips_preroll` | `anm_story0_int_bc` | Plane, water, drips |  |
| `anm_story0_int_bc_rag_splash` | `anm_story0_int_bc` | Rag, splash |  |
| `anm_story0_int_bc_roof_leak_drips` | `anm_story0_int_bc` | Roof, leak, drips | yes |
| `anm_story0_int_bc_roof_leak_drips_ceiling` | `anm_story0_int_bc` | Roof, leak, drips, ceiling | yes |
| `anm_story0_int_bc_roof_leak_drips_fast` | `anm_story0_int_bc` | Roof, leak, drips | yes |
| `anm_story0_int_bc_roof_leak_drips_slow` | `anm_story0_int_bc` | Roof, leak, drips | yes |
| `sp_anm_story0_int_bc_roof_leak_drips` | `anm_story0_int_bc` | Roof, leak, drips |  |
| `anm_story0_int_pr_bottle_beer_drips` | `anm_story0_int_pr` | Bottle, beer, drips | yes |
| `anm_story0_int_pr_bottle_beer_spill` | `anm_story0_int_pr` | Bottle, beer, spill | yes |
| `anm_story0_int_pr_ped_foot_sand_lift` | `anm_story0_int_pr` | Footstep, sand, foot lifting |  |
| `anm_story0_int_pr_roof_leak_drips` | `anm_story0_int_pr` | Roof, leak, drips | yes |
| `anm_story0_int_pr_sand_bang` | `anm_story0_int_pr` | Sand, impact |  |
| `anm_story0_int_pr_sand_dust_ped_fall` | `anm_story0_int_pr` | Sand, dust, falling character |  |
| `anm_story0_int_pr_wash_drips_face_end` | `anm_story0_int_pr` | Washing, drips, face, end |  |
| `anm_story0_int_pr_wash_drips_face_front` | `anm_story0_int_pr` | Washing, drips, face, front |  |
| `anm_story0_int_pr_wash_drips_hand` | `anm_story0_int_pr` | Washing, drips, hand |  |
| `anm_story0_int_pr_wash_splash_contact` | `anm_story0_int_pr` | Washing, splash, contact |  |
| `anm_story0_int_pr_water_spit` | `anm_story0_int_pr` | Water, spit |  |
| `sp_anm_story0_int_pr_roof_leak_drips` | `anm_story0_int_pr` | Roof, leak, drips |  |
| `anm_story0_int_pro_burnout` | `anm_story0_int_pro` | Burnout | yes |
| `anm_story0_int_pro_dye_smk_ft` | `anm_story0_int_pro` | Dye, smoke |  |
| `anm_story0_int_pro_dye_smk_veh` | `anm_story0_int_pro` | Dye, smoke |  |
| `anm_story0_int_pro_dye_smk_veh_exit` | `anm_story0_int_pro` | Dye, smoke, exit | yes |
| `anm_story0_int_pro_dye_smk_veh_exterior` | `anm_story0_int_pro` | Dye, smoke, exterior |  |
| `anm_story0_int_pro_spray_bottle` | `anm_story0_int_pro` | Spray, bottle |  |
| `anm_story0_int_pro_welding_sparks_light` | `anm_story0_int_pro` | Welding, sparks, light | yes |
| `anm_story0_int_ps_plane_disturb` | `anm_story0_int_ps` | Plane, disturbed air | yes |
| `anm_story0_int_ps_plane_exhaust` | `anm_story0_int_ps` | Plane, exhaust | yes |
| `anm_story0_mny_esc_bottle_spill` | `anm_story0_mny_esc` | Bottle, spill |  |
| `anm_story0_mny_esc_fire_sparkler` | `anm_story0_mny_esc` | Fire, sparkler | yes |
| `anm_story0_mny_esc_fire_sparkler_smoke` | `anm_story0_mny_esc` | Fire, sparkler, smoke | yes |
| `anm_story0_mny_esc_heli_downwash` | `anm_story0_mny_esc` | Helicopter, rotor wind | yes |
| `anm_story0_mny_hm_paper_cash_disturb_bed` | `anm_story0_mny_hm` | Paper, cash, disturbed air, bed |  |
| `anm_story0_mny_hm_paper_cash_dump_bag` | `anm_story0_mny_hm` | Paper, cash, bag | yes |
| `anm_story0_mny_kdnp_bang_train` | `anm_story0_mny_kdnp` | Impact, train | yes |
| `anm_story0_mny_kdnp_car_smoke` | `anm_story0_mny_kdnp` | Car, smoke | yes |
| `anm_story0_mny_kdnp_car_smoke_int` | `anm_story0_mny_kdnp` | Car, smoke | yes |
| `anm_story0_mny_kdnp_dust_trail` | `anm_story0_mny_kdnp` | Dust trail | yes |
| `anm_story0_mny_kdnp_engine_fire` | `anm_story0_mny_kdnp` | Engine, fire | yes |
| `anm_story0_mny_kdnp_scrape_sparks` | `anm_story0_mny_kdnp` | Scrape, sparks | yes |
| `anm_story0_mny_kdnp_wheel_dust` | `anm_story0_mny_kdnp` | Wheel, dust | yes |
| `anm_story0_mny_ph_col_bang_ped_fall` | `anm_story0_mny_ph` | Impact, falling character |  |
| `anm_story0_mny_ph_exp_air_grenade` | `anm_story0_mny_ph` | Explosion in the air, grenade |  |
| `anm_story0_mny_ph_liquid_puke` | `anm_story0_mny_ph` | Vomit |  |
| `anm_story0_mny_ph_wheel_fric_jet` | `anm_story0_mny_ph` | Tyre smoke, jet | yes |
| `anm_story0_mny_prty_elevator_sparks` | `anm_story0_mny_prty` | Lift, sparks | yes |
| `anm_story0_mtl_dr_haybale` | `anm_story0_mtl_dr` | Hay bale |  |
| `anm_story0_mtl_dtt_haybale` | `anm_story0_mtl_dtt` | Hay bale |  |
| `anm_story0_mtl_mnt_shower` | `anm_story0_mtl_mnt` | Shower | yes |
| `anm_story0_mtl_mnt_shower_steam` | `anm_story0_mtl_mnt` | Shower, steam | yes |
| `anm_story0_mtl_mnt_wheel_skid` | `anm_story0_mtl_mnt` | Wheel, skid | yes |
| `anm_story0_mtl_mnt_wheel_smoke_closeup` | `anm_story0_mtl_mnt` | Wheel, smoke, close-up | yes |
| `anm_story0_mtl_rm_cash_burst` | `anm_story0_mtl_rm` | Cash, burst |  |
| `anm_story0_mtl_rm_cash_dump_bag` | `anm_story0_mtl_rm` | Cash, bag | yes |
| `anm_story0_mtl_rm_clippers_hair` | `anm_story0_mtl_rm` | Hair clippers, hair | yes |
| `anm_story0_mtl_rm_exhaust` | `anm_story0_mtl_rm` | Exhaust | yes |
| `anm_story0_mtl_rm_wheel_burnout_hard` | `anm_story0_mtl_rm` | Wheel, burnout, hard | yes |
| `anm_story0_rob_boat_cargo_long` | `anm_story0_rob_boat` | Boat, cargo, long | yes |
| `anm_story0_rob_boat_cargo_splash` | `anm_story0_rob_boat` | Boat, cargo, splash | yes |
| `anm_story0_rob_boat_cargo_splash_alt` | `anm_story0_rob_boat` | Boat, cargo, splash, variant |  |
| `anm_story0_rob_boat_cargo_top` | `anm_story0_rob_boat` | Boat, cargo, top | yes |
| `anm_story0_rob_boat_container_splash_contact` | `anm_story0_rob_boat` | Boat, container, splash, contact |  |
| `anm_story0_rob_boat_container_splash_secondary` | `anm_story0_rob_boat` | Boat, container, splash, secondary | yes |
| `anm_story0_rob_boat_glass_break` | `anm_story0_rob_boat` | Boat, glass, breaking |  |
| `anm_story0_rob_boat_ped_water_trail` | `anm_story0_rob_boat` | Boat, water, trail | yes |
| `anm_story0_rob_boat_submerge` | `anm_story0_rob_boat` | Boat, sinking |  |
| `anm_story0_rob_boat_submerge_bone` | `anm_story0_rob_boat` | Boat | yes |
| `anm_story0_rob_boat_water_entry_fast` | `anm_story0_rob_boat` | Boat, going into the water |  |
| `anm_story0_rob_veh_freezer_fog` | `anm_story0_rob_veh` | Freezer, fog, "Meet the Heders" | yes |
| `anm_story0_up_wym_car_tune_flame` | `anm_story0_up` | Car, flame |  |
| `anm_story0_up_wym_car_tune_smoke` | `anm_story0_up` | Car, smoke | yes |
| `anm_mkt3_veh_boat_bow_highspeed` | `anm_water` | Boat, bow wave, full speed | yes |
| `anm_ped_water_entry_surface` | `anm_water` | Going into the water, surface |  |
| `anm_water_drips_cylinder` | `anm_water` | Water, drips, cylinder | yes |
| `anm_water_ped_breath_water_bright` | `anm_water` | Water, breath | yes |
| `anm_water_ped_splash_out_lower_simple` | `anm_water` | Water, splash, coming out of the water, lower body |  |
| `anm_water_ped_splash_out_simple` | `anm_water` | Water, splash, coming out of the water |  |
| `anm_water_ped_water_drips` | `anm_water` | Water, drips | yes |
| `anm_water_ped_water_entry_backjet` | `anm_water` | Water, going into the water, jet thrown up |  |
| `anm_water_ped_water_entry_submerge` | `anm_water` | Water, going into the water, sinking |  |
| `anm_water_ped_water_entry_submerge_bone` | `anm_water` | Water, going into the water | yes |
| `anm_water_ped_water_entry_surface` | `anm_water` | Water, going into the water, surface |  |
| `anm_water_splash_in_aquatic` | `anm_water` | Water, splash, going into the water |  |
| `anm_water_splash_med` | `anm_water` | Water, splash, medium |  |
| `anm_water_splash_out_aquatic` | `anm_water` | Water, splash, coming out of the water |  |
| `ped_water_entry_surface_norefract` | `anm_water` | Going into the water, surface |  |
| `ped_water_entry_surface_trailer` | `anm_water` | Going into the water, surface, trailer |  |

## Scripted scenes

| Name | File | What it is | Loops |
|---|---|---|---|
| `scr_act_fishing_drips` | `scr_act_fishing` | Fishing, drips | yes |
| `scr_act_fishing_drips_lrg` | `scr_act_fishing` | Fishing, drips, large | yes |
| `scr_act_fishing_splash` | `scr_act_fishing` | Fishing, splash |  |
| `scr_act_fishing_splash_lrg` | `scr_act_fishing` | Fishing, splash, large |  |
| `scr_act_fishing_struggle` | `scr_act_fishing` | Fishing, struggle |  |
| `scr_act_fishing_struggle_lrg` | `scr_act_fishing` | Fishing, struggle, large |  |
| `scr_act_fishing_struggle_shark` | `scr_act_fishing` | Fishing, struggle, shark | yes |
| `sp_scr_act_fishing_drips_ripples` | `scr_act_fishing` | Fishing, drips |  |
| `scr_act_power_washer` | `scr_act_power_washer` | Pressure washer | yes |
| `sp_tool_pressure_washer` | `scr_act_power_washer` | Tool, pressure washer |  |
| `scr_act_race_gr_intro_car_fire` | `scr_act_race` | Race, car, fire | yes |
| `scr_act_race_st_checkpoint_smoke` | `scr_act_race_st` | Race, checkpoint, smoke | yes |
| `scr_act_race_st_jumps_landing_flare` | `scr_act_race_st` | Race, flare | yes |
| `scr_act_rob_tool_cutoff_sparks` | `scr_act_rob` | Tool, sparks | yes |
| `scr_arc_bb_blood_entry` | `scr_arc_bb` | Arcade game, Bang For Your Buck, blood, bullet impact |  |
| `scr_arc_bb_blood_entry_shotgun` | `scr_arc_bb` | Arcade game, Bang For Your Buck, blood, bullet impact, shotgun |  |
| `scr_arc_bb_crate_dst_cash` | `scr_arc_bb` | Arcade game, Bang For Your Buck, crate, breaking, cash |  |
| `scr_arc_bb_crate_dst_gold` | `scr_arc_bb` | Arcade game, Bang For Your Buck, crate, breaking, gold |  |
| `scr_arc_bb_weap_tracer` | `scr_arc_bb` | Arcade game, Bang For Your Buck, tracer | yes |
| `src_arc_bb_blood_entry_rpg` | `scr_arc_bb` | Arcade game, Bang For Your Buck, blood, bullet impact, rocket launcher |  |
| `comic_melee_impact` | `scr_arc_st` | Comic, fighting, impact |  |
| `comic_melee_impact_dismemberment` | `scr_arc_st` | Comic, fighting, impact, serious wound |  |
| `scr_arc_st_homeless_super_toxic_belch_aoe` | `scr_arc_st` | Arcade game, Street Trash, homeless man, toxic | yes |
| `scr_arc_st_weapon_break` | `scr_arc_st` | Arcade game, Street Trash, weapon |  |
| `scr_arc_st_wrestler_super_steam` | `scr_arc_st` | Arcade game, Street Trash, wrestler, steam | yes |
| `mg3_blood_entry_enemy` | `scr_arc_svr` | Blood, bullet impact, enemy |  |
| `scr_arc_svr_blood_melee` | `scr_arc_svr` | Arcade game, Street Trash 3, blood, fighting |  |
| `scr_arc_svr_emerging_ground_zombie` | `scr_arc_svr` | Arcade game, Street Trash 3, zombie | yes |
| `scr_arc_svr_explode_torso` | `scr_arc_svr` | Arcade game, Street Trash 3, exploding, torso |  |
| `scr_arc_svr_explode_torso_purple` | `scr_arc_svr` | Arcade game, Street Trash 3, exploding, torso, purple |  |
| `scr_arc_svr_fog` | `scr_arc_svr` | Arcade game, Street Trash 3, fog | yes |
| `scr_arc_svr_ped_smoke_tint` | `scr_arc_svr` | Arcade game, Street Trash 3, smoke | yes |
| `scr_arc_svr_toxic_cloud_aoe` | `scr_arc_svr` | Arcade game, Street Trash 3, toxic, cloud | yes |
| `scr_arc_svr_weap_tracer` | `scr_arc_svr` | Arcade game, Street Trash 3, tracer | yes |
| `mg3_blood_entry_enemy` | `scr_arc_tj` | Blood, bullet impact, enemy |  |
| `scr_arc_tj_crystal_trail` | `scr_arc_tj` | Arcade game, Time Jackers, crystal, trail | yes |
| `scr_arc_tj_screen_embers` | `scr_arc_tj` | Arcade game, Time Jackers, screen, embers | yes |
| `weap_arc_tj_tracer` | `scr_arc_tj` | Arcade game, Time Jackers, tracer | yes |
| `weap_arc_tj_tracer_handgun` | `scr_arc_tj` | Arcade game, Time Jackers, tracer, handgun | yes |
| `scr_arc_tl_candle_flame_flare` | `scr_arc_tl` | Arcade game, Tenebrae Lux, candle, flame flaring up | yes |
| `scr_arc_tl_shadowy_figure` | `scr_arc_tl` | Arcade game, Tenebrae Lux, shadowy figure | yes |
| `scr_arms_truck_metal_scrape` | `scr_arms` | Truck, metal, scrape | yes |
| `scr_car_wash_roller_spray` | `scr_car_wash` | Car wash, roller, spray | yes |
| `scr_car_wash_spray_foam` | `scr_car_wash` | Car wash, spray, foam | yes |
| `scr_car_wash_spray_rinse` | `scr_car_wash` | Car wash, spray | yes |
| `sp_scr_car_wash_water_drips` | `scr_car_wash` | Car wash, water, drips | yes |
| `sp_scr_foam_splash` | `scr_car_wash` | Foam, splash |  |
| `sp_scr_roller_foam_splash` | `scr_car_wash` | Roller, foam, splash |  |
| `scr_ci_up_mjclr_plunge_slpash_loop` | `scr_ci_up_mjclr` | Plunger, splash | yes |
| `scr_ci_up_mjclr_plunge_toilet` | `scr_ci_up_mjclr` | Plunger, toilet |  |
| `scr_cont_deal_tip_sll_beaker_exp` | `scr_cont` | Beaker, explosion |  |
| `scr_cont_deal_tip_sll_lab_exp` | `scr_cont` | Laboratory, explosion |  |
| `scr_cont_deal_tip_sll_smoke` | `scr_cont` | Smoke | yes |
| `scr_cont_deal_tip_sll_smoke_condo` | `scr_cont` | Smoke, flat | yes |
| `scr_cont_deal_tip_sll_steam` | `scr_cont` | Steam | yes |
| `scr_cont_deal_tip_sll_steam_apparatus` | `scr_cont` | Steam, apparatus | yes |
| `scr_cont_deal_tip_sll_steam_pot` | `scr_cont` | Steam, pot | yes |
| `scr_cont_deal_tip_sll_steam_pot_covered` | `scr_cont` | Steam, pot, under a cover | yes |
| `scr_insects_flies` | `scr_cont` | Insects, flies | yes |
| `sp_scr_cont_deal_tip_sll_beaker_fire` | `scr_cont` | Beaker, fire |  |
| `scr_cont_kbos_nr_sink_plunge_bubbles` | `scr_cont_kbos_nr` | Sink, plunger, bubbles |  |
| `scr_cs_treasure_hunter_water_blood` | `scr_cs` | Treasure, water, blood | yes |
| `scr_csc_eco_truck_water_drips` | `scr_csc_eco` | Truck, water, drips | yes |
| `scr_csc_eco_truck_water_sprayer` | `scr_csc_eco` | Truck, water sprayer | yes |
| `scr_dst_liquid_pipe_pressurized` | `scr_csc_eco` | Breaking, pipe, under pressure | yes |
| `sp_scr_dst_liquid_pipe_pressurized_col` | `scr_csc_eco` | Breaking, pipe, under pressure, impact |  |
| `sp_water_splashes_small` | `scr_csc_eco` | Water, splashes, small |  |
| `scr_csc_msi_gr_exp_balloon` | `scr_csc_msi_gr` | Explosion, balloon |  |
| `sp_exp_extinguisher_powder_spears` | `scr_csc_msi_gr` | Explosion, fire extinguisher, powder, spears |  |
| `scr_csc_psp_launch_exhaust_flames` | `scr_csc_psp` | Launch, exhaust, flames | yes |
| `scr_csc_psp_launch_firework` | `scr_csc_psp` | Launch, firework | yes |
| `scr_csc_psp_pitch_fire_water` | `scr_csc_psp` | Flames on the pitch, water | yes |
| `scr_csc_psp_plane_fire_flare` | `scr_csc_psp` | Plane, fire, flare | yes |
| `scr_csc_psp_plane_smoke_exhaust` | `scr_csc_psp` | Plane, smoke, exhaust | yes |
| `ent_sht_sparks` | `scr_csc_ufo` | Bullet impact, sparks |  |
| `scr_csc_ufo_crash_site_plume` | `scr_csc_ufo` | UFO, crash, plume | yes |
| `scr_csc_ufo_fire_reactor_meltdown` | `scr_csc_ufo` | UFO, fire, reactor meltdown | yes |
| `scr_csc_ufo_fire_tunnel_meltdown` | `scr_csc_ufo` | UFO, fire, tunnel | yes |
| `scr_css_brk_alien_egg` | `scr_csc_ufo` | Breaking, alien, egg |  |
| `scr_ufo_toxic_gas_vent` | `scr_csc_ufo` | UFO, toxic, gas, vent | yes |
| `sp_scr_csc_ufo_fire_reactor_meltdown` | `scr_csc_ufo` | UFO, fire, reactor meltdown |  |
| `sp_scr_csc_ufo_fire_reactor_meltdown_2` | `scr_csc_ufo` | UFO, fire, reactor meltdown |  |
| `sp_scr_csc_ufo_fire_reactor_meltdown_3` | `scr_csc_ufo` | UFO, fire, reactor meltdown |  |
| `scr_csc_ysr_save_veh_fire` | `scr_csc_ysr` | Vehicle, fire | yes |
| `scr_css_ape_dust_pollen` | `scr_css_ape` | Dust, pollen | yes |
| `scr_css_ape_dust_pollen_clues` | `scr_css_ape` | Dust, pollen | yes |
| `scr_css_ape_dust_pollen_pit` | `scr_css_ape` | Dust, pollen | yes |
| `scr_css_ape_dust_pollen_shot` | `scr_css_ape` | Dust, pollen | yes |
| `scr_css_fmm_fist_impact` | `scr_css_fmm` | Fist, impact |  |
| `scr_dis_dtg_ped_ember_smoke` | `scr_discoverables` | Ember, smoke | yes |
| `scr_dis_dtg_ped_fire` | `scr_discoverables` | Fire | yes |
| `scr_dis_dtg_ped_fire_limb` | `scr_discoverables` | Fire, limb | yes |
| `scr_dis_hc_vent_smoke_weed` | `scr_discoverables` | Vent, smoke, cannabis | yes |
| `scr_dis_mdd_smoke_drugs_door` | `scr_discoverables` | Smoke, drugs, door | yes |
| `scr_dis_ped_smoulder` | `scr_discoverables` | Smouldering | yes |
| `scr_dis_wmls_eternal_flame` | `scr_discoverables` | Flame | yes |
| `scr_discoverables_bbq_smoke` | `scr_discoverables` | Barbecue, smoke | yes |
| `scr_discowc_cannon_smoke` | `scr_discoverables` | Cannon, smoke | yes |
| `scr_cec_graffiti_labl_smoke` | `scr_generic` | Graffiti, smoke | yes |
| `scr_generic_door_dust_falling` | `scr_generic` | Plain, door, dust, falling |  |
| `scr_generic_door_dust_ground` | `scr_generic` | Plain, door, dust |  |
| `scr_generic_electric_sparks_switch` | `scr_generic` | Plain, electric sparks, switch |  |
| `scr_generic_electric_sparks_switch_loop` | `scr_generic` | Plain, electric sparks, switch, continuous | yes |
| `scr_generic_lingering_smoke` | `scr_generic` | Plain, smoke |  |
| `scr_generic_plane_exhaust_preupdate` | `scr_generic` | Plain, plane, exhaust | yes |
| `scr_gunshot_decompression` | `scr_generic` | Gunshot, decompression | yes |
| `sp_ent_electric_spark_crackle` | `scr_generic` | Electric spark, crackling |  |
| `sp_scr_generic_door_dust_falling` | `scr_generic` | Plain, door, dust, falling |  |
| `scr_ie_bangs_on_window_win_brk` | `scr_ie` | Knocking, window, window breaking |  |
| `scr_ie_bdc_engine_smoke` | `scr_ie` | Engine, smoke | yes |
| `scr_ie_el_engine_fire_wreck` | `scr_ie` | Engine, fire, wreck | yes |
| `scr_ie_fire_campfire_plume` | `scr_ie` | Campfire, campfire, plume | yes |
| `scr_ie_hauwh_candle_flame_flare` | `scr_ie` | Haunted warehouse, candle, flame flaring up | yes |
| `scr_ie_hauwh_candle_flame_flare_lrg` | `scr_ie` | Haunted warehouse, candle, flame flaring up, large |  |
| `scr_ie_hauwh_candle_flame_flare_medium` | `scr_ie` | Haunted warehouse, candle, flame flaring up, medium | yes |
| `scr_ie_hfw_engine_fire_int` | `scr_ie` | Engine, fire | yes |
| `scr_ie_hfw_engine_fire_panel` | `scr_ie` | Engine, fire, panel | yes |
| `scr_ie_hfw_engine_fire_underarch` | `scr_ie` | Engine, fire | yes |
| `scr_ie_hfw_engine_fire_win` | `scr_ie` | Engine, fire, window | yes |
| `scr_ie_hfw_engine_fire_windshield` | `scr_ie` | Engine, fire, windscreen | yes |
| `scr_ie_stalled_boat_blood` | `scr_ie` | Boat in trouble, boat, blood |  |
| `scr_ie_stalled_boat_engine_smoke` | `scr_ie` | Boat in trouble, boat, engine, smoke | yes |
| `scr_ie_stalled_boat_fire_boat` | `scr_ie` | Boat in trouble, boat, fire | yes |
| `scr_ie_stalled_boat_fire_water` | `scr_ie` | Boat in trouble, boat, fire, water | yes |
| `scr_ie_stalled_jet_ski_fuel_leak` | `scr_ie` | Boat in trouble, jet, fuel, leak | yes |
| `scr_ie_tc_ig_drug_dust` | `scr_ie` | Drug, dust |  |
| `scr_ie_beinf_blood_shark_bite` | `scr_ie_beinf` | Beach influencer and a shark, blood, shark, bite | yes |
| `scr_ie_beinf_blood_shark_bite_ped_struggle` | `scr_ie_beinf` | Beach influencer and a shark, blood, shark, bite, struggle | yes |
| `scr_ie_beinf_limb_water_blood` | `scr_ie_beinf` | Beach influencer and a shark, limb, water, blood | yes |
| `anm_ie_fwypr_blood_bear_bite` | `scr_ie_fwypr` | Protest with a bear, blood, bear, bite |  |
| `anm_scr_ie_fwypr_bear_slash_attack` | `scr_ie_fwypr` | Protest with a bear, bear, attack |  |
| `scr_ie_gfu_petrol_spray_nozzle` | `scr_ie_gfu` | Petrol pump accident, petrol, spray, nozzle | yes |
| `scr_ie_gfu_tub_petrol_splash` | `scr_ie_gfu` | Petrol pump accident, tub, petrol, splash | yes |
| `scr_ie_haufw_dissipation` | `scr_ie_haufw` | Haunted motorway, fading away |  |
| `scr_ie_haufw_escape` | `scr_ie_haufw` | Haunted motorway, escape |  |
| `scr_ie_haufw_haze` | `scr_ie_haufw` | Haunted motorway, haze | yes |
| `scr_ie_haufw_haze_long` | `scr_ie_haufw` | Haunted motorway, haze, long | yes |
| `scr_ie_hauwh_atk_appear_smoke_burst` | `scr_ie_hauwh` | Haunted warehouse, appearing, smoke, burst |  |
| `scr_ie_hauwh_atk_disappear_smoke_burst` | `scr_ie_hauwh` | Haunted warehouse, vanishing, smoke, burst |  |
| `scr_ie_hauwh_blackflies_person_looping` | `scr_ie_hauwh` | Haunted warehouse, black flies | yes |
| `scr_ie_hauwh_light_candle_null` | `scr_ie_hauwh` | Haunted warehouse, light, candle, empty effect | yes |
| `scr_ie_hha_cash_fluttering` | `scr_ie_hha` | Dye pack going off, cash, fluttering | yes |
| `scr_ie_hha_dye_smk_ped_limb` | `scr_ie_hha` | Dye pack going off, dye, smoke, limb | yes |
| `scr_ie_hha_dye_smk_ped_torso` | `scr_ie_hha` | Dye pack going off, dye, smoke, torso | yes |
| `scr_ie_hha_dye_smk_veh_door` | `scr_ie_hha` | Dye pack going off, dye, smoke, door | yes |
| `scr_ie_hha_dye_smk_veh_door_left` | `scr_ie_hha` | Dye pack going off, dye, smoke, door, left | yes |
| `scr_ie_hha_dye_smk_veh_door_right` | `scr_ie_hha` | Dye pack going off, dye, smoke, door, right | yes |
| `scr_ie_hha_dye_smk_veh_interior` | `scr_ie_hha` | Dye pack going off, dye, smoke, interior | yes |
| `scr_ie_hha_dye_smk_veh_window` | `scr_ie_hha` | Dye pack going off, dye, smoke, window | yes |
| `scr_ie_hha_dye_smk_veh_window_backleft` | `scr_ie_hha` | Dye pack going off, dye, smoke, window | yes |
| `scr_ie_hha_dye_smk_veh_window_backright` | `scr_ie_hha` | Dye pack going off, dye, smoke, window | yes |
| `scr_ie_hha_dye_smk_veh_window_frontleft` | `scr_ie_hha` | Dye pack going off, dye, smoke, window | yes |
| `scr_ie_hha_dye_smk_veh_window_frontright` | `scr_ie_hha` | Dye pack going off, dye, smoke, window | yes |
| `scr_ie_hha_veh_smoke` | `scr_ie_hha` | Dye pack going off, vehicle, smoke | yes |
| `scr_ie_sexrb_spark_crackle` | `scr_ie_sexrb` | Robots breaking loose, spark, crackling | yes |
| `scr_ie_sexrb_switch_sparks` | `scr_ie_sexrb` | Robots breaking loose, switch, sparks |  |
| `sp_ent_electric_spark_crackle` | `scr_ie_sexrb` | Electric spark, crackling |  |
| `sp_ent_electric_spark_faint` | `scr_ie_sexrb` | Electric spark, faint |  |
| `scr_ie_snatcher_smoke_bomb_poof` | `scr_ie_snatcher` | Snatch thief, smoke, bomb |  |
| `anm_ie_sv_wheel_spray_mud_soft` | `scr_ie_sv` | Spray from a wheel, mud, soft | yes |
| `scr_ie_sv_wheel_spray_mud_soft` | `scr_ie_sv` | Spray from a wheel, mud, soft | yes |
| `scr_intro_plane_cough_smoke` | `scr_intro` | Plane, cough, smoke | yes |
| `veh_engine_smoke_nopanel` | `scr_intro` | Engine, smoke | yes |
| `scr_meditation_focus_mode_breathing_ring` | `scr_meditation` | Meditation, focus mode, breathing, ring | yes |
| `scr_meditation_focus_mode_breathing_ring_complete` | `scr_meditation` | Meditation, focus mode, breathing, ring | yes |
| `scr_meditation_focus_mode_breathing_ring_converge` | `scr_meditation` | Meditation, focus mode, breathing, ring |  |
| `scr_meditation_focus_mode_breathing_ring_glow` | `scr_meditation` | Meditation, focus mode, breathing, ring, glow |  |
| `scr_merc_truck_metal_scrape` | `scr_merc` | Truck, metal, scrape | yes |
| `scr_nie_broke_down_car` | `scr_nie` | Car | yes |
| `scr_nie_coal_roll_burnout` | `scr_nie` | Black smoke, burnout | yes |
| `scr_nie_coal_roll_burnout_init` | `scr_nie` | Black smoke, burnout |  |
| `scr_nie_pbf_fire_pallet` | `scr_nie` | Fire, pallet | yes |
| `scr_nie_pbtc_fire_tire` | `scr_nie` | Fire, tyre | yes |
| `scr_nie_pc_engine_fire` | `scr_nie` | Computer, engine, fire | yes |
| `scr_nie_pc_engine_smoke` | `scr_nie` | Computer, engine, smoke | yes |
| `scr_oper_canister_smoke` | `scr_operation` | Canister, smoke | yes |
| `scr_oper_dst_apartment_wall_smash` | `scr_operation` | Breaking, flat, wall, smashing |  |
| `scr_oper_exp_lab_door_breach` | `scr_operation` | Explosion, laboratory, door blown open |  |
| `scr_oper_exp_van_door_breach` | `scr_operation` | Explosion, van, door blown open |  |
| `scr_oper_canister_smoke` | `scr_placeholder` | Canister, smoke | yes |
| `scr_swat_canister_smoke` | `scr_placeholder` | SWAT team, canister, smoke | yes |
| `sp_exp_grd_firebottle_fire_trail_spread` | `scr_placeholder` | Explosion, on the ground, Molotov cocktail, trail of fire, spreading |  |
| `sp_exp_smoke_spears` | `scr_placeholder` | Explosion, smoke, spears |  |
| `sp_exp_sparks_med` | `scr_placeholder` | Explosion, sparks, medium |  |
| `sp_veh_light_smash_spark` | `scr_placeholder` | Vehicle light breaking, spark |  |
| `veh_light_smash_clear` | `scr_placeholder` | Vehicle light breaking, clear glass |  |
| `scr_puz_ffmh_pixie_trail` | `scr_puz` | Mini-game, trail | yes |
| `scr_puz_sjdt_cloud_puff` | `scr_puz` | Mini-game, cloud |  |
| `scr_scs_crop_dusting` | `scr_scs` | Crop dusting | yes |
| `scr_scs_monster_man_chem_drip_limb` | `scr_scs` | Monster, chemical, drip, limb | yes |
| `scr_scs_monster_man_chem_drip_torso` | `scr_scs` | Monster, chemical, drip, torso | yes |
| `scr_scs_monster_man_chem_shake_off` | `scr_scs` | Monster, chemical |  |
| `scr_scs_monster_man_duster_spray_1a` | `scr_scs` | Monster, crop duster, spray | yes |
| `scr_scs_monster_man_duster_spray_1b` | `scr_scs` | Monster, crop duster, spray | yes |
| `scr_scs_monster_man_duster_spray_1c` | `scr_scs` | Monster, crop duster, spray | yes |
| `scr_scs_monster_man_duster_spray_1d` | `scr_scs` | Monster, crop duster, spray | yes |
| `scr_scs_monster_man_rampage_mortorbike` | `scr_scs` | Monster, rampage | yes |
| `scr_scs_monster_man_toxic_gas` | `scr_scs` | Monster, toxic, gas |  |
| `scr_scs_monster_man_toxic_gas_limb` | `scr_scs` | Monster, toxic, gas, limb | yes |
| `scr_scs_monster_man_toxic_gas_linger` | `scr_scs` | Monster, toxic, gas, lingering | yes |
| `scr_scs_monster_man_toxic_gas_torso` | `scr_scs` | Monster, toxic, gas, torso | yes |
| `scr_scs_monster_man_toxic_trail` | `scr_scs` | Monster, toxic, trail | yes |
| `sp_scr_scs_monster_man_toxic_bubbles` | `scr_scs` | Monster, toxic, bubbles |  |
| `sp_scr_scs_monster_man_toxic_gas_spears` | `scr_scs` | Monster, toxic, gas, spears |  |
| `scr_sec_arom_electric_sparks` | `scr_sec_arom` | Electric sparks | yes |
| `sp_ent_electric_spark_faint` | `scr_sec_arom` | Electric spark, faint |  |
| `scr_secrelm_ghost_dissipation` | `scr_secrelm` | Ghost of the lighthouse, ghost, fading away |  |
| `scr_secrelm_ghost_dissipation_linger` | `scr_secrelm` | Ghost of the lighthouse, ghost, fading away, lingering |  |
| `scr_secrelm_ghost_ship` | `scr_secrelm` | Ghost of the lighthouse, ghost, ship | yes |
| `scr_story0_ah_fin_cloud` | `scr_story0_ah_fin` | Cloud | yes |
| `scr_story0_air_recru_melee_impact` | `scr_story0_air_recru` | Fighting, impact, "Team Building" |  |
| `scr_story0_bh_fin_smoke_grenade` | `scr_story0_bh_fin` | Smoke grenade | yes |
| `scr_story0_bh_fin_tower_post_smoke_column` | `scr_story0_bh_fin` | Tower, smoke afterwards, column | yes |
| `scr_tool_drill_bit_sparks` | `scr_story0_bh_fin` | Tool, drill, sparks | yes |
| `scr_tool_drill_motor_smoke` | `scr_story0_bh_fin` | Tool, drill, motor, smoke | yes |
| `scr_story0_bh_prep_aew_engine_exp` | `scr_story0_bh_prep` | Engine, explosion |  |
| `scr_story0_bh_prep_aew_engine_smoke` | `scr_story0_bh_prep` | Engine, smoke | yes |
| `scr_story0_bh_prep_plane_aew_crash` | `scr_story0_bh_prep` | Plane, crash | yes |
| `scr_story0_bh_prep_safe_pull_dust` | `scr_story0_bh_prep` | Safe, dust |  |
| `scr_story0_bil_ha_ex_structure_fire` | `scr_story0_bil_ha` | Structure, fire | yes |
| `scr_story0_bil_ha_ex_structure_fire_win` | `scr_story0_bil_ha` | Structure, fire, window | yes |
| `scr_story0_bil_ms_con_exp` | `scr_story0_bil_ms` | Explosion |  |
| `scr_story0_bil_ms_motorbike_smk` | `scr_story0_bil_ms` | Motorbike, smoke | yes |
| `scr_story0_bil_pent_car_exp` | `scr_story0_bil_pent` | Car, explosion, "The End of the Road" |  |
| `scr_story0_bil_pent_exp_offscreen` | `scr_story0_bil_pent` | Explosion, "The End of the Road" |  |
| `scr_story0_bil_pent_sauna_steam` | `scr_story0_bil_pent` | Steam, "The End of the Road" | yes |
| `sp_anm_story0_bil_pent_exp_rpg_smoke_trail` | `scr_story0_bil_pent` | Explosion, rocket launcher, smoke trail, "The End of the Road" |  |
| `sp_anm_story0_bil_pent_exp_rpg_spark_trails` | `scr_story0_bil_pent` | Explosion, rocket launcher, spark, trails, "The End of the Road" |  |
| `sp_exp_smoke_spark_trails` | `scr_story0_bil_pent` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `scr_story0_bil_pent` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `scr_story0_bil_pent` | Explosion, spark, trails |  |
| `scr_story0_bil_preci_int_flames` | `scr_story0_bil_preci` | Flames, "Protective Custody" | yes |
| `scr_story0_bil_preci_truck_flames` | `scr_story0_bil_preci` | Truck, flames, "Protective Custody" | yes |
| `sp_scr_story0_bil_preci_flames` | `scr_story0_bil_preci` | Flames, "Protective Custody" |  |
| `scr_story0_bil_pu_blood_drips` | `scr_story0_bil_pu` | Blood, drips | yes |
| `scr_story0_bil_pu_jason_blood_trail` | `scr_story0_bil_pu` | Jason, trail of blood | yes |
| `scr_story0_bil_red_impact_dust` | `scr_story0_bil_red` | Impact, dust, "Caught Slipping" |  |
| `scr_story0_clb_party_blood_impact_melee` | `scr_story0_clb_party` | Blood, impact, fighting, "Headliners" |  |
| `scr_story0_clb_party_glass_blood_drip` | `scr_story0_clb_party` | Glass, blood, drip, "Headliners" |  |
| `scr_story0_clb_party_saliva_impact_melee` | `scr_story0_clb_party` | Saliva, impact, fighting, "Headliners" |  |
| `scr_debris_paper_confetti` | `scr_story0_club_lp` | Debris, paper, confetti | yes |
| `scr_fog_machine_dir` | `scr_story0_club_lp` | Fog, machine | yes |
| `scr_story0_club_lp_dj_pyro` | `scr_story0_club_lp` | DJ, stage fireworks | yes |
| `scr_story0_club_vv_burnout` | `scr_story0_club_vv` | Burnout | yes |
| `scr_story0_club_vv_paint_spray` | `scr_story0_club_vv` | Paint, spray | yes |
| `scr_story0_coa_raid_bridge_exp` | `scr_story0_coa_raid` | Bridge, explosion, "Operation Savage Glory" |  |
| `scr_story0_coa_raid_driver_underwater` | `scr_story0_coa_raid` | Driver, underwater, "Operation Savage Glory" | yes |
| `scr_story0_coa_raid_ship_fire_lod` | `scr_story0_coa_raid` | Ship, fire, distant version, "Operation Savage Glory" | yes |
| `sp_exp_smoke_spark_trails` | `scr_story0_coa_raid` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `scr_story0_coa_raid` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `scr_story0_coa_raid` | Explosion, spark, trails |  |
| `scr_story0_coa_sh_blowtorch` | `scr_story0_coa_sh` | Blowtorch | yes |
| `scr_story0_coa_sh_blowtorch_hotmetal` | `scr_story0_coa_sh` | Blowtorch | yes |
| `scr_story0_coa_sh_boat_signal_flare` | `scr_story0_coa_sh` | Boat, flare | yes |
| `scr_story0_coa_sh_exp` | `scr_story0_coa_sh` | Explosion |  |
| `scr_story0_coa_sh_exp_base` | `scr_story0_coa_sh` | Explosion, base |  |
| `scr_story0_coa_sh_exp_impact` | `scr_story0_coa_sh` | Explosion, impact |  |
| `scr_story0_coa_sh_heli_mist` | `scr_story0_coa_sh` | Helicopter, mist | yes |
| `sp_exp_smoke_trail` | `scr_story0_coa_sh` | Explosion, smoke trail |  |
| `sp_scr_story0_coa_sh_blowtorch` | `scr_story0_coa_sh` | Blowtorch |  |
| `scr_story0_coh_dt_bonfire` | `scr_story0_coh_dt` | Bonfire | yes |
| `scr_story0_coh_dt_boss_fireball` | `scr_story0_coh_dt` | Boss, fireball | yes |
| `scr_story0_coh_dt_death_explo` | `scr_story0_coh_dt` | Death, explosion |  |
| `scr_story0_coh_dt_spawn_explo` | `scr_story0_coh_dt` | Explosion |  |
| `sp_scr_story0_coh_dt_death_explo_trails` | `scr_story0_coh_dt` | Death, explosion, trails |  |
| `scr_story0_csc_psp_fire_stunt_ring` | `scr_story0_csc_psp` | Fire, stunt, ring | yes |
| `scr_story0_int_bc_drug_splash` | `scr_story0_int_bc` | Drug, splash |  |
| `scr_story0_int_bc_fomo_windmill` | `scr_story0_int_bc` | Windmill | yes |
| `scr_story0_mny_party_blood_impact_entry_heel` | `scr_story0_mny_party` | Blood, hit, "Party Hard" |  |
| `scr_story0_mny_party_blood_impact_melee` | `scr_story0_mny_party` | Blood, impact, fighting, "Party Hard" |  |
| `scr_story0_mny_prty_elevator_sparks` | `scr_story0_mny_party` | Lift, sparks | yes |
| `scr_story0_rob_da_crash_exp` | `scr_story0_rob_da` | Crash, explosion |  |
| `sp_exp_smoke_spark_trails` | `scr_story0_rob_da` | Explosion, smoke, spark, trails |  |
| `sp_exp_smoke_trail` | `scr_story0_rob_da` | Explosion, smoke trail |  |
| `sp_exp_spark_trails` | `scr_story0_rob_da` | Explosion, spark, trails |  |
| `scr_story0_rob_gd_car_impact` | `scr_story0_rob_gd` | Car, impact |  |
| `scr_story0_rob_gd_dye_pack_proj` | `scr_story0_rob_gd` | Dye pack, projectile | yes |
| `scr_story0_rob_gd_dye_pack_thrown` | `scr_story0_rob_gd` | Dye pack |  |
| `scr_story0_rob_gd_fire_vehicle_raul` | `scr_story0_rob_gd` | Fire, Raul | yes |
| `scr_story0_up_wym_car_tune_smoke` | `scr_story0_up` | Car, smoke | yes |
| `scr_swat_canister_smoke` | `scr_swat` | SWAT team, canister, smoke | yes |
| `scr_swat_exp_panic_room_breach` | `scr_swat` | SWAT team, explosion, breach |  |
| `scr_liquid_water_drip` | `scr_water` | Water, drip | yes |
| `scr_liquid_water_shower` | `scr_water` | Water, shower | yes |
| `scr_obj_splash_drips` | `scr_water` | Splash, drips | yes |
| `scr_obj_splash_in` | `scr_water` | Splash, going into the water |  |
| `scr_obj_splash_out` | `scr_water` | Splash, coming out of the water |  |
| `scr_obj_splash_wade` | `scr_water` | Splash, wading | yes |
| `scr_ped_breath_scuba` | `scr_water` | Breath, scuba |  |
| `scr_water_fire_hydrant` | `scr_water` | Hydrant, water | yes |
| `sp_exp_grd_fire_hydrant_drops` | `scr_water` | Explosion, on the ground, hydrant, drops |  |
| `sp_liq_wtr_drips_roof_edge` | `scr_water` | Water, drips, roof, edge |  |
| `sp_ped_breath_scuba_surface` | `scr_water` | Breath, scuba, surface |  |
| `scr_ws_sv_flying_cash_flying` | `scr_ws_sv` | Cash |  |
| `sp_scr_ws_sv_flying_cash_trails` | `scr_ws_sv` | Cash, trails |  |
