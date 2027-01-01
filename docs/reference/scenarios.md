# Scenarios

The 873 things a character can be set to do: lean on a wall, sit on a bench, smoke, mow the lawn. [TaskStartScenarioInPlaceHash](natives/TASK/TaskStartScenarioInPlaceHash.md) starts one where the ped stands,
[TaskStartScenarioAtPosition](natives/TASK/TaskStartScenarioAtPosition.md) at a place and a heading. One that needs something (a wall, a chair, a counter) plays without it, in the air: put the ped in front of it.

```lua
-- client: I lean on the wall on my left
TaskStartScenarioInPlaceHash(PlayerPedId(), 'DPS_Lean_Wall_OnLeft', -1, true, 0, -1.0)
```

## Standing

| Name | What it is | Needs |
|---|---|---|
| `DPS_Stand` | Stand |  |
| `DPS_Stand_ItemUse` | Stand and use an object |  |
| `buddy_lean_counter_front` | With a friend, leaning, at a counter | a counter |
| `buddy_lean_counter_onright_drink` | With a friend, leaning, at a counter, drinking | a counter |
| `buddy_lean_railing_front_drink_beer` | With a friend, leaning on a railing, drinking, beer | a railing |
| `buddy_lean_railing_front_drink_coffee` | With a friend, leaning on a railing, drinking, coffee | a railing |
| `buddy_prop_benchpress_lift` | With a friend, bench press, lifting |  |
| `buddy_prop_exercisebike` | With a friend, on an exercise bike |  |
| `buddy_prop_pullupbar_pullup` | With a friend, pull-up bar, pull-ups |  |
| `buddy_prop_squatrack_squats` | With a friend, squat rack, squats |  |
| `buddy_prop_treadmill` | With a friend, on a treadmill |  |
| `buddy_sit_barstool_atbar_right_drink` | With a friend, sitting, on a bar stool, at a bar, right | a bar stool |
| `itemuse_stand_feettogether_armsneutral` | Holding an object, standing, feet together |  |
| `itemuse_stand_feettogether_armsneutral_makeitrain` | Holding an object, standing, feet together, throwing money |  |
| `lite_lean_railing_front_joh_makeitrain_far` | Leaning on a railing, throwing money | a railing |
| `lite_lean_railing_front_joh_makeitrain_near_smoke_weed` | Leaning on a railing, throwing money, smoking a joint | a railing |
| `lite_lean_railing_onback_joh_makeitrain_near` | Back against a railing, throwing money | a railing |
| `lite_lean_railing_onleft_joh_makeitrain_near` | Leaning, at a railing, throwing money, on the left side | a railing |
| `lite_lying_ground_intoxicateddrugunresponsive` | Lying down, on the ground, out cold |  |
| `lite_sit_bench_intoxicateddrugunresponsive` | Sitting, on a bench, out cold | a bench |
| `lite_sit_chair_leanback_joh_makeitrain_near` | Sitting, on a chair, leaning back, throwing money | a chair |
| `lite_sit_chair_leanforward_joh_makeitrain_far` | Sitting, on a chair, leaning forward, throwing money | a chair |
| `lite_sit_ground_backonwall_intoxicateddrugunresponsive` | Sitting, on the ground, back to the wall, out cold |  |
| `lite_sit_sofa_leanback_joh_makeitrain_near` | Sitting, on a sofa, leaning back, throwing money | a sofa |
| `lite_sit_sofa_leanforward_joh_makeitrain_near` | Sitting, on a sofa, leaning forward, throwing money | a sofa |
| `lite_sit_sofa_leanforward_joh_makeitrain_near_cellphone` | Sitting, on a sofa, leaning forward, throwing money, on the phone | a sofa |
| `lite_sit_stage_joh_makeitrain_near` | Sitting, on stage, throwing money |  |
| `lite_stand_intoxicateddrugunresponsive` | Standing, out cold |  |
| `lite_stand_joh_makeitrain_far` | Standing, throwing money |  |
| `lite_stand_joh_makeitrain_near` | Standing, throwing money |  |
| `lite_stand_joh_makeitrain_near_drink_champagne` | Standing, throwing money, drinking |  |
| `lite_stand_railing_onback_joh_makeitrain_near_cellphone` | Standing, back to the railing, throwing money, on the phone | a railing |
| `mammal_cat_poop_base` | Cat, pooping, main pose |  |
| `prop_atm_withdrawal` | Cash machine, withdrawing money |  |
| `prop_bbqgas_cook_burgers` | At a barbecue, cooking, burgers |  |
| `prop_benchpress_lift` | Bench press, lifting |  |
| `prop_cablecrossovers` | On a cable machine |  |
| `prop_cashregister_shopkeeper_timid` | Cash register, shopkeeper, shy |  |
| `prop_cooler_grabdrink` | Taking a drink from a cool box |  |
| `prop_dipbar_dips` | Dips on parallel bars |  |
| `prop_djbooth_hiphop` | DJ booth, hip-hop |  |
| `prop_djbooth_joh` | DJ booth |  |
| `prop_djbooth_latin` | DJ booth, Latin |  |
| `prop_djbooth_techno` | DJ booth, techno |  |
| `prop_dumpster_rummage` | Rummaging in a dumpster |  |
| `prop_exercisebike` | On an exercise bike |  |
| `prop_flattopgrill_cook_meat` | At a griddle, cooking |  |
| `prop_flattopgrill_cook_veggies` | At a griddle, cooking, vegetables |  |
| `prop_generator_repair` | Repairing a generator |  |
| `prop_hostessbooth_stand` | Host stand, standing |  |
| `prop_hottub_sitin` | In a hot tub, sitting | a hot tub |
| `prop_hottub_sitin_drink` | In a hot tub, sitting, drinking | a hot tub |
| `prop_hottub_sitin_smoke` | In a hot tub, sitting, smoking | a hot tub |
| `prop_hottub_siton` | In a hot tub, sitting | a hot tub |
| `prop_hottub_siton_drink` | In a hot tub, sitting, drinking | a hot tub |
| `prop_hottub_siton_smoke` | In a hot tub, sitting, smoking | a hot tub |
| `prop_jackhammer_ground` | With a jackhammer, on the ground |  |
| `prop_latpulldown` | Lat pulldown |  |
| `prop_legpress` | Leg press |  |
| `prop_parkingmeterdigital` | At a parking meter |  |
| `prop_pectoralfly` | Chest fly |  |
| `prop_pillpress` | Using a pill press |  |
| `prop_posiscreen_enterorder` | Typing an order on a till |  |
| `prop_posiscreen_waiting` | Waiting at a till |  |
| `prop_pressurewasher_wall` | With a pressure washer, against a wall | a wall |
| `prop_pullupbar_pullup_240cm` | Pull-up bar, pull-ups |  |
| `prop_sink_wash_hands` | Washing hands at a sink |  |
| `prop_squatrack_squats` | Squat rack, squats |  |
| `prop_watercooler` | At a water cooler |  |
| `prop_workoutbench_flat_dumbbellfly` | On a weight bench, dumbbell flys |  |
| `prop_workoutbench_flat_dumbbellpress` | On a weight bench, dumbbell press |  |
| `rsp_stand_generic_gangvibe` | Standing, gang look |  |
| `Stand` | Standing |  |
| `stand_applysuntanlotion` | Standing, putting on sun cream |  |
| `Stand_ArmsCrossed` | Standing, arms crossed |  |
| `Stand_ArmsCrossed_GangVibe` | Standing, arms crossed, gang look |  |
| `Stand_ArmsCrossed_GangVibe_Smoke` | Standing, arms crossed, gang look, smoking |  |
| `stand_armscrossed_xxl` | Standing, arms crossed, very heavy |  |
| `stand_barbell_bicepcurls` | Standing, with a barbell |  |
| `stand_barbell_deadlift` | Standing, with a barbell, deadlift |  |
| `stand_basketball_hold` | Standing, holding a basketball |  |
| `stand_basketball_loco` | Dribbling a basketball, on the move |  |
| `stand_binoculars` | Standing, with binoculars |  |
| `stand_browse_armscrossed` | Standing, browsing, arms crossed |  |
| `stand_browse_lowshelf` | Standing, browsing, low shelf |  |
| `stand_browse_medshelf` | Standing, browsing, middle shelf |  |
| `Stand_Browse_Table` | Standing, browsing, at a table | a table |
| `Stand_Browse_Window` | Standing, browsing, at a window |  |
| `stand_burpee` | Standing, burpees |  |
| `stand_camera_takephoto` | Standing, taking a photo with a camera |  |
| `stand_cellphone` | Standing, on the phone |  |
| `stand_cellphone_camera` | Standing, filming with the phone |  |
| `stand_cellphone_camera_overhead` | Standing, filming with the phone held high |  |
| `stand_cellphone_camera_selfie` | Standing, taking a selfie |  |
| `Stand_CellPhone_GangVibe` | Standing, on the phone, gang look |  |
| `stand_cellphone_payterminal` | Standing, on the phone, card terminal |  |
| `stand_checkmap` | Standing, checking a map |  |
| `stand_cheer` | Standing, cheering |  |
| `stand_cheer_drink` | Standing, cheering, drinking |  |
| `stand_cheer_smoke` | Standing, cheering, smoking |  |
| `stand_clean_bar` | Standing, cleaning, at a bar |  |
| `stand_clean_counter` | Standing, cleaning, at a counter | a counter |
| `stand_clean_counter_spraybottle` | Standing, cleaning, at a counter, with a spray bottle | a counter |
| `stand_clean_glass` | Standing, cleaning, glass |  |
| `stand_clean_table` | Standing, cleaning, at a table | a table |
| `stand_clean_table_spraybottle` | Standing, cleaning, at a table, with a spray bottle | a table |
| `stand_clean_window` | Standing, cleaning, at a window |  |
| `stand_clipboard_inventory` | Standing, stocktaking with a clipboard |  |
| `stand_construction_flagger` | Standing, stopping traffic at road works |  |
| `Stand_Counter_Browse_GlassCase` | Standing, at a counter, browsing, glass case | a counter |
| `stand_counter_chop_veggies` | Standing, at a counter, vegetables | a counter |
| `stand_counter_computer` | Standing, at a counter, computer | a counter |
| `stand_counter_computer_ifruit` | Standing, at a counter, computer | a counter |
| `stand_counter_laptop` | Standing, at a counter, laptop | a counter |
| `stand_counter_shopkeeper` | Standing, at a counter, shopkeeper | a counter |
| `stand_curls_botharmsalternating` | Standing, curls |  |
| `stand_dance_drunk_med` | Standing, dancing, drunk |  |
| `stand_dance_hiphop_cringe_med` | Standing, hip-hop dancing, badly |  |
| `stand_dance_hiphop_high` | Standing, hip-hop dancing, high |  |
| `stand_dance_hiphop_low` | Standing, hip-hop dancing, low energy |  |
| `stand_dance_hiphop_med` | Standing, hip-hop dancing |  |
| `stand_dance_hiphop_sexy_high` | Standing, hip-hop dancing, sensual, high |  |
| `stand_dance_hiphop_sexy_low` | Standing, hip-hop dancing, sensual, low energy |  |
| `stand_dance_hiphop_sexy_max` | Standing, hip-hop dancing, sensual, full energy |  |
| `stand_dance_hiphop_sexy_med` | Standing, hip-hop dancing, sensual |  |
| `stand_dance_hiphop_smoke` | Standing, hip-hop dancing, smoking |  |
| `stand_dance_hiphop_withproprhand_low` | Standing, hip-hop dancing, object in the right hand, low energy |  |
| `stand_dance_hiphop_withproprhand_med` | Standing, hip-hop dancing, object in the right hand |  |
| `stand_dance_latin_cellphone_low` | Standing, Latin dancing, on the phone, low energy |  |
| `stand_dance_latin_drink_low` | Standing, Latin dancing, drinking, low energy |  |
| `stand_dance_latin_drink_med` | Standing, Latin dancing, drinking |  |
| `stand_dance_latin_high` | Standing, Latin dancing, high |  |
| `stand_dance_latin_low` | Standing, Latin dancing, low energy |  |
| `stand_dance_latin_med` | Standing, Latin dancing |  |
| `stand_dance_latin_sexy_cellphone_high` | Standing, Latin dancing, sensual, on the phone, high |  |
| `stand_dance_latin_sexy_cellphone_low` | Standing, Latin dancing, sensual, on the phone, low energy |  |
| `stand_dance_latin_sexy_drink_low` | Standing, Latin dancing, sensual, drinking, low energy |  |
| `stand_dance_latin_sexy_handsinair_high` | Standing, Latin dancing, sensual, hands in the air, high |  |
| `stand_dance_latin_sexy_high` | Standing, Latin dancing, sensual, high |  |
| `stand_dance_latin_sexy_low` | Standing, Latin dancing, sensual, low energy |  |
| `stand_dance_rock_drink_high` | Standing, rock dancing, drinking, high |  |
| `stand_dance_rock_drink_low` | Standing, rock dancing, drinking, low energy |  |
| `stand_dance_rock_drink_max` | Standing, rock dancing, drinking, full energy |  |
| `stand_dance_rock_drink_med` | Standing, rock dancing, drinking |  |
| `stand_dance_rock_high` | Standing, rock dancing, high |  |
| `stand_dance_rock_low` | Standing, rock dancing, low energy |  |
| `stand_dance_rock_med` | Standing, rock dancing |  |
| `stand_dance_rock_sexy_high` | Standing, rock dancing, sensual, high |  |
| `stand_dance_rock_sexy_low` | Standing, rock dancing, sensual, low energy |  |
| `stand_dance_rock_sexy_max` | Standing, rock dancing, sensual, full energy |  |
| `stand_dance_rock_sexy_med` | Standing, rock dancing, sensual |  |
| `stand_dance_sexy_waiting_dancer` | Standing, dancing, sensual, waiting, dancer |  |
| `stand_dance_techno_cringe_med` | Standing, techno dancing, badly |  |
| `stand_dance_techno_handsinair_high` | Standing, techno dancing, hands in the air, high |  |
| `stand_dance_techno_handsinair_low` | Standing, techno dancing, hands in the air, low energy |  |
| `stand_dance_techno_handsinair_max` | Standing, techno dancing, hands in the air, full energy |  |
| `stand_dance_techno_handsinair_med` | Standing, techno dancing, hands in the air |  |
| `stand_dance_techno_high` | Standing, techno dancing, high |  |
| `stand_dance_techno_low` | Standing, techno dancing, low energy |  |
| `stand_dance_techno_max` | Standing, techno dancing, full energy |  |
| `stand_dance_techno_med` | Standing, techno dancing |  |
| `stand_dance_techno_sexy_high` | Standing, techno dancing, sensual, high |  |
| `stand_dance_techno_sexy_low` | Standing, techno dancing, sensual, low energy |  |
| `stand_dance_techno_sexy_max` | Standing, techno dancing, sensual, full energy |  |
| `stand_dance_techno_sexy_med` | Standing, techno dancing, sensual |  |
| `stand_dance_twerk` | Standing, dancing, twerking |  |
| `stand_drill_wall` | Standing, drilling, against a wall | a wall |
| `stand_drink` | Standing, drinking |  |
| `Stand_Drink_Cellphone` | Standing, drinking, on the phone |  |
| `stand_drink_drunk` | Standing, drinking, drunk |  |
| `Stand_Drink_GangVibe` | Standing, drinking, gang look |  |
| `stand_dumbbell_frontraises` | Standing, dumbbell front raises |  |
| `stand_dumbbell_shrug` | Standing, dumbbell shrugs |  |
| `stand_eat_handheldfood` | Standing, eating, food in hand |  |
| `stand_exhausted` | Standing, exhausted |  |
| `stand_fishing` | Standing, fishing |  |
| `stand_flirty` | Standing, flirting |  |
| `stand_generic` | Standing |  |
| `Stand_Generic_GangVibe` | Standing, gang look |  |
| `stand_golf_scorecard` | Standing, filling in a golf scorecard |  |
| `stand_grabberarm_pickup_trash` | Standing, picking up, rubbish |  |
| `Stand_Guard_Rifle` | Standing, on guard, rifle |  |
| `Stand_Guard_Rifle_Bored` | Standing, on guard, rifle, bored |  |
| `Stand_Guard_Unarmed` | Standing, on guard, unarmed |  |
| `stand_hammer_wall` | Standing, hammering, against a wall | a wall |
| `stand_hedgeclippers` | Standing, with hedge shears |  |
| `stand_hedgetrimmer` | Standing, with a hedge trimmer |  |
| `stand_hose_driveway` | Standing, hosing down a driveway |  |
| `stand_hose_lawn` | Standing, watering a lawn |  |
| `stand_ill` | Standing, feeling ill |  |
| `stand_inpool` | Standing, in the pool |  |
| `Stand_Inspect` | Standing, inspecting |  |
| `stand_inspect_caronlift_undercarriage` | Standing, inspecting the underside of a car on a lift |  |
| `stand_inwater_edgeofpool` | Standing, in the water, at the edge of a pool |  |
| `stand_lateralraises` | Standing, lateral raises |  |
| `stand_leafblower` | Standing, with a leaf blower |  |
| `stand_look_inwindow_creepy` | Standing, peering through a window |  |
| `stand_mirror_oversink` | Standing, at a mirror, over a sink |  |
| `stand_mirror_oversink_lipstick` | Standing, at a mirror, putting on lipstick |  |
| `stand_mirror_selfie` | Standing, at a mirror, taking a selfie |  |
| `stand_mirror_tall` | Standing, at a mirror |  |
| `stand_mop_floor` | Standing, with a mop, on the floor |  |
| `stand_mop_floor_bucket` | Standing, with a mop, on the floor, with a bucket |  |
| `stand_mop_floor_bucket_pickup` | Standing, with a mop, on the floor, with a bucket, picking up |  |
| `stand_mop_floor_bucket_putdown` | Standing, with a mop, on the floor, with a bucket, putting down |  |
| `stand_patrol_military` | Standing guard, soldier |  |
| `stand_pee` | Standing, peeing |  |
| `Stand_Police_Guard` | Standing, police, on guard |  |
| `stand_proteinshake` | Standing, drinking a protein shake |  |
| `stand_rake` | Standing, raking |  |
| `stand_read_magazine` | Standing, reading, magazine |  |
| `stand_scan_box_warehouseshelf` | Standing, scanning items, box, warehouse shelf |  |
| `stand_shopkeeper` | Standing, shopkeeper |  |
| `Stand_Smoke` | Standing, smoking |  |
| `Stand_Smoke_Blunt_HipHop` | Standing, smoking, blunt, hip-hop |  |
| `stand_smoke_drunk` | Standing, smoking, drunk |  |
| `Stand_Smoke_GangVibe` | Standing, smoking, gang look |  |
| `stand_smoke_pipe` | Standing, smoking, pipe |  |
| `stand_squats` | Standing, squats |  |
| `stand_stressed` | Standing, stressed |  |
| `stand_stretch` | Standing, stretching |  |
| `stand_stretch_arms` | Standing, stretching, arms |  |
| `stand_surveyconstruction` | Standing, surveying a building site |  |
| `stand_sweep_withdustpan` | Standing, sweeping with a dustpan |  |
| `Stand_Sweep_WithPushBroom` | Standing, sweeping with a push broom |  |
| `stand_sweep_withstrawbroom` | Standing, sweeping with a straw broom |  |
| `stand_table_baggingpills` | Standing, at a table, bagging pills | a table |
| `stand_tablet` | Standing, tablet |  |
| `stand_till_soil` | Standing, tilling the soil |  |
| `stand_tweak` | Standing, tweaking on drugs |  |
| `stand_wait` | Standing, waiting |  |
| `stand_wateringcan_planters` | Standing, with a watering can |  |
| `stand_weedwacker_ground` | Standing, with a strimmer, on the ground |  |
| `stand_weld_counter` | Standing, welding, at a counter | a counter |
| `stand_workbench_clean_carpart` | Standing, cleaning a car part at a workbench |  |
| `stand_write_notebook` | Standing, writing, notebook |  |
| `standard_3lyr` | Standard, three layers |  |
| `swim_atedgeofpool_deepend_facedown` | Swimming, at the edge of a pool, deep end, face down |  |
| `swim_atedgeofpool_deepend_faceup` | Swimming, at the edge of a pool, deep end, face up |  |
| `swim_atedgeofpool_deepend_front_drink` | Swimming, at the edge of a pool, deep end, drinking |  |
| `swim_atedgeofpool_deepend_onleft` | Swimming, at the edge of a pool, deep end |  |
| `swim_atedgeofpool_deepend_onright` | Swimming, at the edge of a pool, deep end |  |
| `swim_atedgeofpool_deepend_onright_drink` | Swimming, at the edge of a pool, deep end, drinking |  |
| `swim_atedgeofpool_shallowend_facedown` | Swimming, at the edge of a pool, shallow end, face down |  |
| `swim_atedgeofpool_shallowend_faceup` | Swimming, at the edge of a pool, shallow end, face up |  |
| `swim_atedgeofpool_shallowend_front_drink` | Swimming, at the edge of a pool, shallow end, drinking |  |
| `swim_atedgeofpool_shallowend_onleft` | Swimming, at the edge of a pool, shallow end |  |
| `swim_atedgeofpool_shallowend_onright` | Swimming, at the edge of a pool, shallow end |  |
| `swim_atedgeofpool_shallowend_onright_drink` | Swimming, at the edge of a pool, shallow end, drinking |  |
| `walk` | Walking |  |

## Sitting

| Name | What it is | Needs |
|---|---|---|
| `DPS_Sit_Ground` | Sit on the ground |  |
| `DPS_Sit_Ledge_Above` | Sit on a ledge, from above | a ledge |
| `DPS_Sit_Ledge_Below` | Sit on a ledge, from below | a ledge |
| `dps_sit_armchair` | Sitting, in an armchair | an armchair |
| `dps_sit_barstool` | Sitting, on a bar stool | a bar stool |
| `dps_sit_barstool_atbar` | Sitting, on a bar stool, at a bar | a bar stool |
| `dps_sit_barstool_atbar_noback` | Sitting, on a bar stool, at a bar, without a backrest | a bar stool |
| `dps_sit_barstool_noback` | Sitting, on a bar stool, without a backrest | a bar stool |
| `dps_sit_bench` | Sitting, on a bench | a bench |
| `dps_sit_bench_attable` | Sitting, on a bench, at a table | a bench |
| `dps_sit_bench_noback` | Sitting, on a bench, without a backrest | a bench |
| `dps_sit_chair` | Sitting, on a chair | a chair |
| `dps_sit_chair_attable` | Sitting, on a chair, at a table | a chair |
| `dps_sit_sofa_club` | Sitting, on a sofa, with a club | a sofa |
| `dps_sit_sofa_deepseat` | Sitting, on a sofa | a sofa |
| `dps_sit_sofa_leftside` | Sitting, on a sofa | a sofa |
| `dps_sit_sofa_rightside` | Sitting, on a sofa | a sofa |
| `itemuse_sit_armchair` | Holding an object, sitting, in an armchair | an armchair |
| `itemuse_sit_barstool_atbar` | Holding an object, sitting, on a bar stool, at a bar | a bar stool |
| `itemuse_sit_barstool_atbar_noback` | Holding an object, sitting, on a bar stool, at a bar, without a backrest | a bar stool |
| `itemuse_sit_bench` | Holding an object, sitting, on a bench | a bench |
| `itemuse_sit_bench_leanback` | Holding an object, sitting, on a bench, leaning back | a bench |
| `itemuse_sit_bench_noback` | Holding an object, sitting, on a bench, without a backrest | a bench |
| `itemuse_sit_bench_xxl` | Holding an object, sitting, on a bench, very heavy | a bench |
| `itemuse_sit_chair_attable_feettogether_handsofftable` | Holding an object, sitting, on a chair, at a table, feet together | a chair |
| `itemuse_sit_chair_attable_feettogether_handsontable` | Holding an object, sitting, on a chair, at a table, feet together | a chair |
| `itemuse_sit_chair_leanback` | Holding an object, sitting, on a chair, leaning back | a chair |
| `itemuse_sit_chair_leanforward` | Holding an object, sitting, on a chair, leaning forward | a chair |
| `itemuse_sit_ledge` | Holding an object, sitting, on a ledge | a ledge |
| `itemuse_sit_ledge_75cm` | Holding an object, sitting, on a ledge | a ledge |
| `itemuse_sit_steps` | Holding an object, sitting, on steps | steps |
| `sit_armchair` | Sitting, in an armchair | an armchair |
| `sit_armchair_bored` | Sitting, in an armchair, bored | an armchair |
| `sit_armchair_drink` | Sitting, in an armchair, drinking | an armchair |
| `sit_armchair_filenails` | Sitting, in an armchair, filing nails | an armchair |
| `sit_armchair_recliner` | Sitting, in an armchair, in a recliner | an armchair |
| `sit_armchair_smoke` | Sitting, in an armchair, smoking | an armchair |
| `sit_armchairplastic` | Sitting, on a plastic chair |  |
| `sit_barstool` | Sitting, on a bar stool | a bar stool |
| `sit_barstool_atbar_drink_drunk` | Sitting, on a bar stool, at a bar, drinking, drunk | a bar stool |
| `sit_barstool_atbar_smoke` | Sitting, on a bar stool, at a bar, smoking | a bar stool |
| `sit_barstool_atbar_waiting` | Sitting, on a bar stool, at a bar, waiting | a bar stool |
| `sit_barstool_cellphone` | Sitting, on a bar stool, on the phone | a bar stool |
| `sit_barstool_drink` | Sitting, on a bar stool, drinking | a bar stool |
| `sit_beachchair` | Sitting, on a sun lounger | a sun lounger |
| `sit_beachchair_applysuntanlotion` | Sitting, on a sun lounger, putting on sun cream | a sun lounger |
| `sit_bed_watchtv` | Sitting, on a bed, watching TV |  |
| `sit_bench` | Sitting, on a bench | a bench |
| `sit_bench_attable` | Sitting, on a bench, at a table | a bench |
| `sit_bench_attable_cellphone` | Sitting, on a bench, at a table, on the phone | a bench |
| `sit_bench_bored` | Sitting, on a bench, bored | a bench |
| `sit_bench_cellphone` | Sitting, on a bench, on the phone | a bench |
| `sit_bench_checkmap` | Sitting, on a bench, checking a map | a bench |
| `sit_bench_curls_leftarm` | Sitting, on a bench, curls, left arm | a bench |
| `sit_bench_curls_rightarm` | Sitting, on a bench, curls, right arm | a bench |
| `sit_bench_drink` | Sitting, on a bench, drinking | a bench |
| `sit_bench_drink_drunk` | Sitting, on a bench, drinking, drunk | a bench |
| `sit_bench_eat_handheldfood_sandwich` | Sitting, on a bench, eating, food in hand, sandwich | a bench |
| `sit_bench_feetup_legscrossed` | Sitting, on a bench, feet up, legs crossed | a bench |
| `sit_bench_interested_left` | Sitting, on a bench, interested, left | a bench |
| `sit_bench_interested_right` | Sitting, on a bench, interested, right | a bench |
| `sit_bench_laptop` | Sitting, on a bench, laptop | a bench |
| `sit_bench_noback` | Sitting, on a bench, without a backrest | a bench |
| `sit_bench_noback_cellphone` | Sitting, on a bench, without a backrest, on the phone | a bench |
| `sit_bench_noback_drink` | Sitting, on a bench, without a backrest, drinking | a bench |
| `sit_bench_noback_read_book` | Sitting, on a bench, without a backrest, reading, book | a bench |
| `sit_bench_onbackrest` | Sitting, on the back of a bench | a bench |
| `sit_bench_smoke` | Sitting, on a bench, smoking | a bench |
| `sit_bench_xxl` | Sitting, on a bench, very heavy | a bench |
| `sit_bleachers` | Sitting, on bleachers | bleachers |
| `sit_chair` | Sitting, on a chair | a chair |
| `sit_chair_atdesk_computer` | Sitting, on a chair, at a desk, computer | a chair |
| `sit_chair_atdesk_computer_ifruit` | Sitting, on a chair, at a desk, computer | a chair |
| `Sit_Chair_AtTable` | Sitting, on a chair, at a table | a chair |
| `sit_chair_attable_bored` | Sitting, on a chair, at a table, bored | a chair |
| `sit_chair_attable_cellphone` | Sitting, on a chair, at a table, on the phone | a chair |
| `sit_chair_attable_crossword` | Sitting, on a chair, at a table, crossword | a chair |
| `Sit_Chair_AtTable_Drink` | Sitting, on a chair, at a table, drinking | a chair |
| `Sit_Chair_AtTable_Drink_Drunk` | Sitting, on a chair, at a table, drinking, drunk | a chair |
| `sit_chair_attable_eat_handheldfood` | Sitting, on a chair, at a table, eating, food in hand | a chair |
| `sit_chair_attable_interested_left` | Sitting, on a chair, at a table, interested, left | a chair |
| `sit_chair_attable_interested_right` | Sitting, on a chair, at a table, interested, right | a chair |
| `sit_chair_attable_laptop` | Sitting, on a chair, at a table, laptop | a chair |
| `sit_chair_attable_read_book` | Sitting, on a chair, at a table, reading, book | a chair |
| `sit_chair_attable_rollsmoke` | Sitting, on a chair, at a table, rolling a smoke | a chair |
| `Sit_Chair_AtTable_Smoke` | Sitting, on a chair, at a table, smoking | a chair |
| `sit_chair_attable_tablet` | Sitting, on a chair, at a table, tablet | a chair |
| `sit_chair_attable_wait` | Sitting, on a chair, at a table, waiting | a chair |
| `sit_chair_bored` | Sitting, on a chair, bored | a chair |
| `Sit_Chair_Cellphone` | Sitting, on a chair, on the phone | a chair |
| `sit_chair_cellphone_makeup` | Sitting, on a chair, on the phone, putting on make-up | a chair |
| `sit_chair_clean_rifle` | Sitting, on a chair, cleaning, rifle | a chair |
| `sit_chair_clipboard_fillout` | Sitting, on a chair, with a clipboard, filling in a form | a chair |
| `sit_chair_depressed` | Sitting, on a chair, depressed | a chair |
| `sit_chair_drink` | Sitting, on a chair, drinking | a chair |
| `sit_chair_drink_cocktailglass_posh` | Sitting, on a chair, drinking, cocktail glass, elegant | a chair |
| `sit_chair_drink_cocktailglass_smoke` | Sitting, on a chair, drinking, cocktail glass, smoking | a chair |
| `sit_chair_drink_drunk` | Sitting, on a chair, drinking, drunk | a chair |
| `sit_chair_drink_fastfoodcup_smoke` | Sitting, on a chair, drinking, fast-food cup, smoking | a chair |
| `sit_chair_drink_gangvibe` | Sitting, on a chair, drinking, gang look | a chair |
| `Sit_Chair_Drink_Smoke` | Sitting, on a chair, drinking, smoking | a chair |
| `sit_chair_eat_handheldfood` | Sitting, on a chair, eating, food in hand | a chair |
| `sit_chair_exhausted` | Sitting, on a chair, exhausted | a chair |
| `sit_chair_fallasleep` | Sitting, on a chair, falling asleep | a chair |
| `sit_chair_feetonchair` | Sitting, on a chair, feet on the chair | a chair |
| `Sit_Chair_GangVibe` | Sitting, on a chair, gang look | a chair |
| `sit_chair_groom_gross` | Sitting, on a chair, grooming, disgusting | a chair |
| `sit_chair_guard_rifle` | Sitting, on a chair, on guard, rifle | a chair |
| `Sit_Chair_Guard_Rifle_Bored` | Sitting, on a chair, on guard, rifle, bored | a chair |
| `sit_chair_noback` | Sitting, on a chair, without a backrest | a chair |
| `sit_chair_passedout` | Sitting, on a chair, passed out | a chair |
| `sit_chair_read_book` | Sitting, on a chair, reading, book | a chair |
| `sit_chair_read_magazine` | Sitting, on a chair, reading, magazine | a chair |
| `sit_chair_rollcigarette` | Sitting, on a chair, rolling a cigarette | a chair |
| `sit_chair_slumped` | Sitting, on a chair, slumped | a chair |
| `sit_chair_slumped_drink` | Sitting, on a chair, slumped, drinking | a chair |
| `Sit_Chair_Slumped_Smoke` | Sitting, on a chair, slumped, smoking | a chair |
| `sit_chair_smoke` | Sitting, on a chair, smoking | a chair |
| `Sit_Chair_Smoke_Blunt` | Sitting, on a chair, smoking, blunt | a chair |
| `sit_chair_stressed` | Sitting, on a chair, stressed | a chair |
| `sit_chair_tablet` | Sitting, on a chair, tablet | a chair |
| `sit_chairmuskoka` | Sitting, on a garden chair |  |
| `sit_curb` | Sitting, on a kerb | a kerb |
| `sit_curb_cellphone` | Sitting, on a kerb, on the phone | a kerb |
| `sit_curb_cry` | Sitting, on a kerb, crying | a kerb |
| `sit_curb_drink` | Sitting, on a kerb, drinking | a kerb |
| `sit_curb_drink_gangvibe` | Sitting, on a kerb, drinking, gang look | a kerb |
| `sit_curb_eat_handheldfood` | Sitting, on a kerb, eating, food in hand | a kerb |
| `sit_curb_gangvibe` | Sitting, on a kerb, gang look | a kerb |
| `sit_curb_passedout` | Sitting, on a kerb, passed out | a kerb |
| `Sit_Curb_Smoke` | Sitting, on a kerb, smoking | a kerb |
| `sit_ground` | Sitting, on the ground |  |
| `sit_ground_applysuntanlotion` | Sitting, on the ground, putting on sun cream |  |
| `sit_ground_backonwall_beg` | Sitting, on the ground, back to the wall, begging |  |
| `sit_ground_backonwall_cellphone` | Sitting, on the ground, back to the wall, on the phone |  |
| `sit_ground_backonwall_depressed` | Sitting, on the ground, back to the wall, depressed |  |
| `sit_ground_backonwall_drink` | Sitting, on the ground, back to the wall, drinking |  |
| `sit_ground_backonwall_drunk` | Sitting, on the ground, back to the wall, drunk |  |
| `sit_ground_backonwall_generic` | Sitting, on the ground, back to the wall |  |
| `sit_ground_backonwall_homeless` | Sitting, on the ground, back to the wall, homeless person |  |
| `sit_ground_backonwall_passedout` | Sitting, on the ground, back to the wall, passed out |  |
| `sit_ground_backonwall_smoke` | Sitting, on the ground, back to the wall, smoking |  |
| `sit_ground_bored` | Sitting, on the ground, bored |  |
| `sit_ground_cellphone` | Sitting, on the ground, on the phone |  |
| `sit_ground_depressed` | Sitting, on the ground, depressed |  |
| `sit_ground_drink` | Sitting, on the ground, drinking |  |
| `sit_ground_eat_handheldfood` | Sitting, on the ground, eating, food in hand |  |
| `sit_ground_exhausted` | Sitting, on the ground, exhausted |  |
| `sit_ground_homeless` | Sitting, on the ground, homeless person |  |
| `sit_ground_meditate` | Sitting, on the ground, meditating |  |
| `sit_ground_ondrugs_flakka` | Sitting, on the ground, on drugs |  |
| `sit_ground_ondrugs_jonesing` | Sitting, on the ground, in withdrawal |  |
| `sit_ground_ondrugs_paranoid` | Sitting, on the ground, on drugs, paranoid |  |
| `sit_ground_ondrugs_stoned` | Sitting, on the ground, stoned |  |
| `sit_ground_read_book` | Sitting, on the ground, reading, book |  |
| `sit_ground_smoke` | Sitting, on the ground, smoking |  |
| `sit_ground_smoke_pipe` | Sitting, on the ground, smoking, pipe |  |
| `sit_ground_suitcase_rummage` | Sitting, on the ground, rummaging |  |
| `sit_ground_yoga` | Sitting, on the ground, yoga |  |
| `sit_ledge` | Sitting, on a ledge | a ledge |
| `sit_ledge_75cm` | Sitting, on a ledge | a ledge |
| `sit_ledge_cellphone` | Sitting, on a ledge, on the phone | a ledge |
| `Sit_Ledge_CellPhone_75cm` | Sitting, on a ledge, on the phone | a ledge |
| `sit_ledge_drink` | Sitting, on a ledge, drinking | a ledge |
| `sit_ledge_drink_75cm` | Sitting, on a ledge, drinking | a ledge |
| `sit_ledge_eat_handheldfood` | Sitting, on a ledge, eating, food in hand | a ledge |
| `sit_ledge_feetup` | Sitting, on a ledge, feet up | a ledge |
| `sit_ledge_feetup_75cm` | Sitting, on a ledge, feet up | a ledge |
| `sit_ledge_fishing` | Sitting, on a ledge, fishing | a ledge |
| `sit_ledge_pool` | Sitting, on a ledge, at the pool | a ledge |
| `sit_ledge_smoke` | Sitting, on a ledge, smoking | a ledge |
| `Sit_Ledge_Smoke65cm` | Sitting, on a ledge, smoking, 65 cm high | a ledge |
| `sit_ledge_smoke_75cm` | Sitting, on a ledge, smoking | a ledge |
| `sit_ledge_smoke_drunk` | Sitting, on a ledge, smoking, drunk | a ledge |
| `sit_ledge_smoke_drunk_75cm` | Sitting, on a ledge, smoking, drunk | a ledge |
| `sit_ledge_vomit_drunk` | Sitting, on a ledge, vomiting, drunk | a ledge |
| `sit_officechair` | Sitting, on an office chair | an office chair |
| `sit_officechair_atdesk_cellphone` | Sitting, on an office chair, at a desk, on the phone | an office chair |
| `sit_officechair_atdesk_computer` | Sitting, on an office chair, at a desk, computer | an office chair |
| `sit_officechair_atdesk_computer_ifruit` | Sitting, on an office chair, at a desk, computer | an office chair |
| `sit_officechair_atdesk_feetup` | Sitting, on an office chair, at a desk, feet up | an office chair |
| `sit_officechair_atdesk_laptop` | Sitting, on an office chair, at a desk, laptop | an office chair |
| `sit_officechair_atdesk_laptop_smoke` | Sitting, on an office chair, at a desk, laptop, smoking | an office chair |
| `sit_officechair_attable` | Sitting, on an office chair, at a table | an office chair |
| `sit_ontable` | Sitting, on a table |  |
| `sit_railing` | Sitting, at a railing | a railing |
| `sit_sofa_interested_left` | Sitting, on a sofa, interested, left | a sofa |
| `sit_sofa_interested_right` | Sitting, on a sofa, interested, right | a sofa |
| `Sit_Sofa_LeftSide` | Sitting, on a sofa, left side | a sofa |
| `Sit_Sofa_LeftSide_Bored` | Sitting, on a sofa, bored | a sofa |
| `sit_sofa_leftside_drink` | Sitting, on a sofa, drinking | a sofa |
| `Sit_Sofa_LeftSide_Smoke` | Sitting, on a sofa, smoking | a sofa |
| `sit_sofa_middle` | Sitting, on a sofa, in the middle | a sofa |
| `Sit_Sofa_Middle_Bored` | Sitting, on a sofa, bored | a sofa |
| `sit_sofa_middle_drink` | Sitting, on a sofa, drinking | a sofa |
| `Sit_Sofa_Middle_Smoke` | Sitting, on a sofa, smoking | a sofa |
| `sit_sofa_middle_watchtv` | Sitting, on a sofa, watching TV | a sofa |
| `sit_sofa_rightside` | Sitting, on a sofa, right side | a sofa |
| `sit_sofa_rightside_drink` | Sitting, on a sofa, drinking | a sofa |
| `Sit_Sofa_RightSide_Smoke` | Sitting, on a sofa, smoking | a sofa |
| `sit_sofa_rightside_watchtv` | Sitting, on a sofa, watching TV | a sofa |
| `sit_steps` | Sitting, on steps | steps |
| `sit_steps_cellphone` | Sitting, on steps, on the phone | steps |
| `sit_steps_drink` | Sitting, on steps, drinking | steps |
| `sit_steps_read` | Sitting, on steps, reading | steps |
| `sit_steps_smoke` | Sitting, on steps, smoking | steps |
| `Sit_Steps_Smoke_Joint` | Sitting, on steps, smoking, joint | steps |

## Leaning

| Name | What it is | Needs |
|---|---|---|
| `DPS_Lean_Counter_Front` | Lean on a counter | a counter |
| `DPS_Lean_Counter_Front_Female_B` | Lean on a counter, woman, second way | a counter |
| `DPS_Lean_Counter_OnBack` | Lean back on a counter | a counter |
| `DPS_Lean_Railing` | Lean on a railing | a railing |
| `DPS_Lean_Railing_Front_Female_B` | Lean on a railing, woman, second way | a railing |
| `DPS_Lean_Railing_Front_Male_B` | Lean on a railing, man, second way | a railing |
| `DPS_Lean_Railing_OnBack` | Lean back on a railing | a railing |
| `DPS_Lean_Railing_OnBack_Female_B` | Lean back on a railing, woman, second way | a railing |
| `DPS_Lean_Railing_OnLeft` | Lean on a railing, left side | a railing |
| `DPS_Lean_Railing_OnRight` | Lean on a railing, right side | a railing |
| `DPS_Lean_Wall` | Lean back on a wall | a wall |
| `DPS_Lean_Wall_OnLeft` | Lean on a wall, left shoulder | a wall |
| `DPS_Lean_Wall_OnRight` | Lean on a wall, right shoulder | a wall |
| `dps_lean_bar_front` | Leaning, at a bar |  |
| `itemuse_lean_wall_back` | Holding an object, back against a wall | a wall |
| `lean_bar_front` | Leaning, at a bar |  |
| `lean_bar_front_drink_drunk` | Leaning, at a bar, drinking, drunk |  |
| `lean_bar_interested_left` | Leaning, at a bar, interested, left |  |
| `lean_bar_onback` | Back against a bar |  |
| `lean_bar_onback_dance_drink_rock_med` | Back against a bar, dancing, drinking |  |
| `lean_bar_onback_drink` | Back against a bar, drinking |  |
| `lean_bar_onback_interested_front` | Back against a bar, interested |  |
| `lean_bar_onleft` | Leaning, at a bar, on the left side |  |
| `lean_bar_onleft_drink` | Leaning, at a bar, drinking, on the left side |  |
| `lean_bar_onleft_drink_drunk` | Leaning, at a bar, drinking, drunk, on the left side |  |
| `lean_bar_onright` | Leaning, at a bar, on the right side |  |
| `lean_bar_onright_drink` | Leaning, at a bar, drinking, on the right side |  |
| `lean_bar_onright_drink_drunk` | Leaning, at a bar, drinking, drunk, on the right side |  |
| `lean_bar_onright_interested` | Leaning, at a bar, interested, on the right side |  |
| `lean_booth_dance_twerk` | Leaning, on a booth seat, dancing, twerking | a booth seat |
| `lean_chainlinkfence_front` | Leaning, at a fence |  |
| `lean_counter` | Leaning, at a counter | a counter |
| `lean_counter_onback` | Leaning, at a counter, on the back | a counter |
| `Lean_Counter_Texting` | Leaning, at a counter, texting | a counter |
| `lean_post_onleft` | Leaning, against a post, on the left side | a post |
| `Lean_Post_OnRight` | Leaning, against a post, on the right side | a post |
| `lean_railing_dance_twerk` | Leaning, at a railing, dancing, twerking | a railing |
| `Lean_Railing_Front` | Leaning on a railing | a railing |
| `Lean_Railing_Front_CellPhone` | Leaning on a railing, on the phone | a railing |
| `lean_railing_front_cellphone_camera` | Leaning on a railing, filming with the phone | a railing |
| `lean_railing_front_dance_hi` | Leaning on a railing, dancing | a railing |
| `lean_railing_front_dance_hiphop_med` | Leaning on a railing, hip-hop dancing | a railing |
| `lean_railing_front_dance_hiphop_withproprhand_low` | Leaning on a railing, hip-hop dancing, object in the right hand, low energy | a railing |
| `lean_railing_front_dance_sexy` | Leaning on a railing, dancing, sensual | a railing |
| `lean_railing_front_dance_techno_med` | Leaning on a railing, techno dancing | a railing |
| `lean_railing_front_drink` | Leaning on a railing, drinking | a railing |
| `lean_railing_front_drink_drunk` | Leaning on a railing, drinking, drunk | a railing |
| `lean_railing_front_drunk` | Leaning on a railing, drunk | a railing |
| `lean_railing_front_drunk_smoke` | Leaning on a railing, drunk, smoking | a railing |
| `Lean_Railing_Front_Smoke` | Leaning on a railing, smoking | a railing |
| `lean_railing_front_vomit_drunk` | Leaning on a railing, vomiting, drunk | a railing |
| `lean_railing_onback` | Back against a railing | a railing |
| `lean_railing_onback_dance_drink_rock_med` | Back against a railing, dancing, drinking, on a rock | a railing |
| `lean_railing_onback_dance_hiphop_withproprhand_low` | Back against a railing, hip-hop dancing, object in the right hand, low energy | a railing |
| `lean_railing_onback_dance_techno_low` | Back against a railing, techno dancing, low energy | a railing |
| `lean_railing_onback_drink` | Back against a railing, drinking | a railing |
| `lean_railing_onback_smoke` | Back against a railing, smoking | a railing |
| `lean_railing_onleft` | Leaning, at a railing, on the left side | a railing |
| `lean_railing_onleft_cellphone` | Leaning, at a railing, on the phone, on the left side | a railing |
| `lean_railing_onleft_drink` | Leaning, at a railing, drinking, on the left side | a railing |
| `lean_railing_onleft_smoke` | Leaning, at a railing, smoking, on the left side | a railing |
| `lean_railing_onright` | Leaning, at a railing, on the right side | a railing |
| `lean_railing_onright_cellphone` | Leaning, at a railing, on the phone, on the right side | a railing |
| `lean_railing_onright_dance_hiphop_med` | Leaning, at a railing, hip-hop dancing, on the right side | a railing |
| `lean_railing_onright_drink` | Leaning, at a railing, drinking, on the right side | a railing |
| `lean_railing_onright_smoke` | Leaning, at a railing, smoking, on the right side | a railing |
| `lean_railing_stretch` | Leaning, at a railing, stretching | a railing |
| `lean_stage_dance_twerk` | Leaning, on stage, dancing, twerking |  |
| `Lean_Wall_Back` | Back against a wall | a wall |
| `Lean_Wall_Back_Cellphone` | Back against a wall, on the phone | a wall |
| `lean_wall_back_clipboard` | Back against a wall, with a clipboard | a wall |
| `lean_wall_back_drink` | Back against a wall, drinking | a wall |
| `lean_wall_back_drink_drunk` | Back against a wall, drinking, drunk | a wall |
| `lean_wall_back_drink_gangvibe` | Back against a wall, drinking, gang look | a wall |
| `lean_wall_back_eat_handheldfood` | Back against a wall, eating, food in hand | a wall |
| `Lean_Wall_Back_GangVibe` | Back against a wall, gang look | a wall |
| `lean_wall_back_interested` | Back against a wall, interested | a wall |
| `Lean_Wall_Back_Smoke` | Back against a wall, smoking | a wall |
| `Lean_Wall_Back_Smoke_CellPhone` | Back against a wall, smoking, on the phone | a wall |
| `lean_wall_back_smoke_drunk` | Back against a wall, smoking, drunk | a wall |
| `lean_wall_front_drunk` | Leaning, against a wall, drunk | a wall |
| `Lean_Wall_OnLeft` | Leaning, against a wall, on the left side | a wall |
| `Lean_Wall_OnLeft_CellPhone` | Leaning, against a wall, on the phone, on the left side | a wall |
| `lean_wall_onleft_drink` | Leaning, against a wall, drinking, on the left side | a wall |
| `Lean_Wall_OnLeft_Smoke` | Leaning, against a wall, smoking, on the left side | a wall |
| `Lean_Wall_OnRight` | Leaning, against a wall, on the right side | a wall |
| `Lean_Wall_OnRight_CellPhone` | Leaning, against a wall, on the phone, on the right side | a wall |
| `lean_wall_onright_drink` | Leaning, against a wall, drinking, on the right side | a wall |
| `Lean_Wall_OnRight_Smoke` | Leaning, against a wall, smoking, on the right side | a wall |

## Lying down

| Name | What it is | Needs |
|---|---|---|
| `dps_lying_beachchair` | Lying down, on a sun lounger | a sun lounger |
| `dps_lying_beachchair_flat` | Lying down, on a sun lounger | a sun lounger |
| `lying_beachchair_cellphone` | Lying down, on a sun lounger, on the phone | a sun lounger |
| `lying_beachchair_drink` | Lying down, on a sun lounger, drinking | a sun lounger |
| `lying_beachchair_noarmrest_cellphone` | Lying down, on a sun lounger, on the phone | a sun lounger |
| `lying_beachchair_noarmrest_drink` | Lying down, on a sun lounger, drinking | a sun lounger |
| `lying_beachchair_noarmrest_sunbathe` | Lying down, on a sun lounger, sunbathing | a sun lounger |
| `lying_beachchair_read_book` | Lying down, on a sun lounger, reading, book | a sun lounger |
| `lying_beachchair_sunbathe` | Lying down, on a sun lounger, sunbathing | a sun lounger |
| `lying_bench_passedout` | Lying down, on a bench, passed out | a bench |
| `lying_bench_sleep` | Lying down, on a bench, sleeping | a bench |
| `lying_cabanabed_right_cellphone` | Lying down, on a beach bed, right, on the phone | a beach bed |
| `lying_ground_bicyclecrunches` | Lying down, on the ground, bicycle crunches |  |
| `lying_ground_facedown_cellphone` | Lying down, on the ground, face down, on the phone |  |
| `lying_ground_facedown_read_book` | Lying down, on the ground, face down, reading, book |  |
| `lying_ground_facedown_sleep` | Lying down, on the ground, face down, sleeping |  |
| `lying_ground_high` | Lying down, on the ground, high |  |
| `lying_ground_hipthrusts` | Lying down, on the ground, hip thrusts |  |
| `lying_ground_homeless` | Lying down, on the ground, homeless person |  |
| `lying_ground_onback` | Lying down, on the ground, on the back |  |
| `lying_ground_onback_cellphone` | Lying down, on the ground, on the back, on the phone |  |
| `lying_ground_onback_exhausted` | Lying down, on the ground, on the back, exhausted |  |
| `lying_ground_onback_read` | Lying down, on the ground, on the back, reading |  |
| `lying_ground_onleft` | Lying down, on the ground, on the left side |  |
| `lying_ground_onleft_cellphone` | Lying down, on the ground, on the phone |  |
| `lying_ground_onleft_read` | Lying down, on the ground, reading |  |
| `lying_ground_onright` | Lying down, on the ground, on the right side |  |
| `lying_ground_onright_cellphone` | Lying down, on the ground, on the phone |  |
| `lying_ground_onright_read` | Lying down, on the ground, reading |  |
| `lying_ground_passedout` | Lying down, on the ground, passed out |  |
| `lying_ground_situps` | Lying down, on the ground, sit-ups |  |
| `lying_ground_sleep_pillow` | Lying down, on the ground, sleeping, pillow |  |
| `lying_ground_sunbathe_facedown` | Lying down, on the ground, sunbathing, face down |  |
| `lying_ground_sunbathe_faceup` | Lying down, on the ground, sunbathing, face up |  |
| `lying_plank` | Lying down, plank |  |
| `lying_sofa_onback_lside` | Lying down, on a sofa, on the back | a sofa |
| `Lying_Sofa_OnBack_RSide_CellPhone` | Lying down, on a sofa, on the back, on the phone | a sofa |
| `lying_sofa_onleft_lside_cellphone` | Lying down, on a sofa, on the phone | a sofa |
| `lying_sofa_onright_rside` | Lying down, on a sofa | a sofa |
| `Lying_Sofa_OnRight_RSide_CellPhone` | Lying down, on a sofa, on the phone | a sofa |
| `lying_steps_passedout` | Lying down, on steps, passed out | steps |

## Kneeling or crouching

| Name | What it is | Needs |
|---|---|---|
| `kneel_anglegrinder_ground` | Kneeling, with an angle grinder, on the ground |  |
| `Kneel_Browse_Box` | Kneeling, browsing, box |  |
| `kneel_browse_garbage` | Kneeling, searching through rubbish |  |
| `kneel_cellphone_camera` | Kneeling, filming with the phone |  |
| `kneel_cellphone_camera_selfie` | Kneeling, taking a selfie |  |
| `kneel_hammer_ground` | Kneeling, hammering, on the ground |  |
| `kneel_hammer_wall` | Kneeling, hammering, against a wall | a wall |
| `Kneel_Inspect` | Kneeling, inspecting |  |
| `kneel_inspect_ground` | Kneeling, inspecting, on the ground |  |
| `kneel_photograph` | Kneeling, taking a photo |  |
| `kneel_pushups_ground` | Push-ups, on the ground |  |
| `kneel_scan_box_warehouseshelf` | Kneeling, scanning items, box, warehouse shelf |  |
| `kneel_vomit_drunk` | Kneeling, vomiting, drunk |  |
| `kneel_weed` | Kneeling, weeding |  |
| `kneel_weld_ground` | Kneeling, welding, on the ground |  |
| `kneel_weld_wall` | Kneeling, welding, against a wall | a wall |
| `squat_browse_toolbox` | Squatting, searching a toolbox |  |
| `squat_ground` | Squatting, on the ground |  |

## Picking up and putting down

| Name | What it is | Needs |
|---|---|---|
| `carry_pickup_box_1` | Carrying, picking up, box |  |
| `carry_pickup_broomwithdustpan` | Picking up a broom and a dustpan |  |
| `carry_pickup_clipboard` | Carrying, picking up, with a clipboard |  |
| `carry_pickup_hammer_counter` | Carrying, picking up, hammering, at a counter | a counter |
| `carry_pickup_hedgeclipper_ground` | Carrying, picking up, on the ground |  |
| `carry_pickup_hedgetrimmer_ground` | Carrying, picking up, with a hedge trimmer, on the ground |  |
| `carry_pickup_jackhammer` | Carrying, picking up, with a jackhammer |  |
| `carry_pickup_leafblower_ground` | Carrying, picking up, with a leaf blower, on the ground |  |
| `carry_pickup_pushbroom` | Carrying, picking up, with a broom |  |
| `carry_pickup_putdown_broomwithdustpan` | Picking up and putting down a broom and a dustpan |  |
| `Carry_Pickup_Putdown_Clipboard` | Picking up and putting down, with a clipboard |  |
| `carry_pickup_putdown_hedgeclipper_ground` | Picking up and putting down a hedge trimmer |  |
| `carry_pickup_putdown_hedgetrimmer_ground` | Picking up and putting down, with a hedge trimmer, on the ground |  |
| `carry_pickup_putdown_leafblower_ground` | Picking up and putting down, with a leaf blower, on the ground |  |
| `carry_pickup_putdown_pushbroom` | Picking up and putting down, with a broom |  |
| `carry_pickup_putdown_rake_ground` | Picking up and putting down, raking, on the ground |  |
| `carry_pickup_putdown_strawbroom` | Picking up and putting down a straw broom |  |
| `carry_pickup_putdown_wateringcan` | Picking up and putting down, with a watering can |  |
| `carry_pickup_putdown_weedwacker` | Picking up and putting down, with a strimmer |  |
| `carry_pickup_rag` | Carrying, picking up, with a cloth |  |
| `carry_pickup_rake_ground` | Carrying, picking up, raking, on the ground |  |
| `carry_pickup_sack_concrete` | Picking up a sack of concrete |  |
| `carry_pickup_scanner` | Picking up a scanner |  |
| `carry_pickup_strawbroom` | Picking up a straw broom |  |
| `carry_pickup_tablet_counter` | Carrying, picking up, tablet, at a counter | a counter |
| `carry_pickup_wateringcan` | Carrying, picking up, with a watering can |  |
| `carry_pickup_weedwacker` | Carrying, picking up, with a strimmer |  |
| `carry_putdown_box_1` | Carrying, putting down, box |  |
| `carry_putdown_broomwithdustpan` | Putting down a broom and a dustpan |  |
| `carry_putdown_clipboard` | Carrying, putting down, with a clipboard |  |
| `carry_putdown_drink_onbar` | Putting a drink down on a bar |  |
| `carry_putdown_drink_ontable` | Putting a drink down on a table |  |
| `carry_putdown_dumbbell_botharms_rack` | Putting two dumbbells back on the rack |  |
| `carry_putdown_dumbbell_leftarm_rack` | Putting a dumbbell back on the rack, left arm |  |
| `carry_putdown_dumbbell_rightarm_rack` | Putting a dumbbell back on the rack, right arm |  |
| `carry_putdown_grabberarm_trashbag_ground` | Putting down a litter picker and a bin bag |  |
| `carry_putdown_hammer_counter` | Carrying, putting down, hammering, at a counter | a counter |
| `carry_putdown_hedgeclipper_ground` | Putting down a hedge trimmer |  |
| `carry_putdown_hedgetrimmer_ground` | Carrying, putting down, with a hedge trimmer, on the ground |  |
| `carry_putdown_jackhammer` | Carrying, putting down, with a jackhammer |  |
| `carry_putdown_pushbroom` | Carrying, putting down, with a broom |  |
| `carry_putdown_rag` | Carrying, putting down, with a cloth |  |
| `carry_putdown_rake_ground` | Carrying, putting down, raking, on the ground |  |
| `carry_putdown_sack_concrete` | Putting down a sack of concrete |  |
| `carry_putdown_scanner` | Putting down a scanner |  |
| `carry_putdown_spraybottlerag` | Putting down a spray bottle and a cloth |  |
| `carry_putdown_strawbroom` | Putting down a straw broom |  |
| `carry_putdown_tablet_counter` | Carrying, putting down, tablet, at a counter | a counter |
| `carry_putdown_wateringcan` | Carrying, putting down, with a watering can |  |
| `carry_putdown_weedwacker` | Carrying, putting down, with a strimmer |  |

## Animals

| Name | What it is | Needs |
|---|---|---|
| `animal_alligator_dead_pose` | Alligator, dead |  |
| `animal_alligator_rest` | Alligator, resting |  |
| `animal_armadillo_dead_pose` | Armadillo, dead |  |
| `animal_armadillo_dig` | Armadillo, digging |  |
| `animal_bat_hanging` | Bat |  |
| `animal_bear_eat` | Bear, eating |  |
| `animal_bear_forage_ground` | Bear, on the ground |  |
| `animal_bear_rest` | Bear, resting |  |
| `animal_bear_sit` | Bear, sitting |  |
| `animal_bear_sleep` | Bear, sleeping |  |
| `animal_bear_sleep_caged` | Bear, sleeping, in a cage |  |
| `animal_bear_sniff_ground` | Bear, sniffing, on the ground |  |
| `animal_bird_perched` | Bird, perched |  |
| `animal_boar_dead_pose` | Boar, dead |  |
| `animal_boar_drink` | Boar, drinking |  |
| `animal_boar_graze` | Boar, grazing |  |
| `animal_boar_rest` | Boar, resting |  |
| `animal_boar_sit` | Boar, sitting |  |
| `animal_boar_sleep` | Boar, sleeping |  |
| `animal_bobcat_caged_animal_aggressive` | Bobcat, in a cage, aggressive |  |
| `animal_bobcat_drink` | Bobcat, drinking |  |
| `animal_bobcat_eat` | Bobcat, eating |  |
| `animal_bobcat_rest` | Bobcat, resting |  |
| `animal_bobcat_sit` | Bobcat, sitting |  |
| `animal_buck_dead_pose` | Buck, dead |  |
| `animal_capuchin_eating` | Capuchin, eating |  |
| `animal_capuchin_perched` | Capuchin, perched |  |
| `animal_capuchin_sitting` | Capuchin, sitting |  |
| `animal_capuchin_sleeping` | Capuchin, sleeping |  |
| `animal_cat_claw_sharpen` | Cat, sharpening its claws |  |
| `animal_cat_drink` | Cat, drinking |  |
| `animal_cat_drink_bowl` | Cat, drinking, bowl |  |
| `animal_cat_eat` | Cat, eating |  |
| `animal_cat_eat_bowl` | Cat, eating from a bowl |  |
| `animal_cat_flop_on_side` | Cat, flopping on its side |  |
| `animal_cat_groom` | Cat, grooming |  |
| `animal_cat_poop` | Cat, pooping |  |
| `animal_cat_rest` | Cat, resting |  |
| `animal_cat_sit` | Cat, sitting |  |
| `animal_cat_sleep` | Cat, sleeping |  |
| `animal_cattle_dead_pose` | Cattle, dead |  |
| `animal_cattle_drink` | Cattle, drinking |  |
| `animal_cattle_graze` | Cattle, grazing |  |
| `animal_cattle_rest` | Cattle, resting |  |
| `animal_cattle_sleep` | Cattle, sleeping |  |
| `animal_chicken_crowing` | Chicken |  |
| `animal_chicken_dead_pose` | Chicken, dead |  |
| `animal_chicken_eat` | Chicken, eating |  |
| `animal_chicken_rest` | Chicken, resting |  |
| `animal_chicken_sleep` | Chicken, sleeping |  |
| `animal_chimpanzee_happy_hiding_in_barrel` | Chimpanzee, happy |  |
| `animal_chimpanzee_happy_playing_with_ball` | Chimpanzee, happy, playing |  |
| `animal_chimpanzee_happy_resting_in_pipe` | Chimpanzee, happy, resting, pipe |  |
| `animal_chimpanzee_happy_resting_in_tyre` | Chimpanzee, happy, resting |  |
| `animal_cormorant_perched` | Cormorant, perched |  |
| `animal_coyote_digging` | Coyote, digging |  |
| `animal_coyote_drink` | Coyote, drinking |  |
| `animal_coyote_eat` | Coyote, eating |  |
| `animal_coyote_howl` | Coyote |  |
| `animal_coyote_howl_sit` | Coyote, sitting, howling |  |
| `animal_coyote_rest` | Coyote, resting |  |
| `animal_coyote_sit` | Coyote, sitting |  |
| `animal_coyote_sleep` | Coyote, sleeping |  |
| `animal_coyote_sniff_ground` | Coyote, sniffing, on the ground |  |
| `animal_crab_dead_pose` | Crab, dead |  |
| `animal_crane_catch_fish` | Crane, catching, fish |  |
| `animal_crane_perched` | Crane, perched |  |
| `animal_crow_drink` | Crow, drinking |  |
| `animal_crow_eat` | Crow, eating |  |
| `animal_crow_eat_perch` | Crow, eating on a perch |  |
| `animal_crow_perched` | Crow, perched |  |
| `animal_deer_dead_pose` | Deer, dead |  |
| `animal_deer_drink` | Deer, drinking |  |
| `animal_deer_eat_leaves` | Deer, eating |  |
| `animal_deer_graze` | Deer, grazing |  |
| `animal_deer_rest` | Deer, resting |  |
| `animal_deer_sleep` | Deer, sleeping |  |
| `animal_dog_bark_ground` | Dog, barking, on the ground |  |
| `animal_dog_bark_growl` | Dog, barking, growling |  |
| `animal_dog_bark_up` | Dog, barking upwards |  |
| `animal_dog_bark_vicious` | Dog, barking, vicious |  |
| `animal_dog_beg` | Dog, begging |  |
| `animal_dog_caged_aggressive` | Dog, in a cage, aggressive |  |
| `animal_dog_digging` | Dog, digging |  |
| `animal_dog_drink` | Dog, drinking |  |
| `animal_dog_drink_bowl` | Dog, drinking, bowl |  |
| `animal_dog_drink_bowl_small` | Dog, drinking, bowl, small |  |
| `animal_dog_eat` | Dog, eating |  |
| `animal_dog_eat_bone` | Dog, eating a bone |  |
| `animal_dog_eat_bowl` | Dog, eating from a bowl |  |
| `animal_dog_guard_growl` | Dog, on guard, growling |  |
| `animal_dog_howl_sit` | Dog, sitting, howling |  |
| `animal_dog_play_toy` | Dog, playing |  |
| `animal_dog_pooping` | Dog, pooping |  |
| `Animal_Dog_Rest` | Dog, resting |  |
| `animal_dog_rest_couch` | Dog, resting, on a sofa |  |
| `animal_dog_roll_ground` | Dog, rolling over, on the ground |  |
| `Animal_Dog_Sit` | Dog, sitting |  |
| `animal_dog_sleep` | Dog, sleeping |  |
| `animal_dog_sniff_ground` | Dog, sniffing, on the ground |  |
| `animal_dog_stand_hind_legs` | Dog, standing |  |
| `animal_dolphin_jump` | Dolphin, jumping |  |
| `animal_duck_eat` | Duck, eating |  |
| `animal_duck_rest` | Duck, resting |  |
| `animal_eagle_drink` | Eagle, drinking |  |
| `animal_eagle_eat` | Eagle, eating |  |
| `animal_eagle_eat_perch` | Eagle, eating on a perch |  |
| `animal_eagle_perched` | Eagle, perched |  |
| `animal_eagle_perched_caged` | Eagle, perched, in a cage |  |
| `animal_flamingo_bathe` | Flamingo, bathing |  |
| `animal_flamingo_eat` | Flamingo, eating |  |
| `animal_flamingo_rest` | Flamingo, resting |  |
| `animal_flamingo_sleep` | Flamingo, sleeping |  |
| `animal_fox_dead_pose` | Fox, dead |  |
| `animal_fox_digging` | Fox, digging |  |
| `animal_fox_drink` | Fox, drinking |  |
| `animal_fox_eat` | Fox, eating |  |
| `animal_fox_rest` | Fox, resting |  |
| `animal_fox_sit` | Fox, sitting |  |
| `animal_fox_sleep` | Fox, sleeping |  |
| `animal_frigatebird_perched` | Frigatebird, perched |  |
| `animal_gallinule_eat` | Moorhen, eating |  |
| `animal_goose_eat` | Goose, eating |  |
| `animal_goose_rest` | Goose, resting |  |
| `animal_heron_catch_fish` | Heron, catching, fish |  |
| `animal_heron_perched` | Heron, perched |  |
| `animal_heron_rest` | Heron, resting |  |
| `animal_horse_graze` | Horse, grazing |  |
| `animal_horse_rest` | Horse, resting |  |
| `animal_horse_sleep` | Horse, sleeping |  |
| `animal_ibis_eat` | Ibis, eating |  |
| `animal_ibis_perched` | Ibis, perched |  |
| `animal_iguana_bask` | Iguana, basking in the sun |  |
| `animal_iguana_dead_pose` | Iguana, dead |  |
| `animal_mouse_eat` | Mouse, eating |  |
| `animal_nutria_eat` | Coypu, eating |  |
| `animal_nutria_rest` | Coypu, resting |  |
| `animal_opossum_dead_pose` | Opossum, dead |  |
| `animal_opossum_eat` | Opossum, eating |  |
| `animal_otter_eat` | Otter, eating |  |
| `animal_otter_groom` | Otter, grooming |  |
| `animal_otter_rest` | Otter, resting |  |
| `animal_owl_drink` | Owl, drinking |  |
| `animal_owl_eat` | Owl, eating |  |
| `animal_owl_eat_perch` | Owl, eating on a perch |  |
| `animal_owl_perched` | Owl, perched |  |
| `animal_panther_caged_animal_aggressive` | Panther, in a cage, aggressive |  |
| `animal_panther_drink` | Panther, drinking |  |
| `animal_panther_eat` | Panther, eating |  |
| `animal_panther_rest` | Panther, resting |  |
| `animal_panther_sit` | Panther, sitting |  |
| `animal_panther_sleep` | Panther, sleeping |  |
| `animal_parrot_perched` | Parrot, perched |  |
| `animal_parrot_perched_caged` | Parrot, perched, in a cage |  |
| `animal_peafowl_eat` | Peafowl, eating |  |
| `animal_pelican_drink` | Pelican, drinking |  |
| `animal_pelican_perched` | Pelican, perched |  |
| `animal_pelican_sleep` | Pelican, sleeping |  |
| `animal_pig_drink` | Pig, drinking |  |
| `animal_pig_graze` | Pig, grazing |  |
| `animal_pig_rest` | Pig, resting |  |
| `animal_pig_roll_mud` | Pig, rolling over, in the mud |  |
| `animal_pig_sit` | Pig, sitting |  |
| `animal_pig_sleep` | Pig, sleeping |  |
| `animal_pigeon_eat` | Pigeon, eating |  |
| `animal_pigeon_perched` | Pigeon, perched |  |
| `animal_pigeon_rest` | Pigeon, resting |  |
| `animal_rabbit_dead_pose` | Rabbit, dead |  |
| `animal_rabbit_graze` | Rabbit, grazing |  |
| `animal_rabbit_rest` | Rabbit, resting |  |
| `animal_raccoon_dead_pose` | Raccoon, dead |  |
| `animal_raccoon_dig` | Raccoon, digging |  |
| `animal_raccoon_eat` | Raccoon, eating |  |
| `animal_rat_dead_pose` | Rat, dead |  |
| `animal_rat_eat` | Rat, eating |  |
| `animal_sandpiper_eat` | Sandpiper, eating |  |
| `animal_seagull_eat` | Seagull, eating |  |
| `animal_seagull_perched` | Seagull, perched |  |
| `animal_seagull_rest` | Seagull, resting |  |
| `animal_sheep_graze` | Sheep, grazing |  |
| `animal_sheep_rest` | Sheep, resting |  |
| `animal_sheep_sleep` | Sheep, sleeping |  |
| `animal_skunk_dig` | Skunk, digging |  |
| `animal_skunk_eat` | Skunk, eating |  |
| `animal_sparrow_bathe` | Sparrow, bathing |  |
| `animal_sparrow_drink` | Sparrow, drinking |  |
| `animal_sparrow_eat` | Sparrow, eating |  |
| `animal_sparrow_perched` | Sparrow, perched |  |
| `animal_squirrel_eat` | Squirrel, eating |  |
| `animal_swan_eat` | Swan, eating |  |
| `animal_swan_rest` | Swan, resting |  |
| `animal_tiger_caged_animal_aggressive` | Tiger, in a cage, aggressive |  |
| `animal_tiger_rest` | Tiger, resting |  |
| `animal_tiger_sit` | Tiger, sitting |  |
| `animal_tiger_sleep` | Tiger, sleeping |  |
| `animal_turkey_eat` | Turkey, eating |  |
| `animal_vulture_drink` | Vulture, drinking |  |
| `animal_vulture_eat` | Vulture, eating |  |
| `animal_vulture_eat_perch` | Vulture, eating on a perch |  |
| `animal_vulture_perched` | Vulture, perched |  |
| `animal_vulture_sunning` | Vulture |  |
| `animal_woodpecker_pecking_tree` | Woodpecker |  |

## Vehicles

| Name | What it is | Needs |
|---|---|---|
| `park_vehicle` | Parking a vehicle |  |
| `vehicle_exterior_atv_inspect_engine` | Quad, inspecting the engine |  |
| `vehicle_exterior_atv_tinker` | Quad, tinkering |  |
| `vehicle_exterior_car_admire` | Car, admiring |  |
| `vehicle_exterior_car_buff_hood_withrag` | Car, polishing the bonnet, with a cloth |  |
| `vehicle_exterior_car_buff_sidepanels_withrag` | Car, polishing the side panels, with a cloth |  |
| `vehicle_exterior_car_clean_rims` | Car, cleaning, cleaning wheels |  |
| `vehicle_exterior_car_clean_windshield_right` | Car, cleaning, cleaning a windscreen, right |  |
| `vehicle_exterior_car_lean_backonhood` | Car, leaning, back on a car bonnet |  |
| `Vehicle_Exterior_Car_Lean_BackOnSidePanel` | Back against the side of a car |  |
| `vehicle_exterior_car_lying_tinker` | Car, lying down, tinkering |  |
| `vehicle_exterior_motorcycle_tinker_left` | Motorbike, tinkering, left |  |
| `vehicle_exterior_motorcycle_tinker_right` | Motorbike, tinkering, right |  |
| `vehicle_interact_car_inspectengine` | Car, checking the engine |  |
| `vehicle_interact_car_inspectengine_withlight` | Car, checking the engine, with a lamp |  |
| `world_vehicle_empty` | Parked vehicle |  |
