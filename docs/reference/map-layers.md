# Layers of the map

The 1,587 layers of the world that a script can put in place with [RequestIpl](functions/RequestIpl.md) and take away with [RemoveIpl](functions/RemoveIpl.md): barriers, building sites, burnt rooms, furniture. Give what the
first column says as it is: the name when it is known, else the number. Many are already there when the game starts.

```lua
-- client: the finished roof of the house in the Keys
RequestIpl('ky_35_player_completed_roof')
```

## Vice City

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `air_truck_blockade_id_20` | Road blocked by works, first part | Salton | -1804.0 306.4 2.3 | 5 |
| `air_truck_blockade_id_21` | Road blocked by works, second part | Salton | -1812.3 345.8 2.4 | 40 |
| `air_truck_blockade_ss_04` | Truck blocking the road | Salton | -1802.4 308.7 2.3 | 5 |
| `ap_02b_sahara_delivery_6` | Sahara delivery, spot 6 | Salton | -2427.1 -37.6 9.2 | 52 |
| `ap_02g_sahara_delivery_7` | Sahara delivery, spot 7 | Breakwater Quarry | -3362.9 -1072.0 5.5 | 20 |
| `ap_02j_eco_protest` | Ecologists' protest | Bluegrass | -2246.4 -1683.7 4.6 | 108 |
| `ap_02j_eco_protest_gr_burned` | Ecologists' protest, burnt grass | Bluegrass | -2242.7 -1685.4 3.4 | 3 |
| `ap_02j_eco_protest_gr_notburned` | Ecologists' protest, unburnt grass | Bluegrass | -2242.7 -1685.4 3.4 | 3 |
| `ap_12d_sahara_delivery_6` | Sahara delivery, spot 6 | Salton | -2163.4 -84.7 9.5 | 42 |
| `ayoka_clean` | Ayoka shop, clean front | Oldby Island | 1658.4 1342.1 6.8 | 7 |
| `ayoka_damaged` | Ayoka shop, damaged front | Oldby Island | 1656.0 1341.1 5.3 | 10 |
| `billionare_fun_calypso_yacht` | Calypso's yacht, dressed for the party | Rialto Islands | 358.1 1698.8 8.6 | 365 |
| `billionare_fun_calypso_yacht_milo` | Calypso's yacht, inside | Rialto Islands | 359.3 1701.5 3.3 | 423 |
| `bk04_apt_1_f1b_bespoke_exterior` | Penthouse, upper floor, seen from outside | Tequesta Retreat | -1.9 -952.5 186.0 | 114 |
| `bk04_apt_1_gfa_bespoke_exterior` | Penthouse, lower floor, seen from outside | Tequesta Retreat | -11.1 -915.1 187.3 | 1 |
| `bk04_sky_1_gfa_bespoke_exterior` | Sky garage, seen from outside | Tequesta Retreat | -6.9 -947.0 164.7 | 219 |
| `bk_04_craneend` | Fallen crane | Tequesta Retreat | -8.3 -849.9 165.2 | 2 |
| `bk_04_dronedock` | Drone dock on the roof | Tequesta Retreat | 1.7 -907.0 183.3 | 3 |
| `bk_04_ext_pent_des_balc_a` | Penthouse seen from outside, balcony A, destroyed | Tequesta Retreat | 10.8 -944.5 191.7 | 42 |
| `bk_04_ext_pent_des_balc_b` | Penthouse seen from outside, balcony B, destroyed | Tequesta Retreat | -11.1 -915.1 187.3 | 158 |
| `bk_04_ext_pent_des_balc_c` | Penthouse seen from outside, balcony C, destroyed | Tequesta Retreat | -11.4 -963.1 190.3 | 66 |
| `bk_04_ext_pent_des_balc_d` | Penthouse seen from outside, balcony D, destroyed | Tequesta Retreat | 11.3 -924.1 183.4 | 20 |
| `bk_04_ext_pent_doors_a_closed` | Penthouse doors A, closed | Tequesta Retreat | 11.0 -932.0 185.3 | 5 |
| `bk_04_ext_pent_doors_a_open` | Penthouse doors A, open | Tequesta Retreat | 11.0 -932.0 185.3 | 5 |
| `bk_04_ext_pent_doors_closed` | Penthouse terrace doors, closed | Tequesta Retreat | 8.9 -945.7 190.3 | 36 |
| `bk_04_ext_pent_doors_gym_closed` | Penthouse gym doors, closed | Tequesta Retreat | -5.1 -965.1 185.3 | 12 |
| `bk_04_ext_pent_doors_gym_open` | Penthouse gym doors, open | Tequesta Retreat | -5.7 -965.8 185.3 | 11 |
| `bk_04_ext_pent_doors_open` | Penthouse terrace doors, open | Tequesta Retreat | 8.9 -943.6 190.3 | 25 |
| `bk_04_ext_pent_intact_balc_a` | Penthouse seen from outside, balcony A, intact | Tequesta Retreat | 12.1 -948.7 188.8 | 23 |
| `bk_04_ext_pent_intact_balc_b` | Penthouse seen from outside, balcony B, intact | Tequesta Retreat | -10.3 -914.4 188.3 | 138 |
| `bk_04_ext_pent_intact_balc_c` | Penthouse seen from outside, balcony C, intact | Tequesta Retreat | -13.9 -963.9 192.3 | 41 |
| `bk_04_ext_pent_intact_balc_d` | Penthouse seen from outside, balcony D, intact | Tequesta Retreat | 11.5 -924.2 183.3 | 17 |
| `bk_04_ext_sky_damaged` | Sky garage seen from outside, damaged | Tequesta Retreat | -9.8 -916.6 168.2 | 41 |
| `bk_04_ext_sky_doors_closed` | Sky garage, doors closed | Tequesta Retreat | -5.7 -973.7 164.8 | 10 |
| `bk_04_ext_sky_doors_open` | Sky garage, doors open | Tequesta Retreat | -10.5 -903.7 164.8 | 16 |
| `bk_04_ext_sky_fallenrubble_destroyed` | Terrace below the sky garage, under the rubble | Tequesta Retreat | -40.7 -899.7 34.4 | 74 |
| `bk_04_ext_sky_fallenrubble_intact` | Terrace below the sky garage, intact | Tequesta Retreat | -46.0 -892.9 34.2 | 107 |
| `bk_04_ext_sky_intact` | Sky garage seen from outside, intact | Tequesta Retreat | -9.0 -916.5 167.3 | 85 |
| `bk_04_ext_sky_wrecked` | Sky garage seen from outside, wrecked | Tequesta Retreat | -8.2 -917.5 168.2 | 43 |
| `bk_04_fin_heli_balca_destroyed` | Penthouse seen from the helicopter, balcony A, destroyed, empty layer |  |  | 0 |
| `bk_04_fin_heli_balca_intact` | Penthouse seen from the helicopter, balcony A, intact, empty layer |  |  | 0 |
| `bk_04_fin_heli_ph_balca_destroyed` | Penthouse seen from the helicopter, balcony A, destroyed | Tequesta Retreat | -16.6 -937.9 192.9 | 44 |
| `bk_04_fin_heli_ph_balca_intact` | Penthouse seen from the helicopter, balcony A | Tequesta Retreat | 7.2 -938.6 188.5 | 95 |
| `bk_04_fin_heli_ph_balcb_destroyed` | Penthouse seen from the helicopter, balcony B, destroyed | Tequesta Retreat | -6.0 -919.7 192.3 | 45 |
| `bk_04_fin_heli_ph_balcb_intact` | Penthouse seen from the helicopter, balcony B | Tequesta Retreat | -6.2 -919.6 188.5 | 75 |
| `bk_04_fin_heli_ph_balcc_destroyed` | Penthouse seen from the helicopter, balcony C, destroyed | Tequesta Retreat | -6.3 -925.8 192.9 | 49 |
| `bk_04_fin_heli_ph_balcc_intact` | Penthouse seen from the helicopter, balcony C | Tequesta Retreat | -1.9 -968.6 186.3 | 92 |
| `bk_04_fin_heli_ph_kitchen_destroyed` | Penthouse seen from the helicopter, kitchen, destroyed | Tequesta Retreat | 3.8 -927.5 187.9 | 13 |
| `bk_04_fin_heli_ph_kitchen_intact` | Penthouse seen from the helicopter, kitchen | Tequesta Retreat | 3.5 -923.0 185.3 | 13 |
| `bk_04_fin_heli_ph_shell` | Penthouse seen from the helicopter, walls and floors | Tequesta Retreat | -9.1 -934.2 187.5 | 238 |
| `bk_04_fin_int_ph_balca_destroyed` | Penthouse, balcony A, destroyed | Tequesta Retreat | 4.7 -938.1 189.2 | 196 |
| `bk_04_fin_int_ph_balca_intact` | Penthouse, balcony A, intact | Tequesta Retreat | 2.9 -933.4 189.6 | 363 |
| `bk_04_fin_int_ph_balcb_destroyed` | Penthouse, balcony B, destroyed | Tequesta Retreat | -6.0 -919.0 183.6 | 56 |
| `bk_04_fin_int_ph_balcb_intact` | Penthouse, balcony B, intact | Tequesta Retreat | -8.4 -919.0 183.8 | 123 |
| `bk_04_fin_int_ph_balcc_destroyed` | Penthouse, balcony C, destroyed | Tequesta Retreat | -6.3 -971.6 190.7 | 16 |
| `bk_04_fin_int_ph_balcc_intact` | Penthouse, balcony C, intact | Tequesta Retreat | -6.4 -971.7 185.2 | 62 |
| `bk_04_fin_int_ph_bath_destroyed` | Penthouse, bathroom, destroyed | Tequesta Retreat | -10.9 -944.8 183.5 | 63 |
| `bk_04_fin_int_ph_bath_intact` | Penthouse, bathroom, intact | Tequesta Retreat | -12.7 -943.9 185.3 | 25 |
| `bk_04_fin_int_ph_gym_destroyed` | Penthouse, gym, destroyed | Tequesta Retreat | -9.0 -964.9 184.3 | 30 |
| `bk_04_fin_int_ph_gym_intact` | Penthouse, gym, intact | Tequesta Retreat | -2.4 -966.0 186.3 | 37 |
| `bk_04_fin_int_ph_kitchen_destroyed` | Penthouse, kitchen, destroyed | Tequesta Retreat | 3.4 -928.4 184.8 | 55 |
| `bk_04_fin_int_ph_kitchen_intact` | Penthouse, kitchen, intact | Tequesta Retreat | 2.9 -923.0 185.9 | 245 |
| `bk_04_fin_int_ph_livingroom_destroyed` | Penthouse, living room, destroyed | Tequesta Retreat | -14.9 -926.9 183.6 | 177 |
| `bk_04_fin_int_ph_livingroom_intact` | Penthouse, living room, intact | Tequesta Retreat | -15.1 -927.8 183.9 | 145 |
| `bk_04_fin_int_ph_shell` | Penthouse, walls and floors | Tequesta Retreat | -5.9 -943.6 188.4 | 695 |
| `bk_04_fin_int_ph_tv_damaged` | Penthouse, TV room, damaged | Tequesta Retreat | -12.4 -935.1 187.4 | 24 |
| `bk_04_fin_int_ph_tv_destroyed` | Penthouse, TV room, destroyed | Tequesta Retreat | -13.8 -937.0 184.6 | 41 |
| `bk_04_fin_int_ph_tv_intact` | Penthouse, TV room, intact | Tequesta Retreat | -13.1 -934.0 187.4 | 28 |
| `bk_04_fin_int_skyg_carexplosion_destroyed` | Sky garage, after the car exploded | Tequesta Retreat | -0.2 -955.2 170.4 | 44 |
| `bk_04_fin_int_skyg_carexplosion_destroyed_dtl` | Sky garage, after the car exploded, debris | Tequesta Retreat | -2.9 -966.3 163.4 | 88 |
| `bk_04_fin_int_skyg_carexplosion_intact` | Sky garage, before the car explodes | Tequesta Retreat | -3.3 -966.2 164.2 | 107 |
| `bk_04_fin_int_skyg_damaged` | Sky garage, damaged | Tequesta Retreat | -8.2 -919.9 166.9 | 346 |
| `bk_04_fin_int_skyg_destroyed` | Sky garage, destroyed | Tequesta Retreat | -6.5 -921.9 165.9 | 358 |
| `bk_04_fin_int_skyg_intact` | Sky garage, intact | Tequesta Retreat | -7.8 -923.9 167.4 | 251 |
| `bk_04_fin_int_skyg_semidamaged` | Sky garage, half damaged | Tequesta Retreat | -7.2 -928.4 164.4 | 647 |
| `bk_04_fin_int_skyg_shell` | Sky garage, walls and floors | Tequesta Retreat | -3.9 -953.2 167.3 | 331 |
| `bk_04_glass_frag` | Office glass that breaks | Tequesta Retreat | -11.4 -931.8 190.3 | 10 |
| `bk_04_glass_frag_a` | Office glass that breaks, first part | Tequesta Retreat | 12.4 -943.8 188.4 | 93 |
| `bk_04_glass_frag_b` | Office glass that breaks, second part | Tequesta Retreat | -9.8 -914.5 188.4 | 50 |
| `bk_04_glass_frag_c` | Office glass that breaks, third part | Tequesta Retreat | -6.4 -973.9 188.5 | 58 |
| `bk_04_glass_frag_d` | Office glass that breaks, fourth part | Tequesta Retreat | 7.8 -920.5 183.5 | 10 |
| `bk_04_glass_frag_officedoor_closed` | Glass office door, closed | Tequesta Retreat | -4.2 -973.9 193.5 | 3 |
| `bk_04_glass_frag_officedoor_open` | Glass office door, open | Tequesta Retreat | -4.2 -973.7 193.5 | 3 |
| `bk_04_glass_solid` | Office floor, glass that does not break | Tequesta Retreat | -18.6 -923.8 185.3 | 291 |
| `bk_04_heli_crash_debris` | Helicopter crash, debris in the street | Tequesta Retreat | -106.2 -917.2 14.9 | 298 |
| `bk_04_int_pent_a` | Penthouse, inside, everything in place | Tequesta Retreat | 1.4 -939.1 187.3 | 2166 |
| `bk_04_int_pent_b` | Penthouse, inside, walls and doors | Tequesta Retreat | 0.9 -954.8 186.5 | 530 |
| `bk_04_int_sky_a` | Sky garage, inside | Tequesta Retreat | -7.3 -944.2 166.9 | 586 |
| `bk_04_int_stairs_a` | Penthouse stairs | Tequesta Retreat | -13.2 -956.7 180.3 | 60 |
| `bk_04_int_stairs_b` | Penthouse stairs, damaged doors | Tequesta Retreat | -13.6 -953.5 183.3 | 13 |
| `bk_04_pent_glass_frag_01` | Penthouse glass that breaks 1 | Tequesta Retreat | -18.4 -915.1 183.4 | 58 |
| `bk_04_pent_glass_frag_02` | Penthouse glass that breaks 2 | Tequesta Retreat | 8.0 -923.4 193.4 | 52 |
| `bk_04_pent_glass_frag_03` | Penthouse glass that breaks 3 | Tequesta Retreat | 5.7 -968.0 188.5 | 58 |
| `coastguard_raid_dressing` | Coast guard raid, crates and cargo | Waxman Island | 1095.0 -34.9 4.0 | 73 |
| `des_ahat_balcony_collapse_anim` | Collapsing balcony | Salton | -1793.6 331.2 4.8 | 1 |
| `des_ahat_balcony_collapse_end` | Collapsed balcony | Salton | -1793.6 331.2 4.8 | 1 |
| `des_ahat_pallet_drop_anim` | Falling pallet | Salton | -1811.5 337.9 2.3 | 1 |
| `des_ahat_pallet_drop_end` | Fallen pallet | Salton | -1811.5 337.9 2.3 | 1 |
| `des_bhf_tower1_anim` | Rooftop antenna mast 1, collapsing | Downtown | -853.3 -109.9 62.1 | 7 |
| `des_bhf_tower1_end` | Rooftop antenna mast 1, collapsed | Downtown | -850.9 -127.9 44.7 | 50 |
| `des_bhf_tower1_start` | Rooftop antenna mast 1, standing | Downtown | -853.3 -109.8 82.3 | 28 |
| `des_bhf_tower2_anim` | Rooftop antenna mast 2, collapsing | Downtown | -717.0 -139.1 59.5 | 7 |
| `des_bhf_tower2_end` | Rooftop antenna mast 2, collapsed | Downtown | -716.3 -158.5 59.6 | 42 |
| `des_bhf_tower2_start` | Rooftop antenna mast 2, standing | Downtown | -716.9 -139.2 82.3 | 28 |
| `des_bhf_tower3_anim` | Rooftop antenna mast 3, collapsing | Downtown | -737.8 -421.3 49.7 | 8 |
| `des_bhf_tower3_end` | Rooftop antenna mast 3, collapsed | Downtown | -737.8 -443.3 45.4 | 61 |
| `des_bhf_tower3_start` | Rooftop antenna mast 3, standing | Downtown | -737.7 -421.3 71.7 | 29 |
| `des_bhp_safe_pull_anim` | Safe being torn off | Peacock Estates | -1036.6 -2678.9 6.3 | 21 |
| `des_bhp_safe_pull_end` | Torn-off safe | Peacock Estates | -1036.6 -2678.9 6.3 | 3 |
| `dn_02b_mny_escort_aftermath` | Money escort, police tape afterwards | Crosstown | -775.9 485.9 3.1 | 31 |
| `dn_02b_mny_escrt_default` | Money escort, shutter up | Crosstown | -789.5 487.4 4.7 | 3 |
| `dn_05_dwnply_aftermath` | After the party, balloons and barriers | Panos Plaza | -213.6 404.5 10.1 | 69 |
| `dn_05_office_gate_02_closed` | Office gate 2, closed | Panos Plaza | -195.5 461.6 11.2 | 3 |
| `dn_05_office_gate_02_open` | Office gate 2, open | Panos Plaza | -196.7 461.9 11.2 | 3 |
| `dn_05_office_gate_03_closed` | Office gate 3, closed | Panos Plaza | -209.0 461.3 14.6 | 3 |
| `dn_05_office_gate_03_open` | Office gate 3, open | Panos Plaza | -209.9 461.6 14.6 | 3 |
| `dn_05_office_gate_closed` | Office gate, closed | Panos Plaza | -181.7 462.4 7.3 | 3 |
| `dn_05_office_gate_open` | Office gate, open | Panos Plaza | -180.3 463.0 7.3 | 3 |
| `dn_05_redcarpet` | Red carpet | Panos Plaza | -195.2 458.7 10.1 | 3 |
| `dn_05_robbery_cooldown` | Shop shutters closed, after the robbery | Panos Plaza | -213.3 399.5 11.8 | 3 |
| `dn_05b_robbery_cooldown` | Burger Shot shutters closed, after the robbery | Downtown | -281.8 171.5 3.5 | 3 |
| `dn_20_int_hse_14` | Apartment, furnished | Downtown | -691.3 -122.8 99.5 | 572 |
| `dn_24_robbery_cooldown` | Café shutters closed, after the robbery | Downtown | -813.8 -243.8 3.5 | 3 |
| `dn_24_robbery_cooldown_inactive` | Café open, terrace out | Downtown | -809.2 -243.3 1.9 | 6 |
| `dn_28_party_hard_aftermath_immediate` | Party, broken windows just after | Downtown | -471.4 -323.2 1.9 | 30 |
| `dn_28_party_hard_aftermath_post` | Party, new windows afterwards | Downtown | -471.8 -314.2 1.9 | 9 |
| `dn_28_party_hard_arrival` | Party, candles at the entrance | Downtown | -476.4 -310.2 2.9 | 45 |
| `dn_28_party_hard_exit` | Party, candles at the exit | Downtown | -476.9 -311.1 2.3 | 50 |
| `dn_29_party_hard_exit` | Party, stretcher at the exit | Downtown | -461.6 -326.7 1.9 | 1 |
| `ds_01b_condo_rooftop_default` | Apartment building roof, terrace | Tequesta | -904.4 -854.0 22.3 | 268 |
| `ds_07_banktower_imp_levels_aaa` | Bank tower, floors A seen through the glass | Tequesta | -598.8 -942.2 44.5 | 61 |
| `ds_07_banktower_imp_levels_bbb` | Bank tower, floors B seen from far away | Tequesta | -602.6 -938.6 43.4 | 6 |
| `ds_07_banktower_imp_levels_default` | Bank tower, floors seen from far away | Tequesta | -602.6 -938.6 43.4 | 6 |
| `ds_08_druglab_burnt` | Drug lab, burnt | Tequesta | -1104.7 -971.8 5.1 | 31 |
| `ds_08_druglab_burnt_int` | Drug lab, burnt, inside | Tequesta | -1108.2 -971.4 5.1 | 9 |
| `ds_08_druglab_intact` | Drug lab, intact | Tequesta | -1104.4 -973.4 4.0 | 88 |
| `ds_08_druglab_intact_int` | Drug lab, intact, inside | Tequesta | -1108.2 -971.4 5.1 | 13 |
| `ds_13_bank_atrium_aftermath` | Bank hall under repair, after the robbery | Tequesta | -938.4 -1248.7 3.9 | 52 |
| `ds_13_bank_atrium_destroyed` | Bank hall, destroyed | Tequesta | -943.2 -1249.2 7.6 | 16 |
| `ds_13_bank_atrium_intact` | Bank hall, intact | Tequesta | -942.1 -1248.8 7.6 | 18 |
| `ds_13_bank_heist_steps_aftermath` | Bank steps, police tape | Tequesta | -934.0 -1250.7 3.7 | 5 |
| `ds_13_bank_heist_steps_clean` | Bank steps, clean | Tequesta | -936.6 -1250.7 3.7 | 3 |
| `ds_13_bank_heist_steps_damaged` | Bank steps, damaged | Tequesta | -936.1 -1250.7 3.7 | 3 |
| `ds_13_bor_minigame` | Bank, drilling mini-game | Tequesta | -964.0 -1239.0 -27.5 | 7 |
| `ds_13_lobby_glass_static_ambient` | Glass front of the lobby | Tequesta | -946.3 -1247.6 9.9 | 1 |
| `ds_13_rollerdoor_closed` | Roller door, closed | Tequesta | -930.3 -1209.0 0.6 | 3 |
| `ds_13_rollerdoor_open` | Roller door, open | Tequesta | -930.2 -1209.0 3.0 | 3 |
| `ds_33_papas_window_drawing` | Drawing on a window | Peacock Bay | -1122.2 -2055.2 90.3 | 1 |
| `ds_42_driveway_props` | Boxes and crates in a driveway | Peacock Estates | -1049.0 -2684.6 2.1 | 11 |
| `ds_42_set_fixed_base` | Film set, foundation | Peacock Estates | -1020.1 -2672.9 2.2 | 98 |
| `ds_42_set_poolside` | Film set, by the pool | Peacock Estates | -1015.8 -2673.7 2.2 | 12 |
| `ec_crime_scene_sidewalk_blood` | Shooting on a café terrace, blood | Ocean Beach | 1920.4 414.3 5.9 | 1 |
| `ec_crime_scene_sidewalk_shooting` | Shooting on a café terrace, crime scene | Ocean Beach | 1932.6 412.8 2.3 | 10 |
| `ec_crime_scene_sidewalk_shooting02` | Shooting on a café terrace, marks on the ground | Ocean Beach | 1921.4 413.9 5.0 | 1 |
| `ec_crime_scene_sidewalk_shooting_before` | Café terrace, before the shooting | Ocean Beach | 1931.2 412.2 3.0 | 7 |
| `ec_ghost_hotel` | Ghost hotel | Crosstown | -652.3 662.8 11.0 | 1 |
| `ec_sandcars_01a` | Sand sculptures of cars | Ocean Beach | 2017.5 315.5 2.4 | 10 |
| `fi_01_ferry_active` | Ferry at the dock, Dalton Island | Dalton Island | 1813.1 -920.5 2.2 | 104 |
| `id_07_cranes` | Cranes and rubbish | Balsero | -2445.5 773.1 2.4 | 4 |
| `id_08_weaponsexport_active` | Arms traffickers' depot, working | Balsero | -2367.4 696.8 2.7 | 109 |
| `id_08_weaponsexport_cooldown` | Arms traffickers' depot, deserted | Balsero | -2358.6 693.0 2.6 | 17 |
| `id_09c_default_state` | Drug lab, its usual front | Balsero | -1977.5 835.1 6.4 | 1 |
| `id_09c_druglab_burnt` | Drug lab, burnt | Balsero | -1980.1 841.4 2.3 | 25 |
| `id_09c_druglab_burnt_int` | Drug lab, burnt, inside | Balsero | -1978.3 836.5 2.2 | 5 |
| `id_09c_druglab_intact` | Drug lab, intact | Balsero | -1985.8 843.7 2.2 | 93 |
| `id_09c_druglab_intact_int` | Drug lab, intact, inside | Balsero | -1978.3 836.5 2.2 | 5 |
| `id_12_druglab_burnt` | Drug lab, burnt | Balsero | -2675.4 544.7 2.5 | 95 |
| `id_12_druglab_burnt_ext` | Drug lab, burnt, outside | Balsero | -2674.0 545.4 2.5 | 22 |
| `id_12_druglab_burnt_int` | Drug lab, burnt, inside | Balsero | -2677.3 543.8 3.0 | 13 |
| `id_12_druglab_intact` | Drug lab, intact | Balsero | -2676.3 546.3 2.4 | 230 |
| `id_12_druglab_intact_int` | Drug lab, intact, inside | Balsero | -2677.3 543.8 3.0 | 21 |
| `id_16_default_state` | Drug lab, its usual front | Salton | -1869.2 493.4 6.2 | 1 |
| `id_16_druglab_burnt` | Drug lab, burnt | Salton | -1862.5 493.4 2.5 | 20 |
| `id_16_druglab_burnt_int` | Drug lab, burnt, inside | Salton | -1867.0 491.4 2.4 | 5 |
| `id_16_druglab_intact` | Drug lab, intact | Salton | -1858.1 493.0 2.4 | 70 |
| `id_16_druglab_intact_int` | Drug lab, intact, inside | Salton | -1867.0 491.4 2.4 | 5 |
| `id_16_forsale_garage_on` | Garage for sale, sign | Salton | -1820.6 445.7 4.6 | 1 |
| `id_21_armouredtruck_bulletdamage` | Bullet holes left by the armoured truck | Salton | -1781.4 337.9 11.9 | 1 |
| `id_21_scaffold` | Scaffolding | Salton | -1793.6 331.2 4.8 | 6 |
| `id_23c_day` | Flea market, by day | Balsero | -2801.5 720.3 3.4 | 1285 |
| `id_23c_night` | Flea market, by night | Balsero | -2814.4 730.8 2.9 | 200 |
| `id_24_griffin_3gun_02` | Shooting course, stage 2 | Balsero | -2352.9 1355.7 5.7 | 1 |
| `id_24_griffin_3gun_06` | Shooting course, stage 6 | Balsero | -2373.6 1379.9 5.7 | 191 |
| `id_24_griffin_3gun_07` | Shooting course, stage 7 | Balsero | -2342.2 1356.5 5.7 | 117 |
| `id_24_griffin_3gun_08` | Shooting course, stage 8 | Balsero | -2322.2 1344.5 5.7 | 94 |
| `id_24_griffin_facade_01` | Shooting course, fronts of houses | Balsero | -2466.7 1450.0 4.8 | 71 |
| `id_24_griffin_facade_01_targets` | Shooting course, targets of the fronts | Balsero | -2465.9 1449.0 5.0 | 25 |
| `id_24_griffin_highrise_00` | Shooting course, high-rise, barriers | Balsero | -2423.9 1399.4 4.8 | 55 |
| `id_24_griffin_highrise_01` | Shooting course, high-rise 1 | Balsero | -2425.4 1403.9 2.1 | 60 |
| `id_24_griffin_highrise_02` | Shooting course, high-rise 2 | Balsero | -2427.4 1407.7 2.8 | 62 |
| `id_24_griffin_highrise_building` | Shooting course, the high-rise | Balsero | -2420.8 1409.9 4.9 | 22 |
| `id_24_griffin_multistall_01` | Shooting course, stalls | Balsero | -2323.1 1286.9 5.3 | 80 |
| `ie_dealership_theft_aftermath_intermediate` | Car dealership, window under repair | Bayside | -530.4 1453.1 2.1 | 11 |
| `ie_dealership_theft_doors_closed` | Car dealership, doors closed | Bayside | -535.5 1450.1 2.2 | 2 |
| `ie_dealership_theft_doors_open` | Car dealership, doors open | Bayside | -572.4 1431.3 4.4 | 3 |
| `int_clb_1` | Nightclub, walls and bar | Oldby Island | 1296.3 1601.9 301.8 | 14 |
| `nb_01_raulshouseboat` | Raul's houseboat | Vinewood Beach | 589.5 3694.0 5.0 | 233 |
| `nb_01_raulshouseboat_int` | Raul's houseboat, inside | Vinewood Beach | 589.5 3692.3 2.5 | 187 |
| `nb_06_kiosks_day` | Beach kiosk, day | Washington Island | 1692.7 2591.7 3.6 | 11 |
| `nb_13_plaque` | Plaque | Washington Beach | 2046.3 1940.7 2.0 | 3 |
| `nb_13_pool_feature` | Pool decoration | Washington Beach | 2039.0 1946.1 2.3 | 4 |
| `nb_15b_stripper_clothes` | Clothes on the floor | Oldby Island | 2025.4 1605.1 3.7 | 5 |
| `nb_42_highway_heist` | Attack on a truck on the highway | Penmarch Isle | 898.1 1958.2 2.3 | 68 |
| `nb_42_highway_heist_aftermath` | Attack on a truck on the highway, afterwards | Penmarch Isle | 904.3 1955.6 2.1 | 38 |
| `nm_05b_forsale_garage_on` | Garage for sale, sign | Stockyard | -343.4 1709.1 4.1 | 1 |
| `nm_16_scissor_lift_off` | Scissor lift, down | Bayside | -535.5 1240.9 3.1 | 6 |
| `nm_16_scissor_lift_on` | Scissor lift, up | Bayside | -539.5 1242.9 2.7 | 6 |
| `nm_18_druglab_burnt` | Drug lab, burnt | Crosstown | -764.7 1248.5 5.0 | 45 |
| `nm_18_druglab_burnt_int` | Drug lab, burnt, inside | Crosstown | -758.6 1247.0 5.2 | 9 |
| `nm_18_druglab_intact` | Drug lab, intact | Crosstown | -763.4 1249.0 2.0 | 135 |
| `nm_18_druglab_intact_int` | Drug lab, intact, inside | Crosstown | -758.6 1247.0 5.2 | 13 |
| `nm_18_housingsproj_window_closed` | Housing block, window closed | Crosstown | -782.0 1167.3 7.0 | 1 |
| `nm_18_housingsproj_window_open` | Housing block, window open | Crosstown | -781.5 1166.7 7.0 | 1 |
| `nm_20_druglab_burnt` | Drug lab, burnt | Crosstown | -604.1 1052.6 2.5 | 16 |
| `nm_20_druglab_burnt_int` | Drug lab, burnt, inside | Crosstown | -609.0 1053.7 2.4 | 5 |
| `nm_20_druglab_default` | Drug lab, as usual | Crosstown | -602.9 1053.8 6.8 | 2 |
| `nm_20_druglab_intact` | Drug lab, intact | Crosstown | -605.5 1053.0 2.4 | 51 |
| `nm_20_druglab_intact_int` | Drug lab, intact, inside | Crosstown | -609.0 1053.7 2.4 | 5 |
| `nm_21_druglab_burnt` | Drug lab, burnt | Crosstown | -647.1 1110.7 5.2 | 48 |
| `nm_21_druglab_burnt_int` | Drug lab, burnt, inside | Crosstown | -651.0 1110.2 5.2 | 9 |
| `nm_21_druglab_intact` | Drug lab, intact | Crosstown | -647.1 1110.0 5.2 | 134 |
| `nm_21_druglab_intact_int` | Drug lab, intact, inside | Crosstown | -651.0 1110.2 5.2 | 13 |
| `nm_24_driveby` | Traces of a drive-by shooting | Crosstown | -770.0 926.5 2.9 | 1 |
| `nm_25_druglab_burnt` | Drug lab, burnt | Crosstown | -731.7 948.9 2.4 | 14 |
| `nm_25_druglab_burnt_int` | Drug lab, burnt, inside | Crosstown | -736.9 946.3 2.2 | 5 |
| `nm_25_druglab_default` | Drug lab, as usual | Crosstown | -737.8 946.9 6.1 | 1 |
| `nm_25_druglab_intact` | Drug lab, intact | Crosstown | -733.4 943.7 2.2 | 61 |
| `nm_25_druglab_intact_int` | Drug lab, intact, inside | Crosstown | -736.9 946.3 2.2 | 5 |
| `nm_26_filmcrew` | Film crew | Crosstown | -618.1 951.4 2.2 | 106 |
| `po_01e_bankheist_aftercrash` | After the bank robbery crash | Catalan Bay | 482.4 -639.4 -6.0 | 12 |
| `po_01e_bankheist_beforecrashrailing` | Railing, before the crash | Catalan Bay | 483.4 -641.0 -4.5 | 1 |
| `po_01e_highway_heist` | Attack on a truck on the highway | Catalan Bay | 597.3 -661.3 4.0 | 32 |
| `po_01e_highway_heist_aftermath` | Attack on a truck on the highway, afterwards | Catalan Bay | 596.9 -662.1 3.9 | 23 |
| `po_02c_smash_container` | Smashed container | Catalan Bay | 1412.8 -540.0 4.2 | 116 |
| `po_03_sahara_delivery_5` | Sahara delivery, spot 5 | Tequesta Retreat | 127.1 -533.0 16.3 | 35 |
| `po_03c_container_content_default` | Container, closed | Catalan Bay | 602.8 -778.2 4.1 | 1 |
| `po_03c_container_contents` | Container, what it holds | Catalan Bay | 562.8 -795.5 7.1 | 47 |
| `raulshouseboat_01` | Raul's houseboat, first mooring | Peacock Bay | -787.5 -1985.8 5.0 | 236 |
| `raulshouseboat_01_gangway` | Raul's houseboat, first mooring, gangway | Peacock Bay | -784.7 -1986.7 1.9 | 3 |
| `raulshouseboat_01_int` | Raul's houseboat, first mooring, inside | Peacock Bay | -788.6 -1986.4 2.5 | 187 |
| `raulshouseboat_02` | Raul's houseboat, second mooring | Waxman Island | 1285.3 -31.6 5.0 | 683 |
| `raulshouseboat_02_int` | Raul's houseboat, second mooring, inside | Ocean Beach | 1308.1 -52.2 2.5 | 188 |
| `raulshouseboat_02_intb` | Raul's houseboat, second mooring, inside, second part | Waxman Island | 1276.1 -17.7 4.1 | 248 |
| `sb_03_forsale_garage_on` | Garage for sale, sign | Ocean Beach | 1825.6 1024.7 4.8 | 1 |
| `sb_06_alleychase` | Alley chase, part 1 | Ocean Beach | 1680.5 875.3 3.8 | 20 |
| `sb_10_alleychase` | Alley chase, part 2 | Ocean Beach | 1670.5 751.7 3.2 | 28 |
| `sb_16_alleychase` | Alley, during the chase | Ocean Beach | 1661.5 596.3 2.2 | 25 |
| `sb_24_kiosks_day` | Beach kiosk, day | Ocean Beach | 2148.9 587.5 3.4 | 1 |
| `sb_30_heli_gates` | Gates of the villa, helicopter side | Starfish Island | 1288.7 71.5 1.5 | 4 |
| `sb_30_ladder` | Ladder of the villa | Starfish Island | 1238.1 92.6 4.7 | 3 |
| `sb_30_ladder_guard` | Ladder guard | Starfish Island | 1238.1 92.6 4.7 | 3 |
| `sb_30_pier_e_gate_closed` | Pier gate, closed | Ocean Beach | 1415.7 103.0 3.5 | 3 |
| `sb_30_pier_e_gate_open` | Pier gate, open | Ocean Beach | 1417.1 103.9 3.5 | 3 |
| `sb_30_raulshouseboat_02` | Raul's houseboat, second place |  |  | 0 |
| `sb_37_kiosk_day` | Beach kiosk, day | Ocean Beach | 2142.4 -101.2 2.1 | 5 |
| `sb_38_ec_drug_overdose_stage1` | Overdose at a party, first part | Ocean Beach | 1587.1 -183.4 85.6 | 17 |
| `sb_38_ec_drug_overdose_stage1_igm` | Overdose at a party, first part, tables and glasses | Ocean Beach | 1585.4 -182.3 86.3 | 205 |
| `sb_38_ec_drug_overdose_stage2` | Overdose at a party, second part | Ocean Beach | 1585.0 -181.9 86.0 | 478 |
| `sb_38_stunt_gazebo` | AudaCity Stunts, gazebo on the beach | Ocean Beach | 1569.7 -356.6 3.4 | 217 |
| `sb_38_stunt_gazebo_off` | AudaCity Stunts, beach without the gazebo |  |  | 0 |
| `sb_42_kiosks_night` | Beach kiosk, night | Dalton Island | 2154.3 -418.3 2.5 | 3 |
| `sb_44_forsale_garage_on` | Garage for sale, sign | Salton Memorial Island | 1115.2 795.0 2.1 | 1 |
| `sb_50_alleychase` | Alley chase, part 3 | Ocean Beach | 1684.0 943.3 3.6 | 5 |
| `sn_01_default_state` | Drug lab, its usual front | Stockyard | -427.4 2112.0 6.0 | 1 |
| `sn_01_druglab_burnt` | Drug lab, burnt | Stockyard | -424.4 2109.6 2.2 | 21 |
| `sn_01_druglab_burnt_int` | Drug lab, burnt, inside | Stockyard | -421.8 2113.3 2.1 | 5 |
| `sn_01_druglab_intact` | Drug lab, intact | Stockyard | -423.2 2110.2 2.2 | 37 |
| `sn_01_druglab_intact_int` | Drug lab, intact, inside | Stockyard | -421.8 2113.3 2.1 | 5 |
| `sn_02_precinct_barrier_anim` | Police station, barrier that moves | Stockyard | -469.9 1940.9 25.0 | 1 |
| `sn_02_precinct_barrier_broken` | Police station, broken barrier | Stockyard | -470.2 1942.1 24.9 | 14 |
| `sn_02_precinct_barrier_cover` | Police station, rubble of the barrier | Stockyard | -460.3 1966.1 -3.1 | 11 |
| `sn_02_precinct_barrier_intact` | Police station, barrier intact | Stockyard | -469.9 1945.7 26.3 | 3 |
| `sn_04_s4sdrughouse_active` | San4San gang drug house, working | La Perle | -786.6 1701.0 4.4 | 35 |
| `sn_04_s4sdrughouse_cooldown` | San4San gang drug house, deserted | La Perle | -785.9 1700.0 4.1 | 23 |
| `sn_04_s4sdrughouse_cooldown_blockers` | San4San gang drug house, deserted, closed entrances | La Perle | -786.2 1709.5 5.9 | 3 |
| `sn_04_s4sdrughouse_pickups` | San4San gang drug house, items to take | La Perle | -787.0 1709.9 5.9 | 4 |
| `sn_09_car_crash_debris` | Car crash debris | La Perle | -1160.9 1487.7 4.0 | 13 |
| `sn_09_stunt_promoter_trials` | AudaCity Stunts, ramps on a car park roof, first version | La Perle | -1117.4 1528.1 4.1 | 84 |
| `sn_09_stunt_promoter_trials_updated` | AudaCity Stunts, ramps on a car park roof | La Perle | -1122.1 1535.8 9.3 | 212 |
| `sn_13_druglab_burnt` | Drug lab, burnt | La Perle | -691.1 1550.1 2.4 | 66 |
| `sn_13_druglab_burnt_int` | Drug lab, burnt, inside | La Perle | -689.5 1554.0 2.8 | 13 |
| `sn_13_druglab_default_state` | Drug lab, as usual, trailer | La Perle | -689.5 1555.0 3.9 | 12 |
| `sn_13_druglab_intact` | Drug lab, intact | La Perle | -693.0 1554.7 2.3 | 242 |
| `sn_13_druglab_intact_int` | Drug lab, intact, inside | La Perle | -689.5 1554.0 2.8 | 21 |
| `sn_14_default_state` | Drug lab, its usual front | La Perle | -1180.6 1342.0 6.9 | 1 |
| `sn_14_druglab_burnt` | Drug lab, burnt | La Perle | -1180.7 1342.9 4.5 | 60 |
| `sn_14_druglab_burnt_int` | Drug lab, burnt, inside | La Perle | -1183.3 1343.7 4.9 | 13 |
| `sn_14_druglab_intact` | Drug lab, intact | La Perle | -1179.1 1337.8 4.4 | 125 |
| `sn_14_druglab_intact_int` | Drug lab, intact, inside | La Perle | -1183.3 1343.4 4.9 | 21 |
| `sn_17_san4sanrareshoes_active` | San4San gang shoe shop, in business | La Perle | -983.4 1493.0 7.2 | 5 |
| `sn_17_san4sanrareshoes_cooldown` | San4San gang shoe shop, boarded windows | La Perle | -997.4 1490.1 6.7 | 3 |
| `sn_22_default_state` | Drug lab, its usual front | Rockridge | -1057.2 1142.7 7.4 | 3 |
| `sn_22_druglab_burnt` | Drug lab, burnt | Rockridge | -1062.6 1137.8 4.6 | 25 |
| `sn_22_druglab_burnt_int` | Drug lab, burnt, inside | Rockridge | -1058.6 1140.5 4.5 | 5 |
| `sn_22_druglab_intact` | Drug lab, intact | Rockridge | -1063.9 1137.0 4.5 | 60 |
| `sn_22_druglab_intact_int` | Drug lab, intact, inside | Rockridge | -1058.6 1140.5 4.5 | 5 |
| `sn_28_druglab_burnt` | Drug lab, burnt | Rockridge | -1249.2 992.6 5.2 | 14 |
| `sn_28_druglab_burnt_int` | Drug lab, burnt, inside | Rockridge | -1245.2 991.0 5.1 | 5 |
| `sn_28_druglab_default` | Drug lab, as usual | Rockridge | -1244.3 992.4 10.4 | 1 |
| `sn_28_druglab_intact` | Drug lab, intact | Rockridge | -1262.1 988.9 5.1 | 77 |
| `sn_28_druglab_intact_int` | Drug lab, intact, inside | Rockridge | -1245.2 991.0 5.1 | 5 |
| `sn_30_president_office` | President's office | Rockridge | -1384.2 613.7 820.6 | 100 |
| `sn_35_druglab_burnt` | Drug lab, burnt | Crosstown | -907.9 913.2 3.5 | 16 |
| `sn_35_druglab_burnt_int` | Drug lab, burnt, inside | Crosstown | -912.5 913.4 3.5 | 6 |
| `sn_35_druglab_hint_props` | Drug lab, clues outside | Crosstown | -896.8 913.3 2.4 | 9 |
| `sn_35_druglab_intact` | Drug lab, intact | Crosstown | -907.3 913.8 3.4 | 63 |
| `sn_35_druglab_intact_int` | Drug lab, intact, inside | Crosstown | -912.5 913.4 3.5 | 6 |
| `sn_36_default_state` | Drug lab, its usual front | Rockridge | -1433.6 799.2 8.8 | 1 |
| `sn_36_druglab_burnt` | Drug lab, burnt | Rockridge | -1431.5 804.3 6.1 | 34 |
| `sn_36_druglab_burnt_int` | Drug lab, burnt, inside | Rockridge | -1434.6 801.2 6.0 | 9 |
| `sn_36_druglab_intact` | Drug lab, intact | Rockridge | -1431.4 805.0 2.9 | 70 |
| `sn_36_druglab_intact_int` | Drug lab, intact, inside | Rockridge | -1434.6 801.2 6.1 | 13 |
| `sn_39_druglab_burnt` | Drug lab, burnt | Rockridge | -1087.8 796.1 3.7 | 31 |
| `sn_39_druglab_burnt_int` | Drug lab, burnt, inside | Rockridge | -1081.0 798.1 3.8 | 9 |
| `sn_39_druglab_intact` | Drug lab, intact | Rockridge | -1087.9 797.4 3.6 | 98 |
| `sn_39_druglab_intact_int` | Drug lab, intact, inside | Rockridge | -1081.0 798.1 3.8 | 13 |
| `sn_40_highway_heist_aftermath` | Attack on a truck on the highway, afterwards | Crosstown | -958.6 806.4 12.1 | 43 |
| `sn_42_s4stowerblock_cooldown` | San4San gang tower block, deserted | Rockridge | -1342.0 700.8 5.0 | 3 |
| `sn_46_sahara_delivery_9` | Sahara delivery, spot 9 | Little Cuba | -1444.5 441.1 16.6 | 43 |
| `ss_03_robbery_cooldown` | Petrol station shutters closed, after the robbery | Salton | -1971.6 162.2 4.5 | 3 |
| `ss_06_druglab_burnt` | Drug lab, burnt | Salton | -1677.5 -11.1 2.4 | 61 |
| `ss_06_druglab_burnt_int` | Drug lab, burnt, inside | Salton | -1679.4 -13.7 2.3 | 5 |
| `ss_06_druglab_intact` | Drug lab, intact | Salton | -1683.9 -14.9 2.4 | 106 |
| `ss_06_druglab_intact_int` | Drug lab, intact, inside | Salton | -1679.4 -13.7 2.3 | 5 |
| `ss_07_airport_heist_skid_marks` | Skid marks after the airport robbery | Little Cuba | -1543.3 418.1 14.4 | 1 |
| `ss_09_guardiaboatyard_active` | Guardia gang boatyard, working | Little Cuba | -1405.7 175.0 2.3 | 56 |
| `ss_09_guardiaboatyard_baseencounter` | Guardia gang boatyard, on guard | Little Cuba | -1401.9 180.2 1.7 | 8 |
| `ss_09_guardiaboatyard_blocker_01` | Guardia gang boatyard, blocked fence 1 | Little Cuba | -1374.2 160.5 4.4 | 1 |
| `ss_09_guardiaboatyard_blocker_02` | Guardia gang boatyard, blocked fence 2 | Little Cuba | -1418.7 192.6 6.4 | 1 |
| `ss_09_guardiaboatyard_blocker_03` | Guardia gang boatyard, blocked fence 3 | Little Cuba | -1370.5 134.6 5.7 | 1 |
| `ss_09_guardiaboatyard_blocker_04` | Guardia gang boatyard, blocked fence 4 | Little Cuba | -1380.3 125.9 3.0 | 1 |
| `ss_09_guardiaboatyard_blockers` | Guardia gang boatyard, blocked fences | Little Cuba | -1437.8 177.7 3.7 | 1 |
| `ss_09_guardiaboatyard_com_drugs` | Guardia gang boatyard, drugs to take | Little Cuba | -1401.7 136.5 2.3 | 6 |
| `ss_09_guardiaboatyard_com_pickups` | Guardia gang boatyard, items to take | Little Cuba | -1413.0 157.8 2.5 | 9 |
| `ss_09_guardiaboatyard_cooldown` | Guardia gang boatyard, deserted | Little Cuba | -1408.5 185.7 1.6 | 17 |
| `ss_09_midblg_window_closed` | Building window, closed | Little Cuba | -1437.8 177.7 3.7 | 1 |
| `ss_14_intact` | Shen shop, canopy intact | Little Cuba | -1194.2 224.6 5.4 | 8 |
| `ss_24_default_state` | Drug lab, its usual front | Little Cuba | -1038.2 93.8 6.2 | 1 |
| `ss_24_druglab_burnt` | Drug lab, burnt | Little Cuba | -1036.1 91.7 2.4 | 49 |
| `ss_24_druglab_burnt_int` | Drug lab, burnt, inside | Little Cuba | -1036.3 98.8 2.7 | 9 |
| `ss_24_druglab_intact` | Drug lab, intact | Little Cuba | -1050.5 91.3 2.2 | 87 |
| `ss_24_druglab_intact_int` | Drug lab, intact, inside | Little Cuba | -1036.3 98.8 2.7 | 13 |
| `ss_24_sahara_delivery_4` | Sahara delivery, spot 4 | Little Cuba | -979.4 124.0 9.9 | 64 |
| `ss_35b_poolbar_mess` | Pool bar, in a mess | Tequesta | -1152.6 -638.5 2.4 | 70 |
| `ss_36_sahara_delivery_3` | Sahara delivery, spot 3 | Tequesta | -1040.8 -559.8 29.3 | 49 |
| `ss_40_druglab_burnt` | Drug lab, burnt | Tequesta | -1522.9 -702.1 2.4 | 52 |
| `ss_40_druglab_burnt_int` | Drug lab, burnt, inside | Tequesta | -1520.3 -701.7 2.8 | 13 |
| `ss_40_druglab_intact` | Drug lab, intact | Tequesta | -1520.9 -700.0 2.2 | 104 |
| `ss_40_druglab_intact_int` | Drug lab, intact, inside | Tequesta | -1521.0 -701.7 2.8 | 20 |
| `ss_42_house_party` | House party | Tequesta | -1348.7 -741.0 2.5 | 245 |
| `ss_44_sahara_delivery` | Sahara delivery | Tequesta | -1437.8 -914.5 11.8 | 20 |
| `ss_50_chop_shop_pickups` | Chop shop, items to take | Tequesta | -1415.6 -1344.5 2.9 | 4 |
| `ss_50_chop_shop_razorwire_2_broken` | Chop shop, razor wire, second fence, cut | Tequesta | -1420.3 -1363.1 4.6 | 1 |
| `ss_50_chop_shop_razorwire_2_intact` | Chop shop, razor wire, second fence | Tequesta | -1420.3 -1363.1 4.6 | 1 |
| `ss_50_chop_shop_razorwire_broken` | Chop shop, razor wire, cut | Tequesta | -1451.9 -1329.6 5.3 | 1 |
| `ss_50_chop_shop_razorwire_intact` | Chop shop, razor wire | Tequesta | -1451.9 -1329.6 5.3 | 1 |
| `ss_50_druglab_burnt` | Drug lab, burnt | Tequesta | -1454.6 -1306.0 2.6 | 67 |
| `ss_50_druglab_burnt_int` | Drug lab, burnt, inside | Tequesta | -1448.3 -1304.2 5.5 | 9 |
| `ss_50_druglab_intact` | Drug lab, intact | Tequesta | -1454.7 -1306.0 2.6 | 140 |
| `ss_50_druglab_intact_int` | Drug lab, intact, inside | Tequesta | -1452.0 -1304.2 5.5 | 12 |
| `ss_50_vehiclechopshop_active` | Chop shop, working | Tequesta | -1433.9 -1341.1 3.1 | 44 |
| `ss_50_vehiclechopshop_cooldown` | Chop shop, deserted | Tequesta | -1442.7 -1336.8 3.3 | 50 |
| `ss_53_sahara_delivery_10` | Sahara delivery, spot 10 | Peacock Bay | -1409.0 -1550.3 9.7 | 39 |
| `stunt_promoter_launch_party_aftermath_immediate` | AudaCity launch party, just after | Tequesta | -924.1 -920.6 11.0 | 181 |
| `stunt_promoter_launch_party_stage_built` | AudaCity launch party on the roof of the Neo Paloma, stage ready | Tequesta | -903.3 -835.5 27.4 | 723 |
| `stunt_promoter_launch_party_stage_construction` | AudaCity launch party on the roof of the Neo Paloma, stage being built | Tequesta | -909.9 -862.3 22.3 | 56 |
| `vi_01_highway_heist` | Attack on a truck on the highway | Vice Beach | 1151.9 1429.9 6.0 | 16 |
| `vi_01_highway_heist_aftermath` | Attack on a truck on the highway, afterwards | Vice Beach | 1142.2 1423.1 5.9 | 9 |
| `vi_04_highway_heist` | Attack on a truck on the highway | Vice Beach | 1135.3 1413.3 5.3 | 3 |
| `vi_05b_cartelkidnap_mound` | Mound of earth, cartel kidnapping | Rialto Islands | 419.3 1445.9 1.9 | 11 |
| `vi_07_beach_items` | Things on the beach | Salton Memorial Island | 756.3 946.5 3.1 | 11 |
| `vi_07b_drugkingpin_active` | Drug kingpin's mansion, lived in | Vespucci Island | 475.9 1208.7 2.8 | 53 |
| `vi_07b_drugkingpin_cooldown` | Drug kingpin's mansion, deserted | Vespucci Island | 476.4 1208.4 5.9 | 46 |
| `vi_07b_drugkingpin_cooldown_blockers` | Drug kingpin's mansion, deserted, closed doors | Vespucci Island | 477.7 1207.9 5.3 | 3 |
| `vi_08_clubgetevidence_blocked` | Dante Fresh's mansion, blocked doors | Starfish Island | 575.4 378.7 7.4 | 23 |
| `vi_08_clubgetevidence_curtain` | Dante Fresh's mansion, curtain | Starfish Island | 562.4 380.9 9.5 | 1 |
| `vi_08_clubgetevidence_ladder` | Dante Fresh's mansion, ladder and tools | Starfish Island | 609.6 408.1 3.9 | 8 |
| `vi_08_clubgetevidence_party` | Dante Fresh's mansion, remains of the party | Waxman Island | 568.0 348.3 3.9 | 118 |
| `vi_08_clubgetevidence_unblocked` | Dante Fresh's mansion, open doors | Starfish Island | 572.1 378.7 7.8 | 65 |
| `vi_11_mansion_carwash` | Mansion, car wash | Starfish Island | 907.4 461.1 3.2 | 2 |
| `vi_13_car_crash_debris` | Car crash debris | Panos Plaza | 140.5 462.7 12.3 | 25 |
| `vi_13_cartheftring_active` | Car thieves' garage, working | Panos Plaza | 106.1 355.6 2.7 | 256 |
| `vi_13_cartheftring_cooldown` | Car thieves' garage, deserted | Panos Plaza | 106.4 350.4 2.2 | 167 |
| `vi_14_coastalwall_ladders` | Sea wall, ladders | Waxman Island | 1135.4 53.1 1.1 | 2 |
| `vi_14_ferry_active` | Ferry at the dock, Waxman Island | Waxman Island | 658.2 10.1 1.9 | 116 |
| `vi_17_rooftop_party` | Rooftop party | Catalan Island | 294.9 1126.1 61.7 | 84 |
| `vk_01_ladder_active` | Ladder | Catalan Bay | 474.8 -1235.1 6.6 | 2 |
| `vk_04_board_default` | Board, usual | Catalan Key | -32.9 -1693.9 5.3 | 3 |
| `vk_04_board_unvandalised` | Board, clean | Catalan Key | -32.9 -1693.9 5.3 | 3 |
| `vk_04_board_vandal` | Board, vandalised | Catalan Key | -32.9 -1693.8 5.3 | 10 |
| `vk_04_eco_group_carpark` | Ecologists' group, car park | Catalan Key | 17.9 -1842.0 2.6 | 10 |
| `vk_05_tennis_match_day` | Tennis, match day | Catalan Key | -352.6 -1962.0 4.8 | 378 |
| `vk_05_tv_filmcrew` | TV crew | Catalan Key | -326.1 -1835.1 4.4 | 68 |
| `vk_06_after_party` | House on stilts, after the party | Corsair Key | -149.3 -3322.1 1.8 | 5 |
| `vk_06_after_party_props` | House on stilts, after the party, things left behind | Corsair Key | -128.2 -3479.2 -16.0 | 32 |
| `vk_06_before_party` | House on stilts, before the party | Corsair Key | -152.2 -3328.7 1.8 | 4 |
| `vk_06_before_party_props` | House on stilts, before the party, furniture | Corsair Key | -129.9 -3314.0 2.2 | 55 |
| `0x26a02b19eeae0bb1` | Barrel · Pallet | Atlantic Island | 960.3 2842.9 6.3 | 2 |
| `0x04841a8f1d17aa42` | Barrel, pile · Barrel, metal · Pallet | Balsero | -2192.8 1136.1 4.2 | 5 |
| `0x976c84a09fcb2ab1` | Gazebo · Feather flag, Top Fun · Plastic table | Balsero | -2858.9 785.1 3.5 | 49 |
| `0x5a65602ed99debdb` | Pallet box · Pallet, stack · Dumpster, plastic, laundry | Balsero | -2790.1 703.2 2.8 | 41 |
| `0x16c0e8c1600aecd4` | Picnic table | Balsero | -2792.5 734.0 2.8 | 3 |
| `0x06d8b095b5970c50` | Piece of scenery | Balsero | -2821.0 722.2 4.3 | 2 |
| `0x28886fa7f50e72f3` | Piece of scenery | Balsero | -2767.3 768.6 4.3 | 2 |
| `0x3aa6bbb448226b8d` | Piece of scenery | Balsero | -2786.1 715.0 4.3 | 2 |
| `0x3dcaf3062f32be51` | Piece of scenery | Balsero | -2786.4 715.0 4.3 | 2 |
| `0x4ece1a6c7d0e2ca3` | Piece of scenery | Balsero | -2821.0 722.2 4.3 | 2 |
| `0x7967ca033fc37d64` | Piece of scenery | Balsero | -2785.9 758.7 4.3 | 2 |
| `0x8a214349b5e180ad` | Piece of scenery | Balsero | -2323.1 776.8 2.5 | 1 |
| `0xa1254200b00ec28a` | Piece of scenery | Balsero | -2830.5 747.3 4.3 | 2 |
| `0xd6db29284d5742d2` | Piece of scenery | Balsero | -2830.9 747.3 4.3 | 2 |
| `0xe0b23cf598d39d86` | Piece of scenery | Balsero | -2785.7 757.3 5.4 | 2 |
| `0xe14326e1b2167458` | Piece of scenery | Balsero | -2766.9 768.4 4.3 | 2 |
| `0xfe42d5fcf6b483fa` | Wooden crate · Gas tank | Balsero | -2818.9 552.0 2.9 | 3 |
| `0x5d065809c81b4b6a` | Work light | Balsero | -2338.4 776.9 2.5 | 3 |
| `0x5f1c323f51968e13` | Compound gate | Bayside | -425.3 1446.5 2.0 | 4 |
| `0x6d5960bf76f1e86e` | Compound gate | Bayside | -425.3 1446.5 2.0 | 4 |
| `0xb3139f56ab767f4e` | Crate, water | Bayside | -473.3 1461.9 7.7 | 1 |
| `0x036a62d0c5e51aaa` | Litter · Stool · Bin bag | Bayside | -470.8 1244.5 7.1 | 32 |
| `0xc0732c405cb34446` | Piece of scenery | Bayside | -528.9 1455.7 2.1 | 3 |
| `0xb10bb68e8878a2c3` | Plastic chair · Broom · Stool | Bayside | -466.8 1244.9 7.1 | 19 |
| `0xbc59dfb46548f316` | Plastic chair · Broom · Stool | Bayside | -466.7 1246.0 7.1 | 14 |
| `0xb127446f9965f2d2` | Window | Bayside | -532.5 1451.6 2.2 | 5 |
| `0x97a0d4835f730e85` | Tent, deflated · Bin bag · Tarp | Bluegrass | -2246.7 -1683.8 4.5 | 26 |
| `0x7505b52a1c4cb637` | Bollard | Catalan Bay | 597.1 -662.3 3.9 | 8 |
| `0x5189b5a4552ea437` | Container · Cabin, portable · Concrete barrier, stack | Catalan Bay | 907.5 -1265.2 4.2 | 261 |
| `0x5834436c8d3ad489` | Container · Container, Navitrak | Catalan Bay | 1176.8 -448.2 4.3 | 8 |
| `0xd06859f39a1c46ba` | Container · Container, Navitrak | Catalan Bay | 1176.8 -448.2 4.3 | 8 |
| `0xd2094df9b55b9174` | Container · Map · Note, shipping | Catalan Bay | 565.3 -795.6 10.8 | 6 |
| `0x3cab6112aaf792cf` | Container, Bilgeco · Container · Pallet | Catalan Bay | 1301.5 -746.4 4.8 | 93 |
| `0x9eefb7382fbbce34` | Pallet, pile · Barrel, metal · Gas tank | Catalan Bay | 1303.8 -641.9 9.9 | 8 |
| `0x6d53fc734786088d` | Piece of scenery | Catalan Bay | 474.8 -1235.1 7.3 | 6 |
| `0x570dc9527170d017` | Ceiling light | Catalan Key | 59.8 -1602.7 17.4 | 4 |
| `0x0d67956093a84485` | Lift · Rolling scaffold · Crate, water | Catalan Key | 50.3 -1598.3 3.6 | 50 |
| `0x366f6b0ce0e87e2f` | Metal barrier · Traffic cone · Sign, wet floor | Catalan Key | 77.3 -1715.3 3.2 | 8 |
| `0x1bee5ad08b207359` | Parasol, beach · Alligator, inflatable · Sun lounger | Catalan Key | 371.0 -2154.8 2.0 | 107 |
| `0xd1a8517675a02406` | Piece of scenery | Catalan Key | -429.5 -1758.6 4.2 | 1 |
| `0xcec3e85b51f31d11` | Rubbish, pile · Rubbish, glass · Cardboard box, flat | Catalan Key | -520.5 -1714.7 6.7 | 32 |
| `0x047ac5d964e04f50` | Plastic chair · Barrel, Brooks · Rubbish, plastic chair | Corsair Key | -158.6 -3417.8 0.1 | 97 |
| `0x8011694a0d3982d1` | Bollard | Crosstown | -786.9 490.0 1.8 | 8 |
| `0xfbd1295fab5746a3` | Car shell, sport, Elegy · Scrap, truck · Table | Crosstown | -903.8 857.2 2.3 | 16 |
| `0x0c386fe8f622c248` | Cash machine | Crosstown | -712.1 1161.3 2.2 | 2 |
| `0x52630e4f6b1b09b6` | Cash machine | Crosstown | -712.1 1161.3 2.2 | 1 |
| `0xdec41f64956f72b0` | Crash barrier · Bollard | Crosstown | -958.3 811.9 12.2 | 14 |
| `0x4b43597e34825d3b` | Crash barrier · Plastic barrier · Scrap, car bumper | Crosstown | -955.7 792.7 11.6 | 103 |
| `0x98b20c84f87c51ea` | Flare | Crosstown | -615.3 921.5 1.9 | 5 |
| `0x93756a9483f2846b` | Piece of scenery | Crosstown | -755.5 715.3 1.9 | 1 |
| `0x86f660c03abeb036` | Plastic barrier · Plastic crate · Cement, bags | Crosstown | -542.5 1161.4 1.2 | 3 |
| `0x93b6e51490d89b96` | Truck, pallet · Pallet box · Cardboard box | Crosstown | -833.3 1128.8 2.1 | 5 |
| `0xe57521a1a09a001d` | Gazebo · Feather flag, Top Fun · Plastic table | Dalton Island | 1769.7 -901.8 2.9 | 49 |
| `0x5fe2b8988682e18f` | Pallet | Dalton Island | 1948.5 -1057.8 2.9 | 2 |
| `0x79c42793593d0da4` | Parasol · Deck chair · Dining table | Dalton Island | 2095.2 -771.1 2.1 | 10 |
| `0x02b08b81d15a7514` | Planks, wood · Rubbish, blocks · Barrel, plastic | Dalton Island | 1773.0 -922.8 2.2 | 7 |
| `0x8be78983831412ab` | Pallet, pile · Container · Container, plain | Decor District | 38.4 2255.7 62.2 | 4 |
| `0x7718a9697c9fa962` | Cash machine | Downtown | -572.6 -490.8 1.8 | 1 |
| `0xf9ca343b5f58013c` | Cash machine | Downtown | -571.5 22.7 2.0 | 1 |
| `0x8861f631e4802a07` | Cash machine, plain | Downtown | -572.6 -490.8 1.8 | 2 |
| `0xcd1d62911de09e64` | Cash machine, plain | Downtown | -571.5 22.7 2.0 | 2 |
| `0xe18c2a70353a2452` | Chair, camping · Backpack · Beer, Logger, open bottle | Downtown | -358.6 -79.9 2.2 | 6 |
| `0x1ab9dae180c7b8e4` | Double bed · Sofa · Wardrobe | Downtown | -240.5 -194.1 250.5 | 222 |
| `0x9808b3830353d4a1` | Flagpole · Lectern | Downtown | -240.0 -238.7 3.3 | 7 |
| `0x780ae3d2609169dd` | Gazebo · Feather flag, Top Fun · Plastic table | Downtown | 32.3 124.1 2.6 | 46 |
| `0x4fd0a2cdeddaa444` | Lift door, modern · Sofa · Door, house, sliding, frame | Downtown | -546.6 -512.7 71.3 | 117 |
| `0x016d880a60073fc6` | Metal barrier · Police tape, door, cloth · Traffic cone | Downtown | -848.8 50.9 3.2 | 31 |
| `0x2e29ea7154dd52da` | Tower crane jib · Tower crane section · Tower crane, base | Downtown | -818.3 -111.6 37.2 | 29 |
| `0xfbc9743bbb6a70cd` | Tower crane jib · Tower crane section · Tower crane, base | Downtown | -764.3 -112.0 37.2 | 28 |
| `0x9fee4ff57a2d6c4d` | Tower crane jib · Tower crane, base · Tower crane section | Downtown | -744.2 -421.3 50.3 | 22 |
| `0x6d347ee5525f0435` | Coil of plastic pipe · Barrel, metal | Gloriana Key | 446.4 -1328.3 3.7 | 5 |
| `0x0eb3d3675309baaa` | Bong · Rum, bottle · Glass | La Perle | -971.3 1565.4 4.2 | 3 |
| `0x2aecc2cc373897c0` | Chain-link fence | La Perle | -1148.3 1457.8 4.2 | 3 |
| `0xbcccc32668eb0afe` | Chain-link fence | La Perle | -1139.9 1454.9 4.1 | 2 |
| `0x77962a49e8b7de75` | Piece of scenery | La Perle | -1122.0 1470.5 10.7 | 3 |
| `0x7f227da8efaae238` | Piece of scenery | La Perle | -1088.4 1490.1 6.2 | 4 |
| `0x8d8b72d2fce12260` | Piece of scenery | La Perle | -1122.0 1470.5 7.6 | 2 |
| `0x13737e728c8c4cdc` | Police tape, door frame, cloth | La Perle | -699.1 1323.2 5.0 | 1 |
| `0x95972c8038dfc7cd` | Police tape, door frame, cloth | La Perle | -709.0 1302.5 5.4 | 2 |
| `0xbd0cf95672d3c461` | Rubbish, pile · Wreck, muscle · Rubbish, rubble pile | La Perle | -1108.5 1530.5 9.3 | 67 |
| `0x5d9381fe647d2d32` | Air conditioner · Roof vent | Leith River | 321.3 4431.6 25.8 | 6 |
| `0xcc5c473f5964cd46` | Roof vent · Rubbish, scrap pile · Rubbish, rubble | Leith River | 319.6 4432.8 25.6 | 47 |
| `0x3439487a65410fcf` | Air cargo · Traffic cone | Little Cuba | -901.9 62.0 157.6 | 9 |
| `0x206b0ebf5c7f7db5` | Ammo box, assault rifle · Ammo box, tactical | Little Cuba | -1128.6 403.9 11.7 | 2 |
| `0x9d6281bee4f341f7` | Barbecue, smoker · Parasol · Barbecue | Little Cuba | -1319.8 -36.2 2.3 | 87 |
| `0x55fabfdec822986a` | Cage, explosive | Little Cuba | -1449.9 159.5 9.0 | 1 |
| `0x16b7006ea3ce0628` | Cash machine | Little Cuba | -1219.1 152.9 0.1 | 2 |
| `0x5e44637e16175fd4` | Cash machine | Little Cuba | -1219.1 152.9 0.1 | 1 |
| `0xd89f110611200a65` | Chair, camping · Metal patio chair · Bucket | Little Cuba | -1130.0 403.8 3.0 | 11 |
| `0xb231358a0be22003` | Cool box · Cigar box, Macizo · Pills, commercial, bottle | Little Cuba | -1138.3 381.3 11.9 | 4 |
| `0x6d716f30ddb77456` | Metal patio chair · Bucket | Little Cuba | -1131.1 406.0 2.4 | 3 |
| `0x60139aad230b5c60` | Plastic crate · Rope, drums · Buoy, dock | Little Cuba | -1128.2 -486.7 2.4 | 7 |
| `0xccd61746ddd7dc6f` | Plastic crate · Rope, drums · Buoy, dock | Little Cuba | -1268.3 -342.4 1.4 | 6 |
| `0x1804e47ae85230f8` | Roof, pigeon · Stepladder · Wooden crate | Little Cuba | -1128.9 380.4 11.0 | 27 |
| `0x6e4f989b5757258e` | Stepladder · Luggage · Fluorescent work light | Little Cuba | -1194.8 225.0 0.6 | 13 |
| `0x2238e3c7921c4c20` | Stretcher trolley · Cut-off saw · Traffic cone | Little Cuba | -948.0 481.0 2.9 | 44 |
| `0xe7a00c8396004360` | Traffic cone | Little Cuba | -979.2 114.2 9.7 | 11 |
| `0xa84104f3c457ae08` | Wheelbarrow · Sacks, construction site · Rubbish, debris | Little Cuba | -1135.4 381.5 11.4 | 13 |
| `0x1e64c48feee0225a` | Crate, water · Cement mixer · Plastic barrier | Ocean Beach | 1436.8 487.0 10.9 | 12 |
| `0x06a779f1eae79366` | Flamingo, inflatable · DJ, desk · Sofa | Ocean Beach | 2075.7 1078.5 5.0 | 291 |
| `0xaf2aa3db9433d4b1` | Gazebo · Parasol, beach · Sun lounger, bed | Ocean Beach | 2152.4 34.2 1.7 | 790 |
| `0xd955f0bc3afdb8c2` | Gazebo · Parasol, beach · Sun lounger, bed | Ocean Beach | 2172.8 558.8 2.0 | 1851 |
| `0x9deff1761048af00` | Jetty rocks · Motorbike, tyre | Ocean Beach | 1519.2 -284.1 0.1 | 6 |
| `0xbcbe30853ba59c0d` | Pallet box · Fishing, table · Truck, pallet | Ocean Beach | 1299.7 66.5 1.3 | 21 |
| `0x67740e7ebcdc3620` | Parasol, beach · Parasol · Sun lounger, shade | Ocean Beach | 2218.4 1065.6 1.9 | 1163 |
| `0x4df30e34422153fb` | Rubbish, pile · Rubbish, cardboard, flat · Rubbish, motel, debris | Ocean Beach | 1457.2 182.5 2.1 | 48 |
| `0xd6a308d6b94a47a2` | Rubbish, scrap pile · Pallet box · Truck, pallet | Ocean Beach | 1297.3 71.2 1.3 | 56 |
| `0x32834ecb2abce027` | Sea rocks, medium, pile · Gazebo · Parasol, beach | Ocean Beach | 2170.2 -349.4 1.5 | 995 |
| `0x7097731703d7901a` | Speaker, portable | Ocean Beach | 2171.8 317.8 0.8 | 1 |
| `0x814303e3223e9c48` | Speaker, portable | Ocean Beach | 2213.3 812.1 1.4 | 1 |
| `0x05f96cd442d8285a` | Stereo | Ocean Beach | 2186.1 655.9 2.0 | 1 |
| `0x1e033fba1a1ce22e` | Stereo | Ocean Beach | 2181.2 517.6 1.4 | 1 |
| `0x6031e6b3e9d78caf` | Stereo | Ocean Beach | 2173.7 389.6 1.1 | 1 |
| `0x786f74f7093824e3` | Sun lounger | Ocean Beach | 2153.3 480.7 2.3 | 16 |
| `0x63e6cd2c77dc71b7` | Traffic light · Parasol · Dumpster | Ocean Beach | 1682.4 903.5 3.6 | 27 |
| `0x04f0040d2c934768` | Cash machine | Oldby Island | 1466.7 1751.8 4.9 | 1 |
| `0x74001fc9d2fabb1a` | Cash machine, Hobbs Milford | Oldby Island | 1466.7 1751.8 4.9 | 2 |
| `0xe5bd51ba798aaf63` | Champagne, Blêuter'd, ice bucket · Flamingo, float · Assorted canapés | Oldby Island | 1932.9 1572.0 73.1 | 17 |
| `0xf20bc427dc123ace` | Gazebo · Balloon, display, arch · Table, display, cloth | Oldby Island | 1821.5 1474.3 5.1 | 70 |
| `0xcdcfe4154c5e29b1` | Road block | Oldby Island | 1439.0 1516.9 4.4 | 5 |
| `0x9bc4cb68e883088e` | Road block · Plastic barrier | Oldby Island | 1521.7 1397.0 2.3 | 4 |
| `0x2faea04d46334ccc` | Sign, Hollow Earth · Traffic cone | Oldby Island | 1719.5 1793.3 2.0 | 3 |
| `0xd8ebaed662cb1d1f` | Stool | Oldby Island | 2059.5 1608.9 3.6 | 3 |
| `0x628f20ca1341632e` | Barrier, rope | Panos Plaza | -193.7 457.6 10.1 | 7 |
| `0x77e6777966f30861` | Barrier, rope | Panos Plaza | -156.3 688.4 6.7 | 2 |
| `0x87e515f7d4baf9a0` | Basketball, bin · Sign, Court Session | Panos Plaza | -216.1 407.6 10.1 | 2 |
| `0x532a829453e8eaa2` | Cleaning, trolley · Sign, wet floor | Panos Plaza | -196.9 457.6 10.1 | 2 |
| `0x0e493243bda609bf` | Crane, excavator · Tower crane jib · Barge | Panos Plaza | -117.3 525.2 17.0 | 186 |
| `0x58185d06d724bda6` | Gantry, left · Gantry · Street light | Panos Plaza | -60.2 525.4 20.2 | 178 |
| `0x4874ad3734411d95` | Piece of scenery | Panos Plaza | -45.5 545.3 19.4 | 16 |
| `0xca2cc576a4750177` | Piece of scenery | Panos Plaza | -61.2 528.9 14.6 | 32 |
| `0x813e590ffc520de2` | Stepladder · Metal barrier · Work light | Panos Plaza | -259.0 419.2 10.1 | 30 |
| `0x9dcf9e9d95988137` | Pallet box · Pallet | Peacock Bay | -1396.6 -1827.5 3.0 | 3 |
| `0x6464f4c9c4ac8641` | Parasol · Potted plant, bird of paradise, medium · Pallet, bag | Peacock Estates | -1095.7 -2785.2 2.3 | 34 |
| `0x2b84b3e8d9e3790c` | Parasol · Potted plant, bird of paradise, medium · Sun lounger | Peacock Estates | -1007.5 -2674.6 2.1 | 34 |
| `0x4411f8bd323af592` | Parasol · Sun lounger · Side table, small | Peacock Estates | -1021.6 -2646.9 2.1 | 17 |
| `0xe9293efca7438d8b` | Parasol, beach · Parasol · Sun lounger | Peacock Estates | -1006.1 -2651.3 2.1 | 5 |
| `0x8d9a849bfbe1df3e` | Parasol, beach · Studio, softbox · Plastic table | Peacock Estates | -1008.5 -2648.5 2.1 | 21 |
| `0xb1bb55c3f179fecd` | Piece of scenery | Peacock Estates | -1036.1 -2678.7 6.3 | 6 |
| `0x1dca811f92177e96` | Potted plant, bird of paradise, medium · Sun lounger · Parasol | Peacock Estates | -1015.3 -2680.4 2.1 | 27 |
| `0x8e93f820adfd18f1` | Safe, end | Peacock Estates | -1034.7 -2676.1 6.3 | 6 |
| `0xec75ef91872f3e11` | Table, paints · Cement mixer · Cement, bags | Peacock Estates | -1037.4 -2681.4 2.1 | 23 |
| `0xa516df094a549b0a` | Wall light · Intercom | Peacock Estates | -1068.0 -2697.0 4.7 | 7 |
| `0x0cc6a42adbe2eb96` | Window | Peacock Estates | -1036.1 -2678.7 6.3 | 4 |
| `0xc482084902972197` | Street light | Penmarch Isle | 904.5 1954.8 2.1 | 1 |
| `0x7dfcb257f7386e0b` | Champagne, Blêuter'd, ice bucket · Champagne, ice bucket · Cocktail, glass | Rialto Islands | 361.6 1702.7 8.9 | 11 |
| `0xc7be77f3f4dbf4fb` | Ammo box, assault rifle · Ammo box · Cigarettes, Redwood | Rockridge | -1283.4 1192.5 4.3 | 3 |
| `0x2a29c9d83a4f048b` | Barbecue · Plastic table · Truck, sack | Rockridge | -1275.6 1206.8 4.0 | 70 |
| `0x837fd95fca7d84a4` | Barbecue · Plastic table · Truck, sack | Rockridge | -1274.4 1210.0 3.9 | 39 |
| `0x4b6d85aad166cfb0` | Barge · Container | Rockridge | -1614.0 692.5 1.9 | 4 |
| `0xfb20f1df21932be8` | Car shell, sport, Elegy · Plastic table · Trolley | Rockridge | -1257.3 1212.2 4.1 | 18 |
| `0x07dac9e0173d0285` | Cash machine | Rockridge | -1369.4 802.2 3.7 | 1 |
| `0x6d9149fd56dc19a2` | Cash machine, plain | Rockridge | -1369.4 802.2 3.7 | 2 |
| `0xfbc5f6a8fbd3375a` | Concrete barrier · Work light · Traffic cone | Rockridge | -1661.8 771.4 3.8 | 17 |
| `0xfc88e2619854f4ba` | Glass trolley · Stepladder · Table, metal | Rockridge | -1074.6 942.2 5.3 | 23 |
| `0xe9bff57c102ee96a` | Metal barrier · Police tape, door, cloth · Traffic cone | Rockridge | -1062.8 941.0 6.1 | 56 |
| `0x6285d51f03132e10` | Pallet box · Truck, pallet · Trolley, cage | Rockridge | -1536.2 592.9 2.7 | 41 |
| `0xcde025b18cc3c3c0` | Pallet · Traffic cone · Broom | Rockridge | -1536.3 596.0 2.8 | 13 |
| `0x0724ec2680d12be3` | Piece of scenery | Rockridge | -1340.2 636.7 10.2 | 3 |
| `0x751bca398c312631` | Piece of scenery | Rockridge | -1340.2 636.7 10.2 | 3 |
| `0x6e62817ff5b287e9` | Pile of cash, commercial | Rockridge | -1278.5 1201.4 4.3 | 2 |
| `0x5d38d6f91eec9aa8` | Roller door, 3 × 2.7 m · Plastic table · Door, metal bars | Rockridge | -1105.5 915.1 5.2 | 136 |
| `0x1a73928e7a5ca006` | Sign, cardboard · Basket, flowers · Police tape, door frame, cloth | Rockridge | -1316.0 640.6 2.5 | 41 |
| `0x3da9eb3588cae81b` | Stepladder · Pallet, pile · Barrel | Rockridge | -1169.8 1237.1 4.2 | 134 |
| `0x897b13cb67ed1323` | Trolley, cage · Laundry, cart · Truck, sack | Rockridge | -1231.6 1121.9 4.1 | 13 |
| `0x88ac74868254f520` | Trolley, cage · Plastic crate · Keg | Rockridge | -1239.3 1011.9 5.0 | 11 |
| `0x87f76c2133a8d9b7` | Truck, pallet · Laundry, cart · Wheelchair, folded | Rockridge | -1017.1 948.0 4.1 | 16 |
| `0x690e8419e8ebd722` | Wooden crate · Barrel, metal · Plastic crate | Rockridge | -1692.1 783.3 3.8 | 7 |
| `0x56d74cfe50101e6b` | Concrete barrier | Salton | -1682.8 351.6 13.4 | 4 |
| `0xe67c440e08de9961` | Concrete barrier · Traffic drum | Salton | -1690.0 347.5 13.5 | 13 |
| `0xc9b949a0ee893112` | Concrete barrier · Traffic drum · Scrap, car bumper | Salton | -1702.8 337.8 13.7 | 129 |
| `0xa55d8239057915c0` | Crash barrier · Litter · Scrap, car bumper | Salton | -1475.5 -549.8 12.6 | 97 |
| `0x780c9bb8f87f8852` | Gazebo · Feed bag · Crate, water | Salton | -1783.4 449.3 13.8 | 14 |
| `0xde2a26178cec71ff` | Pallet, pile | Salton | -1957.0 -542.2 4.0 | 2 |
| `0x5b29d98b618db912` | Piece of scenery | Salton | -1573.7 -430.5 11.2 | 6 |
| `0xb8b837dc9295ad06` | Piece of scenery | Salton | -1574.9 -429.7 11.2 | 4 |
| `0xc3434c5cc649835c` | Piece of scenery | Salton | -1792.0 328.1 4.2 | 1 |
| `0xd74b02b46b90ea21` | Piece of scenery | Salton | -1610.1 398.9 15.3 | 8 |
| `0xb0f59c416f5bfdfc` | Route number sign, West, 404 · Speed limit sign, Speed Limit · Traffic cone | Salton | -1710.4 343.8 14.4 | 5 |
| `0x5d134f846e88f282` | Rubbish, concrete, debris · Traffic cone | Salton | -1573.9 -428.6 10.8 | 20 |
| `0x4827797ea272c5ee` | Sign, construction site · Traffic drum | Salton | -1733.6 323.8 14.0 | 12 |
| `0x35cc99fe13601723` | Traffic cone | Salton | -1671.3 348.7 13.1 | 13 |
| `0x42ea5e935cc5c94c` | Traffic drum · Rubbish, pile · Rubbish, concrete, debris | Salton | -1683.0 349.7 13.6 | 6 |
| `0x80ab82563e145c1e` | Wooden crate · Wooden crate, vintage | Salton | -1663.0 361.0 13.8 | 17 |
| `0x63fc72b15992cb5f` | Work light | Salton | -1697.0 326.3 3.4 | 2 |
| `0xf5825ae0d6452138` | Work light | Salton | -1697.5 324.3 3.4 | 2 |
| `0x68ab498859cfea8a` | Cardboard box · Drugs, cup · Drugs, commercial, wrapped | Southside | -1702.7 -1968.9 4.5 | 7 |
| `0xa9a3877241566fa4` | Cash machine | Southside | -1772.5 -2203.6 4.3 | 1 |
| `0xe3be30cb2ab7d011` | Cash machine, plain | Southside | -1772.5 -2203.6 4.3 | 2 |
| `0x6518d5fea2f5cd76` | Crate, water · Dumpster, plastic | Southside | -1869.3 -1486.7 3.5 | 3 |
| `0x2fc5fae10d705ac6` | Cup, polystyrene, stack · Drugs, cup · Soda, Sprunk, open can | Southside | -1703.6 -1967.6 3.8 | 17 |
| `0xf09e05a3ca283376` | Fuel can · Ammo box, assault rifle · Tobacco | Southside | -1705.8 -1950.9 4.5 | 9 |
| `0x31bf9f3ecd1400b1` | Parasol · Rubbish, cardboard · Table | Southside | -1713.1 -2153.2 5.1 | 51 |
| `0xb761ef5c641bbee7` | Rubbish · Truck, pallet · Pallet, pile | Southside | -1730.9 -1820.5 5.0 | 31 |
| `0x2f0c1be552803db8` | Rubbish, sofa · Chair, camping · Plastic chair | Southside | -1697.9 -1965.7 4.5 | 38 |
| `0x099b18db7a281818` | Table · Rubbish, cardboard · Plastic chair | Southside | -1721.7 -2167.0 4.3 | 11 |
| `0x91b9da556f04ca83` | Truck, pallet · Trolley, cage · Rubbish, tyre, pile | Southside | -1730.3 -1820.2 5.0 | 40 |
| `0x8ab9c8b83d1566fd` | Basket · Barrel, plastic · Pallet | Starfish Island | 1002.7 548.5 2.7 | 6 |
| `0xf57f47960ce59a7e` | Champagne, Blêuter'd, ice bucket · Lotion · Champagne, glass | Starfish Island | 545.7 387.3 2.8 | 5 |
| `0x0c53bfc4e0f00a0a` | Flamingo, inflatable · Alligator, inflatable · Garden hose | Starfish Island | 982.3 492.4 3.8 | 202 |
| `0x6acdc4af6bcc4183` | Flamingo, inflatable · Sun lounger · Gym ball | Starfish Island | 985.0 497.7 3.7 | 28 |
| `0x27ee0bedcb090f7f` | Piece of scenery | Starfish Island | 898.5 434.5 3.5 | 1 |
| `0x8268043976ab4cb4` | Piece of scenery | Starfish Island | 898.5 434.3 3.5 | 1 |
| `0xd513064c02d2f02e` | Bin bag · Rubbish, cardboard · Rubbish, plastic chair | Stockyard | -346.4 1686.9 2.3 | 7 |
| `0x7382889258b29a16` | Cardboard box, pile · Trolley, flatbed · Pallet, pile | Stockyard | -385.2 1929.5 2.9 | 32 |
| `0x032118c6ccb8eee0` | Cash machine | Stockyard | -72.6 1921.8 2.3 | 2 |
| `0x99db423890e507e0` | Cash machine | Stockyard | -72.6 1921.8 2.3 | 1 |
| `0x37e3d296f139577f` | DJ, desk · Laptop · Mat, entrance | Stockyard | -359.4 1718.3 3.2 | 32 |
| `0x5fd62a788ab5f7c2` | Piece of scenery | Stockyard | -471.2 2026.9 3.0 | 1 |
| `0xdcf8f998364ac4b7` | Piece of scenery | Stockyard | -397.7 1921.8 5.5 | 3 |
| `0xbeb1c3e38422dc9e` | Rubbish, cardboard · Laundromat, cardboard · Oil, container | Stockyard | -421.4 2114.6 2.2 | 22 |
| `0x8f179fb99a11ec92` | Trolley, flatbed · Trolley, cage · Litter | Stockyard | -419.1 1928.2 2.5 | 35 |
| `0x1efa8cd10b09dd12` | Barge · Container · Steel sheet | Tequesta | -649.9 -679.5 2.2 | 22 |
| `0xc5f8cfaabce8b9ab` | Bollard | Tequesta | -921.8 -804.7 2.1 | 2 |
| `0x5bdaf49879512931` | Breakable glass | Tequesta | -943.6 -1247.8 11.3 | 20 |
| `0x60969975d9bf099a` | Cash machine | Tequesta | -853.0 -989.9 1.7 | 1 |
| `0x56aa77f2f3b10307` | Cash machine, plain | Tequesta | -853.0 -989.9 1.7 | 2 |
| `0x5dcb25c950ebcd99` | Date palm, medium, lights · Flamingo, inflatable · Pelican, inflatable | Tequesta | -655.1 -797.7 33.4 | 39 |
| `0x731f584d0ec8d43b` | Dumpster · Rubbish, fridge · Sofa | Tequesta | -1460.6 -1310.7 2.5 | 58 |
| `0x30343acf76bff6bc` | Feather flag, AudaCity · AudaCity, box, pile · Valet parking | Tequesta | -840.7 -789.3 2.0 | 45 |
| `0xd13d212aecc9904d` | Feather flag, AudaCity · AudaCity, box, pile · Valet parking | Tequesta | -840.3 -788.7 2.0 | 50 |
| `0x950af6ddd76d9f0b` | Feather flag, AudaCity · Balloon, display · Work light | Tequesta | -609.3 -861.5 2.1 | 17 |
| `0xf0a740f525152803` | Lobby, door | Tequesta | -942.4 -1248.9 9.4 | 17 |
| `0x471428d2c14cb4c6` | Metal barrier | Tequesta | -888.6 -876.4 2.5 | 6 |
| `0x27a21dd8be2db62b` | Piece of scenery | Tequesta | -893.3 -822.2 70.1 | 2 |
| `0x8f9f7ad355fcc030` | Piece of scenery | Tequesta | -893.3 -822.2 70.1 | 1 |
| `0x49bce350462691cc` | Plastic barrier · Traffic drum | Tequesta | -649.0 -698.1 2.1 | 8 |
| `0x60f4ff0f2f880b1c` | Scaffold ramp, set · Pipes, stack · Plywood, stack | Tequesta | -933.5 -938.5 8.0 | 254 |
| `0x643a6d5e31c69e82` | Scaffold ramp, set · Pipes, stack · Plywood, stack | Tequesta | -933.6 -938.7 8.0 | 280 |
| `0x650b70a00ffb0a1c` | Scaffold ramp, set · Pipes, stack · Plywood, stack | Tequesta | -933.1 -937.6 8.0 | 282 |
| `0x8d3f13eddbccb692` | Scaffold ramp, set · Pipes, stack · Plywood, stack | Tequesta | -933.6 -938.7 8.0 | 299 |
| `0xab72e452935acd69` | Scaffold ramp, set · Pipes, stack · Plywood, stack | Tequesta | -933.9 -940.0 8.0 | 228 |
| `0xbe044d64aed105a4` | Scaffold ramp, set · Pipes, stack · Plywood, stack | Tequesta | -933.6 -938.7 8.0 | 293 |
| `0x130b1343c033e373` | Scaffold ramp, set · Street light · Scaffolding, set | Tequesta | -938.9 -948.4 19.5 | 366 |
| `0xfceade496407ee76` | Sign, for sale, Vice City | Tequesta | -1206.3 -1427.1 171.9 | 1 |
| `0x100ae86d18d9da4d` | Sign, for sale, garage | Tequesta | -1401.9 -697.6 4.5 | 1 |
| `0xd99244a19c19ea43` | Sun lounger · Beach bag · Side table, small | Tequesta | -655.5 -790.4 33.4 | 24 |
| `0x9844a1d707567f28` | Balconies, large · Globe, lamp · Candle, glass, lantern | Tequesta Retreat | -6.3 -936.8 179.5 | 22 |
| `0xc2ba4d731b50089b` | Balconies, large, end · Globe, lamp · Candle, glass, lantern | Tequesta Retreat | -6.3 -936.8 179.5 | 22 |
| `0xd2ac78ddcc22801d` | Balcony | Tequesta Retreat | -6.3 -973.2 188.8 | 3 |
| `0xcc68a3c890ce8148` | Balcony, side | Tequesta Retreat | 12.9 -944.1 188.8 | 3 |
| `0xc433188712a7fb4b` | Cement blocks · Work light · Fence, metal, mesh | Tequesta Retreat | -96.6 -911.2 14.9 | 17 |
| `0x902247831609c4bd` | Crane, breaking up | Tequesta Retreat | -17.6 -910.3 116.6 | 11 |
| `0x0568a775b8bf4734` | Equipment, box | Tequesta Retreat | -2.1 -939.6 198.3 | 1 |
| `0xa01afff13a558427` | Glass | Tequesta Retreat | 8.1 -925.7 193.4 | 9 |
| `0xd366b70db5d0dbdc` | Glass | Tequesta Retreat | -19.7 -914.6 183.4 | 17 |
| `0xdd1055dc5be0943e` | Glass | Tequesta Retreat | 6.7 -968.1 188.4 | 36 |
| `0xf8dafc279f945e40` | Glass | Tequesta Retreat | -19.1 -951.3 188.4 | 154 |
| `0x28ec39de8767e334` | Helipad | Tequesta Retreat | -20.3 -905.0 165.0 | 8 |
| `0x2d96ece1f1d0e944` | Piece of scenery | Tequesta Retreat | -5.1 -943.9 189.9 | 3 |
| `0x628cf0cd33c35619` | Piece of scenery | Tequesta Retreat | -14.6 -907.6 163.1 | 1 |
| `0xaa5403af5b27b55f` | Piece of scenery | Tequesta Retreat | -19.4 -939.6 190.3 | 9 |
| `0x7b9d4abe40deb15f` | Rubble, group, small · Scaffolding · Scaffolding, set | Tequesta Retreat | -136.9 -886.1 151.9 | 166 |
| `0xd0ed49ff3e5d5030` | Scaffolding · Table, paints · Table | Tequesta Retreat | -157.2 -916.0 151.9 | 18 |
| `0x0d0e89b0cc84dea1` | Sun lounger · Coffee table · Candle, glass, lantern | Tequesta Retreat | 12.2 -948.3 183.3 | 4 |
| `0x9474d037c318d660` | Sun lounger · Table · Sofa | Tequesta Retreat | -25.8 -903.4 131.3 | 32 |
| `0xbaeb40be965e8237` | Sun lounger · Table · Sofa | Tequesta Retreat | -26.2 -904.6 127.9 | 27 |
| `0x5f46ec1917369272` | Tower crane jib | Tequesta Retreat | -90.9 -868.2 207.7 | 1 |
| `0xc9b9dc664910c1a2` | Tower crane jib | Tequesta Retreat | -90.9 -868.2 207.7 | 1 |
| `0x283bc2e410ffe1c9` | Tower crane jib, distant version | Tequesta Retreat | -90.9 -868.2 207.7 | 1 |
| `0xcf58f8ae5d6d0b50` | Tower crane section · Tower crane, collar | Tequesta Retreat | -90.9 -868.2 187.8 | 3 |
| `0xb5220473dd2b8aed` | Turntable · Champagne, Blêuter'd, ice bucket · Plate, stack | Tequesta Retreat | -8.5 -918.9 183.8 | 15 |
| `0xf0e16cd7a29bb200` | Concrete barrier | Three Toe Lake | -3692.0 -526.5 10.6 | 53 |
| `0x788bc451d47a9dac` | Pallet box | Three Toe Lake | -3285.7 -11.2 3.8 | 3 |
| `0xa614cb3860d9f7c7` | Pipes, plastic, stack · Pipes, stack · Sign | Three Toe Lake | -3643.8 -666.8 10.6 | 20 |
| `0x00c9550e0366a0e7` | Concrete barrier · Plastic barrier | VCIA | -2378.8 -917.4 4.0 | 19 |
| `0x8d9efe17977705fc` | Loader, air cargo container · Stepladder · Air cargo container | VCIA | -2110.8 -1162.0 4.1 | 110 |
| `0xa103d82b94c3c5d8` | Loader, air cargo container · Trailer, stairs · Baggage loader | VCIA | -2080.5 -1222.5 4.3 | 56 |
| `0x32cb5ec21699152b` | Trailer, stairs · Traffic cone · Bollard | VCIA | -2134.3 -1124.3 4.1 | 55 |
| `0x9d6ec7eb4f85351b` | Drugs, commercial, cocaine, wrapped | Vespucci Island | 477.5 1204.3 2.7 | 2 |
| `0x01e9d6db9fb3868f` | Molotov cocktail · Cigar box, Macizo · Pills, commercial, bottle | Vespucci Island | 478.8 1204.9 10.4 | 3 |
| `0x7ad8c198d7b0cb03` | Champagne, Blêuter'd, ice bucket · Tray, waiter · Pitcher | Vice Beach | 1487.5 1330.8 43.9 | 73 |
| `0x4e0b6a8c6df22f7c` | Picnic table · Garden gnome | Vice Beach | 1463.5 845.2 6.7 | 5 |
| `0x5349751504f945cc` | Piece of scenery | Vice Beach | 1485.4 838.3 6.9 | 2 |
| `0xc41c4b0fa2beb484` | Coat rack · Bin bag · Bin | Vinewood Beach | 643.8 3884.7 5.1 | 17 |
| `0x98694c7dda397fb9` | Garden hose · Paddling pool · Wheelchair, broken | Vinewood Beach | 647.8 3879.2 5.2 | 235 |
| `0xc94348d3dec5868b` | Gazebo · Parasol, beach · Sun lounger, bed | Washington Beach | 2184.8 1583.2 2.0 | 1686 |
| `0xde69c41fb8410fa7` | Path light | Washington Beach | 2039.5 1958.8 2.0 | 14 |
| `0xba54da10f377a24b` | Chair, camping · Gun case · Duffle bag, empty | Washington Island | 1602.7 2542.9 194.6 | 8 |
| `0x4aa26c5034ec53f8` | Gazebo · Feather flag, Top Fun · Plastic table | Washington Island | 1345.6 2239.3 4.6 | 53 |
| `0x15ee3586f3a8bb26` | Gazebo · Parasol, beach · Sun lounger, bed | Washington Island | 1648.6 2657.2 1.2 | 713 |
| `0x10c9bb39849c7f44` | Gun case · Backpack · Food box, burger | Washington Island | 1481.8 2616.5 137.1 | 18 |
| `0x78e1431f443d4dcb` | Road block · Traffic drum · Traffic cone | Washington Island | 1582.0 2135.6 6.8 | 50 |
| `0x117a7ad962506d82` | Sign, for sale, garage | Washington Island | 1508.2 2051.4 6.9 | 1 |
| `0xa5a59dcdb36f2b27` | Sign, wet floor · Luggage · Towel, roll | Washington Island | 1675.2 2319.7 73.1 | 10 |
| `0x6a302f0faf06a9be` | Air cargo · Box of vegetables, orange, pile · Beer, stock | Waxman Island | 1291.6 -31.9 1.7 | 16 |
| `0xc922235d8e3f6b77` | Air cargo · Pallet box · Truck, pallet | Waxman Island | 248.8 -304.1 3.9 | 14 |
| `0x1ec7d417f0ddad13` | Broom · Beer, Lavazas, pack · Cleaning product, spray | Waxman Island | 298.5 -285.1 36.8 | 33 |
| `0xec1f7a1cf42fd30b` | Hammer · Beer, Patriot, open bottle · Beer, Stronzo, open bottle | Waxman Island | 1119.5 -42.1 4.0 | 12 |
| `0x57c9034e6b2bedeb` | Lift · Cable drum · Trailer, gas | Waxman Island | 1149.5 1.9 4.8 | 6 |
| `0xdc1251782dbb1e76` | Pallet box · Truck, pallet · Pallet, bag | Waxman Island | 1313.6 -93.0 1.3 | 10 |
| `0xce4063d8e0078d57` | Pallet · Cocaine, bale | Waxman Island | 1101.3 -71.6 4.4 | 51 |
| `0xae7c2fe0638faa64` | Piece of scenery | Waxman Island | 443.3 -278.9 10.6 | 4 |
| `0xe880384279f681b5` | Piece of scenery | Waxman Island | 391.5 -320.8 7.6 | 2 |
| `0xcfdc0726057c1778` | Rolling scaffold · Garden hose · Trolley, cage | Waxman Island | 424.8 -306.8 39.8 | 67 |
| `0xe57a0433349cff9c` | Rolling scaffold · Stepladder · Cleaning, trolley | Waxman Island | 402.4 -321.0 9.4 | 67 |
| `0x6daaea65d4ec6394` | Sofa · Potted plant, ZZ plant · Empty concrete planter, square | Waxman Island | 425.9 -302.1 39.8 | 45 |

## Towns

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `beach_party_base_state_01` | Beach without the party, spot 1 | Port Gellhorn | -6768.2 4103.5 1.6 | 12 |
| `beach_party_base_state_02` | Beach without the party, spot 2 | Port Gellhorn | -6770.9 4103.3 1.6 | 17 |
| `beach_party_base_state_03` | Beach without the party, spot 3 | Port Gellhorn | -6769.7 4103.3 1.6 | 8 |
| `beach_party_lrg_01` | Beach party, large 1 | Port Gellhorn | -6768.8 4105.9 1.6 | 79 |
| `beach_party_lrg_03` | Beach party, large 3 | Port Gellhorn | -6755.9 3850.2 2.6 | 162 |
| `beach_party_med_01` | Beach party, medium 1 | Port Gellhorn | -6770.1 4103.3 1.5 | 16 |
| `beach_party_med_03` | Beach party, medium 3 | Port Gellhorn | -6755.8 3850.3 2.2 | 88 |
| `beach_party_sml_01` | Beach party, small 1 | Port Gellhorn | -6766.6 4102.4 1.6 | 7 |
| `beach_party_sml_03` | Beach party, small 3 | Port Gellhorn | -6755.8 3849.6 2.2 | 18 |
| `beach_party_xlarge_01` | Beach party, extra large | Port Gellhorn | -6768.9 4104.6 1.6 | 41 |
| `ec_cheaterhouse_after` | Belongings thrown out of a house, after the quarrel | Port Gellhorn | -6947.8 3696.2 2.4 | 15 |
| `ec_cheaterhouse_busted` | Belongings thrown out of a house, the cheater caught | Port Gellhorn | -6945.5 3690.9 2.4 | 55 |
| `ec_cheaterhouse_fighting` | Belongings thrown out of a house, the quarrel | Port Gellhorn | -6947.9 3687.3 2.4 | 14 |
| `ec_cheaterhouse_married` | House of the quarrel, before | Port Gellhorn | -6947.5 3689.0 3.2 | 36 |
| `ec_sofa_swing_01` | Sofa turned into a swing 1 | Port Gellhorn | -6458.7 3679.7 9.7 | 1 |
| `ec_sofa_swing_01_aftermath` | Sofa turned into a swing 1, broken | Port Gellhorn | -6458.7 3679.7 7.9 | 1 |
| `ec_yardsale_04` | Yard sale | Belville | -1488.2 2715.1 11.3 | 211 |
| `int_ufo_1` | Flying saucer, inside | Grassrivers | -5100.3 -2428.4 150.0 | 317 |
| `tw10_02b_ec_yardsale01` | Yard sale | Gellhorn | -6521.9 2960.1 4.2 | 142 |
| `tw10_03_bowling_active` | Bowling alley, back yard | Port Gellhorn | -6362.2 3223.4 4.5 | 84 |
| `tw10_03_bowling_cooldown` | Bowling alley, back yard, deserted | Port Gellhorn | -6382.8 3226.0 4.5 | 121 |
| `tw10_03_bowling_pickups` | Bowling alley, items to take | Port Gellhorn | -6359.5 3227.1 5.2 | 4 |
| `tw10_04_ladies_night` | Ladies' night sign | Port Gellhorn | -6361.5 3590.6 7.9 | 1 |
| `tw10_04_stripclub_banner` | Strip club banner | Port Gellhorn | -6359.9 3588.8 10.0 | 2 |
| `tw10_04d_koltvangarage_active` | Kolt gang garage, working | Port Gellhorn | -6510.3 3548.7 4.5 | 81 |
| `tw10_04d_koltvangarage_cooldown` | Kolt gang garage, deserted | Port Gellhorn | -6499.1 3550.0 4.5 | 28 |
| `tw10_07b_crimescene` | Crime scene | Port Gellhorn | -6363.0 4324.4 13.2 | 2 |
| `tw10_07b_crimescene_02` | Crime scene, second part | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw10_07b_crimescene_breakable` | Crime scene, tape that breaks | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw10_07b_crimescene_breakable_02` | Crime scene, tape that breaks, second part | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw10_07b_crimescene_broken` | Crime scene, broken glass | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw10_07b_crimescene_broken_02` | Crime scene, broken tape | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw10_07b_koltstashhouse_active` | Kolt gang stash house, working | Port Gellhorn | -6356.6 4315.3 11.2 | 75 |
| `tw10_07b_koltstashhouse_cooldown` | Kolt gang stash house, deserted | Port Gellhorn | -6348.4 4315.0 11.4 | 60 |
| `tw10_08d_koltdocks_active` | Kolt gang docks, working | Port Gellhorn | -6559.8 4305.2 3.0 | 314 |
| `tw10_08d_koltdocks_cooldown` | Kolt gang docks, deserted | Port Gellhorn | -6568.0 4306.9 2.4 | 182 |
| `tw10_08d_koltdocks_cooldown_blockers` | Kolt gang docks, deserted, blocked entrances | Port Gellhorn | -6571.5 4302.9 7.5 | 13 |
| `tw10_08d_koltdocks_pickups` | Kolt gang docks, items to take | Port Gellhorn | -6568.7 4326.4 2.9 | 4 |
| `tw10_09e_party_base_state_01` | Beach the day after, spot 1 | Port Gellhorn | -6755.8 3849.7 2.2 | 29 |
| `tw10_09e_party_base_state_02` | Beach the day after, spot 2 | Port Gellhorn | -6759.1 3849.6 2.2 | 26 |
| `tw10_09e_party_base_state_03` | Beach the day after, spot 3 | Port Gellhorn | -6750.3 3853.2 2.9 | 17 |
| `tw2_01_sahara_delivery_8` | Sahara delivery, spot 8 | Hamlet | -2548.9 -3010.4 11.3 | 38 |
| `tw2_05_camino_01` | Camino, part 1 | Hamlet | -2591.4 -3175.4 10.7 | 3 |
| `tw2_05_camino_03` | Camino, part 3 | Hamlet | -2591.4 -3175.3 10.8 | 3 |
| `tw2_06_caminos_sale_sign` | Los Caminos, for sale sign | Hamlet | -2669.2 -3208.8 5.7 | 1 |
| `tw2_06_msevn_aftermath` | House for sale, building works, just after | Hamlet | -2670.9 -3215.6 5.7 | 14 |
| `tw2_06_msevn_postmission` | House for sale, building works, later | Hamlet | -2664.0 -3218.7 5.9 | 41 |
| `tw2_11_flip_aftermath` | House for sale, trashed | Hamlet | -2883.7 -3323.1 6.5 | 30 |
| `tw2_11_flip_aftermath_mia` | House for sale, trashed, garden | Hamlet | -2867.5 -3334.8 6.6 | 25 |
| `tw2_11_flip_clean` | House for sale, clean | Hamlet | -2879.0 -3323.5 6.6 | 38 |
| `tw2_11_flip_clean_mia` | House for sale, clean, garden | Hamlet | -2870.6 -3338.9 6.5 | 51 |
| `tw2_11_flip_junk` | House for sale, full of junk | Hamlet | -2879.5 -3325.8 6.6 | 69 |
| `tw2_11_flip_junk_mia` | House for sale, full of junk, garden | Hamlet | -2872.1 -3338.0 6.5 | 146 |
| `tw2_11_flip_m7_graffiti_ext` | House for sale, graffiti outside | Hamlet | -2873.3 -3339.5 6.4 | 10 |
| `tw2_14_junkyard_active` | Junkyard, in business | Hamlet | -2496.1 -3354.1 9.2 | 80 |
| `tw2_14_junkyard_cooldown` | Junkyard, deserted | Hamlet | -2496.1 -3352.2 9.1 | 105 |
| `tw2_14_junkyard_pickups` | Junkyard, items to take | Hamlet | -2494.9 -3354.5 9.8 | 15 |
| `tw2_14_scrap_04_structure_active` | Scrapyard, building in use | Hamlet | -2488.5 -3374.9 10.6 | 1 |
| `tw2_14_scrap_04_structure_blockers` | Scrapyard, building closed up | Hamlet | -2486.0 -3375.1 10.6 | 1 |
| `tw2_15_forsale_garage_on` | Garage for sale, sign | Hamlet | -2349.6 -3423.1 10.3 | 1 |
| `tw2_17_stuntjump05_ramp` | Stunt jump ramp | Boone Speedway | -2850.6 -3505.6 4.2 | 3 |
| `tw2_20_precinct_damaged` | Police station, damaged | Hamlet | -2651.1 -3518.3 12.7 | 3 |
| `tw2_20_precinct_intact` | Police station, intact | Hamlet | -2650.1 -3518.4 15.6 | 3 |
| `tw3_05_ec_jasonluciacarving_01` | Jason and Lucia's carving 1 | Ambrosia | -3354.6 4244.5 34.4 | 1 |
| `tw3_05_ec_jasonluciacarving_02` | Jason and Lucia's carving 2 | Ambrosia | -3354.6 4244.5 34.4 | 1 |
| `tw3_08_clubhouse_active` | Clubhouse, in business | Ambrosia | -3012.3 3954.1 21.2 | 46 |
| `tw3_08_clubhouse_cooldown` | Clubhouse, afterwards | Ambrosia | -3010.1 3956.6 21.3 | 11 |
| `tw3_08_clubhouse_cooldown_blockers` | Clubhouse, afterwards, boarded windows | Ambrosia | -3028.2 3960.2 28.7 | 2 |
| `tw3_09_ambrosia_fig8` | Ambrosia circuit, figure of eight | Ambrosia | -2886.0 4719.4 23.2 | 95 |
| `tw3_09_ambrosia_fig8_variant02` | Ambrosia circuit, figure of eight, second version | Ambrosia | -2904.6 4718.4 25.6 | 539 |
| `tw3_09_ambrosia_gap` | Ambrosia, gap for the race | Ambrosia | -2962.6 4722.7 28.7 | 20 |
| `tw3_09_ambrosia_oval` | Ambrosia circuit, oval | Ambrosia | -2960.3 4719.5 23.3 | 280 |
| `tw3_09_ambrosia_oval_layer2` | Ambrosia circuit, oval, tyre walls | Ambrosia | -2971.0 4707.8 23.4 | 212 |
| `tw3_09_billy_foodtrucks_closed` | Food trucks, closed | Ambrosia | -2981.4 4610.6 25.2 | 4 |
| `tw3_09_billy_foodtrucks_open` | Food trucks, open | Ambrosia | -2981.8 4609.2 25.0 | 3 |
| `tw3_09_billyfinale_aftermath` | Food trucks, police scene | Ambrosia | -2973.2 4603.5 23.5 | 20 |
| `tw3_09_billyfinale_truck` | Food truck and tables | Ambrosia | -2979.2 4607.4 24.7 | 175 |
| `tw3_22_forsale_garage_on` | Garage for sale, sign | Ambrosia | -2920.6 4218.2 24.7 | 1 |
| `tw3_23_carwash_active` | Car wash, in business | Ambrosia | -2773.9 4071.7 22.7 | 114 |
| `tw3_23_carwash_cooldown` | Car wash, deserted | Ambrosia | -2776.1 4071.7 22.9 | 43 |
| `tw3_23_carwash_cooldown_blockers` | Car wash, deserted, closed hatch | Ambrosia | -2776.0 4058.3 27.6 | 3 |
| `tw3_24_forsale_garage_on` | Garage for sale, sign | Ambrosia | -2677.1 4029.4 25.3 | 1 |
| `tw4_26_forsale_garage_on` | Garage for sale, sign | Capri | -6835.6 13.6 10.5 | 1 |
| `tw7_02_graffitilab_cooldown_active` | Graffiti lab, back in use | Grassrivers | -4969.2 -2540.6 1.9 | 42 |
| `tw7_02_graffitilab_cooldown_regular` | Graffiti lab, deserted | Grassrivers | -4966.0 -2556.4 1.9 | 56 |
| `tw7_02_graffitilab_pickups` | Graffiti lab, items to take | Grassrivers | -4990.4 -2569.5 2.4 | 3 |
| `tw7_04_lpnfishwarehouse_active` | LPN gang fish warehouse, working | Watson Bay | -5373.9 -3109.8 2.4 | 170 |
| `tw7_04_lpnfishwarehouse_cooldown` | LPN gang fish warehouse, deserted | Watson Bay | -5374.3 -3120.6 2.4 | 160 |
| `tw7_04_lpnfishwarehouse_cooldown_blockers` | LPN gang fish warehouse, deserted, closed windows | Watson Bay | -5382.4 -3102.3 4.9 | 2 |
| `tw7_30_building_02_active` | Building, air conditioner | Grassrivers | -4573.4 -2932.1 6.9 | 1 |
| `tw7_30_lpnsafehouse_active` | LPN gang safehouse, working | Grassrivers | -4582.4 -2926.8 2.1 | 168 |
| `tw7_30_lpnsafehouse_cooldown` | LPN gang safehouse, deserted | Grassrivers | -4586.1 -2926.0 1.6 | 96 |
| `tw7_30_lpnsafehouse_cooldown_blockers` | LPN gang safehouse, deserted, closed entrances | Watson Bay | -4580.6 -2932.6 7.8 | 3 |
| `0x9f618b3fa8582e63` | Ammo box, shotgun · Ammo box, pistol | Ambrosia | -2766.1 4064.6 23.7 | 2 |
| `0x417e5cebd0f96fe4` | Bag, commercial, first aid kit | Ambrosia | -2765.6 4067.6 23.7 | 2 |
| `0xbd05ec53d4c945be` | Concrete barrier · Barrel | Ambrosia | -3005.7 3513.8 14.9 | 7 |
| `0x3c472ae024d37ffb` | Concrete barrier · Chain-link fence | Ambrosia | -2544.1 4075.6 21.8 | 5 |
| `0x955fe96e6e59e60b` | Concrete barrier · Fence, wire, 3 m · Chain-link fence, post | Ambrosia | -2536.4 4072.3 21.7 | 11 |
| `0x645623b8d41a8125` | Fence, wire, 3 m | Ambrosia | -2856.5 4558.5 22.8 | 2 |
| `0x46d3a4e6c14fd74d` | Fence, wire, 3 m · Fence, wire, 1 m · Fence, wire, post | Ambrosia | -2871.1 4193.0 23.1 | 8 |
| `0xb10de27f44e9b84f` | Fence, wire, 3 m · Fence, wire, 1 m · Fence, wire, post | Ambrosia | -2873.6 4195.9 23.2 | 7 |
| `0x0789283966cd5749` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Ambrosia | -3088.4 4140.4 24.2 | 8 |
| `0x157f9f8754fbed88` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Ambrosia | -3088.0 4141.8 24.2 | 9 |
| `0xee744255552ef0ac` | Litter · Torn paper · Envelope | Ambrosia | -2740.1 4560.6 22.7 | 28 |
| `0xa0122d48735fb75f` | Picnic table · Garden hose · Bin | Ambrosia | -3007.3 4638.1 24.2 | 21 |
| `0x0b6ee1f2975586b0` | Piece of scenery | Ambrosia | -2933.9 4809.0 23.3 | 3 |
| `0x1a5c66aba87818f1` | Piece of scenery | Ambrosia | -2962.6 4722.7 28.1 | 3 |
| `0x21e7574dbe4ffd05` | Piece of scenery | Ambrosia | -2955.4 4721.7 27.3 | 3 |
| `0xa0e50cd9b86ada7b` | Planks, wood · Repeatable piece, wood | Ambrosia | -3084.0 4141.8 24.2 | 5 |
| `0x99f7aef54809e990` | Racing tent · Cabin, portable · Racing tent, cheques | Ambrosia | -2959.6 4709.7 23.2 | 83 |
| `0xcf9ff1c2beaf3147` | Sign, for sale, Vice City | Ambrosia | -2668.9 4033.6 23.4 | 1 |
| `0xc2c22944cdf7189a` | Gazebo · Table, display, cloth · Chair, metal | Belville | -1267.7 2712.6 10.6 | 10 |
| `0x6a1fa1ff4f7d584f` | Paper roll | Belville | -1016.7 2914.6 10.1 | 3 |
| `0x555c6a20c62edbb1` | Piece of scenery | Big Pine | -5310.8 -1999.6 0.7 | 1 |
| `0x0ea0dae2832e909c` | Container · Feather flag, Grease Nation · Feather flag, Boone, speedway | Boone Speedway | -3096.6 -3346.1 5.1 | 156 |
| `0x1ab50ba1114cca6b` | Container · Feather flag, Grease Nation · Feather flag, United States | Boone Speedway | -3096.6 -3409.2 7.2 | 125 |
| `0x83f484fd2b85da37` | Crate, water · Wooden crate · Keg | Boone Speedway | -3065.6 -3550.0 7.7 | 7 |
| `0x4695a581c9fc05ec` | Feather flag, oil · Feather flag, repair · Rubbish, tyre | Boone Speedway | -3120.0 -3434.5 5.8 | 21 |
| `0x57bf2809b9ac3204` | Can, energy drink · Hatch · Drug, bag, empty | Capri | -6843.8 -60.0 7.5 | 16 |
| `0x260ef7982b045206` | Dumpster · Bin bag · Cardboard box | Capri | -6827.0 -3.0 8.6 | 5 |
| `0x69aba431af282de8` | Hatch | Capri | -6839.8 -63.6 7.5 | 1 |
| `0x0113b458038c2f78` | Portable toilet · Cement, bags | Capri | -6982.3 -128.9 5.3 | 3 |
| `0x08f9ba9965c92fb1` | Chair, camping · Plastic chair · Chair, metal | Grassrivers | -4658.0 -2480.3 1.1 | 23 |
| `0xa7fabacfed915cda` | Bench | Hamlet | -2692.6 -2946.5 11.0 | 1 |
| `0x0820b02660df81f5` | Bollard | Hamlet | -2645.4 -3512.6 8.1 | 1 |
| `0x9fe690e583c8ec4d` | Bollard | Hamlet | -2645.5 -3512.6 10.6 | 2 |
| `0xad1f32c184a5adf5` | Fence, wood, board | Hamlet | -2607.7 -3134.3 8.2 | 3 |
| `0xe87bcc24647bef38` | Gazebo · Feather flag, Top Fun · Plastic table | Hamlet | -2245.7 -3334.0 9.6 | 54 |
| `0x1cf196a7a8954481` | Piece of scenery | Hamlet | -2479.0 -3232.7 12.9 | 3 |
| `0x429308ba22120f4d` | Piece of scenery | Hamlet | -2513.6 -3606.9 6.8 | 3 |
| `0x4e3929a3d6b60b5b` | Piece of scenery | Hamlet | -2599.2 -3592.1 8.2 | 1 |
| `0x5d94f76d22980907` | Piece of scenery | Hamlet | -2594.4 -3583.9 8.2 | 1 |
| `0xc17437807cdd4020` | Piece of scenery | Hamlet | -2597.0 -3588.0 8.2 | 1 |
| `0xdfbb434451139e84` | Piece of scenery | Hamlet | -2590.0 -3566.5 8.2 | 1 |
| `0x0b699dadfb1f3f09` | Sign, construction site · Plastic barrier · Traffic drum | Hamlet | -2624.4 -3502.1 8.0 | 23 |
| `0x9c7ced7f438fe16a` | Sign, construction site · Plastic barrier · Traffic drum | Hamlet | -2622.5 -3500.2 8.1 | 22 |
| `0x895db50770776077` | Sign, for sale | Hamlet | -2727.7 -3560.7 6.1 | 1 |
| `0xa5ed5eee079b8505` | Tarp, construction site, pallet · Dumpster · Portable toilet | Hamlet | -2663.8 -3437.7 7.7 | 57 |
| `0xde579f9be9b83b54` | Truck, sack · Chair, metal · Plastic crate | Hamlet | -2944.2 -2663.7 8.1 | 15 |
| `0x9a2f564c8568ac40` | Truck, sack · Litter · Chair, metal | Hamlet | -2944.1 -2663.5 8.2 | 7 |
| `0xd08ecec665cd87c0` | Ammunition · Body armour · Bag, commercial, first aid kit | Port Gellhorn | -6855.7 3984.1 14.1 | 62 |
| `0xe6f57075b6c32d1d` | Armchair, worn · Rubbish, cardboard, flat · Plastic chair | Port Gellhorn | -6771.6 4118.0 1.5 | 35 |
| `0x21a49669cab4a43e` | Arrow sign | Port Gellhorn | -6766.6 4031.6 2.9 | 1 |
| `0x378c20e09dfb2d48` | Arrow sign | Port Gellhorn | -6766.7 4032.1 2.9 | 1 |
| `0x50de3d6e12bb65c1` | Arrow sign | Port Gellhorn | -6766.8 4032.0 2.9 | 1 |
| `0x6c8d2104d11d3ae3` | Arrow sign | Port Gellhorn | -6767.3 4031.9 2.9 | 1 |
| `0x52888101168b589c` | Banknote counter · Cash, commercial, roll · Lighter | Port Gellhorn | -6855.3 3980.6 16.9 | 12 |
| `0xc9dd524a9b12d7fe` | Barrel | Port Gellhorn | -6532.5 4291.7 3.2 | 5 |
| `0xd3496bee8448279d` | Barrel, metal | Port Gellhorn | -6421.8 3355.6 3.9 | 3 |
| `0x5d1595d988e99c8c` | Chair, camping · Dining table · Litter | Port Gellhorn | -6754.3 4105.6 1.7 | 15 |
| `0xe4bcfb352a1fc677` | Cigarettes, Redwood | Port Gellhorn | -6347.7 4307.4 12.0 | 1 |
| `0x928fe00e8edf4ade` | Container | Port Gellhorn | -6170.3 3972.2 21.9 | 1 |
| `0xc3c6883c4aa8cac6` | Cool box · Cigarettes, Redwood | Port Gellhorn | -6337.0 4330.4 12.2 | 2 |
| `0xb2514b8758ea3416` | Devanity car · Wreck, Blista | Port Gellhorn | -6540.1 3930.3 9.1 | 2 |
| `0x35c359f7f790afc0` | Dumpster | Port Gellhorn | -6478.4 3573.6 4.5 | 1 |
| `0x635713d82b55cbca` | Dumpster | Port Gellhorn | -6478.2 3571.7 4.5 | 1 |
| `0x904ed6e15521c9a8` | Dumpster · Bricks, rubble · Bin bag | Port Gellhorn | -6527.9 4038.2 9.2 | 37 |
| `0xb2b678998099f5fd` | Dumpster · Dumpster, scrap · Rubbish, scrap pile | Port Gellhorn | -6548.5 3719.7 9.5 | 51 |
| `0x16af255986611ff2` | Dumpster · Rubbish, scrap · Metal barrier | Port Gellhorn | -6414.7 3319.7 4.0 | 50 |
| `0xf337fd3b823c5899` | Fence, wood, board · Barrel, crushed | Port Gellhorn | -6520.0 4343.9 2.0 | 2 |
| `0x6a23c36428f0ef96` | Fence, wood, board · Repeatable piece, wood · Rubbish, debris | Port Gellhorn | -6507.0 4298.6 8.2 | 8 |
| `0x6ef17ddd1900a22a` | Fence, wood, board · Sawhorse · Toolbox | Port Gellhorn | -6595.2 4255.0 3.0 | 4 |
| `0xea688a836e4cc6b2` | Fire, beach · Chair, camping · Litter | Port Gellhorn | -6772.1 4136.8 1.0 | 9 |
| `0xf3a3213692317552` | Gas tank · Fuel can | Port Gellhorn | -6353.8 4322.6 11.2 | 3 |
| `0x224a83fc9f594d87` | Homeless camp, tent · Homeless camp, cart · Rubbish, cardboard | Port Gellhorn | -6866.5 3962.6 14.4 | 332 |
| `0x6544702d2d229769` | Injector pen · Pills, commercial, bottle | Port Gellhorn | -6354.4 4330.1 12.4 | 2 |
| `0x139209b04cc7beba` | Litter · Fire, beach · Cool box | Port Gellhorn | -6791.9 4092.7 1.0 | 6 |
| `0x47b8b144fe1f31a6` | Molotov cocktail · Cigarette, packet, open · Pills, commercial, bottle | Port Gellhorn | -6485.9 3567.0 5.4 | 4 |
| `0x54b219ad9d8efedd` | Oil, Grease Nation · Car, commercial, battery | Port Gellhorn | -6337.5 4320.2 11.2 | 2 |
| `0xaf31db8df5d7e2cf` | Pallet, pile · Rope, drums · Buoy, dock | Port Gellhorn | -6656.9 3715.3 3.5 | 7 |
| `0xc38d6c86fe580066` | Parasol · Plastic table · Chair, camping | Port Gellhorn | -6308.2 4082.7 21.2 | 5 |
| `0x6f39939580e8968b` | Partition, wood · Football, mini · Chute, construction site | Port Gellhorn | -6786.6 3817.1 6.0 | 12 |
| `0xb597680866f3372c` | Piece of scenery | Port Gellhorn | -6277.2 4505.2 11.9 | 3 |
| `0x93889b540f13d85d` | Pile of cash, commercial | Port Gellhorn | -6842.7 3997.6 7.9 | 5 |
| `0x9925b446672d5b93` | Pile of cash, commercial | Port Gellhorn | -6558.5 4292.6 2.5 | 2 |
| `0x26d03d3ff95d0520` | Pile of plant pots · Tarp · Rubbish, cardboard | Port Gellhorn | -6870.4 3959.6 13.1 | 178 |
| `0xe5b971900b7183dc` | Pipes, concrete | Port Gellhorn | -6167.0 3968.6 23.1 | 3 |
| `0xd06e4e97a52d6b8f` | Police tape, door, cloth | Port Gellhorn | -6186.3 4521.2 15.1 | 4 |
| `0x3b50070ee4de5e2c` | Skid mark | Port Gellhorn | -6288.4 3357.4 5.1 | 1 |
| `0xbac8024ca7cefe71` | Skid mark | Port Gellhorn | -6285.1 3361.7 5.1 | 1 |
| `0x8923235ad8184df4` | Speaker, stage · Speaker · Cable, roll | Port Gellhorn | -6517.5 4025.7 13.2 | 10 |
| `0x14de3a3f613bd9bb` | Gazebo · Feather flag, Top Fun · Plastic table | Tortoise Lake | -6468.8 489.9 7.9 | 52 |
| `0x17cfb132879fd0b5` | Parasol · Plastic table · Chair, camping | Tortoise Lake | -6358.5 290.1 8.4 | 6 |
| `0xda4ccbd2b884ddb6` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Watson Bay | -4795.5 -3318.9 1.4 | 8 |
| `0xaaa360d2ad140a67` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Watson Bay | -4793.4 -3318.9 1.4 | 9 |
| `0x6a602fea6e6dcf42` | Planks, wood · Repeatable piece, wood | Watson Bay | -4793.5 -3323.3 1.4 | 5 |

## The Keys and the south

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `beach_party_lrg_05` | Beach party, large 5 | Abismo Key | -4352.9 -7416.4 1.5 | 103 |
| `beach_party_sml_04` | Beach party, small 4 | Permit Keys | -5760.4 -6702.0 0.7 | 103 |
| `ec_dead_paraglider_01` | Paraglider caught in a tree | Bobcat Bight | -7337.1 -721.1 20.1 | 3 |
| `ec_dead_paraglider_aftermath_01` | Paraglider caught in a tree, afterwards | Bobcat Bight | -7335.8 -719.9 7.5 | 1 |
| `ec_pink_flamingo_fire_active_01` | Pink flamingo boat on fire | Belpoint | -8648.0 -332.2 0.9 | 4 |
| `ec_pink_flamingo_fire_aftermath_01` | Pink flamingo boat, burnt | Belpoint | -8648.0 -332.2 0.9 | 3 |
| `ex_drugisland_ranger` | Ranger's island, party remains | Belpoint | -7961.9 -500.9 2.0 | 592 |
| `ex_keylento_crimescene_after` | Crime scene in Key Lento, afterwards | Key Lento | -2582.4 -6292.2 3.3 | 7 |
| `ex_keylento_party_after` | Party in the Keys, the day after | Shoeless Keys | -1866.1 -5341.6 2.6 | 626 |
| `ex_keylento_party_before` | Party in the Keys, before | Shoeless Keys | -1863.3 -5338.9 2.5 | 20 |
| `ky_27b_jasonluciaengrv` | Jason and Lucia, engraving | Gambit Bay | -2288.3 -5237.1 1.9 | 1 |
| `ky_27b_rustyanchor_active` | Rusty Anchor bar, in business | Gambit Bay | -2266.0 -5265.3 3.7 | 74 |
| `ky_32b_closed` | Terrace, closed | Key Lento | -2028.0 -5645.1 2.5 | 11 |
| `ky_32b_open` | Terrace, open | Key Lento | -2030.8 -5646.0 3.5 | 55 |
| `ky_34_yard_sale` | Yard sale | Gambit Bay | -2264.3 -5564.5 2.9 | 108 |
| `ky_34_yard_sale_c` | Yard sale, balloons | Gambit Bay | -2191.6 -5397.9 4.8 | 2 |
| `ky_34_yard_sale_d` | Yard sale, balloons, fourth part | Gambit Bay | -2082.9 -5397.1 5.9 | 1 |
| `ky_35_billionaire_house_1` | Jason's house, after the billionaire mission | Gambit Bay | -2352.3 -5522.2 5.6 | 188 |
| `ky_35_billionaire_house_fire` | Jason's house, after the fire | Gambit Bay | -2351.1 -5529.5 5.3 | 269 |
| `ky_35_dumpster_shingles` | Shingles in the dumpster | Gambit Bay | -2360.7 -5543.9 3.8 | 3 |
| `ky_35_dumpster_steps` | Dumpster by the steps | Gambit Bay | -2359.1 -5544.1 3.8 | 8 |
| `ky_35_dumpster_tarp` | Tarp over the dumpster | Gambit Bay | -2362.2 -5543.4 4.1 | 3 |
| `ky_35_during_new_boards_lower_stack` | Jason's house: stack of new boards | Gambit Bay | -2344.3 -5531.0 2.2 | 4 |
| `ky_35_player_broken_roof` | Jason's house: broken roof | Gambit Bay | -2349.7 -5531.5 10.1 | 49 |
| `ky_35_player_broken_slats` | Jason's house: broken boards | Gambit Bay | -2352.1 -5521.8 5.4 | 5 |
| `ky_35_player_broken_steps` | Jason's house: broken steps | Gambit Bay | -2345.3 -5532.6 3.3 | 3 |
| `ky_35_player_broken_steps_02` | Jason's house: broken steps, second part | Gambit Bay | -2345.3 -5536.2 5.2 | 3 |
| `ky_35_player_completed_roof` | Jason's house: finished roof | Gambit Bay | -2348.7 -5533.0 9.8 | 12 |
| `ky_35_player_completed_slats` | Jason's house: finished boards | Gambit Bay | -2351.2 -5521.8 6.5 | 3 |
| `ky_35_player_completed_steps` | Jason's house: finished steps | Gambit Bay | -2345.3 -5534.4 5.3 | 6 |
| `ky_35_player_fixed_steps` | Jason's house: repaired steps | Gambit Bay | -2345.3 -5532.6 3.3 | 1 |
| `ky_35_player_fixed_steps_02` | Jason's house: repaired steps, second part | Gambit Bay | -2345.3 -5536.3 5.3 | 3 |
| `ky_35_playerhouse_aftermath` | Jason's house, after the storm | Gambit Bay | -2346.3 -5531.0 3.2 | 11 |
| `ky_35_playerhouse_interior` | Jason's house, inside | Gambit Bay | -2348.2 -5532.3 6.8 | 209 |
| `ky_35_policetape` | Police tape | Gambit Bay | -2348.8 -5561.8 4.1 | 4 |
| `ky_35_punch_bag` | Punch bag | Gambit Bay | -2354.3 -5530.4 1.9 | 1 |
| `ky_35_punch_bag_bracket` | Punch bag bracket | Gambit Bay | -2354.3 -5530.1 3.9 | 1 |
| `ky_35_repair_roof_section_1` | Jason's house: roof, part 1 | Gambit Bay | -2347.9 -5533.7 9.6 | 3 |
| `ky_35_repair_roof_section_2` | Jason's house: roof, part 2 | Gambit Bay | -2348.7 -5533.7 9.8 | 3 |
| `ky_35_repair_roof_section_3` | Jason's house: roof, part 3 | Gambit Bay | -2349.3 -5533.0 10.0 | 3 |
| `ky_35_shirely_car_request` | Shirley's place: asking for a car | Gambit Bay | -2293.3 -5523.8 2.1 | 2 |
| `ky_35_shirely_cigarette_request` | Shirley's place: asking for cigarettes | Gambit Bay | -2299.7 -5537.4 2.0 | 7 |
| `ky_35_shirely_default` | Shirley's place, usual | Gambit Bay | -2299.6 -5537.4 2.2 | 8 |
| `ky_35_shirely_rum_delivered` | Shirley's place: rum delivered | Gambit Bay | -2299.0 -5537.0 2.0 | 6 |
| `ky_35_shirely_rum_request` | Shirley's place: asking for rum | Gambit Bay | -2299.0 -5537.0 2.0 | 6 |
| `ky_35_shirely_tidy` | Shirley's place, tidy | Gambit Bay | -2299.0 -5528.7 2.1 | 5 |
| `ky_39_separated_couple` | Separated couple's house | Key Lento | -2530.2 -5715.0 5.0 | 1 |
| `ky_41_boat_hoist_lowered_slings` | Boat hoist, slings lowered | Key Lento | -2545.9 -5793.1 2.3 | 3 |
| `ky_42_criminalexoticanimals_active` | Exotic animal traffickers, working | Key Lento | -2461.2 -5983.1 3.5 | 76 |
| `ky_42_criminalexoticanimals_cooldown` | Exotic animal traffickers, deserted | Key Lento | -2460.3 -5983.9 3.5 | 28 |
| `ky_42_criminalexoticanimals_pickups` | Exotic animal traffickers, items to take | Key Lento | -2455.8 -5976.0 4.4 | 2 |
| `ky_44_donniestrailer_flagdown` | Donnie's trailer, flag down | Key Lento | -2686.5 -6048.5 4.9 | 2 |
| `ky_44_donniestrailer_flagup` | Donnie's trailer, flag up | Key Lento | -2686.5 -6048.6 7.0 | 2 |
| `ky_49_cal_backyard_asleep` | Cal's backyard, Cal asleep | Key Lento | -2955.4 -6682.9 2.1 | 12 |
| `ky_49_cal_backyard_default` | Cal's backyard, usual | Key Lento | -2964.6 -6664.0 2.0 | 16 |
| `ky_49_cal_backyard_hangout` | Cal's backyard, with friends | Key Lento | -2964.6 -6664.0 2.0 | 7 |
| `ky_49_cal_tiki_bbq` | Cal's tiki barbecue | Key Lento | -2952.8 -6681.1 1.8 | 30 |
| `ky_49_cal_tiki_default` | Cal's tiki bar, usual | Key Lento | -2955.0 -6681.8 1.3 | 27 |
| `ky_50_flower_stall_closed` | Flower stall, closed | Key Lento | -2929.9 -6365.7 2.1 | 3 |
| `ky_50_flower_stall_open` | Flower stall, open | Key Lento | -2929.9 -6365.1 3.2 | 16 |
| `tr_abi_18_stealhelis_airbase_dressing` | Air base, crates and cargo | Goose Key | -7011.8 -7102.8 2.9 | 216 |
| `tr_abi_18_stealhelis_initialaftermath` | Air base, just after the helicopter theft | Goose Key | -7160.2 -6921.9 3.0 | 9 |
| `tr_abi_18_stealhelis_ladders` | Air base, ladders | Goose Key | -7055.0 -7000.0 17.6 | 2 |
| `tr_mari_01_ie_watercraft_dog_01` | Camp on a boat, with a dog | Belpoint | -8693.2 -102.2 2.8 | 21 |
| `tr_mari_02_ie_watercraft_dog_01` | Camp on a boat, with a dog | Bobcat Key | -6381.3 -2254.2 1.4 | 16 |
| `tr_mari_03_kingfisher_blockers` | Kingfisher, blocked entrance | Wetman Bay | -4500.0 -4435.3 3.2 | 3 |
| `tr_mari_03_kingfishershacks_active` | Kingfisher shacks, lived in | Wetman Bay | -4483.6 -4445.8 1.5 | 75 |
| `tr_mari_03_kingfishershacks_cooldown` | Kingfisher shacks, deserted | Wetman Bay | -4485.2 -4439.2 2.9 | 10 |
| `tr_psb_02_ie_watercraft_dog_01` | Camp on a boat, with a dog | Peregrine Bay | -1188.1 -4538.7 1.0 | 23 |
| `tr_sby_01_billionaire_pickup_aftermath_initial` | Billionaire's island, just after, police barriers | Shoeless Keys | -2685.9 -4696.1 1.7 | 31 |
| `tr_sby_01_billionaire_pickup_aftermath_intermediate` | Billionaire's island, some time after, cleaning up | Shoeless Keys | -2650.7 -4733.2 1.8 | 29 |
| `tr_sby_01_billionaire_pickup_default` | Billionaire's island, usual state | Shoeless Keys | -2652.5 -4727.8 2.7 | 457 |
| `tr_sby_01_igm_memorial` | Memorial ceremony | Shoeless Keys | -2707.2 -4725.6 2.9 | 38 |
| `tr_wky_01_boat_hangout` | Boats side by side, parasols and coolers | Permit Keys | -5525.0 -5983.6 0.9 | 12 |
| `0x6987a8bd58fafb48` | Piece of scenery | Belpoint | -8695.0 -104.5 2.3 | 3 |
| `0x235b657ffe280a3b` | Crate, water · Barrel, pile · Barrel, Brooks | Bobcat Key | -5778.7 -2599.5 1.6 | 12 |
| `0x902693f5be5079a3` | Piece of scenery | Bobcat Key | -6381.3 -2251.7 0.9 | 3 |
| `0x2be68b97e0d2e563` | Trailer, generator · Pallet box · Truck, pallet | Bobcat Key | -5932.1 -2416.4 1.6 | 14 |
| `0x81d5376bdc20687f` | Parasol, beach · Alligator, inflatable · Sun lounger | Capri | -7201.3 19.0 2.0 | 652 |
| `0xf79d745f7361a3e0` | Concrete barrier | Corsair Key | -668.6 -3288.9 -5.8 | 1 |
| `0x4b7698ddf95c3dfd` | Rubbish, concrete, debris | Corsair Key | -721.2 -3426.1 11.3 | 1 |
| `0xdbc2bb5144f2c415` | Sun lounger, shade · Camera, digital · Plastic table, folding | Cottonmouth Lake | -3940.2 -5444.8 1.4 | 29 |
| `0x5194a42a8735acda` | Bed | Gambit Bay | -2348.0 -5533.2 10.3 | 4 |
| `0x66a1f6cc61898b4f` | Coffee table · Table, box · Crib, box | Gambit Bay | -2361.0 -5544.3 4.5 | 6 |
| `0xf049100ce9949325` | Litter | Gambit Bay | -2000.0 -5465.4 4.5 | 6 |
| `0x68156c2a5142c740` | Nail gun | Gambit Bay | -2352.3 -5521.2 5.0 | 1 |
| `0x6c30f208280ee7af` | Parasol, beach · Sun lounger · Trolley | Gambit Bay | -2299.6 -5537.4 2.2 | 8 |
| `0x0d67a2fa495b1687` | Piece of scenery | Gambit Bay | -2347.9 -5533.4 9.3 | 2 |
| `0x3f3d0b170a9bbc57` | Piece of scenery | Gambit Bay | -2236.2 -5463.4 2.6 | 3 |
| `0x5b7d8c204c71b2f0` | Piece of scenery | Gambit Bay | -2345.4 -5534.4 6.0 | 2 |
| `0x628982cdf69754ad` | Piece of scenery | Gambit Bay | -2343.1 -5538.0 2.0 | 1 |
| `0x91af92116a0dcbe5` | Piece of scenery | Gambit Bay | -2343.5 -5533.4 2.0 | 1 |
| `0xf0ffe460d369d5a9` | Piece of scenery | Gambit Bay | -2344.1 -5531.9 2.0 | 3 |
| `0x3e38e20e78575e52` | Plank, wood | Gambit Bay | -2344.2 -5532.5 2.2 | 7 |
| `0x6eb3f1a964f23721` | Plank, wood | Gambit Bay | -2345.4 -5534.4 4.5 | 3 |
| `0xa6f8ba76ad020385` | Poster | Gambit Bay | -2700.5 -5344.7 5.2 | 25 |
| `0x718abb5e8adb6e88` | Tree log · Swamp lily | Gambit Bay | -2989.5 -5170.5 1.8 | 5 |
| `0x8518040e646ea729` | Work light · Traffic cone | Gambit Bay | -2336.7 -5574.4 2.5 | 15 |
| `0x1dd3bd2d070c4dbd` | Barbecue · Chair, camping · Wicker chair | Key Lento | -2954.7 -6681.6 1.3 | 15 |
| `0x91b321aa643b39a9` | Chair, metal · Cool box · Beer, Steamboat, open bottle | Key Lento | -2540.0 -5828.5 2.3 | 3 |
| `0x1565e26cfe014587` | Cool box | Key Lento | -2680.2 -6047.7 2.2 | 1 |
| `0x3c07d2e764aae096` | Cool box | Key Lento | -2680.2 -6047.7 2.2 | 1 |
| `0xe7025be2e11d31d0` | Ice, bucket · Beer, Lavazas, open bottle | Key Lento | -2741.3 -6418.8 5.1 | 2 |
| `0xdb14413a2f3fe8c7` | Keypad | Key Lento | -2949.0 -6365.4 2.1 | 1 |
| `0x7e87e63e4b42c38b` | Pallet box | Key Lento | -3229.4 -6747.3 2.0 | 2 |
| `0x2698e91163a32c51` | Pallet, soda · Trolley, flatbed · Truck, sack | Key Lento | -2160.0 -5777.7 3.9 | 11 |
| `0x3120e96778d9f609` | Piece of scenery | Key Lento | -2931.9 -6424.7 4.1 | 1 |
| `0xcfaa1cee771dc3c3` | Piece of scenery | Key Lento | -2532.0 -5818.1 2.2 | 3 |
| `0xcffb3c833ecfdc14` | Piece of scenery | Key Lento | -2950.0 -6374.3 3.6 | 2 |
| `0x8b4d181946f432d6` | Wreck, pickup · Scrap, car, exhaust · Rubbish, pile | Key Lento | -3069.5 -6633.2 2.0 | 7 |
| `0xb2bf718e0def7176` | Balloon | Maroon Key | -4440.6 -6796.1 1.7 | 1 |
| `0xdffccbb994bb3fb5` | Bin bag · Litter | Maroon Key | -3375.7 -6806.5 2.1 | 46 |
| `0xb008f294655189be` | Lighting tower trailer · Sign, construction site · Steel sheet | Maroon Key | -3403.5 -6817.8 2.1 | 25 |
| `0x59883fd015576d81` | Parasol, beach · Sun lounger · Cool box | Peregrine Bay | -1406.1 -5088.5 0.2 | 18 |
| `0x3c75167adbad1466` | Piece of scenery | Peregrine Bay | -1185.5 -4539.7 0.9 | 3 |
| `0xfd899483167da5f8` | Sign · Road block · Work light | Shoeless Keys | -2122.3 -5129.7 6.1 | 74 |
| `0xa0f9763d3dde0a61` | Sun lounger · Plastic table · Table, garden | Shoeless Keys | -1837.5 -5375.5 2.1 | 82 |
| `0xb75a27aad3c69305` | Sun lounger · Table, garden · Floatie | Shoeless Keys | -1834.1 -5366.0 2.0 | 10 |
| `0x3b7a7912c59cc6d5` | Hatch, tank | Tola Bay | -6645.0 -1699.7 0.4 | 1 |
| `0xca3c0bcfff83d7db` | Hatch, tank | Tola Bay | -6645.0 -1699.7 0.4 | 1 |
| `0x4dfc5331b5275813` | Backpack · Molotov cocktail · Cardboard box | Wetman Bay | -4459.5 -4436.9 1.8 | 17 |
| `0xbc37d681492934cb` | Mat, gym · Beach towel · Towel, pile | Wetman Bay | -4604.8 -4147.8 0.6 | 23 |
| `0x2223e04d7ff1e1da` | Pamphlet | Wetman Bay | -4809.8 -4242.0 3.2 | 1 |

## Countryside

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `beach_party_lrg_02` | Beach party, large 2 | Wild Hog Point | -7146.8 3152.2 1.4 | 60 |
| `beach_party_med_02` | Beach party, medium 2 | Wild Hog Point | -7144.5 3153.9 1.5 | 40 |
| `beach_party_sml_02` | Beach party, small 2 | Wild Hog Point | -7148.8 3155.9 1.4 | 10 |
| `ec_atv_cottage_grgdoor_closed` | Cottage garage door, closed | Saint Attaway Islands | -3306.1 8344.4 10.9 | 2 |
| `ec_bridge_with_swing_01` | Rope swing under a bridge | MacAlister Gold Mine | -4450.6 7425.0 26.1 | 1 |
| `ec_cargo_container_on_shore_001` | Container washed ashore | Wild Hog Point | -7752.2 3202.0 1.1 | 38 |
| `ec_circlesofhell_drugtrip_02` | Hallucination: circles of hell | Zephyr Islands | -7510.1 6468.2 124.7 | 297 |
| `ec_circlesofhell_drugtrip_gates` | Hallucination: gates of hell | Zephyr Islands | -7506.5 6481.9 125.1 | 2 |
| `ec_container_drug_trip_gang` | Drug container, the gang's things | Lake Tallaloko | -1408.9 7067.0 31.1 | 37 |
| `ec_container_drug_trip_gang_aftermath` | Drug container, the gang's things, afterwards | Lake Tallaloko | -1408.3 7066.4 30.8 | 47 |
| `ec_dead_bungee_jumper` | Bungee jumper, his things on the bridge | Tortoise Lake | -6127.7 391.4 59.5 | 18 |
| `ec_dead_parachute_01` | Parachute caught in a tree | Mount Kalaga National Park | -3353.2 6233.2 360.5 | 3 |
| `ec_doublecross_accident_01` | Road accident | Manifest Canyon | -4783.6 4939.7 65.6 | 1 |
| `ec_hairy_man_footprints01` | Hairy man's footprints | Pelican River | -3726.1 -3160.4 3.0 | 1 |
| `ec_hollowearth_01_before` | Hollow Earth, the ground before | Emerald River | -4726.2 2480.3 16.1 | 3 |
| `ec_hollowearth_02_dig_start` | Hollow Earth, start of the dig | Emerald River | -4726.2 2480.3 16.1 | 3 |
| `ec_hollowearth_04_sinkhole` | Hollow Earth, the hole | Emerald River | -4726.2 2480.3 16.1 | 6 |
| `ec_hollowearth_05_sinkhole_after` | Hollow Earth, the hole, afterwards | Emerald River | -4760.8 2483.5 9.9 | 377 |
| `ec_hunting_signs` | Hunting shop signs | Dawson Dam | -2790.4 7374.1 71.6 | 2 |
| `ec_killer_karen_confrontation` | Killer Karen, the confrontation | Leith River | -64.2 3593.6 3.2 | 9 |
| `ec_killer_karen_confrontation_end` | Killer Karen, the confrontation, police scene | Leith River | -73.8 3597.6 3.8 | 5 |
| `ec_killer_karen_construction` | Killer Karen, the building site | Leith River | -114.9 3462.2 3.1 | 22 |
| `ec_killer_karen_construction_both` | Killer Karen, the building site, common part | Leith River | -114.9 3460.5 4.4 | 3 |
| `ec_killer_karen_construction_end` | Killer Karen, the building site, police scene | Leith River | -114.9 3459.9 3.4 | 34 |
| `ec_killer_karen_garden` | Killer Karen, the garden | Leith River | 103.3 3571.8 4.2 | 5 |
| `ec_killer_karen_garden_end` | Killer Karen, the garden, police scene | Leith River | 103.3 3571.8 3.8 | 6 |
| `ec_killer_karen_intro` | Killer Karen, at her house | Atlantic Island | 151.7 3383.1 2.9 | 10 |
| `ec_killer_karen_intro_end` | Killer Karen, at her house, police scene | Atlantic Island | 152.7 3389.4 3.7 | 4 |
| `ec_killer_karen_wash` | Killer Karen, the wash | Leith River | 8.4 3411.7 2.7 | 21 |
| `ec_killer_karen_wash_end` | Killer Karen, the wash, police scene | Leith River | 7.9 3408.6 3.8 | 6 |
| `ec_mudslide_car_closed` | Car in the mud, boot closed | Bonanza | -3902.7 8386.6 17.9 | 1 |
| `ec_mudslide_car_open` | Car in the mud, boot open | Bonanza | -3902.7 8386.6 17.9 | 1 |
| `ec_sinkhole_004` | Sinkhole, fourth part | Leonida State Prison | -5555.0 839.0 44.8 | 1 |
| `ec_sinkhole_after` | Road collapsed into a hole | Leonida State Prison | -5555.7 898.0 50.2 | 10 |
| `ec_sinkhole_before` | Road before it collapses | Leonida State Prison | -5550.0 839.0 44.9 | 2 |
| `ec_sinkhole_start` | Road starting to collapse | Leonida State Prison | -5555.0 839.0 44.8 | 1 |
| `ec_sofa_swing_02` | Sofa turned into a swing 2 | Frogswater | -5068.8 3885.8 3.8 | 1 |
| `ec_sofa_swing_02_aftermath` | Sofa turned into a swing 2, broken | Frogswater | -5069.3 3885.9 1.6 | 1 |
| `ec_sofa_swing_03` | Sofa turned into a swing 3 | Dawson Dam | -2769.5 6872.3 137.5 | 1 |
| `ec_sofa_swing_03_aftermath` | Sofa turned into a swing 3, broken | Dawson Dam | -2771.4 6871.9 134.8 | 1 |
| `ec_swamp_meditation_dressing` | Meditation in the swamp, candle and incense | Cottonmouth Lake | -3494.9 -5071.6 0.9 | 10 |
| `fh_dawson_res_water_high` | Dawson reservoir, high water | Kalaga Reservoir | -2912.0 6751.6 112.0 | 53 |
| `fh_dawson_res_water_high_veg` | Dawson reservoir, high water, plants |  |  | 0 |
| `fh_dawson_res_water_low` | Dawson reservoir, low water | Kalaga Reservoir | -2886.8 6752.0 102.0 | 33 |
| `fh_dawson_res_water_low_veg` | Dawson reservoir, low water, plants |  |  | 0 |
| `fh_dawson_res_water_mid` | Dawson reservoir, medium water | Kalaga Reservoir | -2898.0 6752.0 107.0 | 36 |
| `fh_dawson_res_water_mid_veg` | Dawson reservoir, medium water, plants |  |  | 0 |
| `fh_lfm_05_ie_watercraft_dog` | Camp on a boat, with a dog | San Malo Bay | -6628.5 6794.0 1.3 | 19 |
| `fh_lkv_06_ie_murder_island` | Murder island, screens and ammunition | Hyde Island | -2543.6 9080.5 7.1 | 104 |
| `fh_shl_01_burnt_ruins` | Burnt ruins | Grayson | -5347.1 6694.4 65.8 | 9 |
| `fh_shl_01_haunted_freeway` | Haunted freeway | Grayson | -5786.9 6219.3 38.6 | 2 |
| `fh_shl_01_house4_burning` | House on fire | Grayson | -5561.7 6897.2 7.9 | 85 |
| `fh_shl_01_house4_burnt` | House, burnt | Grayson | -5559.5 6895.0 10.4 | 10 |
| `fh_shl_01_house4_intact` | House, intact | Grayson | -5561.4 6898.1 7.9 | 81 |
| `fh_shl_01_house4_repairing` | House being repaired | Grayson | -5554.5 6894.6 7.9 | 46 |
| `fh_shl_01_roadside_fire_burned` | Roadside, burnt grass | Grayson | -5591.2 6603.0 44.4 | 1 |
| `fh_shl_01_roadside_fire_burning` | Roadside fire | Grayson | -5590.5 6598.4 47.0 | 3 |
| `fh_shl_01_ruins_01` | Ruins | Grayson | -5348.5 6693.0 63.5 | 70 |
| `fh_shl_01_ruins_01_burning` | Ruins on fire | Grayson | -5346.2 6688.8 65.9 | 4 |
| `fh_shl_01_ruins_01_burnt` | Burnt ruins | Grayson | -5348.2 6688.8 65.8 | 8 |
| `fh_shl_02_firewatch_tower_decal` | Marks on the watchtower | Mount Kalaga National Park | -4253.1 6546.4 279.8 | 1 |
| `fh_shl_03_jungle_airstrip` | Jungle airstrip, first piece | Mount Kalaga National Park | -3535.9 5872.5 198.7 | 1 |
| `fh_shl_05_haunted_freeway` | Haunted freeway | MacAlister Gold Mine | -4683.8 7173.0 54.2 | 2 |
| `fh_shl_05_haunted_freeway_01` | Haunted freeway, second spot | MacAlister Gold Mine | -3924.5 7447.9 63.9 | 1 |
| `fh_shl_05_motel_ground_exploded` | Motel ground, after the explosion | MacAlister Gold Mine | -4207.5 7343.7 48.5 | 3 |
| `fh_shl_05_motel_ground_not_exploded` | Motel ground, intact | MacAlister Gold Mine | -4207.5 7343.7 48.3 | 3 |
| `fh_shl_06_haunted_freeway` | Haunted freeway | Dawson Dam | -2767.7 7547.0 68.1 | 1 |
| `fh_shl_06_traincarriages_racemode` | Train carriages, for the race | Moreau | -3455.2 7727.9 71.0 | 51 |
| `hunter_store_closed` | Hunting shop, closed | Dawson Dam | -2789.1 7372.7 71.2 | 3 |
| `hunter_store_open` | Hunting shop, open | Dawson Dam | -2789.1 7372.7 71.2 | 3 |
| `ie_haunted_freeway` | Haunted freeway | Emerald Springs | -4471.1 2782.4 22.0 | 1 |
| `ie_panther_chase_workout_01` | Panther chase, exercise spot 1 | Frogswater | -5205.2 3872.8 8.1 | 2 |
| `ie_panther_chase_workout_02` | Panther chase, exercise spot 2 | Moreau River | -2276.8 7966.8 3.4 | 2 |
| `ie_panther_chase_workout_03` | Panther chase, exercise spot 3 | Mount Kalaga National Park | -4704.2 6282.4 262.7 | 3 |
| `ie_panther_chase_workout_04` | Panther chase, exercise spot 4 | Grayson | -4962.8 7111.2 4.5 | 3 |
| `ie_panther_chase_workout_05` | Panther chase, exercise spot 5 | Saint Attaway Islands | -3369.4 8322.9 9.5 | 2 |
| `ie_panther_chase_workout_07` | Panther chase, exercise spot 7 | Kalaga Reservoir | -2457.9 6187.2 149.5 | 2 |
| `ie_panther_chase_workout_08` | Panther chase, exercise spot 8 | Kalaga Reservoir | -2261.5 6165.3 107.4 | 2 |
| `ie_panther_chase_workout_09` | Panther chase, exercise spot 9 | Manifest Canyon | -4885.2 5268.5 120.4 | 2 |
| `ie_panther_chase_workout_10` | Panther chase, exercise spot 10 | Tallaloko | -2373.4 7400.7 65.9 | 2 |
| `lo_afm_02_mmfarm_doorbashed` | Farm, barn door smashed | Frogswater | -3963.8 4030.2 47.1 | 3 |
| `lo_afm_02_mmfarm_doorclosed` | Farm, barn door closed | Frogswater | -3963.5 4028.9 47.1 | 3 |
| `lo_afm_02_mmfarm_dooronfloor` | Farm, barn door on the ground | Frogswater | -3966.5 4032.0 45.0 | 3 |
| `lo_afm_02_mmfarm_dooropen` | Farm, barn door open | Frogswater | -3961.8 4032.7 47.1 | 3 |
| `lo_afm_02_mmfarm_policetape` | Farm, police tape | Frogswater | -3962.5 4026.9 46.3 | 8 |
| `lo_afm_05_hut_entrance_01_closed` | Hut entrance, closed | Frogswater | -4786.3 4415.9 16.2 | 2 |
| `lo_afm_05_hut_entrance_01_open` | Hut entrance, open | Frogswater | -4786.8 4416.6 14.5 | 2 |
| `lo_afm_05_mushroomgrow_active` | Mushroom farm, working | Frogswater | -4737.0 4153.9 42.3 | 66 |
| `lo_afm_05_mushroomgrow_cooldown` | Mushroom farm, deserted | Frogswater | -4736.5 4149.1 41.9 | 69 |
| `lo_dhl_01_emergency_landing` | Emergency landing, belongings on the ground | Manifest Canyon | -5454.4 5586.9 123.4 | 24 |
| `lo_dhl_01_emergency_landing_after` | Emergency landing, ground after | Manifest Canyon | -5455.8 5582.8 123.7 | 3 |
| `lo_dhl_01_emergency_landing_before` | Emergency landing, ground before | Manifest Canyon | -5455.8 5582.8 123.7 | 3 |
| `lo_dhl_02_jungle_airstrip` | Jungle airstrip, wrecks and fuel | Mount Kalaga National Park | -4120.8 5563.2 108.1 | 20 |
| `lo_dhl_03_jungle_airstrip` | Jungle airstrip, last piece | Lake Leonida | -2807.3 5550.3 135.5 | 3 |
| `lo_dhl_03_jungle_airstrip_occl` | Jungle airstrip, what hides the rest |  |  | 0 |
| `lo_fts_06_gangways_mission` | Gangways | Draper Bay | -7444.6 4582.3 3.1 | 3 |
| `lo_fts_helitank_closed` | Helicopter tank covers, closed | Draper Island | -8021.4 4858.4 9.2 | 6 |
| `lo_fts_helitank_open` | Helicopter tank covers, open | Draper Island | -8018.5 4857.9 6.7 | 10 |
| `lo_int1_01_boarded_windows` | Boarded-up windows | Frogswater | -5346.6 3477.9 66.6 | 15 |
| `lo_int1_01_const_closed` | Roadworks, road closed | Port Gellhorn | -6051.5 3930.4 29.2 | 46 |
| `lo_int1_01_const_open` | Roadworks, road open | Frogswater | -5436.8 3659.4 66.3 | 29 |
| `lo_int1_01_intact_windows` | Windows, intact | Frogswater | -5347.0 3472.4 70.4 | 12 |
| `lo_int1_02_barn_doors_intact` | Barn doors, intact | Frogswater | -5065.7 3663.4 35.9 | 6 |
| `lo_int1_02_barn_prop_aftermath` | Barn, afterwards, broken doors | Frogswater | -5051.4 3645.3 36.0 | 26 |
| `lo_int1_02_barn_prop_barrier` | Barn, things blocking the way | Frogswater | -5052.3 3647.2 35.9 | 11 |
| `lo_int1_02_clean_poolwater` | Pool, clean water | Frogswater | -5021.1 3137.5 46.7 | 2 |
| `lo_int1_02_cleanpool` | Swimming pool, clean | Frogswater | -5021.9 3132.9 47.3 | 58 |
| `lo_int1_02_manure_backyardarea` | Manure behind the house | Frogswater | -5028.8 3126.3 49.5 | 3 |
| `lo_int1_02_manure_cleanup` | Garden after the manure was cleaned up | Frogswater | -5005.4 3136.2 47.4 | 19 |
| `lo_int1_02_manure_frontofhouse` | Manure in front of the house | Frogswater | -5011.6 3117.7 49.8 | 3 |
| `lo_int1_02_manure_garagearea` | Manure by the garage | Frogswater | -5003.8 3134.3 49.6 | 3 |
| `lo_int1_02_manure_leftsideofhouse` | Manure on the left of the house | Frogswater | -5026.7 3114.8 49.7 | 3 |
| `lo_int1_02_manure_poolarea` | Manure around the pool | Frogswater | -5019.7 3138.7 50.0 | 5 |
| `lo_int1_02_manure_poolwater` | Pool, water full of manure | Frogswater | -5021.1 3137.5 46.7 | 2 |
| `lo_int_01_motelshootout_default` | Motel, before the shootout | Frogswater | -5363.1 3484.2 66.4 | 13 |
| `lo_lkl_04_fcbikerbar_active` | Biker bar, in business | Ambrosia | -2031.4 3915.4 25.3 | 158 |
| `lo_lkl_04_fcbikerbar_cooldown` | Biker bar, trashed | Ambrosia | -2031.7 3914.5 24.6 | 116 |
| `lo_lr4_01_barrel_tables_default` | Tables made of barrels | Frogswater | -3780.9 4909.4 18.4 | 18 |
| `lo_mwb_01_ie_watercraft_dog` | Camp on a boat, with a dog | Sandbars | -9284.2 3685.0 1.5 | 21 |
| `lo_pen_01_submerged_car_window_01_dirty` | Sunken car, dirty window | Port Gellhorn | -6948.7 3513.6 -0.2 | 1 |
| `lo_rtrk_02_pit` | Raceway pits | Gellhorn Raceway | -6729.9 2250.3 17.6 | 55 |
| `lo_rtrk_04_camping` | Camping at the raceway | Gellhorn | -6217.1 1683.9 50.5 | 133 |
| `lo_rtrk_track_full_loop` | Gellhorn circuit, barriers of the full loop | Gellhorn Raceway | -7008.9 2114.2 17.4 | 309 |
| `lo_shc_01_stallopen` | Market stall, open | Port Gellhorn | -5719.3 4242.7 23.7 | 3 |
| `lo_slv_01_dodo_pavilion` | Dodo pavilion | Emerald Springs | -4262.9 2685.7 10.2 | 221 |
| `lo_slv_02_ka_crashedplane` | Crashed plane, drugs on the ground | Emerald River | -4436.2 2154.2 5.7 | 4 |
| `lo_slv_02_ka_crashedplane_back` | Rear of a crashed plane | Emerald River | -4435.8 2154.3 6.2 | 8 |
| `lo_spl_05_bbd_02_defaced` | Defaced billboard | Belville | -1254.6 3252.2 30.9 | 2 |
| `lo_spl_05_bbd_02_default` | Billboard, usual | Belville | -1254.6 3252.2 30.9 | 2 |
| `lo_spl_05_fmm_rampage_imap` | Warehouse where everything breaks | Belville | -1201.7 3728.2 34.7 | 157 |
| `lo_spl_05_methfacility_active` | Meth lab warehouse, working | Belville | -1198.8 3729.7 35.0 | 166 |
| `lo_spl_05_methfacility_cooldown` | Meth lab warehouse, deserted | Belville | -1205.3 3723.6 34.8 | 25 |
| `lo_spl_05_methfacility_cooldown_blockers` | Meth lab warehouse, deserted, boarded entrances | Belville | -1189.9 3744.8 43.8 | 4 |
| `lo_spl_07_forsale_garage_on` | Garage for sale, sign | Belville | -1705.4 2634.3 14.9 | 1 |
| `ma_cfm_03_rogue_deputy` | Deputy's camp, food and drinks | Tortoise Lake | -6633.0 786.8 2.5 | 25 |
| `ma_cfm_03_rogue_deputy_aftermath` | Deputy's camp, police scene | Tortoise Lake | -6640.4 788.9 1.8 | 37 |
| `ma_cfm_04_irrigation_systems` | Irrigation of the fields | Nehrling River | -5688.4 409.7 10.3 | 21 |
| `ma_cnw_06_papaaudacitystunt8` | AudaCity Stunts, giant ramp and two barges on the lake | Three Toe Lake | -3804.5 -357.7 6.5 | 63 |
| `ma_mar_02_kf_crashedplane` | Crashed plane on fire, luggage | Boone Speedway | -3019.6 -3872.1 1.1 | 27 |
| `ma_mar_02_kf_crashedplane_pickups` | Crashed plane, drugs to take | Boone Speedway | -3021.0 -3869.1 1.0 | 4 |
| `ma_mar_02_kfseedymotel_active` | Seedy motel, in business | Pelican Valley | -3030.7 -4118.0 2.0 | 35 |
| `ma_mar_02_kfseedymotel_cooldown` | Seedy motel, deserted | Pelican Valley | -3022.5 -4118.1 1.8 | 13 |
| `ma_mar_03_breedingcamp` | Animal breeders' camp, working | Cottonmouth Lake | -3491.0 -4495.9 1.9 | 132 |
| `ma_mar_03_breedingcamp_aftermath` | Animal breeders' camp, deserted | Cottonmouth Lake | -3488.1 -4479.4 1.7 | 57 |
| `ma_mar_03_breedingcamp_pickups` | Animal breeders' camp, items to take | Cottonmouth Lake | -3472.0 -4483.4 2.1 | 58 |
| `ma_mar_03_ie_watercraft_dog_01` | Camp on a boat, with a dog | Cottonmouth Lake | -3792.8 -5236.5 1.2 | 17 |
| `ma_mar_03_mr_mangrove_footprint` | Footprint in the mangrove | Gullet Marsh | -4100.0 -3793.9 1.3 | 1 |
| `ma_mar_03_mr_mangrove_grd_col_mission` | Mangrove ground, during the mission | Gullet Marsh | -4118.4 -3809.2 0.4 | 1 |
| `ma_mar_03_mr_mangrove_grd_col_normal` | Mangrove ground, usual | Gullet Marsh | -4118.4 -3809.2 0.4 | 1 |
| `ma_mar_03_weapons_table_1` | Table with weapons and drugs | Cottonmouth Lake | -3499.0 -4483.4 2.2 | 9 |
| `ma_mar_04_ec_fracking_ladder2_blocked` | Fracking site, blocked ladder | Watson Bay | -4456.4 -3744.8 36.0 | 3 |
| `ma_mar_04_ex_cone_msg_01` | Message written with traffic cones 1 | Grassrivers | -4078.8 -2475.4 24.5 | 4 |
| `ma_mar_04_ex_cone_msg_02` | Message written with traffic cones 2 | Grassrivers | -4078.8 -2475.7 24.5 | 4 |
| `ma_mar_04_ex_cone_msg_03` | Message written with traffic cones 3 | Grassrivers | -4078.8 -2475.7 24.6 | 4 |
| `ma_mar_04_ex_cone_msg_04` | Message written with traffic cones 4 | Grassrivers | -4078.8 -2475.7 24.6 | 4 |
| `ma_mar_04_ex_cone_msg_05` | Message written with traffic cones 5 | Grassrivers | -4078.8 -2475.7 24.5 | 4 |
| `ma_mar_04_ex_cone_msg_06` | Message written with traffic cones 6 | Grassrivers | -4078.8 -2475.7 24.6 | 4 |
| `ma_mar_04_fracking_destroyed_01` | Gas drilling site, destroyed, part 1 | Watson Bay | -4461.7 -3745.5 8.6 | 64 |
| `ma_mar_04_fracking_destroyed_02` | Gas drilling site, destroyed, part 2 | Watson Bay | -4472.6 -3763.9 2.3 | 133 |
| `ma_mar_04_fracking_destroyed_03` | Gas drilling site, destroyed, part 3 | Watson Bay | -4471.3 -3762.4 2.5 | 168 |
| `ma_mar_04_fracking_intact` | Gas drilling site, intact | Watson Bay | -4462.2 -3746.2 6.1 | 75 |
| `ma_mar_04_fracking_intact_tow` | Fracking site, intact, tower | Watson Bay | -4457.9 -3745.4 36.4 | 26 |
| `ma_ssf_02_fruit_market_dodo` | Fruit market | Buckskin Swamp | -3464.1 732.2 3.8 | 140 |
| `nb_16_kiosk_day` | Beach kiosk, day | Washington Beach | 2179.7 1566.9 5.5 | 13 |
| `nb_lel_01_basejump_reward` | Reward for the base jump | Waning Sands | -807.8 4410.6 19.1 | 3 |
| `nb_lel_01_hangar_default` | Hangar, as usual | Waning Sands | -764.1 4376.2 19.7 | 79 |
| `nb_lel_01_robbery_safe_01` | Safe to rob | Waning Sands | -762.9 4373.3 19.1 | 1 |
| `nb_rnf_01_surv_electricfence_off` | Electric fence, off | Lake Leonida | -2596.9 5534.1 40.8 | 1 |
| `nb_rnf_01_surv_electricfence_on` | Electric fence, on | Lake Leonida | -2597.1 5534.8 40.8 | 1 |
| `nb_rnf_01_surv_fixed_fenceelectric_off` | Electric fence, off | Lake Leonida | -2596.9 5534.1 40.4 | 1 |
| `nb_rnf_01_surv_fixed_fenceelectric_on` | Electric fence, on | Lake Leonida | -2597.1 5534.8 40.4 | 1 |
| `nb_tpk_01_haunted_freeway` | Haunted freeway | Tallaloko | -2047.6 7523.0 55.0 | 2 |
| `nb_tpk_02_ie_watercraft_dog_01` | Camp on a boat, with a dog | Frampton Islands | -1017.9 8309.5 1.1 | 15 |
| `nb_wei_01_ie_watercraft_01` | Camp on a boat | Richard Barebone State Park | 234.4 5415.6 1.5 | 15 |
| `owe_kingfisher_cover` | Kingfisher shacks, crates to hide behind | Cottonmouth Lake | -3455.4 -4418.9 1.5 | 21 |
| `owe_mrmangrove_kirk01` | Mr Mangrove, what is left of Kirk | Gullet Marsh | -3737.8 -3655.3 1.6 | 4 |
| `owe_mrmangrove_pit3` | Mr Mangrove's pit 3 | Gullet Marsh | -3840.6 -3593.2 0.6 | 7 |
| `owe_mrmangrove_pit6` | Mr Mangrove's pit 6 | Gullet Marsh | -3800.7 -3562.7 1.0 | 9 |
| `owe_targetpractice_round_01` | Target practice, round 1 | MacAlister Gold Mine | -3819.1 7448.7 39.8 | 73 |
| `owe_targetpractice_round_02` | Target practice, round 2 | MacAlister Gold Mine | -3820.0 7448.4 39.0 | 11 |
| `sb_02_kiosks_day` | Beach kiosk, day | Little Hardin Island | 2202.2 6399.9 38.0 | 2 |
| `target_practice_loc_01a` | Shooting range in the wild, targets | Port Gellhorn | -6093.7 3806.8 38.1 | 49 |
| `target_practice_loc_01b` | Shooting range in the wild, pumpkins and melons | Port Gellhorn | -6127.6 3823.3 34.4 | 9 |
| `telenovela_beach` | Telenovela set, the beach | Sandbars | -9459.7 2407.8 1.4 | 48 |
| `telenovela_release` | Telenovela set, roadside billboard | Leonida State Prison | -4946.0 1741.8 25.0 | 1 |
| `telenovela_stage` | Telenovela set, concert stage | Mount Kalaga National Park | -4357.8 5542.2 123.1 | 332 |
| `telenovela_swamp_skull` | Telenovela set, giant skull in the swamp | Buckskin Swamp | -3775.8 1459.1 1.7 | 1 |
| `treasure_pontoon_tilted` | Treasure ship Gabriella, the pontoon, tilted | Leonida Bay | -6498.6 -4432.5 0.9 | 65 |
| `treasure_ship_sunk` | Treasure ship Gabriella, sunk | Leonida Bay | -6470.4 -4342.2 -20.4 | 943 |
| `ufo_seeker_moreau` | UFO hunter's camp in Moreau | Moreau | -3650.7 8233.7 70.9 | 14 |
| `ufo_seeker_moreau_aftermath` | UFO hunter's camp in Moreau, the crater | Moreau | -3651.4 8233.2 69.7 | 3 |
| `ufo_seeker_riverside` | UFO hunter's camp by the river | Manifest Canyon | -5406.5 4598.8 2.2 | 17 |
| `ufo_seeker_riverside_aftermath` | UFO hunter's camp by the river, the crater | Manifest Canyon | -5404.4 4598.9 2.4 | 6 |
| `0x070464c173a9da1f` | Brands' paddock, racing tents | Ambrosia | -2908.7 4856.0 23.2 | 219 |
| `0xec928eae2f3ebf61` | Gazebo · Feather flag, Top Fun · Plastic table | Ambrosia | -2673.5 3241.2 12.3 | 48 |
| `0xd82dc9e500f70a82` | Lockbox · Pile of cash, commercial | Ambrosia | -2027.8 3913.9 25.3 | 2 |
| `0x44115934fd000f5d` | Molotov cocktail · Bag, commercial, first aid kit · Ammo box, shotgun | Ambrosia | -2029.9 3915.3 25.5 | 9 |
| `0x03c754abc6293ff8` | Oil, Grease Nation · Car, commercial, battery | Ambrosia | -2031.4 3933.4 25.3 | 2 |
| `0x1da4db24b0ed8a1b` | Racing tent · Camping, tent · Gazebo | Ambrosia | -3531.6 4795.4 24.9 | 344 |
| `0x05d6e5e5091d3fef` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1972.9 3420.7 20.5 | 244 |
| `0x6f55f98b76fd4680` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1977.7 3207.0 20.5 | 140 |
| `0x8af17877596aedc2` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -2019.3 3220.4 20.0 | 109 |
| `0xc94e9cd56182d9bb` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1952.7 3395.4 20.7 | 153 |
| `0xff1d74f7b0cc8af4` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -2019.8 3191.4 20.3 | 85 |
| `0xbf4f35c0326eb830` | Effect piece, sugar, smoke | Belville | -1943.2 3433.3 21.0 | 5 |
| `0x4f2f866cfe114855` | Handbag, commercial · Make-up, powder · Make-up, foundation | Belville | -1370.1 4043.5 45.6 | 9 |
| `0xbbf133b81d901a56` | Pane, glass | Belville | -1189.8 3749.3 43.9 | 3 |
| `0x1b9181dcdd8a55c5` | Piece of scenery | Belville | -1189.8 3748.0 44.4 | 2 |
| `0xffa83bab605d7562` | Piece of scenery | Belville | -1189.8 3748.0 44.3 | 1 |
| `0x402ea4b732401f46` | Sign, for sale, Vice City | Belville | -1704.4 2631.8 12.8 | 1 |
| `0x0b4f009c5c9ed567` | Stall, fruit | Belville | -1035.1 3656.0 38.6 | 4 |
| `0xf275c4239eedc797` | Dumpster · Concrete barrier · Traffic drum | Big Pine | -4719.9 -993.7 15.1 | 118 |
| `0xb777afccce2bedff` | Dumpster · Pallet, bag · Portable toilet | Big Pine | -5317.2 -1162.5 37.9 | 66 |
| `0x75375539a1898ce9` | Dumpster · Portable toilet · Barrel, metal | Big Pine | -5307.8 -1210.5 38.1 | 15 |
| `0xb59c08a71b5e3ac9` | Pallet, pile · Barrel, pile · Gas tank | Big Pine | -5472.7 -1093.3 40.3 | 7 |
| `0x5aaa21ccd87fe139` | Piece of scenery | Big Pine | -5290.9 -1166.8 41.4 | 5 |
| `0xd955ccf262ecd0cc` | Piece of scenery | Big Pine | -5108.5 -1847.0 4.2 | 2 |
| `0x6bc4ef93811e28c3` | Trolley, flatbed · Cage, animal | Bluegrass | -2409.7 -1679.2 3.2 | 4 |
| `0xd6bc5c98dd395744` | Wooden crate · Pallet, farm | Bluegrass | -2575.9 -2166.7 3.2 | 3 |
| `0xc6114d188214df58` | Chair, camping · Backpack · Cool box | Boone Speedway | -3284.2 -3611.1 0.4 | 14 |
| `0xb6f3a6ebc5a59328` | Litter, event · Luggage · Rag, tattoo | Boone Speedway | -3020.0 -3870.3 1.0 | 14 |
| `0x7120abeb09c0665c` | Rubbish, washing machine · Rubbish, oven · Rubbish, debris | Boone Speedway | -3012.3 -4113.4 2.4 | 4 |
| `0xadee36d62136cc45` | Swamp lily | Boone Speedway | -3447.8 -3440.8 1.5 | 4 |
| `0xb5b2d7873c444218` | Swamp lily | Boone Speedway | -2955.8 -3783.5 1.2 | 4 |
| `0x91eeb9283714d07c` | Planks, wood · Bin bag | Borrachero Sound | -7698.7 1976.4 1.8 | 2 |
| `0xf0feaf23ffd787b2` | Bag, construction site · Metal barrier · Pallet | Breakwater Quarry | -3720.0 -982.1 27.1 | 54 |
| `0x77b4b74db2868498` | Barrel, pile · Trestle · Barrel, crushed | Breakwater Quarry | -4234.9 -833.3 4.9 | 10 |
| `0x6a45fdf0256dfc59` | Ladder | Breakwater Quarry | -3737.0 -982.8 2.9 | 1 |
| `0x164ce7ce4ff9c80f` | Piece of scenery | Breakwater Quarry | -3736.7 -982.4 8.8 | 1 |
| `0x688282e5051b963d` | Piece of scenery | Breakwater Quarry | -3736.7 -982.4 8.7 | 1 |
| `0xb4a3a607777d07a4` | Street light | Breakwater Quarry | -3719.9 -932.5 17.5 | 32 |
| `0xf7cfe86b8dd91c55` | Barrel, metal · Luggage · Pumpkin, hanging | Buckskin Swamp | -3798.7 984.7 3.3 | 25 |
| `0x677ae3d4ba1b6fce` | Container · Wreck, pickup · Boat, row | Buckskin Swamp | -3817.8 958.6 3.0 | 88 |
| `0x67e8e103371cb019` | Gazebo · Feather flag, Top Fun · Plastic table | Buckskin Swamp | -4236.1 915.7 5.4 | 53 |
| `0x9d5b77c7c092f6ed` | Planks, wood · Pallet · Traffic cone | Buckskin Swamp | -3988.0 457.6 2.7 | 4 |
| `0xfe7a2839046b1d20` | Boat · Hatch, boat · Hanging rope | Corsair Key | -128.7 -3482.9 -13.2 | 13 |
| `0x139e86d06cdaa5e7` | Piece of scenery | Corsair Key | -133.8 -3471.6 -14.0 | 3 |
| `0x4a427c5b2e2fd5e2` | Boat, row · Camping, tent · Homeless camp, tent | Cottonmouth Lake | -3841.2 -4643.3 1.2 | 67 |
| `0x02a3efb0a0351774` | Pallet, pile · Jerrycan · Container, plain | Cottonmouth Lake | -3501.9 -4494.3 1.4 | 4 |
| `0x8139842216f50309` | Piece of scenery | Cottonmouth Lake | -3500.4 -4453.5 3.0 | 3 |
| `0xfb4297bf84559622` | Piece of scenery | Cottonmouth Lake | -3793.8 -5237.8 0.6 | 3 |
| `0x45071057186b3983` | Planks, wood | Cottonmouth Lake | -3294.5 -5231.3 1.0 | 1 |
| `0x732035b91b45e842` | Tree log · Swamp lily | Cottonmouth Lake | -3255.7 -4696.3 0.8 | 7 |
| `0x9c8b8468b9e3e79f` | Effect piece, river | Dawson Dam | -2676.8 7304.9 54.7 | 301 |
| `0xb1c18cd15959e198` | Effect piece, river | Dawson Dam | -2671.1 7310.0 53.3 | 288 |
| `0x3e45eaf9cf814268` | Group of rocks | Dawson Dam | -3015.3 6971.6 134.6 | 1 |
| `0x2cc8d890ca0bbe34` | Log, book | Dawson Dam | -3053.9 7100.7 180.3 | 1 |
| `0x1f1b97d5ba1f29ef` | Missing tourist, crate, lid · Light | Dawson Dam | -3003.8 6904.3 71.3 | 4 |
| `0x16f4383f6fc56f5e` | Piece of scenery | Dawson Dam | -2753.1 7377.7 67.1 | 3 |
| `0x318c421faf5b476a` | Piece of scenery | Dawson Dam | -2753.1 7377.8 67.1 | 3 |
| `0x458f3d479f6f2ad9` | Piece of scenery | Dawson Dam | -2836.7 6868.7 90.4 | 3 |
| `0x9caae0b1ef82116b` | Piece of scenery | Dawson Dam | -2836.7 6868.7 91.3 | 3 |
| `0xcce9f623eb24efd0` | Piece of scenery | Dawson Dam | -2619.0 6815.7 158.9 | 1 |
| `0xa7e6f8ff1e62c15c` | Equipment, box · Bag, parachute · Cone, beach | Downtown | -580.5 -337.0 177.0 | 99 |
| `0xf2246a30128f2ad8` | Dumpster, scrap | Draper Bay | -7838.1 4125.4 3.6 | 1 |
| `0x1782768dfa4fe137` | Container | Draper Island | -7857.9 4714.7 5.2 | 1 |
| `0xdd564d146eda410b` | Crate, water · Wooden crate · Plank, wood | Draper Island | -8479.3 4832.1 4.2 | 4 |
| `0x89aee9cb306daee0` | Gazebo · Feather flag, Top Fun · Plastic table | Draper Island | -7420.5 5067.5 4.6 | 53 |
| `0x63363740d95ff983` | Boat, row · Picnic table · Crate, water | Emerald River | -4295.5 1936.9 9.5 | 333 |
| `0xabc17a01d074fae6` | Door · Fridge, half · Broom | Emerald River | -4747.8 2469.6 17.1 | 39 |
| `0x3d0f28e96b272cd8` | Gazebo · Sign, Hollow Earth · Pallet, pile | Emerald River | -4760.4 2486.0 18.1 | 308 |
| `0x65d765a5fd9cbcca` | Hollow globe · Gazebo · Plastic table | Emerald River | -4760.8 2483.4 9.9 | 381 |
| `0xdc9056019c7c38a3` | Potted plant, areca palm, medium · Boat, row · Picnic table | Emerald River | -4306.2 1927.5 9.6 | 634 |
| `0xb7d5a49669ebfd7d` | Sign, Hollow Earth · Pallet, pile · Pallet box | Emerald River | -4760.5 2486.0 18.1 | 299 |
| `0x56e39e7bd90e50ac` | Handbag, commercial · Make-up, powder · Make-up, foundation | Emerald Springs | -4504.3 2601.4 10.9 | 7 |
| `0x18baeb436bc16447` | Nursery pot bag, large, group · Nursery pot bag, large · Door, houseboat | Emerald Springs | -4259.6 2701.9 10.9 | 90 |
| `0xa33a7b0b73cd820f` | Beer, Barracho, open can | Frampton Islands | -1889.3 7995.3 2.8 | 3 |
| `0x6092c7fe1872bdfc` | Parasol, beach · Plastic table · Chair, metal | Frampton Islands | -1890.5 7930.2 2.4 | 29 |
| `0x8bba3a32173dc4c1` | Rubbish, scrap · Barrel, plastic · Pallet | Frampton Islands | -1663.5 8439.7 30.4 | 6 |
| `0x022730ed02ba3552` | Bale, racing · Track marker, post | Frogswater | -4217.7 4424.7 45.4 | 157 |
| `0x35b4d17e526468f3` | Bale, racing · Track marker, post | Frogswater | -4135.5 4459.7 44.7 | 209 |
| `0x4c9266714a16cc45` | Bale, racing · Track marker, post | Frogswater | -4161.6 4463.9 43.8 | 280 |
| `0x74ee43e415e45704` | Bale, racing · Track marker, post | Frogswater | -4102.1 4466.5 44.5 | 202 |
| `0xc42a58b920ab49fc` | Bale, racing · Track marker, post | Frogswater | -4162.9 4457.0 44.7 | 189 |
| `0x3055be9a8ef40dbd` | Beer, Patriot, pack | Frogswater | -3850.7 4969.0 18.8 | 130 |
| `0x9c32725639e99921` | Body armour · Bag, commercial, first aid kit · Ammo box, assault rifle | Frogswater | -4736.9 4154.2 42.8 | 5 |
| `0xca5549ca0258eccd` | Cleaning, trolley · Laundry, cart · Traffic drum | Frogswater | -5337.2 3445.6 65.8 | 29 |
| `0x1f1445ccbf5ed6cc` | Concrete barrier, stack · Road block · Traffic drum | Frogswater | -5276.5 3452.1 64.7 | 35 |
| `0x9c508fd9d317959d` | Container · Wreck, pickup · Rubbish, fridge | Frogswater | -4976.0 4585.9 6.2 | 59 |
| `0x2e9c358e16440ca2` | Feather flag, Grease Nation · Feather flag, United States · Plastic barrier | Frogswater | -3863.1 5025.2 15.5 | 100 |
| `0x0642546abeee6943` | Feather flag, Grease Nation · Feather flag, United States · Road block | Frogswater | -3861.8 5053.6 15.5 | 447 |
| `0x3d41d9dfb40ba94f` | Litter · Plastic chair · Litter, strip, 4 m | Frogswater | -5314.5 3473.7 65.1 | 16 |
| `0xe1f2da4b4af97579` | Mannequin, base | Frogswater | -4776.6 4441.2 15.3 | 4 |
| `0x105d909075b67c3b` | Picnic table · Crisps, bag, open · Cup, polystyrene | Frogswater | -3778.4 4910.8 18.1 | 5 |
| `0xceacfe6fd6c686ac` | Pipes, plastic, stack · Generator · Road block | Frogswater | -5285.7 3468.7 64.7 | 58 |
| `0x18c1495d9a30e4c7` | Pipes, plastic, stack · Road block · Traffic drum | Frogswater | -5283.8 3548.6 64.8 | 42 |
| `0xd54747763d87e8ee` | Pipes, plastic, stack · Road block · Traffic drum | Frogswater | -5280.2 3450.2 64.7 | 41 |
| `0x23abbcb224aedab7` | Plastic barrier · Hay bale | Frogswater | -3952.3 5038.2 15.2 | 39 |
| `0x812a8247f65c9040` | Plastic barrier · Hay bale · Bale, racing | Frogswater | -4157.6 4460.4 44.9 | 231 |
| `0xa2b9c2c9666e8be9` | Plastic chair · Rubbish, plastic chair · Litter | Frogswater | -5316.6 3472.9 65.0 | 20 |
| `0x662bd8a77cc98652` | Plastic table · Plastic chair · Chair, metal | Frogswater | -5334.2 3447.2 66.5 | 33 |
| `0x0c48ea13304661a5` | Pumpkin, hanging | Frogswater | -5067.9 4567.4 5.0 | 1 |
| `0x2037e1557eaabeea` | Racing tent · Racing tent, Thrillbilly · Gazebo | Frogswater | -3775.5 4967.4 16.8 | 752 |
| `0x63e0bfe59d80cd62` | Racing tent, Thrillbilly · Camping, tent · Lift, cherry picker | Frogswater | -4099.4 4690.8 31.8 | 572 |
| `0xbfa6e29cfa8801ad` | Sign, for sale, garage | Frogswater | -5448.2 3597.5 69.2 | 1 |
| `0xb277df8ad431dee7` | Wooden crate · Rubbish, cardboard · Pumpkin | Frogswater | -5059.5 4573.2 4.0 | 14 |
| `0x015f8ece91a6397d` | Wooden crate · Rubbish, plastic chair · Pumpkin | Frogswater | -4961.0 4557.4 7.1 | 3 |
| `0x169ab1a359dd4f60` | Barrel, metal · Luggage · Pumpkin, hanging | Gellhorn | -5674.6 1727.8 51.1 | 26 |
| `0x32a6b121e551ac49` | Barrel, metal · Luggage · Pumpkin, hanging | Gellhorn | -6033.0 1350.8 48.6 | 12 |
| `0x0d6d54052eca9ec9` | Container · Boat, row · Rubbish, fridge | Gellhorn | -6078.7 1409.9 45.9 | 96 |
| `0x4eae39916ff4e0b0` | Container · Wreck, pickup · Animal target | Gellhorn | -5636.1 1820.9 54.0 | 84 |
| `0x4087dd448165c04d` | Handbag, commercial · Make-up, powder · Make-up, foundation | Gellhorn | -5430.4 2331.3 42.6 | 7 |
| `0x65f1928c6e1348a7` | Handbag, commercial · Make-up, powder · Make-up, foundation | Gellhorn | -6143.3 1241.9 42.2 | 7 |
| `0x3e740501059e1348` | Blown-up whale | Gellhorn Raceway | -7220.7 1466.0 1.6 | 4 |
| `0x32f2748e1b6bc905` | Concrete barrier | Gellhorn Raceway | -6962.0 2194.0 17.6 | 63 |
| `0x4e7c208440ffef5a` | Concrete barrier | Gellhorn Raceway | -6960.1 2185.0 17.6 | 25 |
| `0x9a2ded7d688d4b2c` | Lift, cherry picker · Gazebo · Lift | Gellhorn Raceway | -7027.2 1896.9 16.0 | 99 |
| `0x7b5dadaf49016283` | Piece of scenery | Gellhorn Raceway | -7220.7 1466.0 1.6 | 1 |
| `0xc16418be40149c70` | Piece of scenery | Gellhorn Raceway | -7132.9 1969.3 19.6 | 3 |
| `0xee94a7bca335206e` | Piece of scenery | Gellhorn Raceway | -7220.7 1466.0 1.6 | 1 |
| `0x2642e0fe71bfe885` | Racing tent · Drawer · Whiteboard | Gellhorn Raceway | -6848.2 2195.6 17.6 | 151 |
| `0x278d279e3a883140` | Racing tent · Gazebo · Whiteboard | Gellhorn Raceway | -6808.4 2245.4 17.6 | 83 |
| `0xa9fd4d3baff5d8b3` | Racing tent · Gazebo · Whiteboard | Gellhorn Raceway | -6732.9 2322.3 17.6 | 232 |
| `0x3c760ccfc6656f6c` | Racing tent · Racing tent, Dewbauchee · Racing tent, Chepalle | Gellhorn Raceway | -6845.0 2199.7 17.6 | 154 |
| `0x8ce28f6f99cff357` | Scrap, shelf, rims · Engine, hoist · Tyre, new | Gellhorn Raceway | -6766.0 2294.1 17.6 | 131 |
| `0x42d364c4078fcc8a` | Spectators' village, behind the grandstand | Gellhorn Raceway | -6605.0 2187.2 17.7 | 261 |
| `0xa0bb21f89a463186` | Track barrier | Gellhorn Raceway | -6565.1 2514.5 17.6 | 8 |
| `0xd9e7bb370b271e9b` | Track barrier · Concrete barrier · Traffic cone | Gellhorn Raceway | -6993.4 1967.7 15.7 | 437 |
| `0xde26bdb913784243` | Track barrier · Concrete barrier · Traffic cone | Gellhorn Raceway | -6977.3 2124.0 17.6 | 392 |
| `0xe527e53c6fd1a159` | Track barrier · Concrete barrier · Traffic cone | Gellhorn Raceway | -6965.1 2139.9 17.6 | 165 |
| `0x54aff530126a607b` | Track barrier · Tyres, off-road · Concrete barrier | Gellhorn Raceway | -6926.0 2003.5 17.6 | 512 |
| `0x919bdca41bed0274` | Track barrier · Tyres, off-road · Concrete barrier | Gellhorn Raceway | -6986.4 1976.0 17.6 | 496 |
| `0x057b2418cc09a915` | Tyre wall, block · Concrete barrier · Tyre wall, double | Gellhorn Raceway | -7066.5 1961.1 16.0 | 392 |
| `0x3e8a09fdbff6219e` | Container · Pallet, broken · Rubbish, tyre | Grassrivers | -3935.8 -2062.5 27.4 | 11 |
| `0x1689c838229b5b00` | Handbag, commercial · Make-up, powder · Make-up, foundation | Grassrivers | -4381.6 -2455.0 3.4 | 8 |
| `0x3434d40de58c4eb2` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Grayson | -5640.5 6766.2 16.3 | 8 |
| `0x96fcd27485deaf07` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Grayson | -5640.4 6766.2 16.3 | 9 |
| `0xa34f60fe9dde1a83` | Parasol, beach · Plastic table · Chair, metal | Grayson | -5675.1 6805.5 7.3 | 25 |
| `0xbe1796521c859ceb` | Parasol, beach · Plastic table · Chair, metal | Grayson | -5675.2 6805.5 7.3 | 27 |
| `0xa6af04e56d21bbb9` | Planks, wood · Repeatable piece, wood | Grayson | -5639.0 6763.8 16.3 | 5 |
| `0xc778208feabec57c` | Sign · Sign, Logging Ahead · Sign, do not enter | Grayson | -5080.3 7054.6 31.8 | 93 |
| `0x5a8c3130773fba29` | Speed limit sign · Route number sign, North, 45 · Route number sign, South, 13 | Grayson | -5215.5 7005.0 27.3 | 31 |
| `0x1109935d7ac43f02` | Swamp lily · Horse | Gullet Marsh | -3816.9 -3584.2 1.0 | 8 |
| `0x7e0933d1d4deaa74` | Swamp lily · Horse | Gullet Marsh | -3850.5 -3571.9 0.8 | 8 |
| `0x1cacf1198119521b` | Tree log · Swamp lily · Ivy, dry | Gullet Marsh | -3890.8 -3573.0 0.6 | 27 |
| `0xf8c1b51bcd538e01` | Plastic barrier · Traffic drum | Hamlet | -2415.6 -3113.3 13.0 | 5 |
| `0x8663a924400b08c9` | Camping, tent · Plastic table · Chair, camping | Kalaga Reservoir | -3151.0 6300.4 314.7 | 55 |
| `0x7f5be334a19f47a7` | Logbook | Kalaga Reservoir | -2680.8 6541.5 173.8 | 1 |
| `0xd44f36b6f3360d5f` | Logbook | Kalaga Reservoir | -2557.1 6286.7 233.2 | 1 |
| `0x06937937bc00d656` | Wreck, pickup | Kalaga Reservoir | -2457.9 5884.8 70.0 | 2 |
| `0x08cfe66f2a8f92ba` | Piece of scenery | La Perle | -1239.9 1677.2 2.5 | 1 |
| `0x50d192b1366dfa02` | Electric fence | Lake Leonida | -2597.2 5535.7 45.3 | 2 |
| `0x28b75873771d8b02` | Piece of scenery | Lake Leonida | -2478.0 5589.1 54.5 | 3 |
| `0x44beefea3d3471cd` | Piece of scenery | Lake Leonida | -2478.1 5589.3 56.3 | 3 |
| `0x90b68cda5b34a4ae` | Piece of scenery | Lake Leonida | -2433.8 5473.7 38.1 | 3 |
| `0xfafe6cb8cb9a8a35` | Piece of scenery | Lake Leonida | -2597.2 5535.2 43.7 | 3 |
| `0xb7575f0751f76221` | Sign, for sale, Vice City | Lake Leonida | -2008.3 5356.8 21.0 | 1 |
| `0x7ca47a7d7794a541` | Container · Tarp, farm, rolled · Metal shelf | Lake Tallaloko | -1421.7 7057.3 95.7 | 105 |
| `0xd42490fd3be3f7b9` | Logs, tied bundle · Container · Wreck, pickup, Duneloader | Lake Tallaloko | -1401.8 7015.8 96.8 | 1427 |
| `0x1556ce751d5eb201` | Metal shelf · Workbench, wood · Clutter, boxes | Lake Tallaloko | -1396.4 7051.8 91.8 | 29 |
| `0xe6cda72869ae897c` | Metal shelf · Workbench, wood · Clutter, boxes | Lake Tallaloko | -1397.0 7051.3 91.9 | 27 |
| `0xd38e20fc6a9d4353` | Pallet, pile · Bag of compost · Wooden crate | Lake Tallaloko | -1381.3 7093.7 31.9 | 65 |
| `0xf98f4ec1a65ae63b` | Pallet, stack · Dumpster · Barrel, metal | Lake Tallaloko | -836.8 7102.6 4.1 | 7 |
| `0xd5577e970a200dea` | Piece of scenery | Lake Tallaloko | -1362.4 7117.2 34.3 | 3 |
| `0x52f8093084ef3e04` | Plastic crate · Cardboard box · Bag of compost | Lake Tallaloko | -1370.3 7095.7 32.2 | 50 |
| `0x06d0b3bd26746c70` | Plastic table · Chair, metal · Plastic crate | Lake Tallaloko | -1242.5 7035.4 28.9 | 26 |
| `0x9c2237fd0dfc564a` | Plastic table · Pallet, pile · Chair, folded | Lake Tallaloko | -1381.7 7095.7 31.2 | 38 |
| `0x95c4f9aaf31ad210` | Safety switch box · Wall light | Lake Tallaloko | -1421.0 7038.2 96.0 | 5 |
| `0x70040acdbf4e3edb` | Bread, basket · Cake · Towel, roll | Leith River | 51.6 3656.0 3.1 | 32 |
| `0xc05aa25668b2e77c` | Dining table · Barbecue · Speaker | Leith River | 270.4 3957.4 3.2 | 105 |
| `0x4be753fd99bf6901` | Gazebo · Feather flag, Top Fun · Plastic table | Leith River | -299.4 3649.8 7.3 | 51 |
| `0x19c58fa2c9244d1e` | Piece of scenery | Leith River | -341.3 3752.3 9.8 | 3 |
| `0x30348bb389a8371d` | Piece of scenery | Leith River | -341.3 3752.3 9.1 | 3 |
| `0x942e5a5609a39e8c` | Toolbox · Bag, beach · Pipe | Leith River | 3.2 3502.5 3.3 | 9 |
| `0x8fb930ef154eceb6` | Wreck, pickup · Parasol, beach · Portable toilet | MacAlister Gold Mine | -3815.6 7447.5 39.6 | 143 |
| `0xf065f0fcab260758` | Feather flag, Top Fun · Plastic table · Track sign | Manifest Canyon | -5622.9 5045.7 36.7 | 46 |
| `0x2d7ccf8c06887c6c` | Gazebo · Camping, tent · Plastic table | Manifest Canyon | -4706.6 5898.8 219.0 | 39 |
| `0xb3ee3f1dffa66e53` | Handbag, commercial · Make-up, powder · Make-up, foundation | Manifest Canyon | -5646.5 5687.8 94.0 | 7 |
| `0xcee795680e18cd7c` | Handbag, commercial · Make-up, powder · Make-up, foundation | Manifest Canyon | -5443.5 4763.4 4.1 | 7 |
| `0x40975b2ff20eca0e` | Hay bale · Hay bale, seating · Feed bag | Manifest Canyon | -5936.6 4626.6 6.4 | 86 |
| `0x95fa89ef46fd0f9a` | Hay bale · Hay bale, stack · Hay bale, seating | Manifest Canyon | -5937.6 4634.3 6.3 | 31 |
| `0x555180f52b9c8bba` | Hay bale, end · Hay bale, stack · Hay bale, seating | Manifest Canyon | -5936.7 4632.9 6.3 | 42 |
| `0xbc54ffd09b5623f4` | Hay bale, seating · Wheelbarrow · Rubbish, tyre, pile | Manifest Canyon | -5694.4 4548.3 16.0 | 59 |
| `0x64042a17c2c07ba9` | Hay bale, stack · Hay bale, seating · Bin | Manifest Canyon | -5935.6 4630.0 6.4 | 105 |
| `0x117f154ebcf433d9` | Hay bale, stack · Hay bale, seating · Hay bale | Manifest Canyon | -5936.3 4630.6 6.5 | 73 |
| `0xb54b774d577fc03f` | Piece of scenery | Manifest Canyon | -4703.7 5890.8 218.1 | 1 |
| `0xcb071096a103ee5b` | Piece of scenery | Manifest Canyon | -5871.3 5542.6 122.3 | 2 |
| `0xec5ef225a1b3702b` | Rubbish, fridge · Rubbish, table · Hay bale | Manifest Canyon | -5763.0 4551.4 17.0 | 27 |
| `0x476216f8654ead62` | Wreck, pickup | Manifest Canyon | -5866.0 4530.6 11.7 | 4 |
| `0x60ddef7af4f2b880` | Wreck, sedan · Wreck, Blista · Rubbish, cardboard, flat | Manifest Canyon | -5907.8 4513.2 11.3 | 56 |
| `0x08c015c45ca5ab65` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Millport | -1039.6 6364.3 30.8 | 8 |
| `0xf1d2f116a1033b21` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Millport | -1039.6 6364.3 30.8 | 9 |
| `0x4b6c9dd9fa60ae16` | Gazebo · Feather flag, Top Fun · Plastic table | Millport | -735.6 6152.2 19.8 | 49 |
| `0x1b301fcf1811dc87` | Piece of scenery | Millport | -1095.4 6450.3 39.3 | 1 |
| `0x1ea7047aaeeb04ef` | Planks, wood · Repeatable piece, wood | Millport | -1044.0 6362.9 30.8 | 5 |
| `0xa0fa43dbc713fd16` | Basket · Barrel · Barrel, metal | Millport Basin | -694.8 6644.3 1.8 | 9 |
| `0xb626f17e4e8727d3` | Gazebo · Feather flag, Top Fun · Picnic table | Moreau | -3510.8 7557.8 73.1 | 97 |
| `0x9d7ff09ab05b99fd` | Driftwood, large · Wreck, bus · Barrel, pile | Moreau River | -2554.2 7684.2 54.7 | 64 |
| `0xda61a654be792227` | Piece of scenery | Moreau River | -2522.4 7716.3 55.4 | 3 |
| `0xb43ddb0abb04ee74` | Satellite dish · Rubbish, scrap pile | Moreau River | -2521.4 7710.6 55.4 | 14 |
| `0xfc36b243576e0176` | Flag, hand | Mount Kalaga National Park | -3443.8 6475.1 394.2 | 1 |
| `0xdb4f19fec45df512` | Planks, wood · Rubbish, cardboard · Rubbish, tyre, pile | Mount Kalaga National Park | -4308.2 5586.1 108.1 | 8 |
| `0x116bff849d567dee` | Pallet box · Rubbish, debris | Nehrling River | -5480.8 -559.5 3.7 | 4 |
| `0x4e3f8e30b3b88375` | Cable drum · Rubbish, debris | Peacock Estates | -1479.7 -2658.4 5.0 | 2 |
| `0xae254d77640c3bce` | Container · Picnic table · Vending machine, soda | Pelican River | -4159.4 -2942.4 1.7 | 17 |
| `0xa6d058823b249aa6` | Gazebo · Container · Feather flag, Stanley | Pelican River | -4131.4 -2932.6 2.2 | 429 |
| `0x253eabff937c5d3a` | Gazebo · Deck chair · Chair, camping | Pelican River | -4408.4 -3327.5 3.4 | 46 |
| `0x72bb0c4195adad00` | Paint, tub · Litter | Pelican River | -3742.0 -2711.0 58.1 | 2 |
| `0x9518999c7a0cda1c` | Planks, wood · Plastic chair | Pelican River | -4148.0 -2980.4 2.0 | 2 |
| `0x7934116ad7142ba1` | Racing tent · Feather flag · Plastic table | Pelican River | -4042.0 -2913.4 1.7 | 67 |
| `0x5bf8c5b993fc4c85` | Tarp · Chair, camping · Litter | Pelican River | -4403.0 -3326.7 3.5 | 20 |
| `0x6112326bd0f253e9` | Tree log · Swamp lily | Pelican River | -3636.6 -3217.3 1.4 | 5 |
| `0x8bd20919542cef57` | Cage, animal · Rubbish, table · Wooden crate | Pelican Valley | -3569.4 -4082.0 1.4 | 22 |
| `0x5daff93d975ca5b6` | Cool box · Life jacket · Rubbish, debris | Pelican Valley | -3320.8 -4068.8 0.6 | 20 |
| `0xfb3f9d90aa393d7c` | Door, house | Pelican Valley | -3017.6 -4118.9 1.8 | 1 |
| `0x8e5ac7a2a7cd2dba` | Piece of scenery | Pelican Valley | -3019.8 -4120.8 1.7 | 2 |
| `0xa058d9e19c313a7f` | Rubbish, scrap pile · Luggage · Bag, laptop | Pelican Valley | -4109.8 -3964.1 0.4 | 27 |
| `0x8c151a39d2936199` | Workbench, wood · Litter · Cage, animal | Pelican Valley | -3569.8 -4084.4 1.5 | 81 |
| `0xa8532bbda55d8a26` | Cable drum · Planks, wood · Rubbish, debris | Peregrine Bay | -1878.8 -4056.3 1.3 | 3 |
| `0xe4917dd574fc8783` | Handbag, commercial · Make-up, powder · Make-up, foundation | Port Gellhorn | -5689.5 3333.8 67.8 | 9 |
| `0xf4b3b6788a819730` | Handbag, commercial · Make-up, powder · Make-up, foundation | Port Gellhorn | -5635.5 3607.5 82.2 | 7 |
| `0x65f0c3812f9fca38` | Piece of scenery | Port Gellhorn | -5719.3 4242.7 23.7 | 3 |
| `0xedf39cc42a7e045e` | Piece of scenery | Port Gellhorn | -6948.7 3513.6 -0.2 | 1 |
| `0x7168b38868a3daf1` | Wreck, pickup · Barrel, pile · Rubbish, cardboard, flat | Port Gellhorn | -6047.4 3753.0 42.0 | 66 |
| `0x72fb2818b5b865f6` | Piece of scenery | Shoeless Keys | -2820.9 -4492.7 1.4 | 2 |
| `0xdb3a0241b56bfcd9` | Piece of scenery | Shoeless Keys | -2810.6 -4498.1 1.4 | 2 |
| `0x1c2683e36a731e14` | Crate, water · Pallet box · Pot, Roman | Southside | -2165.9 -2419.2 3.2 | 4 |
| `0xdc373f99f4f3b36b` | Crate, water · Barrel, plastic · Barrel, plastic, crushed | Stockyard | -831.7 2246.3 5.6 | 9 |
| `0xb76c54dc3158dd59` | Backpack · Bottle | Tallaloko | -2025.5 7615.0 20.5 | 2 |
| `0x12b387cbd296c9a3` | Piece of scenery | Tallaloko | -2295.6 7635.2 16.9 | 3 |
| `0x952e73cacb9a9d5f` | Piece of scenery | Tallaloko | -2388.1 7609.3 33.2 | 162 |
| `0xf1350d82b2b04f54` | Piece of scenery | Tallaloko | -2294.6 7631.1 12.0 | 3 |
| `0xf7b9b25c0552ed47` | Piece of scenery | Tallaloko | -2384.7 7610.5 32.6 | 154 |
| `0x91c22e06ad153771` | Hay bale | Tortoise Lake | -6237.5 1143.8 34.7 | 9 |
| `0x097f1c35b66881d1` | Bridge · Kudzu, dry, round · Motorway sign, straight on | Waning Sands | -161.9 5052.6 23.1 | 16 |
| `0x39d6a6ba0e7db306` | Metal shelf · Stepladder · Drawer | Waning Sands | -769.7 4378.2 19.8 | 136 |
| `0x80b13c3dc0684611` | Motorway sign, straight on · Motorway sign, exit direction · Highway, sign | Waning Sands | -162.3 5052.3 23.5 | 14 |
| `0x1b32b54c08fe3de2` | Parasol · Fridge · Barbecue | Waning Sands | -327.4 4341.2 3.8 | 27 |
| `0xad4b64289c813112` | Sign, for sale, garage | Waning Sands | -807.5 4409.7 22.3 | 1 |
| `0x1ec3c7182d86481b` | Tower · Pipes | Watson Bay | -4455.2 -3746.2 13.8 | 12 |
| `0x693a795ab24a24ad` | Tower · Pipes · Drill | Watson Bay | -4455.2 -3746.2 13.8 | 14 |
| `0x0104885a15199c7c` | Tree log · Swamp lily | Watson Bay | -4649.5 -3569.4 1.5 | 5 |
| `0x97ae04a48a6e6140` | Cool box · Toolbox · Crisps, bag, open | Wetman Bay | -3897.7 -4768.9 1.6 | 9 |

## At sea and mini-games

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `ec_exploding_boat_wreck` | Wreck of an exploded boat | Leonida Bay | -6080.4 -4655.7 -23.5 | 8 |
| `ec_sos_01` | SOS on a beach, with a fire | Leonida Bay | -7274.5 -3908.8 1.5 | 114 |
| `sea_cargo_02_telenovela_ship` | Telenovela set, cruise ship | Off Corsair Key | 1870.2 -7396.4 12.4 | 1 |
| `sea_city_01_cship_med` | Large container ship at sea | Off Dalton Island | 4622.2 -3695.8 10.2 | 1246 |
| `sea_city_01_cship_med_int1` | Large container ship, inside, part 1 | Off Dalton Island | 4584.2 -3667.1 29.9 | 167 |
| `sea_city_01_cship_med_int10` | Large container ship, inside, part 10 | Off Dalton Island | 4583.1 -3665.9 9.9 | 71 |
| `sea_city_01_cship_med_int11` | Large container ship, inside, part 11 | Off Dalton Island | 4581.8 -3664.2 5.3 | 85 |
| `sea_city_01_cship_med_int13` | Large container ship, inside, part 13 | Off Dalton Island | 4607.7 -3675.8 7.3 | 4 |
| `sea_city_01_cship_med_int17` | Large container ship, inside, part 17 | Off Dalton Island | 4634.7 -3698.4 7.3 | 4 |
| `sea_city_01_cship_med_int2` | Large container ship, inside, part 2 | Off Dalton Island | 4583.2 -3665.9 26.5 | 71 |
| `sea_city_01_cship_med_int21` | Large container ship, inside, part 21 | Off Dalton Island | 4661.8 -3721.1 7.3 | 4 |
| `sea_city_01_cship_med_int23` | Large container ship, inside, part 23 | Off Dalton Island | 4674.1 -3731.4 7.3 | 4 |
| `sea_city_01_cship_med_int3` | Large container ship, inside, part 3 | Off Dalton Island | 4583.2 -3665.9 23.2 | 71 |
| `sea_city_01_cship_med_int6` | Large container ship, inside, part 6 | Off Dalton Island | 4583.2 -3665.9 19.9 | 71 |
| `sea_city_01_cship_med_int7` | Large container ship, inside, part 7 | Off Dalton Island | 4583.2 -3665.9 16.6 | 71 |
| `sea_city_01_cship_med_int8` | Large container ship, inside, part 8 | Off Dalton Island | 4583.1 -3665.9 13.3 | 71 |
| `sea_city_01_cship_small` | Container ship at sea | Off Dalton Island | 4674.4 -3704.5 5.3 | 338 |
| `sea_city_01_cship_small_int1` | Container ship, inside, part 1 | Off Dalton Island | 4700.8 -3724.4 20.5 | 91 |
| `survivor_city` | Freedom City, the streets | Freedom City, arcade game Street Trash 3 | 2211.5 -6590.8 150.0 | 8668 |
| `survivor_city_variation_ambulance_01` | Freedom City, ambulance and medical supplies 1 | Freedom City, arcade game Street Trash 3 | 2181.1 -6497.0 150.0 | 8 |
| `survivor_city_variation_ambulance_02` | Freedom City, ambulance and medical supplies 2 | Freedom City, arcade game Street Trash 3 | 2229.2 -6684.3 149.9 | 9 |
| `survivor_city_variation_ambulance_03` | Freedom City, ambulance and medical supplies 3 | Freedom City, arcade game Street Trash 3 | 2298.5 -6613.4 150.0 | 8 |
| `survivor_city_variation_ambulance_04` | Freedom City, ambulance and medical supplies 4 | Freedom City, arcade game Street Trash 3 | 2272.8 -6518.1 149.9 | 7 |
| `survivor_city_variation_chemical_spill_01` | Freedom City, chemical spill 1 | Freedom City, arcade game Street Trash 3 | 2177.9 -6602.7 150.2 | 14 |
| `survivor_city_variation_chemical_spill_02` | Freedom City, chemical spill 2 | Freedom City, arcade game Street Trash 3 | 2216.4 -6637.0 150.3 | 10 |
| `survivor_city_variation_chemical_spill_03` | Freedom City, chemical spill 3 | Freedom City, arcade game Street Trash 3 | 2192.3 -6683.8 150.2 | 12 |
| `survivor_city_variation_chemical_spill_04` | Freedom City, chemical spill 4 | Freedom City, arcade game Street Trash 3 | 2254.6 -6605.6 150.2 | 13 |
| `survivor_city_variation_crashed_heli` | Freedom City, crashed helicopter | Freedom City, arcade game Street Trash 3 | 2227.3 -6535.4 150.0 | 23 |
| `survivor_city_variation_crashed_plane` | Freedom City, crashed plane | Freedom City, arcade game Street Trash 3 | 2266.5 -6553.1 149.9 | 17 |
| `survivor_city_variation_electric_puddle_01` | Freedom City, electrified puddle 1 | Freedom City, arcade game Street Trash 3 | 2179.1 -6559.4 150.0 | 2 |
| `survivor_city_variation_electric_puddle_02` | Freedom City, electrified puddle 2 | Freedom City, arcade game Street Trash 3 | 2210.8 -6603.4 153.6 | 2 |
| `survivor_city_variation_electric_puddle_03` | Freedom City, electrified puddle 3 | Freedom City, arcade game Street Trash 3 | 2178.0 -6652.8 153.5 | 2 |
| `survivor_city_variation_electric_puddle_04` | Freedom City, electrified puddle 4 | Freedom City, arcade game Street Trash 3 | 2240.6 -6636.3 151.9 | 2 |
| `survivor_city_variation_electric_puddle_05` | Freedom City, electrified puddle 5 | Freedom City, arcade game Street Trash 3 | 2284.5 -6608.5 153.5 | 2 |
| `survivor_city_variation_electric_puddle_06` | Freedom City, electrified puddle 6 | Freedom City, arcade game Street Trash 3 | 2219.4 -6511.8 153.6 | 2 |
| `survivor_city_variation_swat_van_01` | Freedom City, police van and weapon cases 1 | Freedom City, arcade game Street Trash 3 | 2176.3 -6543.1 149.9 | 7 |
| `survivor_city_variation_swat_van_02` | Freedom City, police van and weapon cases 2 | Freedom City, arcade game Street Trash 3 | 2178.9 -6633.3 149.9 | 6 |
| `survivor_city_variation_swat_van_03` | Freedom City, police van and weapon cases 3 | Freedom City, arcade game Street Trash 3 | 2236.1 -6606.0 149.9 | 6 |
| `survivor_city_variation_swat_van_04` | Freedom City, police van and weapon cases 4 | Freedom City, arcade game Street Trash 3 | 2262.0 -6580.1 149.9 | 6 |
| `td_main` | Time Jackers: Rewind, the whole set | Time Jackers: Rewind, video game | 1332.2 -6311.9 149.9 | 6079 |
| `td_main_future` | Time Jackers: Rewind, the future | Time Jackers: Rewind, video game | 1197.1 -6350.2 163.2 | 293 |
| `td_main_past` | Time Jackers: Rewind, the past | Time Jackers: Rewind, video game | 1205.2 -6345.9 166.1 | 962 |
| `telenovela_lucia_toys` | Telenovela set, Lucia's toys | Telenovela set | 1479.0 -7050.0 52.5 | 4 |
| `telenovella_streetscenes` | Telenovela set, the street | Telenovela set | 1475.5 -7057.3 52.5 | 885 |
| `tl_boat` | Tenebrae Lux, the boat Dawnbringer | Tenebrae Lux, video game | -9882.3 -2907.7 1.0 | 4 |
| `tl_container_closed` | Tenebrae Lux, container closed | Tenebrae Lux, video game | -10102.4 -2740.4 0.6 | 1 |
| `tl_container_open` | Tenebrae Lux, container open | Tenebrae Lux, video game | -10102.4 -2740.4 0.6 | 1 |
| `tl_main` | Tenebrae Lux, the island | Tenebrae Lux, video game | -9974.7 -2817.2 7.2 | 1427 |
| `tl_main_zuchcabin` | Tenebrae Lux, Zuch's cabin | Tenebrae Lux, video game | -9822.4 -2858.0 7.0 | 194 |
| `tl_void` | Tenebrae Lux, the void | Tenebrae Lux, video game | -10312.0 -2816.1 17.4 | 81 |
| `treasure_pontoon` | Treasure ship Gabriella, the pontoon | Leonida Bay | -6511.7 -4443.3 1.4 | 72 |
| `treasure_pontoon_sunk` | Treasure ship Gabriella, the pontoon, sunk | Leonida Bay | -6495.1 -4421.0 -24.6 | 55 |
| `treasure_ship` | Treasure ship Gabriella, afloat | Leonida Bay | -6488.5 -4367.8 10.3 | 1172 |
| `treasure_ship_aftermath` | Treasure ship Gabriella, what floats after the wreck | Leonida Bay | -6490.4 -4369.2 0.3 | 140 |
| `treasure_ship_sunk_glass` | Treasure ship Gabriella, sunk, windows | Leonida Bay | -6494.9 -4391.0 -0.8 | 44 |
| `treasure_ship_tilted` | Treasure ship Gabriella, tilted | Leonida Bay | -6486.7 -4371.3 7.5 | 1319 |
| `treasure_ship_tilted_cont00` | Treasure ship Gabriella, tilted, containers 0 | Leonida Bay | -6443.5 -4311.7 10.7 | 4 |
| `treasure_ship_tilted_cont1` | Treasure ship Gabriella, tilted, containers 1 | Leonida Bay | -6460.6 -4342.0 8.8 | 4 |
| `treasure_ship_tilted_cont2` | Treasure ship Gabriella, tilted, containers 2 | Leonida Bay | -6470.9 -4355.9 11.0 | 8 |
| `treasure_ship_tilted_cont3` | Treasure ship Gabriella, tilted, containers 3 | Leonida Bay | -6438.8 -4299.4 7.1 | 17 |
| `0xafb2519811c484dd` | Table, paints · Fence, wood, log, 3 m · Bin | Bang For Your Buck, arcade game | -8988.2 -2296.1 32.0 | 187 |
| `0x6ce6d906e7d752cd` | Tree log, moss · Fieldstone, large, pile · Tree stump, medium | Bang For Your Buck, arcade game | -9971.3 -2326.1 16.7 | 714 |
| `0xd87a7164e0a4a84c` | Tree log, moss · Tree stump, medium · Utility pole | Bang For Your Buck, arcade game | -9452.4 -2304.0 24.4 | 807 |
| `0x56adfc6766864856` | Grate, shipwreck | Corsair Key | -493.9 -5278.8 -29.9 | 1 |
| `0xe2a29ec3a4e558d1` | Grate, shipwreck | Corsair Key | -494.4 -5278.6 -27.2 | 1 |
| `0x0ee24dcbd7ddbc2e` | Piece of scenery | Corsair Key | -489.7 -5413.0 0.9 | 1 |
| `0x2c2daea8c6da3288` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2258.5 -6593.6 150.0 | 29 |
| `0x2c54e1663067f45c` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2189.1 -6604.9 150.0 | 36 |
| `0x3961640e6849d4e4` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2175.7 -6617.0 150.0 | 27 |
| `0x647d39da714903f1` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2179.7 -6564.0 150.0 | 27 |
| `0x6677acd50c4fe623` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2178.9 -6672.3 150.0 | 17 |
| `0xa45b866fa32b32e1` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2249.1 -6604.4 150.0 | 32 |
| `0xdbf170032a7049ee` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2265.6 -6606.9 150.0 | 35 |
| `0xe70c51608e134b76` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2186.0 -6683.2 150.0 | 20 |
| `0x0c5f900319f97b17` | Flare | Freedom City, arcade game Street Trash 3 | 2315.6 -6552.7 150.0 | 3 |
| `0x05e8b916790292b7` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2258.8 -6540.1 150.0 | 16 |
| `0x36d3b2e58030d1d0` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2216.9 -6592.3 150.2 | 14 |
| `0x6639c04c81323a33` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2235.3 -6534.9 150.0 | 21 |
| `0x89d15a269e884192` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2257.5 -6636.0 150.1 | 27 |
| `0x9339a6c5db497e41` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2188.2 -6650.5 150.5 | 14 |
| `0xaef6a6101a5e0631` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2244.0 -6671.8 150.2 | 21 |
| `0xc21670ee60ea2a32` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2203.6 -6508.7 150.3 | 14 |
| `0xec9d8e76387c81c1` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2209.6 -6617.6 150.0 | 16 |
| `0xf8ddb01179d83857` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2189.3 -6549.5 150.0 | 21 |
| `0xc031fce067d0ea34` | Wooden crate · Crate, military · Plastic barrier | Freedom City, arcade game Street Trash 3 | 2314.2 -6562.7 150.0 | 20 |
| `0x7f9409118f08a758` | Wreck · Rubbish, pile · Wreck, sedan | Freedom City, arcade game Street Trash 3 | 2279.2 -6550.6 150.0 | 40 |
| `0x002f880bbdca67f5` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.5 -4396.4 13.3 | 71 |
| `0x1548dc1719e7cbe0` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.5 -4396.4 10.0 | 71 |
| `0x1b9ada84d00326a5` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6500.0 -4396.5 -1.7 | 71 |
| `0x3895252f6fd73089` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6500.8 -4396.5 -4.9 | 71 |
| `0x3c6148a6fc9c230a` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6503.4 -4396.1 13.9 | 71 |
| `0x44eed2f78adb0e54` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6501.8 -4396.8 23.7 | 71 |
| `0x47b27256ce4f7a2a` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6502.9 -4396.4 17.2 | 71 |
| `0x61656a0d49c00789` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6499.3 -4396.6 1.6 | 71 |
| `0x67bb7dee82e5eed2` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.0 -4396.5 10.7 | 71 |
| `0x726b0c06bbab37f4` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.3 -4395.6 23.2 | 71 |
| `0x8167be6a36c30066` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6502.3 -4397.2 -11.2 | 71 |
| `0x849d2e8496dedaa7` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.5 -4396.3 7.5 | 71 |
| `0x9a7e983a8b66d92a` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.3 -4395.6 26.5 | 71 |
| `0xae44c2631f51436b` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6501.5 -4396.5 -8.1 | 71 |
| `0xb4b5f9f64b0067de` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6503.1 -4397.1 -14.5 | 71 |
| `0xce14dc1aa09fc009` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.3 -4395.6 16.6 | 71 |
| `0xef15f41eac59fcfa` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6504.3 -4395.6 19.9 | 71 |
| `0xfd190525308c3ef3` | Bridge, stairs · Cargo ship, doors · Door, ship | Leonida Bay | -6502.4 -4396.6 20.4 | 71 |
| `0x128c4149e33e19c2` | Cargo, container | Leonida Bay | -6465.5 -4329.8 3.9 | 8 |
| `0x45742e93c45b710d` | Cargo, container | Leonida Bay | -6465.5 -4329.8 3.9 | 17 |
| `0x4c26c1582c634ac4` | Cargo, container | Leonida Bay | -6465.5 -4329.8 3.9 | 4 |
| `0x8444903721aad4c0` | Cargo, container · Cargo, crane · Cargo, barge | Leonida Bay | -6465.5 -4329.8 3.9 | 10 |
| `0x00f1bad117b60289` | Console · Console, end · Bookshelves | Leonida Bay | -6497.1 -4396.0 5.4 | 167 |
| `0x2fac75360fde6b47` | Console · Console, end · Bookshelves | Leonida Bay | -6503.4 -4395.1 29.9 | 159 |
| `0xd10b56629f63daba` | Console · Console, end · Bookshelves | Leonida Bay | -6499.9 -4396.6 27.6 | 167 |
| `0xc7b3b2104c0fb711` | Container | Leonida Bay | -6465.1 -4330.0 7.3 | 6 |
| `0xd0b5df926c04061c` | Container · Container, tank | Leonida Bay | -6444.6 -4311.6 15.9 | 6 |
| `0x18220281a2663738` | Drug, plane | Leonida Bay | -6488.9 -4510.5 -33.2 | 13 |
| `0x01b6310ac44f0ca0` | Pipes, bridge · Pipes, corridor · Locker room | Leonida Bay | -6503.8 -4400.9 -17.2 | 85 |
| `0xab496877754d5941` | Pipes, bridge · Pipes, corridor · Locker room | Leonida Bay | -6505.2 -4399.7 3.9 | 85 |
| `0xf48e448c4c128d83` | Pipes, bridge · Pipes, corridor · Locker room | Leonida Bay | -6504.2 -4400.0 5.4 | 85 |
| `0x07dfeaba215249bd` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6442.8 -4286.3 -32.8 | 113 |
| `0x15554e268a4ceb5b` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6476.2 -4346.6 -25.6 | 118 |
| `0x220d8b1c33d62e34` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6492.5 -4376.6 3.9 | 118 |
| `0x26ef4532e6a63cbd` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6449.4 -4301.8 -0.2 | 118 |
| `0x290878a0e925342e` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6466.9 -4330.4 0.8 | 113 |
| `0x47d268a8b269a23b` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6483.4 -4360.9 4.1 | 113 |
| `0x4fa898aed0749c07` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6458.8 -4316.0 -28.8 | 119 |
| `0x6baaaf71cc4257ee` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6457.6 -4315.6 0.2 | 118 |
| `0x6e60c1ab49ef764b` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6493.8 -4376.1 1.8 | 118 |
| `0x736a05b089482420` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6493.4 -4377.1 -21.9 | 118 |
| `0x7cdef2ed69f034e3` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6451.0 -4302.1 -31.0 | 118 |
| `0x9417a3b9ef719a86` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6474.4 -4346.3 3.9 | 118 |
| `0xa15f7a97609bb0fe` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6485.0 -4360.7 1.6 | 113 |
| `0xa61c945ced1391da` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6475.7 -4345.9 1.0 | 118 |
| `0xa7513401c3f9a3da` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6485.2 -4361.3 -23.7 | 113 |
| `0xade373e38d2dbf9e` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6438.9 -4286.6 4.1 | 113 |
| `0xcb1802ad40ce7d75` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6465.3 -4330.6 4.1 | 113 |
| `0xcd9cdd0ef45d6b4f` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6440.6 -4286.3 -0.4 | 113 |
| `0xd7745f19ccd19c8b` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6447.9 -4302.3 3.9 | 118 |
| `0xdb0b94526f2b1f4f` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6467.9 -4330.8 -27.4 | 113 |
| `0xe2a5471c0980ca94` | Pipes, corridor · Pipes · Cables | Leonida Bay | -6456.2 -4316.1 3.9 | 118 |
| `0x575ed0fb2475449a` | Debris · Life ring · Cocaine, bale, damaged | Riquezas Keys | -7402.7 -5294.4 -0.0 | 30 |
| `0x7848d1f85e298584` | Chandelier, close to the ceiling · Cabinet, display · Table, wood | Telenovela set | 1492.3 -7046.7 54.2 | 185 |
| `0x10fbfa4114346e18` | Pylon · Pylon, rugs, bolts · Cypress bush, large | Telenovela set | 1932.1 -7047.6 72.1 | 464 |
| `0xe092a3f4af225fd5` | Pylon · Pylon, rugs, bolts · Cypress bush, large | Telenovela set | 1646.6 -7052.1 61.0 | 3221 |
| `0x41cddcaa4f17cd5a` | Sofa · Dining table · Cabinet, display | Telenovela set | 1449.8 -7050.1 53.7 | 214 |
| `0x4b4d936f458ec2ac` | Toy · Toy, boat · Toy, car | Telenovela set | 1480.9 -7050.3 52.5 | 4 |
| `0x13d4ccc0d01a47de` | Chair, leather · Clock · Globe | Tenebrae Lux, video game | -10295.5 -2827.8 10.7 | 33 |
| `0x75c1f412b210a43b` | Chair, leather · Clock · Globe | Tenebrae Lux, video game | -10295.9 -2827.3 10.0 | 32 |
| `0x09ad1980e85fb875` | Electrical box · Radio, old · Fan, ceiling | Tenebrae Lux, video game | -9941.6 -2806.3 10.9 | 113 |
| `0x2a27b1d6785c3ea9` | Electrical box · Radio, old · Fan, ceiling | Tenebrae Lux, video game | -9941.1 -2804.9 10.3 | 96 |
| `0x129fe95b56ed4d0a` | Bin · Wall light | Time Jackers: Rewind, video game | 1315.1 -6356.3 160.4 | 5 |
| `0x0f30e7f31b1d55d3` | Hologram | Time Jackers: Rewind, video game | 1351.4 -6344.0 161.3 | 3 |
| `0xd13bd364e33d5623` | Wall light | Time Jackers: Rewind, video game | 1317.4 -6347.2 162.7 | 2 |
