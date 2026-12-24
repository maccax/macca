# Layers of the map

The 1,520 layers of the world that a script can put in place with [RequestIpl](functions/RequestIpl.md) and take away with [RemoveIpl](functions/RemoveIpl.md): barriers, building sites, burnt rooms, furniture. Give what the
first column says as it is: the name when it is known, else the number. Many are already there when the game starts.

```lua
-- client: the finished roof of the house in the Keys
RequestIpl('ky_35_player_completed_roof')
```

## Vice City

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `air_truck_blockade_ss_04` | Truck blocking the road | Salton | -1802.4 308.7 2.3 | 5 |
| `ap_02j_eco_protest` | Ecologists' protest | Bluegrass | -2246.4 -1683.7 4.6 | 108 |
| `ap_02j_eco_protest_gr_burned` | Ecologists' protest, burnt grass | Bluegrass | -2242.7 -1685.4 3.4 | 3 |
| `ap_02j_eco_protest_gr_notburned` | Ecologists' protest, unburnt grass | Bluegrass | -2242.7 -1685.4 3.4 | 3 |
| `bk_04_dronedock` | Drone dock on the roof | Tequesta Retreat | 1.7 -907.0 183.3 | 3 |
| `bk_04_ext_pent_doors_closed` | Penthouse terrace doors, closed | Tequesta Retreat | 8.9 -945.7 190.3 | 36 |
| `bk_04_ext_pent_doors_open` | Penthouse terrace doors, open | Tequesta Retreat | 8.9 -943.6 190.3 | 25 |
| `bk_04_glass_frag_officedoor_closed` | Glass office door, closed | Tequesta Retreat | -4.2 -973.9 193.5 | 3 |
| `bk_04_glass_frag_officedoor_open` | Glass office door, open | Tequesta Retreat | -4.2 -973.7 193.5 | 3 |
| `des_ahat_balcony_collapse_end` | Collapsed balcony | Salton | -1793.6 331.2 4.8 | 1 |
| `des_ahat_pallet_drop_end` | Fallen pallet | Salton | -1811.5 337.9 2.3 | 1 |
| `des_bhp_safe_pull_end` | Torn-off safe | Peacock Estates | -1036.6 -2678.9 6.3 | 3 |
| `dn_05_dwnply_aftermath` | After the party, balloons and barriers | Panos Plaza | -213.6 404.5 10.1 | 69 |
| `dn_05_office_gate_02_closed` | Office gate 2, closed | Panos Plaza | -195.5 461.6 11.2 | 3 |
| `dn_05_office_gate_02_open` | Office gate 2, open | Panos Plaza | -196.7 461.9 11.2 | 3 |
| `dn_05_office_gate_03_closed` | Office gate 3, closed | Panos Plaza | -209.0 461.3 14.6 | 3 |
| `dn_05_office_gate_03_open` | Office gate 3, open | Panos Plaza | -209.9 461.6 14.6 | 3 |
| `dn_05_office_gate_closed` | Office gate, closed | Panos Plaza | -181.7 462.4 7.3 | 3 |
| `dn_05_office_gate_open` | Office gate, open | Panos Plaza | -180.3 463.0 7.3 | 3 |
| `dn_05_redcarpet` | Red carpet | Panos Plaza | -195.2 458.7 10.1 | 3 |
| `ds_08_druglab_burnt` | Drug lab, burnt | Tequesta | -1104.7 -971.8 5.1 | 31 |
| `ds_08_druglab_intact` | Drug lab, intact | Tequesta | -1104.4 -973.4 4.0 | 88 |
| `ds_13_bank_atrium_aftermath` | Bank hall under repair, after the robbery | Tequesta | -938.4 -1248.7 3.9 | 52 |
| `ds_13_bank_atrium_destroyed` | Bank hall, destroyed | Tequesta | -943.2 -1249.2 7.6 | 16 |
| `ds_13_bank_atrium_intact` | Bank hall, intact | Tequesta | -942.1 -1248.8 7.6 | 18 |
| `ds_13_bank_heist_steps_clean` | Bank steps, clean | Tequesta | -936.6 -1250.7 3.7 | 3 |
| `ds_13_bank_heist_steps_damaged` | Bank steps, damaged | Tequesta | -936.1 -1250.7 3.7 | 3 |
| `ds_13_lobby_glass_static_ambient` | Glass front of the lobby | Tequesta | -946.3 -1247.6 9.9 | 1 |
| `ds_13_rollerdoor_closed` | Roller door, closed | Tequesta | -930.3 -1209.0 0.6 | 3 |
| `ds_13_rollerdoor_open` | Roller door, open | Tequesta | -930.2 -1209.0 3.0 | 3 |
| `ds_33_papas_window_drawing` | Drawing on a window | Peacock Bay | -1122.2 -2055.2 90.3 | 1 |
| `ds_42_driveway_props` | Boxes and crates in a driveway | Peacock Estates | -1049.0 -2684.6 2.1 | 11 |
| `fi_01_ferry_active` | Ferry at the dock, Dalton Island | Dalton Island | 1813.1 -920.5 2.2 | 104 |
| `id_07_cranes` | Cranes and rubbish | Balsero | -2445.5 773.1 2.4 | 4 |
| `id_09c_druglab_burnt` | Drug lab, burnt | Balsero | -1980.1 841.4 2.3 | 25 |
| `id_09c_druglab_intact` | Drug lab, intact | Balsero | -1985.8 843.7 2.2 | 93 |
| `id_12_druglab_burnt` | Drug lab, burnt | Balsero | -2675.4 544.7 2.5 | 95 |
| `id_12_druglab_intact` | Drug lab, intact | Balsero | -2676.3 546.3 2.4 | 230 |
| `id_16_druglab_burnt` | Drug lab, burnt | Salton | -1862.5 493.4 2.5 | 20 |
| `id_16_druglab_intact` | Drug lab, intact | Salton | -1858.1 493.0 2.4 | 70 |
| `id_21_armouredtruck_bulletdamage` | Bullet holes left by the armoured truck | Salton | -1781.4 337.9 11.9 | 1 |
| `id_21_scaffold` | Scaffolding | Salton | -1793.6 331.2 4.8 | 6 |
| `id_24_griffin_facade_01` | Shooting course, fronts of houses | Balsero | -2466.7 1450.0 4.8 | 71 |
| `id_24_griffin_highrise_01` | Shooting course, high-rise 1 | Balsero | -2425.4 1403.9 2.1 | 60 |
| `id_24_griffin_highrise_02` | Shooting course, high-rise 2 | Balsero | -2427.4 1407.7 2.8 | 62 |
| `id_24_griffin_multistall_01` | Shooting course, stalls | Balsero | -2323.1 1286.9 5.3 | 80 |
| `nb_01_raulshouseboat` | Raul's houseboat | Vinewood Beach | 589.5 3694.0 5.0 | 233 |
| `nb_01_raulshouseboat_int` | Raul's houseboat, inside | Vinewood Beach | 589.5 3692.3 2.5 | 187 |
| `nb_06_kiosks_day` | Beach kiosk, day | Washington Island | 1692.7 2591.7 3.6 | 11 |
| `nb_13_plaque` | Plaque | Washington Beach | 2046.3 1940.7 2.0 | 3 |
| `nb_13_pool_feature` | Pool decoration | Washington Beach | 2039.0 1946.1 2.3 | 4 |
| `nb_15b_stripper_clothes` | Clothes on the floor | Oldby Island | 2025.4 1605.1 3.7 | 5 |
| `nm_16_scissor_lift_off` | Scissor lift, down | Bayside | -535.5 1240.9 3.1 | 6 |
| `nm_16_scissor_lift_on` | Scissor lift, up | Bayside | -539.5 1242.9 2.7 | 6 |
| `nm_18_druglab_burnt` | Drug lab, burnt | Crosstown | -764.7 1248.5 5.0 | 45 |
| `nm_18_druglab_intact` | Drug lab, intact | Crosstown | -763.4 1249.0 2.0 | 135 |
| `nm_20_druglab_burnt` | Drug lab, burnt | Crosstown | -604.1 1052.6 2.5 | 16 |
| `nm_20_druglab_default` | Drug lab, as usual | Crosstown | -602.9 1053.8 6.8 | 2 |
| `nm_20_druglab_intact` | Drug lab, intact | Crosstown | -605.5 1053.0 2.4 | 51 |
| `nm_21_druglab_burnt` | Drug lab, burnt | Crosstown | -647.1 1110.7 5.2 | 48 |
| `nm_21_druglab_intact` | Drug lab, intact | Crosstown | -647.1 1110.0 5.2 | 134 |
| `nm_24_driveby` | Traces of a drive-by shooting | Crosstown | -770.0 926.5 2.9 | 1 |
| `nm_25_druglab_burnt` | Drug lab, burnt | Crosstown | -731.7 948.9 2.4 | 14 |
| `nm_25_druglab_default` | Drug lab, as usual | Crosstown | -737.8 946.9 6.1 | 1 |
| `nm_25_druglab_intact` | Drug lab, intact | Crosstown | -733.4 943.7 2.2 | 61 |
| `po_01e_bankheist_aftercrash` | After the bank robbery crash | Catalan Bay | 482.4 -639.4 -6.0 | 12 |
| `po_02c_smash_container` | Smashed container | Catalan Bay | 1412.8 -540.0 4.2 | 116 |
| `sb_06_alleychase` | Alley chase, part 1 | Ocean Beach | 1680.5 875.3 3.8 | 20 |
| `sb_10_alleychase` | Alley chase, part 2 | Ocean Beach | 1670.5 751.7 3.2 | 28 |
| `sb_16_alleychase` | Alley, during the chase | Ocean Beach | 1661.5 596.3 2.2 | 25 |
| `sb_24_kiosks_day` | Beach kiosk, day | Ocean Beach | 2148.9 587.5 3.4 | 1 |
| `sb_30_heli_gates` | Gates of the villa, helicopter side | Starfish Island | 1288.7 71.5 1.5 | 4 |
| `sb_30_ladder` | Ladder of the villa | Starfish Island | 1238.1 92.6 4.7 | 3 |
| `sb_30_pier_e_gate_closed` | Pier gate, closed | Ocean Beach | 1415.7 103.0 3.5 | 3 |
| `sb_30_pier_e_gate_open` | Pier gate, open | Ocean Beach | 1417.1 103.9 3.5 | 3 |
| `sb_30_raulshouseboat_02` | Raul's houseboat, second place |  |  | 0 |
| `sb_37_kiosk_day` | Beach kiosk, day | Ocean Beach | 2142.4 -101.2 2.1 | 5 |
| `sb_42_kiosks_night` | Beach kiosk, night | Dalton Island | 2154.3 -418.3 2.5 | 3 |
| `sb_50_alleychase` | Alley chase, part 3 | Ocean Beach | 1684.0 943.3 3.6 | 5 |
| `sn_01_druglab_burnt` | Drug lab, burnt | Stockyard | -424.4 2109.6 2.2 | 21 |
| `sn_01_druglab_intact` | Drug lab, intact | Stockyard | -423.2 2110.2 2.2 | 37 |
| `sn_09_car_crash_debris` | Car crash debris | La Perle | -1160.9 1487.7 4.0 | 13 |
| `sn_13_druglab_burnt` | Drug lab, burnt | La Perle | -691.1 1550.1 2.4 | 66 |
| `sn_13_druglab_intact` | Drug lab, intact | La Perle | -693.0 1554.7 2.3 | 242 |
| `sn_14_druglab_burnt` | Drug lab, burnt | La Perle | -1180.7 1342.9 4.5 | 60 |
| `sn_14_druglab_intact` | Drug lab, intact | La Perle | -1179.1 1337.8 4.4 | 125 |
| `sn_22_druglab_burnt` | Drug lab, burnt | Rockridge | -1062.6 1137.8 4.6 | 25 |
| `sn_22_druglab_intact` | Drug lab, intact | Rockridge | -1063.9 1137.0 4.5 | 60 |
| `sn_28_druglab_burnt` | Drug lab, burnt | Rockridge | -1249.2 992.6 5.2 | 14 |
| `sn_28_druglab_default` | Drug lab, as usual | Rockridge | -1244.3 992.4 10.4 | 1 |
| `sn_28_druglab_intact` | Drug lab, intact | Rockridge | -1262.1 988.9 5.1 | 77 |
| `sn_35_druglab_burnt` | Drug lab, burnt | Crosstown | -907.9 913.2 3.5 | 16 |
| `sn_35_druglab_intact` | Drug lab, intact | Crosstown | -907.3 913.8 3.4 | 63 |
| `sn_36_druglab_burnt` | Drug lab, burnt | Rockridge | -1431.5 804.3 6.1 | 34 |
| `sn_36_druglab_intact` | Drug lab, intact | Rockridge | -1431.4 805.0 2.9 | 70 |
| `sn_39_druglab_burnt` | Drug lab, burnt | Rockridge | -1087.8 796.1 3.7 | 31 |
| `sn_39_druglab_intact` | Drug lab, intact | Rockridge | -1087.9 797.4 3.6 | 98 |
| `ss_06_druglab_burnt` | Drug lab, burnt | Salton | -1677.5 -11.1 2.4 | 61 |
| `ss_06_druglab_intact` | Drug lab, intact | Salton | -1683.9 -14.9 2.4 | 106 |
| `ss_07_airport_heist_skid_marks` | Skid marks after the airport robbery | Little Cuba | -1543.3 418.1 14.4 | 1 |
| `ss_09_midblg_window_closed` | Building window, closed | Little Cuba | -1437.8 177.7 3.7 | 1 |
| `ss_24_druglab_burnt` | Drug lab, burnt | Little Cuba | -1036.1 91.7 2.4 | 49 |
| `ss_24_druglab_intact` | Drug lab, intact | Little Cuba | -1050.5 91.3 2.2 | 87 |
| `ss_35b_poolbar_mess` | Pool bar, in a mess | Tequesta | -1152.6 -638.5 2.4 | 70 |
| `ss_40_druglab_burnt` | Drug lab, burnt | Tequesta | -1522.9 -702.1 2.4 | 52 |
| `ss_40_druglab_intact` | Drug lab, intact | Tequesta | -1520.9 -700.0 2.2 | 104 |
| `ss_50_druglab_burnt` | Drug lab, burnt | Tequesta | -1454.6 -1306.0 2.6 | 67 |
| `ss_50_druglab_intact` | Drug lab, intact | Tequesta | -1454.7 -1306.0 2.6 | 140 |
| `ss_50_vehiclechopshop_active` | Chop shop, working | Tequesta | -1433.9 -1341.1 3.1 | 44 |
| `ss_50_vehiclechopshop_cooldown` | Chop shop, deserted | Tequesta | -1442.7 -1336.8 3.3 | 50 |
| `vi_13_car_crash_debris` | Car crash debris | Panos Plaza | 140.5 462.7 12.3 | 25 |
| `vi_14_ferry_active` | Ferry at the dock, Waxman Island | Waxman Island | 658.2 10.1 1.9 | 116 |
| `vk_01_ladder_active` | Ladder | Catalan Bay | 474.8 -1235.1 6.6 | 2 |
| `vk_04_board_default` | Board, usual | Catalan Key | -32.9 -1693.9 5.3 | 3 |
| `vk_04_board_unvandalised` | Board, clean | Catalan Key | -32.9 -1693.9 5.3 | 3 |
| `vk_04_board_vandal` | Board, vandalised | Catalan Key | -32.9 -1693.8 5.3 | 10 |
| `0x26a02b19eeae0bb1` | Barrel · Pallet | Atlantic Island | 960.3 2842.9 6.3 | 2 |
| `0x04841a8f1d17aa42` | Barrel, pile · Barrel, metal · Pallet | Balsero | -2192.8 1136.1 4.2 | 5 |
| `0x307b5eee76a91804` | Cargo, military · Stall, fruit · Crate, military | Balsero | -2367.4 696.8 2.7 | 109 |
| `0x4dcd2484af70f435` | Container · Sedan · Wreck, sedan | Balsero | -2801.5 720.3 3.4 | 1285 |
| `0x6413162a32ae322d` | Container · Trolley, cage · Metal shelf | Balsero | -2814.4 730.8 2.9 | 200 |
| `0x1e2dc98c18ff3309` | Crate, water · Woodpile · Tyres, off-road | Balsero | -2420.8 1409.9 4.9 | 22 |
| `0x5f948c137923806e` | Door, trailer, truck · Breakable glass · Rubbish, litter | Balsero | -2677.3 543.8 3.0 | 21 |
| `0xcebe5668139ed754` | Door, trailer, truck · Rubbish, litter · Decal, tape | Balsero | -2677.3 543.8 3.0 | 13 |
| `0x976c84a09fcb2ab1` | Gazebo · Feather flag, Top Fun · Plastic table | Balsero | -2858.9 785.1 3.5 | 49 |
| `0x5a65602ed99debdb` | Pallet box · Pallet, stack · Dumpster, plastic, laundry | Balsero | -2790.1 703.2 2.8 | 41 |
| `0x4c24177d3de7fb94` | Pallet, bag | Balsero | -2352.9 1355.7 5.7 | 1 |
| `0x31975cdaeea08406` | Pallet, bag · Pallet, pile · Bag, construction site | Balsero | -2342.2 1356.5 5.7 | 117 |
| `0xc69d4b8a9c1f81a7` | Pallet, bag · Pallet, pile · Bag, construction site | Balsero | -2322.2 1344.5 5.7 | 94 |
| `0x08290239c2ff81c7` | Pallet, bag · Pallet, pile · Sacks, construction site | Balsero | -2373.6 1379.9 5.7 | 191 |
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
| `0x6307fec96b23b397` | Plastic chair · Barrel, metal · Ammo box | Balsero | -2358.6 693.0 2.6 | 17 |
| `0x82f00591c0b8aefb` | Plastic table · Sacks, construction site · Barrel, plastic | Balsero | -2423.9 1399.4 4.8 | 55 |
| `0x62838ac427663fe7` | Roller door, 3 × 2.7 m | Balsero | -1978.3 836.5 2.2 | 5 |
| `0xee32fa3c4bd6a2c8` | Roller door, 3 × 2.7 m | Balsero | -1978.3 836.5 2.2 | 5 |
| `0x0060ccabcdd47601` | Roof vent | Balsero | -1977.5 835.1 6.4 | 1 |
| `0x06465c14a14deee3` | Rubbish, table · Oil, container · Gas tank | Balsero | -2674.0 545.4 2.5 | 22 |
| `0xd091228dd9e5b570` | Target, griffin | Balsero | -2465.9 1449.0 5.0 | 25 |
| `0xfe42d5fcf6b483fa` | Wooden crate · Gas tank | Balsero | -2818.9 552.0 2.9 | 3 |
| `0x5d065809c81b4b6a` | Work light | Balsero | -2338.4 776.9 2.5 | 3 |
| `0xb3139f56ab767f4e` | Crate, water | Bayside | -473.3 1461.9 7.7 | 1 |
| `0x5f1c323f51968e13` | Gate | Bayside | -425.3 1446.5 2.0 | 4 |
| `0x6d5960bf76f1e86e` | Gate | Bayside | -425.3 1446.5 2.0 | 4 |
| `0x0277e0dbf30bb04e` | Glass trolley · Window · Road block | Bayside | -530.4 1453.1 2.1 | 11 |
| `0x0aed6c6461349916` | Piece of scenery | Bayside | -572.4 1431.3 4.4 | 3 |
| `0xc0732c405cb34446` | Piece of scenery | Bayside | -528.9 1455.7 2.1 | 3 |
| `0xb10bb68e8878a2c3` | Plastic chair · Broom · Stool | Bayside | -466.8 1244.9 7.1 | 19 |
| `0xbc59dfb46548f316` | Plastic chair · Broom · Stool | Bayside | -466.7 1246.0 7.1 | 14 |
| `0x036a62d0c5e51aaa` | Rubbish, litter · Stool · Bin bag | Bayside | -470.8 1244.5 7.1 | 32 |
| `0x5b6a9277ad6c0c69` | Window | Bayside | -535.5 1450.1 2.2 | 2 |
| `0xb127446f9965f2d2` | Window | Bayside | -532.5 1451.6 2.2 | 5 |
| `0x97a0d4835f730e85` | Tent, deflated · Bin bag · Tarp | Bluegrass | -2246.7 -1683.8 4.5 | 26 |
| `0x94b6eb74f7219d0a` | Board · Cardboard box, flat · Volleyball | Breakwater Quarry | -3362.9 -1072.0 5.5 | 20 |
| `0x7505b52a1c4cb637` | Bollard | Catalan Bay | 597.1 -662.3 3.9 | 8 |
| `0x8648d5f6ec0ba2e5` | Container | Catalan Bay | 602.8 -778.2 4.1 | 1 |
| `0x5189b5a4552ea437` | Container · Cabin, portable · Concrete barrier, stack | Catalan Bay | 907.5 -1265.2 4.2 | 261 |
| `0x318fbd7e62d8524d` | Container · Cargo, military · Pallet box | Catalan Bay | 562.8 -795.5 7.1 | 47 |
| `0x5834436c8d3ad489` | Container · Container, Navitrak | Catalan Bay | 1176.8 -448.2 4.3 | 8 |
| `0xd06859f39a1c46ba` | Container · Container, Navitrak | Catalan Bay | 1176.8 -448.2 4.3 | 8 |
| `0xd2094df9b55b9174` | Container · Map · Note, shipping | Catalan Bay | 565.3 -795.6 10.8 | 6 |
| `0x3cab6112aaf792cf` | Container, Bilgeco · Container · Pallet | Catalan Bay | 1301.5 -746.4 4.8 | 93 |
| `0x9eefb7382fbbce34` | Pallet, pile · Barrel, metal · Gas tank | Catalan Bay | 1303.8 -641.9 9.9 | 8 |
| `0x4472d1f19f9a4976` | Piece of scenery | Catalan Bay | 483.4 -641.0 -4.5 | 1 |
| `0x6d53fc734786088d` | Piece of scenery | Catalan Bay | 474.8 -1235.1 7.3 | 6 |
| `0xa07f34001d1bb493` | Rubbish · Rubbish, litter, strip, 4 m · Rubbish, litter, event | Catalan Bay | 596.9 -662.1 3.9 | 23 |
| `0x1ce4e31924534700` | Scrap, car · Rubbish · Scrap, car, fender | Catalan Bay | 597.3 -661.3 4.0 | 32 |
| `0x573b2a6b4dd4902a` | Balloon, display, arch · Plastic table · Balloon, display | Catalan Island | 294.9 1126.1 61.7 | 84 |
| `0x570dc9527170d017` | Ceiling light | Catalan Key | 59.8 -1602.7 17.4 | 4 |
| `0x09169ddcc41f6f91` | Gazebo · Studio, softbox · Studio | Catalan Key | -326.1 -1835.1 4.4 | 68 |
| `0x0d67956093a84485` | Lift · Rolling scaffold · Crate, water | Catalan Key | 50.3 -1598.3 3.6 | 50 |
| `0x366f6b0ce0e87e2f` | Metal barrier · Traffic cone · Sign, wet floor | Catalan Key | 77.3 -1715.3 3.2 | 8 |
| `0x849df7c4ae00ac8d` | Parasol · Corner sofa · Potted plant, mixed plants, large | Catalan Key | -352.6 -1962.0 4.8 | 378 |
| `0x1bee5ad08b207359` | Parasol, beach · Alligator, inflatable · Sun lounger | Catalan Key | 371.0 -2154.8 2.0 | 107 |
| `0xd1a8517675a02406` | Piece of scenery | Catalan Key | -429.5 -1758.6 4.2 | 1 |
| `0xb3db85ccc15e3654` | Plastic crate · Container · Bucket | Catalan Key | 17.9 -1842.0 2.6 | 10 |
| `0xcec3e85b51f31d11` | Rubbish · Rubbish, glass · Cardboard box, flat | Catalan Key | -520.5 -1714.7 6.7 | 32 |
| `0xb3cb007d86d8158f` | Cool box · Gas tank · Plastic crate | Corsair Key | -128.2 -3479.2 -16.0 | 32 |
| `0x9531c0f6e3484494` | Picnic table · Sun lounger · Truck, sack | Corsair Key | -129.9 -3314.0 2.2 | 55 |
| `0x7eb95b6a51a196d1` | Piece of scenery | Corsair Key | -149.3 -3322.1 1.8 | 5 |
| `0xfb19f72498f10088` | Piece of scenery | Corsair Key | -152.2 -3328.7 1.8 | 4 |
| `0x047ac5d964e04f50` | Plastic chair · Barrel, Brooks · Rubbish, plastic chair | Corsair Key | -158.6 -3417.8 0.1 | 97 |
| `0x7e30020c9a6ec15f` | Barrel, plastic, crushed · Oil, container · Gas tank | Crosstown | -896.8 913.3 2.4 | 9 |
| `0xdec41f64956f72b0` | Barrier · Bollard | Crosstown | -958.3 811.9 12.2 | 14 |
| `0x4b43597e34825d3b` | Barrier · Plastic barrier · Scrap, car | Crosstown | -955.7 792.7 11.6 | 103 |
| `0xddfec6eeb77ee6a3` | Barrier · Rubbish, litter · Rubbish | Crosstown | -958.6 806.4 12.1 | 43 |
| `0x8011694a0d3982d1` | Bollard | Crosstown | -786.9 490.0 1.8 | 8 |
| `0x0c386fe8f622c248` | Cash machine | Crosstown | -712.1 1161.3 2.2 | 2 |
| `0x52630e4f6b1b09b6` | Cash machine | Crosstown | -712.1 1161.3 2.2 | 1 |
| `0xf30a016018a8d05a` | Concrete barrier, stack · Gazebo · Studio | Crosstown | -618.1 951.4 2.2 | 106 |
| `0x188eab7b885fb8ab` | Door, house | Crosstown | -651.0 1110.2 5.2 | 9 |
| `0x3c44961d0cb29ed3` | Door, house | Crosstown | -758.6 1247.0 5.2 | 9 |
| `0x94c9dbbd8df6a3b5` | Door, house · Breakable glass | Crosstown | -758.6 1247.0 5.2 | 13 |
| `0xcf49505e136710fc` | Door, house · Breakable glass | Crosstown | -651.0 1110.2 5.2 | 13 |
| `0x98b20c84f87c51ea` | Flare | Crosstown | -615.3 921.5 1.9 | 5 |
| `0x34ebf0b7e70b179c` | Piece of scenery | Crosstown | -782.0 1167.3 7.0 | 1 |
| `0x6303125854bcb026` | Piece of scenery | Crosstown | -652.3 662.8 11.0 | 1 |
| `0x93756a9483f2846b` | Piece of scenery | Crosstown | -755.5 715.3 1.9 | 1 |
| `0x9e831f92024bd503` | Piece of scenery | Crosstown | -781.5 1166.7 7.0 | 1 |
| `0xcf26de71343405b6` | Piece of scenery | Crosstown | -789.5 487.4 4.7 | 3 |
| `0x86f660c03abeb036` | Plastic barrier · Plastic crate · Cement, bags | Crosstown | -542.5 1161.4 1.2 | 3 |
| `0x051b10fe850819f0` | Police tape, door, cloth · Police tape, door frame, cloth | Crosstown | -775.9 485.9 3.1 | 31 |
| `0x09078030a7f0f639` | Roller door, 3 × 2.7 m | Crosstown | -609.0 1053.7 2.4 | 5 |
| `0x74fff323b684514e` | Roller door, 3 × 2.7 m | Crosstown | -736.9 946.3 2.2 | 5 |
| `0xc0ccd6995fded4c5` | Roller door, 3 × 2.7 m | Crosstown | -609.0 1053.7 2.4 | 5 |
| `0xe2645c06e0fd9f2d` | Roller door, 3 × 2.7 m | Crosstown | -736.9 946.3 2.2 | 5 |
| `0x6163cda5d2336863` | Roller door, 3 × 2.7 m · Wall light | Crosstown | -912.5 913.4 3.5 | 6 |
| `0xddc44d23c8aa78a6` | Roller door, 3 × 2.7 m · Wall light | Crosstown | -912.5 913.4 3.5 | 6 |
| `0xfbd1295fab5746a3` | Shell, sport, Elegy · Scrap, truck · Table | Crosstown | -903.8 857.2 2.3 | 16 |
| `0x93b6e51490d89b96` | Truck, pallet · Pallet box · Cardboard box | Crosstown | -833.3 1128.8 2.1 | 5 |
| `0xe57521a1a09a001d` | Gazebo · Feather flag, Top Fun · Plastic table | Dalton Island | 1769.7 -901.8 2.9 | 49 |
| `0x5fe2b8988682e18f` | Pallet | Dalton Island | 1948.5 -1057.8 2.9 | 2 |
| `0x79c42793593d0da4` | Parasol · Deck chair · Dining table | Dalton Island | 2095.2 -771.1 2.1 | 10 |
| `0x02b08b81d15a7514` | Planks, wood · Rubbish, blocks · Barrel, plastic | Dalton Island | 1773.0 -922.8 2.2 | 7 |
| `0x8be78983831412ab` | Pallet, pile · Container · Container, plain | Decor District | 38.4 2255.7 62.2 | 4 |
| `0x278c67216e750bc3` | Barrier, rope · Parking · Toolbox | Downtown | -476.4 -310.2 2.9 | 45 |
| `0x0d8eba8cc49747a1` | Bed · Bath, low · Sofa | Downtown | -691.3 -122.8 99.5 | 572 |
| `0x1ab9dae180c7b8e4` | Bed · Sofa · Wardrobe | Downtown | -240.5 -194.1 250.5 | 222 |
| `0x7718a9697c9fa962` | Cash machine | Downtown | -572.6 -490.8 1.8 | 1 |
| `0xf9ca343b5f58013c` | Cash machine | Downtown | -571.5 22.7 2.0 | 1 |
| `0x8861f631e4802a07` | Cash machine, plain | Downtown | -572.6 -490.8 1.8 | 2 |
| `0xcd1d62911de09e64` | Cash machine, plain | Downtown | -571.5 22.7 2.0 | 2 |
| `0xe18c2a70353a2452` | Chair, camping · Backpack · Beer, Logger, open bottle | Downtown | -358.6 -79.9 2.2 | 6 |
| `0x9808b3830353d4a1` | Flagpole · Lectern | Downtown | -240.0 -238.7 3.3 | 7 |
| `0x780ae3d2609169dd` | Gazebo · Feather flag, Top Fun · Plastic table | Downtown | 32.3 124.1 2.6 | 46 |
| `0x6288dbfb10d9c0fd` | Glass trolley · Road block · Traffic cone | Downtown | -471.8 -314.2 1.9 | 9 |
| `0x4fd0a2cdeddaa444` | Lift door, modern · Sofa · Door, house, sliding, frame | Downtown | -546.6 -512.7 71.3 | 117 |
| `0xd047d2904013162c` | Metal barrier · Bin · Traffic cone | Downtown | -471.4 -323.2 1.9 | 30 |
| `0x016d880a60073fc6` | Metal barrier · Police tape, door, cloth · Traffic cone | Downtown | -848.8 50.9 3.2 | 31 |
| `0xe294bcca08b8723c` | Metal barrier, tape · Parking · Candles | Downtown | -476.9 -311.1 2.3 | 50 |
| `0x1562feee266f6ad6` | Piece of scenery | Downtown | -281.8 171.5 3.5 | 3 |
| `0x3c3be70785bd84dc` | Piece of scenery | Downtown | -813.8 -243.8 3.5 | 3 |
| `0x63cb62eb2ec276eb` | Rubbish · Antenna · Antenna, panel | Downtown | -716.3 -158.5 59.6 | 42 |
| `0x89ccf8d45ce31f39` | Rubbish · Antenna · Antenna, panel | Downtown | -737.8 -443.3 45.4 | 61 |
| `0xca7c2c69d8da8c26` | Rubbish · Antenna · Antenna, panel | Downtown | -850.9 -127.9 44.7 | 50 |
| `0x8cb4b784accf4589` | Stretcher trolley | Downtown | -461.6 -326.7 1.9 | 1 |
| `0x60591e5f64e19548` | Table · Pavement sign, Down Time Café · Chair, metal | Downtown | -809.2 -243.3 1.9 | 6 |
| `0x3633068a62462f17` | Tower | Downtown | -737.8 -421.3 49.7 | 8 |
| `0x837895fb0197bd25` | Tower | Downtown | -853.3 -109.9 62.1 | 7 |
| `0xd9c390bf8fdb6293` | Tower | Downtown | -717.0 -139.1 59.5 | 7 |
| `0x2e29ea7154dd52da` | Tower crane · Tower crane, base · Tower crane, collar | Downtown | -818.3 -111.6 37.2 | 29 |
| `0x9fee4ff57a2d6c4d` | Tower crane · Tower crane, base · Tower crane, collar | Downtown | -744.2 -421.3 50.3 | 22 |
| `0xfbc9743bbb6a70cd` | Tower crane · Tower crane, base · Tower crane, collar | Downtown | -764.3 -112.0 37.2 | 28 |
| `0x0e0bb0043833e155` | Tower, electrical box · Antenna · Antenna, panel | Downtown | -737.7 -421.3 71.7 | 29 |
| `0x14e1838367780f4e` | Tower, electrical box · Antenna · Antenna, panel | Downtown | -853.3 -109.8 82.3 | 28 |
| `0x93e4b08a2c268b21` | Tower, electrical box · Antenna · Antenna, panel | Downtown | -716.9 -139.2 82.3 | 28 |
| `0x6d347ee5525f0435` | Coil of plastic pipe · Barrel, metal | Gloriana Key | 446.4 -1328.3 3.7 | 5 |
| `0xb72c846509efedc0` | Air conditioner | La Perle | -1180.6 1342.0 6.9 | 1 |
| `0xb41afa9f02b257f9` | Ammo box | La Perle | -787.0 1709.9 5.9 | 4 |
| `0x0eb3d3675309baaa` | Bong · Rum, bottle · Glass | La Perle | -971.3 1565.4 4.2 | 3 |
| `0x2aecc2cc373897c0` | Chain-link fence | La Perle | -1148.3 1457.8 4.2 | 3 |
| `0xbcccc32668eb0afe` | Chain-link fence | La Perle | -1139.9 1454.9 4.1 | 2 |
| `0x140c837eaa686086` | Door, trailer, truck · Breakable glass · Rubbish, litter | La Perle | -689.5 1554.0 2.8 | 21 |
| `0x30c09ba4b861c5cb` | Door, trailer, truck · Breakable glass · Rubbish, litter | La Perle | -1183.3 1343.4 4.9 | 21 |
| `0x67752d93c0e7fbad` | Door, trailer, truck · Rubbish, litter · Decal, tape | La Perle | -1183.3 1343.7 4.9 | 13 |
| `0xa84cf4aa28400215` | Door, trailer, truck · Rubbish, litter · Decal, tape | La Perle | -689.5 1554.0 2.8 | 13 |
| `0x1f2e06d5509feab4` | Jump ramp, papaya, Vice City · Papaya, gazebo · Container | La Perle | -1122.1 1535.8 9.3 | 212 |
| `0x6ac55b7f12bb8d0d` | Piece of scenery | La Perle | -786.2 1709.5 5.9 | 3 |
| `0x77962a49e8b7de75` | Piece of scenery | La Perle | -1122.0 1470.5 10.7 | 3 |
| `0x7f227da8efaae238` | Piece of scenery | La Perle | -1088.4 1490.1 6.2 | 4 |
| `0x8d8b72d2fce12260` | Piece of scenery | La Perle | -1122.0 1470.5 7.6 | 2 |
| `0xcb3259a9609dec16` | Piece of scenery | La Perle | -997.4 1490.1 6.7 | 3 |
| `0x13737e728c8c4cdc` | Police tape, door frame, cloth | La Perle | -699.1 1323.2 5.0 | 1 |
| `0x95972c8038dfc7cd` | Police tape, door frame, cloth | La Perle | -709.0 1302.5 5.4 | 2 |
| `0x72f2b698f9187a3f` | Police tape, door frame, cloth · Door, house · Wall light | La Perle | -689.5 1555.0 3.9 | 12 |
| `0xbd0cf95672d3c461` | Rubbish · Wreck, muscle · Portable toilet | La Perle | -1108.5 1530.5 9.3 | 67 |
| `0x5b20b315bdb59480` | Scooter, Ragno · Barbecue · Sun lounger | La Perle | -786.6 1701.0 4.4 | 35 |
| `0xcfffa8c25b80609d` | Sun lounger · Rubbish, shelves · Bin | La Perle | -785.9 1700.0 4.1 | 23 |
| `0xee5ec042eb0186b7` | Walkie-talkie · Can, energy drink · Canned food, beans | La Perle | -983.4 1493.0 7.2 | 5 |
| `0x9d2efd4dce5d05b5` | Wreck · Jump ramp, papaya, 20° · Wreck, pickup | La Perle | -1117.4 1528.1 4.1 | 84 |
| `0x5d9381fe647d2d32` | Air conditioner · Roof vent | Leith River | 321.3 4431.6 25.8 | 6 |
| `0x3439487a65410fcf` | Air cargo · Traffic cone | Little Cuba | -901.9 62.0 157.6 | 9 |
| `0x206b0ebf5c7f7db5` | Ammo box, assault rifle · Ammo box, tactical | Little Cuba | -1128.6 403.9 11.7 | 2 |
| `0x9d6281bee4f341f7` | Barbecue, smoker · Parasol · Barbecue | Little Cuba | -1319.8 -36.2 2.3 | 87 |
| `0xa17a5b2822fb85a8` | Boat · Boat, Squalo · Wreck, boat | Little Cuba | -1405.7 175.0 2.3 | 56 |
| `0x55fabfdec822986a` | Cage, explosive | Little Cuba | -1449.9 159.5 9.0 | 1 |
| `0xaabc14d87651e850` | Cardboard box · Ammo box, assault rifle · Ammo box, pistol | Little Cuba | -1413.0 157.8 2.5 | 9 |
| `0x16b7006ea3ce0628` | Cash machine | Little Cuba | -1219.1 152.9 0.1 | 2 |
| `0x5e44637e16175fd4` | Cash machine | Little Cuba | -1219.1 152.9 0.1 | 1 |
| `0x6d716f30ddb77456` | Chair · Bucket | Little Cuba | -1131.1 406.0 2.4 | 3 |
| `0xd89f110611200a65` | Chair, camping · Chair · Bucket | Little Cuba | -1130.0 403.8 3.0 | 11 |
| `0xb231358a0be22003` | Cool box · Cigar box, Macizo · Pills, commercial, bottle | Little Cuba | -1138.3 381.3 11.9 | 4 |
| `0x15db6c8b841c1318` | Door, house | Little Cuba | -1036.3 98.8 2.7 | 9 |
| `0xb6292a04f81dc86f` | Door, house · Breakable glass | Little Cuba | -1036.3 98.8 2.7 | 13 |
| `0xb952cf8d20771807` | Drugs, commercial, cocaine, wrapped | Little Cuba | -1401.7 136.5 2.3 | 6 |
| `0xa9c5fe6e804fbd44` | Dumpster · Wooden crate · Barrel, plastic, crushed | Little Cuba | -1408.5 185.7 1.6 | 17 |
| `0x18fe844ecb72b265` | Piece of scenery | Little Cuba | -1437.8 177.7 3.7 | 1 |
| `0xa8551d57fb1a1ff8` | Piece of scenery | Little Cuba | -1374.2 160.5 4.4 | 1 |
| `0xcb7bd8fce8a5a1d8` | Piece of scenery | Little Cuba | -1380.3 125.9 3.0 | 1 |
| `0xd5a566cc1500f615` | Piece of scenery | Little Cuba | -1418.7 192.6 6.4 | 1 |
| `0xdd2dfa9cfe357845` | Piece of scenery | Little Cuba | -1370.5 134.6 5.7 | 1 |
| `0x60139aad230b5c60` | Plastic crate · Rope, drums · Buoy, dock | Little Cuba | -1128.2 -486.7 2.4 | 7 |
| `0xccd61746ddd7dc6f` | Plastic crate · Rope, drums · Buoy, dock | Little Cuba | -1268.3 -342.4 1.4 | 6 |
| `0x1804e47ae85230f8` | Roof, pigeon · Stepladder · Wooden crate | Little Cuba | -1128.9 380.4 11.0 | 27 |
| `0x53f89230954f3025` | Roof, pipe | Little Cuba | -1038.2 93.8 6.2 | 1 |
| `0x004996edaf85db10` | Rubbish, cardboard, flat · Cardboard box, flat · Rubbish, litter | Little Cuba | -1444.5 441.1 16.6 | 43 |
| `0x6e4f989b5757258e` | Stepladder · Luggage · Utility light, fluorescent | Little Cuba | -1194.8 225.0 0.6 | 13 |
| `0x2238e3c7921c4c20` | Stretcher trolley · Cut-off saw · Traffic cone | Little Cuba | -948.0 481.0 2.9 | 44 |
| `0xe7a00c8396004360` | Traffic cone | Little Cuba | -979.2 114.2 9.7 | 11 |
| `0x655f8018c20e3719` | Traffic cone · Paintings, wrapped · Camping, tent | Little Cuba | -979.4 124.0 9.9 | 64 |
| `0x8087364ac7e36348` | Trolley, flatbed · Wooden crate · Gun case | Little Cuba | -1401.9 180.2 1.7 | 8 |
| `0x75700d1cb1ba42d6` | Utility light, fluorescent · Light | Little Cuba | -1194.2 224.6 5.4 | 8 |
| `0xa84104f3c457ae08` | Wheelbarrow · Sacks, construction site · Rubbish, debris | Little Cuba | -1135.4 381.5 11.4 | 13 |
| `0xf4e1bf9b468285d5` | Coffee table · Door, 1.1 m · Modern chair | Ocean Beach | 1308.1 -52.2 2.5 | 188 |
| `0x1e64c48feee0225a` | Crate, water · Cement, mixer · Plastic barrier | Ocean Beach | 1436.8 487.0 10.9 | 12 |
| `0x03c4256bb4effac3` | Flamingo, inflatable · Counter · DJ, desk | Ocean Beach | 1585.4 -182.3 86.3 | 205 |
| `0x06a779f1eae79366` | Flamingo, inflatable · DJ, desk · Sofa | Ocean Beach | 2075.7 1078.5 5.0 | 291 |
| `0x2ab8c6ebea9bf496` | Flamingo, inflatable · Sun lounger · Counter | Ocean Beach | 1585.0 -181.9 86.0 | 478 |
| `0xaf2aa3db9433d4b1` | Gazebo · Parasol, beach · Sun lounger, bed | Ocean Beach | 2152.4 34.2 1.7 | 790 |
| `0xd955f0bc3afdb8c2` | Gazebo · Parasol, beach · Sun lounger, bed | Ocean Beach | 2172.8 558.8 2.0 | 1851 |
| `0x9deff1761048af00` | Jetty rocks · Motorbike, tyre | Ocean Beach | 1519.2 -284.1 0.1 | 6 |
| `0xbcbe30853ba59c0d` | Pallet box · Fishing, table · Truck, pallet | Ocean Beach | 1299.7 66.5 1.3 | 21 |
| `0x13e198f685b2618a` | Papaya, gazebo · Feather flag, Audacity · Light | Ocean Beach | 1569.7 -356.6 3.4 | 217 |
| `0x67740e7ebcdc3620` | Parasol, beach · Parasol · Sun lounger, shade | Ocean Beach | 2218.4 1065.6 1.9 | 1163 |
| `0x180834717ab33042` | Piece of scenery | Ocean Beach | 1921.4 413.9 5.0 | 1 |
| `0xa9f8ad8bb2547f35` | Piece of scenery | Ocean Beach | 1920.4 414.3 5.9 | 1 |
| `0xd6a308d6b94a47a2` | Rubbish · Pallet box · Truck, pallet | Ocean Beach | 1297.3 71.2 1.3 | 56 |
| `0x4df30e34422153fb` | Rubbish · Rubbish, cardboard, flat · Rubbish, motel, debris | Ocean Beach | 1457.2 182.5 2.1 | 48 |
| `0xaf7087c24d136f24` | Sand, car, statue · Work light · Sign | Ocean Beach | 2017.5 315.5 2.4 | 10 |
| `0x32834ecb2abce027` | Sea rocks, medium, pile · Gazebo · Parasol, beach | Ocean Beach | 2170.2 -349.4 1.5 | 995 |
| `0xb8d9251104d04dc1` | Sign, for sale, garage | Ocean Beach | 1825.6 1024.7 4.8 | 1 |
| `0x7097731703d7901a` | Speaker, portable | Ocean Beach | 2171.8 317.8 0.8 | 1 |
| `0x814303e3223e9c48` | Speaker, portable | Ocean Beach | 2213.3 812.1 1.4 | 1 |
| `0x05f96cd442d8285a` | Stereo | Ocean Beach | 2186.1 655.9 2.0 | 1 |
| `0x1e033fba1a1ce22e` | Stereo | Ocean Beach | 2181.2 517.6 1.4 | 1 |
| `0x6031e6b3e9d78caf` | Stereo | Ocean Beach | 2173.7 389.6 1.1 | 1 |
| `0x786f74f7093824e3` | Sun lounger | Ocean Beach | 2153.3 480.7 2.3 | 16 |
| `0xe717511526f54327` | Sun lounger · Modern chair · Dining table | Ocean Beach | 1587.1 -183.4 85.6 | 17 |
| `0x76800ad6e3f8068d` | Table · Chair, metal · Napkin | Ocean Beach | 1931.2 412.2 3.0 | 7 |
| `0xf7d250bec06ca04a` | Table · Chair, metal · Napkin | Ocean Beach | 1932.6 412.8 2.3 | 10 |
| `0x63e6cd2c77dc71b7` | Traffic light · Parasol · Dumpster | Ocean Beach | 1682.4 903.5 3.6 | 27 |
| `0x04f0040d2c934768` | Cash machine | Oldby Island | 1466.7 1751.8 4.9 | 1 |
| `0x74001fc9d2fabb1a` | Cash machine, Hobbs Milford | Oldby Island | 1466.7 1751.8 4.9 | 2 |
| `0xe5bd51ba798aaf63` | Champagne, Blêuter'd, cooler · Flamingo, float · Assorted canapés | Oldby Island | 1932.9 1572.0 73.1 | 17 |
| `0xf20bc427dc123ace` | Gazebo · Balloon, display, arch · Table, display, cloth | Oldby Island | 1821.5 1474.3 5.1 | 70 |
| `0x309ae6d3d5affa0d` | Piece of scenery | Oldby Island | 1658.4 1342.1 6.8 | 7 |
| `0x687d0331e5b2d98d` | Piece of scenery | Oldby Island | 1296.3 1601.9 301.8 | 14 |
| `0xcdcfe4154c5e29b1` | Road block | Oldby Island | 1439.0 1516.9 4.4 | 5 |
| `0x9bc4cb68e883088e` | Road block · Plastic barrier | Oldby Island | 1521.7 1397.0 2.3 | 4 |
| `0x2faea04d46334ccc` | Sign, Hollow Earth · Traffic cone | Oldby Island | 1719.5 1793.3 2.0 | 3 |
| `0xcabb4cc606e89c72` | Stepladder · Mallet | Oldby Island | 1656.0 1341.1 5.3 | 10 |
| `0xd8ebaed662cb1d1f` | Stool | Oldby Island | 2059.5 1608.9 3.6 | 3 |
| `0x628f20ca1341632e` | Barrier, rope | Panos Plaza | -193.7 457.6 10.1 | 7 |
| `0x77e6777966f30861` | Barrier, rope | Panos Plaza | -156.3 688.4 6.7 | 2 |
| `0x87e515f7d4baf9a0` | Basketball, bin · Sign | Panos Plaza | -216.1 407.6 10.1 | 2 |
| `0x532a829453e8eaa2` | Cleaning, trolley · Sign, wet floor | Panos Plaza | -196.9 457.6 10.1 | 2 |
| `0x6337c88f042275e0` | Container · Gazebo · Sport | Panos Plaza | 106.1 355.6 2.7 | 256 |
| `0x0e493243bda609bf` | Crane, excavator · Tower crane · Barge | Panos Plaza | -117.3 525.2 17.0 | 186 |
| `0x58185d06d724bda6` | Gantry, left · Gantry · Street light | Panos Plaza | -60.2 525.4 20.2 | 178 |
| `0x61b3faa263faac8f` | Gazebo · Drawer · Metal shelf | Panos Plaza | 106.4 350.4 2.2 | 167 |
| `0x4874ad3734411d95` | Piece of scenery | Panos Plaza | -45.5 545.3 19.4 | 16 |
| `0xaa2c4ca890d81f32` | Piece of scenery | Panos Plaza | -213.3 399.5 11.8 | 3 |
| `0xca2cc576a4750177` | Piece of scenery | Panos Plaza | -61.2 528.9 14.6 | 32 |
| `0x813e590ffc520de2` | Stepladder · Metal barrier · Work light | Panos Plaza | -259.0 419.2 10.1 | 30 |
| `0x549c540cab4eb690` | Coffee table · Door, 1.1 m · Modern chair | Peacock Bay | -788.6 -1986.4 2.5 | 187 |
| `0x9dcf9e9d95988137` | Pallet box · Pallet | Peacock Bay | -1396.6 -1827.5 3.0 | 3 |
| `0x2fc2d0d3f686c97f` | Piece of scenery | Peacock Bay | -784.7 -1986.7 1.9 | 3 |
| `0x02433b77ff921c77` | Potted plant, areca palm, small · Sun lounger · Towel | Peacock Bay | -787.5 -1985.8 5.0 | 236 |
| `0x39acb27c143eacaa` | Rubbish, tyre, debris · Cardboard box, flat · Heap of cloth | Peacock Bay | -1409.0 -1550.3 9.7 | 39 |
| `0x6464f4c9c4ac8641` | Parasol · Potted plant, bird of paradise, medium · Pallet, bag | Peacock Estates | -1095.7 -2785.2 2.3 | 34 |
| `0x2b84b3e8d9e3790c` | Parasol · Potted plant, bird of paradise, medium · Sun lounger | Peacock Estates | -1007.5 -2674.6 2.1 | 34 |
| `0xcf64e4648824becf` | Parasol · Studio, softbox · Plastic table | Peacock Estates | -1020.1 -2672.9 2.2 | 98 |
| `0x4411f8bd323af592` | Parasol · Sun lounger · Side table, small | Peacock Estates | -1021.6 -2646.9 2.1 | 17 |
| `0xe9293efca7438d8b` | Parasol, beach · Parasol · Sun lounger | Peacock Estates | -1006.1 -2651.3 2.1 | 5 |
| `0x8d9a849bfbe1df3e` | Parasol, beach · Studio, softbox · Plastic table | Peacock Estates | -1008.5 -2648.5 2.1 | 21 |
| `0xb1bb55c3f179fecd` | Piece of scenery | Peacock Estates | -1036.1 -2678.7 6.3 | 6 |
| `0x1dca811f92177e96` | Potted plant, bird of paradise, medium · Sun lounger · Parasol | Peacock Estates | -1015.3 -2680.4 2.1 | 27 |
| `0x1b9d9de8f57e58f1` | Safe | Peacock Estates | -1036.6 -2678.9 6.3 | 21 |
| `0x8e93f820adfd18f1` | Safe, end | Peacock Estates | -1034.7 -2676.1 6.3 | 6 |
| `0xa1edaaf3728e11ea` | Studio, softbox · Plastic table · Flight case | Peacock Estates | -1015.8 -2673.7 2.2 | 12 |
| `0xec75ef91872f3e11` | Table, paints · Cement, mixer · Cement, bags | Peacock Estates | -1037.4 -2681.4 2.1 | 23 |
| `0xa516df094a549b0a` | Wall light · Intercom | Peacock Estates | -1068.0 -2697.0 4.7 | 7 |
| `0x0cc6a42adbe2eb96` | Window | Peacock Estates | -1036.1 -2678.7 6.3 | 4 |
| `0xd6c9d83508d92bd6` | Rubbish · Rubbish, concrete, debris · Rubbish, litter | Penmarch Isle | 904.3 1955.6 2.1 | 38 |
| `0xc482084902972197` | Street light | Penmarch Isle | 904.5 1954.8 2.1 | 1 |
| `0x0d5d62e398721fa5` | Street light · Scrap, car · Rubbish | Penmarch Isle | 898.1 1958.2 2.3 | 68 |
| `0x7dfcb257f7386e0b` | Champagne, Blêuter'd, cooler · Champagne, cooler · Cocktail, glass | Rialto Islands | 361.6 1702.7 8.9 | 11 |
| `0x55df36a229139516` | Digger, bucket · Wheelbarrow · Rubbish | Rialto Islands | 419.3 1445.9 1.9 | 11 |
| `0x35c5516c7968bcb2` | Yacht, bridge, control · Sofa · Bed | Rialto Islands | 359.3 1701.5 3.3 | 423 |
| `0x0ad2a2c2f269401c` | Yacht, seat · Potted plant, areca palm, small · Yacht, dining table | Rialto Islands | 358.1 1698.8 8.6 | 365 |
| `0xc7be77f3f4dbf4fb` | Ammo box, assault rifle · Ammo box · Cigarettes, Redwood | Rockridge | -1283.4 1192.5 4.3 | 3 |
| `0x2a29c9d83a4f048b` | Barbecue · Plastic table · Truck, sack | Rockridge | -1275.6 1206.8 4.0 | 70 |
| `0x837fd95fca7d84a4` | Barbecue · Plastic table · Truck, sack | Rockridge | -1274.4 1210.0 3.9 | 39 |
| `0x4b6d85aad166cfb0` | Barge · Container | Rockridge | -1614.0 692.5 1.9 | 4 |
| `0x07dac9e0173d0285` | Cash machine | Rockridge | -1369.4 802.2 3.7 | 1 |
| `0x6d9149fd56dc19a2` | Cash machine, plain | Rockridge | -1369.4 802.2 3.7 | 2 |
| `0xfbc5f6a8fbd3375a` | Concrete barrier · Work light · Traffic cone | Rockridge | -1661.8 771.4 3.8 | 17 |
| `0x3e75be983a3491df` | Door, house | Rockridge | -1434.6 801.2 6.0 | 9 |
| `0x6c99e3696f90ef26` | Door, house | Rockridge | -1081.0 798.1 3.8 | 9 |
| `0x0c0bfda026da906d` | Door, house · Breakable glass | Rockridge | -1081.0 798.1 3.8 | 13 |
| `0x3e4e32a602ed91e0` | Door, house · Breakable glass | Rockridge | -1434.6 801.2 6.1 | 13 |
| `0xfc88e2619854f4ba` | Glass trolley · Stepladder · Table, metal | Rockridge | -1074.6 942.2 5.3 | 23 |
| `0xe9bff57c102ee96a` | Metal barrier · Police tape, door, cloth · Traffic cone | Rockridge | -1062.8 941.0 6.1 | 56 |
| `0x6285d51f03132e10` | Pallet box · Truck, pallet · Trolley, cage | Rockridge | -1536.2 592.9 2.7 | 41 |
| `0xcde025b18cc3c3c0` | Pallet · Traffic cone · Broom | Rockridge | -1536.3 596.0 2.8 | 13 |
| `0x0724ec2680d12be3` | Piece of scenery | Rockridge | -1340.2 636.7 10.2 | 3 |
| `0x19f04f06f6cea7c4` | Piece of scenery | Rockridge | -1057.2 1142.7 7.4 | 3 |
| `0x751bca398c312631` | Piece of scenery | Rockridge | -1340.2 636.7 10.2 | 3 |
| `0xeba9d253a9ac82a9` | Piece of scenery | Rockridge | -1342.0 700.8 5.0 | 3 |
| `0x6e62817ff5b287e9` | Pile of cash, commercial | Rockridge | -1278.5 1201.4 4.3 | 2 |
| `0x074b6e1bf50c831a` | Roller door, 3 × 2.7 m | Rockridge | -1245.2 991.0 5.1 | 5 |
| `0x2ae11e117050512b` | Roller door, 3 × 2.7 m | Rockridge | -1058.6 1140.5 4.5 | 5 |
| `0x602a1440c9103dba` | Roller door, 3 × 2.7 m | Rockridge | -1058.6 1140.5 4.5 | 5 |
| `0x9eb57880aa3c68b4` | Roller door, 3 × 2.7 m | Rockridge | -1245.2 991.0 5.1 | 5 |
| `0x5d38d6f91eec9aa8` | Roller door, 3 × 2.7 m · Plastic table · Door, metal bars | Rockridge | -1105.5 915.1 5.2 | 136 |
| `0x651bff77bdc2210b` | Roof, pipe | Rockridge | -1433.6 799.2 8.8 | 1 |
| `0xfb20f1df21932be8` | Shell, sport, Elegy · Plastic table · Trolley | Rockridge | -1257.3 1212.2 4.1 | 18 |
| `0x1a73928e7a5ca006` | Sign, cardboard · Basket, flowers · Police tape, door frame, cloth | Rockridge | -1316.0 640.6 2.5 | 41 |
| `0x023f60663db9f400` | Sofa · Desk, wood · Chair | Rockridge | -1384.2 613.7 820.6 | 100 |
| `0x3da9eb3588cae81b` | Stepladder · Pallet, pile · Barrel | Rockridge | -1169.8 1237.1 4.2 | 134 |
| `0x897b13cb67ed1323` | Trolley, cage · Laundry, cart · Truck, sack | Rockridge | -1231.6 1121.9 4.1 | 13 |
| `0x88ac74868254f520` | Trolley, cage · Plastic crate · Keg | Rockridge | -1239.3 1011.9 5.0 | 11 |
| `0x87f76c2133a8d9b7` | Truck, pallet · Laundry, cart · Wheelchair, folded | Rockridge | -1017.1 948.0 4.1 | 16 |
| `0x690e8419e8ebd722` | Wooden crate · Barrel, metal · Plastic crate | Rockridge | -1692.1 783.3 3.8 | 7 |
| `0xb224731dcba8debb` | Balcony | Salton | -1793.6 331.2 4.8 | 1 |
| `0xa55d8239057915c0` | Barrier · Rubbish, litter · Scrap, car | Salton | -1475.5 -549.8 12.6 | 97 |
| `0x0a8d73c22ab3f8a4` | Cardboard box, Sahara · Cardboard box · Cardboard box, flat | Salton | -2163.4 -84.7 9.5 | 42 |
| `0x56d74cfe50101e6b` | Concrete barrier | Salton | -1682.8 351.6 13.4 | 4 |
| `0xe67c440e08de9961` | Concrete barrier · Traffic drum | Salton | -1690.0 347.5 13.5 | 13 |
| `0xc9b949a0ee893112` | Concrete barrier · Traffic drum · Scrap, car | Salton | -1702.8 337.8 13.7 | 129 |
| `0x780c9bb8f87f8852` | Gazebo · Feed bag · Crate, water | Salton | -1783.4 449.3 13.8 | 14 |
| `0x218b66d606bc84a8` | Pallet | Salton | -1811.5 337.9 2.3 | 1 |
| `0xde2a26178cec71ff` | Pallet, pile | Salton | -1957.0 -542.2 4.0 | 2 |
| `0x290282e2f9e32449` | Piece of scenery | Salton | -1971.6 162.2 4.5 | 3 |
| `0x5b29d98b618db912` | Piece of scenery | Salton | -1573.7 -430.5 11.2 | 6 |
| `0xb8b837dc9295ad06` | Piece of scenery | Salton | -1574.9 -429.7 11.2 | 4 |
| `0xc3434c5cc649835c` | Piece of scenery | Salton | -1792.0 328.1 4.2 | 1 |
| `0xd74b02b46b90ea21` | Piece of scenery | Salton | -1610.1 398.9 15.3 | 8 |
| `0x0360241235e1f260` | Road block · Traffic drum · Plastic barrier | Salton | -1812.3 345.8 2.4 | 40 |
| `0x0dfbf76895827051` | Roller door, 3 × 2.7 m | Salton | -1679.4 -13.7 2.3 | 5 |
| `0x67bd36e8802a5a91` | Roller door, 3 × 2.7 m | Salton | -1679.4 -13.7 2.3 | 5 |
| `0x80da308b0bdff057` | Roller door, 3 × 2.7 m | Salton | -1867.0 491.4 2.4 | 5 |
| `0x8c28e12970bddb5a` | Roller door, 3 × 2.7 m | Salton | -1867.0 491.4 2.4 | 5 |
| `0xda8a2c5009227214` | Roof vent | Salton | -1869.2 493.4 6.2 | 1 |
| `0xb0f59c416f5bfdfc` | Route number sign · Speed limit sign · Traffic cone | Salton | -1710.4 343.8 14.4 | 5 |
| `0xbd0a569cd86a1d97` | Rubbish, cardboard, flat · Cardboard box · Rubbish, tyre, debris | Salton | -2427.1 -37.6 9.2 | 52 |
| `0x5d134f846e88f282` | Rubbish, concrete, debris · Traffic cone | Salton | -1573.9 -428.6 10.8 | 20 |
| `0x173ff1824942ec2c` | Sign · Road block · Traffic drum | Salton | -1804.0 306.4 2.3 | 5 |
| `0x4827797ea272c5ee` | Sign, construction site · Traffic drum | Salton | -1733.6 323.8 14.0 | 12 |
| `0xea2b00b374da87b4` | Sign, for sale, garage | Salton | -1820.6 445.7 4.6 | 1 |
| `0x35cc99fe13601723` | Traffic cone | Salton | -1671.3 348.7 13.1 | 13 |
| `0x42ea5e935cc5c94c` | Traffic drum · Rubbish · Rubbish, concrete, debris | Salton | -1683.0 349.7 13.6 | 6 |
| `0x80ab82563e145c1e` | Wooden crate · Wooden crate, vintage | Salton | -1663.0 361.0 13.8 | 17 |
| `0x63fc72b15992cb5f` | Work light | Salton | -1697.0 326.3 3.4 | 2 |
| `0xf5825ae0d6452138` | Work light | Salton | -1697.5 324.3 3.4 | 2 |
| `0xf0aec61cbb3ba0ed` | Chair, camping · Airbed · Cool box | Salton Memorial Island | 756.3 946.5 3.1 | 11 |
| `0xf5c7d97f66d1b7b8` | Sign, for sale, Vice City | Salton Memorial Island | 1115.2 795.0 2.1 | 1 |
| `0x68ab498859cfea8a` | Cardboard box · Drugs, cup · Drugs, commercial, wrapped | Southside | -1702.7 -1968.9 4.5 | 7 |
| `0xa9a3877241566fa4` | Cash machine | Southside | -1772.5 -2203.6 4.3 | 1 |
| `0xe3be30cb2ab7d011` | Cash machine, plain | Southside | -1772.5 -2203.6 4.3 | 2 |
| `0x6518d5fea2f5cd76` | Crate, water · Dumpster, plastic | Southside | -1869.3 -1486.7 3.5 | 3 |
| `0x2fc5fae10d705ac6` | Cup, polystyrene, stack · Drugs, cup · Soda, Sprunk, open can | Southside | -1703.6 -1967.6 3.8 | 17 |
| `0xf09e05a3ca283376` | Fuel, can · Ammo box, assault rifle · Tobacco | Southside | -1705.8 -1950.9 4.5 | 9 |
| `0x31bf9f3ecd1400b1` | Parasol · Rubbish, cardboard · Table | Southside | -1713.1 -2153.2 5.1 | 51 |
| `0x2f0c1be552803db8` | Rubbish, sofa · Chair, camping · Plastic chair | Southside | -1697.9 -1965.7 4.5 | 38 |
| `0xb761ef5c641bbee7` | Rubbish, trash · Truck, pallet · Pallet, pile | Southside | -1730.9 -1820.5 5.0 | 31 |
| `0x099b18db7a281818` | Table · Rubbish, cardboard · Plastic chair | Southside | -1721.7 -2167.0 4.3 | 11 |
| `0x91b9da556f04ca83` | Truck, pallet · Trolley, cage · Rubbish, tyre, pile | Southside | -1730.3 -1820.2 5.0 | 40 |
| `0x8ab9c8b83d1566fd` | Basket · Barrel, plastic · Pallet | Starfish Island | 1002.7 548.5 2.7 | 6 |
| `0xf57f47960ce59a7e` | Champagne, Blêuter'd, cooler · Lotion · Champagne, glass | Starfish Island | 545.7 387.3 2.8 | 5 |
| `0xd77bfc17104da702` | Door, commercial | Starfish Island | 575.4 378.7 7.4 | 23 |
| `0x0c53bfc4e0f00a0a` | Flamingo, inflatable · Alligator, inflatable · Garden hose | Starfish Island | 982.3 492.4 3.8 | 202 |
| `0x6acdc4af6bcc4183` | Flamingo, inflatable · Sun lounger · Gym ball | Starfish Island | 985.0 497.7 3.7 | 28 |
| `0x77cf3adca81b75da` | Garden hose | Starfish Island | 907.4 461.1 3.2 | 2 |
| `0xc8dcf756b9ddbfdb` | Ladder · Work light · Tool | Starfish Island | 609.6 408.1 3.9 | 8 |
| `0x27ee0bedcb090f7f` | Piece of scenery | Starfish Island | 898.5 434.5 3.5 | 1 |
| `0x5325f0e730bf03ec` | Piece of scenery | Starfish Island | 562.4 380.9 9.5 | 1 |
| `0x8268043976ab4cb4` | Piece of scenery | Starfish Island | 898.5 434.3 3.5 | 1 |
| `0xb97e4693b44e9a80` | Piece of scenery | Starfish Island | 1238.1 92.6 4.7 | 3 |
| `0x39321cf398619ea2` | Sliding door · Door, commercial · Glass | Starfish Island | 572.1 378.7 7.8 | 65 |
| `0x7d84ff1bc385314e` | Barrier | Stockyard | -469.9 1940.9 25.0 | 1 |
| `0xd513064c02d2f02e` | Bin bag · Rubbish, cardboard · Rubbish, plastic chair | Stockyard | -346.4 1686.9 2.3 | 7 |
| `0x7382889258b29a16` | Cardboard box, pile · Trolley, flatbed · Pallet, pile | Stockyard | -385.2 1929.5 2.9 | 32 |
| `0x032118c6ccb8eee0` | Cash machine | Stockyard | -72.6 1921.8 2.3 | 2 |
| `0x99db423890e507e0` | Cash machine | Stockyard | -72.6 1921.8 2.3 | 1 |
| `0x37e3d296f139577f` | DJ, desk · Laptop · Mat, entrance | Stockyard | -359.4 1718.3 3.2 | 32 |
| `0x5fd62a788ab5f7c2` | Piece of scenery | Stockyard | -471.2 2026.9 3.0 | 1 |
| `0x9c154c9f8ea8a972` | Piece of scenery | Stockyard | -460.3 1966.1 -3.1 | 11 |
| `0xdcf8f998364ac4b7` | Piece of scenery | Stockyard | -397.7 1921.8 5.5 | 3 |
| `0x3777275d6122e7a6` | Roller door, 3 × 2.7 m | Stockyard | -421.8 2113.3 2.1 | 5 |
| `0xe2fe237b8ba0c6b4` | Roller door, 3 × 2.7 m | Stockyard | -421.8 2113.3 2.1 | 5 |
| `0x791e896cb7928478` | Roof vent | Stockyard | -427.4 2112.0 6.0 | 1 |
| `0x68b0b14b5efa8fba` | Rubbish · Rubbish, rubble | Stockyard | -470.2 1942.1 24.9 | 14 |
| `0xbeb1c3e38422dc9e` | Rubbish, cardboard · Laundromat, cardboard · Oil, container | Stockyard | -421.4 2114.6 2.2 | 22 |
| `0x7ae32d06543a5135` | Sign, for sale, garage | Stockyard | -343.4 1709.1 4.1 | 1 |
| `0x8f179fb99a11ec92` | Trolley, flatbed · Trolley, cage · Rubbish, litter | Stockyard | -419.1 1928.2 2.5 | 35 |
| `0x733b405a4382aa73` | Turn sign, left bend | Stockyard | -469.9 1945.7 26.3 | 3 |
| `0x799fb9e00d158b91` | Bank, tower, glass | Tequesta | -598.8 -942.2 44.5 | 61 |
| `0x1efa8cd10b09dd12` | Barge · Container · Steel | Tequesta | -649.9 -679.5 2.2 | 22 |
| `0xc5f8cfaabce8b9ab` | Bollard | Tequesta | -921.8 -804.7 2.1 | 2 |
| `0x5bdaf49879512931` | Breakable glass | Tequesta | -943.6 -1247.8 11.3 | 20 |
| `0xce4bc657ed84831d` | Cardboard box, flat · Rubbish, litter · Shoe, box | Tequesta | -1040.8 -559.8 29.3 | 49 |
| `0x60969975d9bf099a` | Cash machine | Tequesta | -853.0 -989.9 1.7 | 1 |
| `0x56aa77f2f3b10307` | Cash machine, plain | Tequesta | -853.0 -989.9 1.7 | 2 |
| `0x5dcb25c950ebcd99` | Date palm, medium, lights · Flamingo, inflatable · Pelican, inflatable | Tequesta | -655.1 -797.7 33.4 | 39 |
| `0x68a6e552d3c0359e` | Door, house | Tequesta | -1108.2 -971.4 5.1 | 9 |
| `0x971534b06f66233e` | Door, house · Breakable glass | Tequesta | -1108.2 -971.4 5.1 | 13 |
| `0x45dd7c538d07ef67` | Door, metal bars | Tequesta | -1448.3 -1304.2 5.5 | 9 |
| `0x925a5c98aff3b6d4` | Door, metal bars · Breakable glass | Tequesta | -1452.0 -1304.2 5.5 | 12 |
| `0x39cb4187337463a5` | Door, metal bars · Breakable glass · Rubbish, litter | Tequesta | -1521.0 -701.7 2.8 | 20 |
| `0x4ea967f1c100f53a` | Door, metal bars · Rubbish, litter · Decal, tape | Tequesta | -1520.3 -701.7 2.8 | 13 |
| `0x731f584d0ec8d43b` | Dumpster · Rubbish, fridge · Sofa | Tequesta | -1460.6 -1310.7 2.5 | 58 |
| `0x950af6ddd76d9f0b` | Feather flag, Audacity · Balloon, display · Work light | Tequesta | -609.3 -861.5 2.1 | 17 |
| `0x30343acf76bff6bc` | Feather flag, Audacity · Box, Audacity, pile · Parking | Tequesta | -840.7 -789.3 2.0 | 45 |
| `0xd13d212aecc9904d` | Feather flag, Audacity · Box, Audacity, pile · Parking | Tequesta | -840.3 -788.7 2.0 | 50 |
| `0xf0a740f525152803` | Lobby, door | Tequesta | -942.4 -1248.9 9.4 | 17 |
| `0x471428d2c14cb4c6` | Metal barrier | Tequesta | -888.6 -876.4 2.5 | 6 |
| `0xdfb667404d58a420` | Molotov cocktail · Ammo box, shotgun · Cigarettes, Redwood | Tequesta | -1415.6 -1344.5 2.9 | 4 |
| `0xfb5005df62d45c28` | Parasol · Corner sofa · Table, tennis | Tequesta | -904.4 -854.0 22.3 | 268 |
| `0xcee31a7fdcccd4f3` | Parasol · Scaffolding, screen · Curtain, LED | Tequesta | -903.3 -835.5 27.4 | 723 |
| `0x12d3c8f83f582963` | Piece of scenery | Tequesta | -1420.3 -1363.1 4.6 | 1 |
| `0x161158af287daf50` | Piece of scenery | Tequesta | -602.6 -938.6 43.4 | 6 |
| `0x18926f6c931c7b3c` | Piece of scenery | Tequesta | -602.6 -938.6 43.4 | 6 |
| `0x27a21dd8be2db62b` | Piece of scenery | Tequesta | -893.3 -822.2 70.1 | 2 |
| `0x2fecc2dba060cf76` | Piece of scenery | Tequesta | -964.0 -1239.0 -27.5 | 7 |
| `0x87ffefdc4fdfdd2f` | Piece of scenery | Tequesta | -1420.3 -1363.1 4.6 | 1 |
| `0x8f9f7ad355fcc030` | Piece of scenery | Tequesta | -893.3 -822.2 70.1 | 1 |
| `0x9f8782a619e27d1d` | Piece of scenery | Tequesta | -1451.9 -1329.6 5.3 | 1 |
| `0xc50e0a1835ddd884` | Piece of scenery | Tequesta | -1451.9 -1329.6 5.3 | 1 |
| `0x49bce350462691cc` | Plastic barrier · Traffic drum | Tequesta | -649.0 -698.1 2.1 | 8 |
| `0x138c8ae8293daf37` | Police tape, end, left · Police tape, end, right | Tequesta | -934.0 -1250.7 3.7 | 5 |
| `0xceff00f800f37e19` | Rubbish · TV, boxed · Rubbish, litter | Tequesta | -1437.8 -914.5 11.8 | 20 |
| `0x60f4ff0f2f880b1c` | Scaffolding, set · Pipes, stack · Plywood, stack | Tequesta | -933.5 -938.5 8.0 | 254 |
| `0x643a6d5e31c69e82` | Scaffolding, set · Pipes, stack · Plywood, stack | Tequesta | -933.6 -938.7 8.0 | 280 |
| `0x650b70a00ffb0a1c` | Scaffolding, set · Pipes, stack · Plywood, stack | Tequesta | -933.1 -937.6 8.0 | 282 |
| `0x8d3f13eddbccb692` | Scaffolding, set · Pipes, stack · Plywood, stack | Tequesta | -933.6 -938.7 8.0 | 299 |
| `0xab72e452935acd69` | Scaffolding, set · Pipes, stack · Plywood, stack | Tequesta | -933.9 -940.0 8.0 | 228 |
| `0xbe044d64aed105a4` | Scaffolding, set · Pipes, stack · Plywood, stack | Tequesta | -933.6 -938.7 8.0 | 293 |
| `0x3c1ece94bc686d5f` | Scaffolding, set · Plywood, stack · Basket | Tequesta | -924.1 -920.6 11.0 | 181 |
| `0x130b1343c033e373` | Scaffolding, set · Street light · Stage | Tequesta | -938.9 -948.4 19.5 | 366 |
| `0xfceade496407ee76` | Sign, for sale, Vice City | Tequesta | -1206.3 -1427.1 171.9 | 1 |
| `0x100ae86d18d9da4d` | Sign, for sale, garage | Tequesta | -1401.9 -697.6 4.5 | 1 |
| `0xd99244a19c19ea43` | Sun lounger · Beach bag · Side table, small | Tequesta | -655.5 -790.4 33.4 | 24 |
| `0x995331db4d237540` | Tarp, construction site, pallet · Plywood, stack · Wooden crate | Tequesta | -909.9 -862.3 22.3 | 56 |
| `0x62f55c17d7ac2169` | Wicker chair · Plastic table · Barbecue | Tequesta | -1348.7 -741.0 2.5 | 245 |
| `0xd2ac78ddcc22801d` | Balcony | Tequesta Retreat | -6.3 -973.2 188.8 | 3 |
| `0xcc68a3c890ce8148` | Balcony, side | Tequesta Retreat | 12.9 -944.1 188.8 | 3 |
| `0xb329b30c9ebe4802` | Car lift · Head, sculpture · Foot of a Venus statue | Tequesta Retreat | -7.2 -928.4 164.4 | 647 |
| `0xea067786a8c33a12` | Car lift · Head, sculpture · Foot of a Venus statue | Tequesta Retreat | -7.3 -944.2 166.9 | 586 |
| `0xe761326320c116ae` | Car lift · Roller door, 4.5 × 3 m · Statue, horse | Tequesta Retreat | -6.9 -947.0 164.7 | 219 |
| `0x71ad5eec6f962584` | Ceiling light | Tequesta Retreat | -9.8 -916.6 168.2 | 41 |
| `0x7ef527b7753cd5b6` | Ceiling light · Track light · Ceiling light, recessed | Tequesta Retreat | -0.2 -955.2 170.4 | 44 |
| `0xc433188712a7fb4b` | Cement blocks · Work light · Fence, metal, mesh | Tequesta Retreat | -96.6 -911.2 14.9 | 17 |
| `0x37a6e92e165906c4` | Cladding · Pillar · Ceiling light | Tequesta Retreat | -6.3 -925.8 192.9 | 49 |
| `0x902247831609c4bd` | Crane | Tequesta Retreat | -17.6 -910.3 116.6 | 11 |
| `0x0568a775b8bf4734` | Equipment, box | Tequesta Retreat | -2.1 -939.6 198.3 | 1 |
| `0xbad7b7fd0a48067a` | Fireplace, debris · Globe, lamp · Track light | Tequesta Retreat | -13.8 -937.0 184.6 | 41 |
| `0x2ef8c283b152ca14` | Flat · Cladding · Statue | Tequesta Retreat | 7.2 -938.6 188.5 | 95 |
| `0xce536a586562ebe5` | Flat · Cladding · Statue | Tequesta Retreat | -16.6 -937.9 192.9 | 44 |
| `0x95a8d536104895a9` | Flat · Floor lamp · Hanging lamp | Tequesta Retreat | 2.9 -933.4 189.6 | 363 |
| `0x8cfa032bfaf7b97d` | Fridge, door, flat · Pillar · Sink, gunmetal | Tequesta Retreat | 2.9 -923.0 185.9 | 245 |
| `0x05343ccfa7a016ce` | Glass | Tequesta Retreat | -6.4 -973.9 188.5 | 58 |
| `0x1c80e7008a6a66c1` | Glass | Tequesta Retreat | -9.8 -914.5 188.4 | 50 |
| `0x371a952a56413508` | Glass | Tequesta Retreat | 8.0 -923.4 193.4 | 52 |
| `0x3e820341c4d39160` | Glass | Tequesta Retreat | -11.4 -931.8 190.3 | 10 |
| `0x5c6a3afa4ee2148c` | Glass | Tequesta Retreat | 7.8 -920.5 183.5 | 10 |
| `0xa01afff13a558427` | Glass | Tequesta Retreat | 8.1 -925.7 193.4 | 9 |
| `0xb5864055fc84968d` | Glass | Tequesta Retreat | 5.7 -968.0 188.5 | 58 |
| `0xd366b70db5d0dbdc` | Glass | Tequesta Retreat | -19.7 -914.6 183.4 | 17 |
| `0xdd1055dc5be0943e` | Glass | Tequesta Retreat | 6.7 -968.1 188.4 | 36 |
| `0xe7c149b03bf2a9fb` | Glass | Tequesta Retreat | 12.4 -943.8 188.4 | 93 |
| `0xf8dafc279f945e40` | Glass | Tequesta Retreat | -19.1 -951.3 188.4 | 154 |
| `0xd1806b35f1df7882` | Grill · Scaffolding · Tarp, construction site, pallet | Tequesta Retreat | -5.9 -943.6 188.4 | 695 |
| `0x6318d63dc23aeb43` | Group of rocks · Rubbish · Sun lounger | Tequesta Retreat | -40.7 -899.7 34.4 | 74 |
| `0xc48d3ef72184a6af` | Hanging lamp · Chair · Side table, marble | Tequesta Retreat | -6.0 -919.7 192.3 | 45 |
| `0x28ec39de8767e334` | Helipad | Tequesta Retreat | -20.3 -905.0 165.0 | 8 |
| `0x9844a1d707567f28` | Large · Globe, lamp · Candle, glass, lantern | Tequesta Retreat | -6.3 -936.8 179.5 | 22 |
| `0xc2ba4d731b50089b` | Large, end · Globe, lamp · Candle, glass, lantern | Tequesta Retreat | -6.3 -936.8 179.5 | 22 |
| `0x3745c785f9750be7` | Lift cabin · Cladding · Treadmill, gym | Tequesta Retreat | -1.9 -968.6 186.3 | 92 |
| `0x5f4b749b3dcaf55b` | Lift cabin · Light box · Pillar | Tequesta Retreat | -8.2 -919.9 166.9 | 346 |
| `0xbca8f10767b41926` | Lift cabin · Sun lounger · Viewing scope, flat | Tequesta Retreat | -10.3 -914.4 188.3 | 138 |
| `0x02f85b8dc9ab0cc4` | Lift door · Studio, softbox · Floor lamp, tube | Tequesta Retreat | -3.3 -966.2 164.2 | 107 |
| `0x7c341e83ac0037bd` | Lift door · TV · Globe, lamp | Tequesta Retreat | -13.1 -934.0 187.4 | 28 |
| `0x0e8bd9d6e403a657` | Light | Tequesta Retreat | -9.0 -964.9 184.3 | 30 |
| `0xbe392d423f55077b` | Light box · Cargo, military · Metal shelf | Tequesta Retreat | -6.5 -921.9 165.9 | 358 |
| `0xbb69eaa66c379c19` | Light box · Ring light, large · Lift door | Tequesta Retreat | -7.8 -923.9 167.4 | 251 |
| `0x3a2f7669d439d3ce` | Locker · Ceiling, flat · Lift door | Tequesta Retreat | 0.9 -954.8 186.5 | 530 |
| `0xc6b2bae31c609344` | Parasol · Sun lounger · Potted plant, mixed plants, small | Tequesta Retreat | -46.0 -892.9 34.2 | 107 |
| `0x987388e7f0e15c86` | Penthouse, door frame · Door | Tequesta Retreat | -13.6 -953.5 183.3 | 13 |
| `0x34e78dfc8f3d7b08` | Penthouse, door frame · Penthouse, door · Door | Tequesta Retreat | -13.2 -956.7 180.3 | 60 |
| `0x5c578970d6a7f8e0` | Pergola · Sculpture, hand · Cladding | Tequesta Retreat | -3.9 -953.2 167.3 | 331 |
| `0x02091b0f7ce15a05` | Piece of scenery | Tequesta Retreat | -5.1 -965.1 185.3 | 12 |
| `0x1c4de87dbac1588f` | Piece of scenery | Tequesta Retreat | -6.3 -971.6 190.7 | 16 |
| `0x2d96ece1f1d0e944` | Piece of scenery | Tequesta Retreat | -5.1 -943.9 189.9 | 3 |
| `0x5e20fb08f94e57db` | Piece of scenery | Tequesta Retreat | -5.7 -973.7 164.8 | 10 |
| `0x628cf0cd33c35619` | Piece of scenery | Tequesta Retreat | -14.6 -907.6 163.1 | 1 |
| `0x6d8c7ce9796ed61f` | Piece of scenery | Tequesta Retreat | 11.0 -932.0 185.3 | 5 |
| `0xa506117386519d9e` | Piece of scenery | Tequesta Retreat | -5.7 -965.8 185.3 | 11 |
| `0xaa5403af5b27b55f` | Piece of scenery | Tequesta Retreat | -19.4 -939.6 190.3 | 9 |
| `0xe100e61cc8b2b9fd` | Piece of scenery | Tequesta Retreat | 3.8 -927.5 187.9 | 13 |
| `0xf23fe7da18ef4828` | Piece of scenery | Tequesta Retreat | -10.5 -903.7 164.8 | 16 |
| `0xff40518b7ad33fd1` | Piece of scenery | Tequesta Retreat | 11.0 -932.0 185.3 | 5 |
| `0x7d9f44ca806aec0d` | Rubbish · Flat · Floor lamp | Tequesta Retreat | 4.7 -938.1 189.2 | 196 |
| `0x373922273daa1b8d` | Rubbish · Hanging lamp · Chair | Tequesta Retreat | -6.0 -919.0 183.6 | 56 |
| `0xec4b598032b75620` | Rubbish · Office desk · Large | Tequesta Retreat | -1.9 -952.5 186.0 | 114 |
| `0xb6c70b9dda215269` | Rubbish · Rubbish, litter · Watermelon | Tequesta Retreat | 3.4 -928.4 184.8 | 55 |
| `0x8dcdc8eb566cff08` | Rubbish · Wall, sculpture, damaged · Rubbish, concrete, debris | Tequesta Retreat | -10.9 -944.8 183.5 | 63 |
| `0x63c3b6777691b131` | Rubbish, cardboard, flat · Water cooler bottle · Cardboard box, Sahara | Tequesta Retreat | 127.1 -533.0 16.3 | 35 |
| `0xc71a621f5cdb3827` | Rubbish, rubble · Ceiling light | Tequesta Retreat | -8.2 -917.5 168.2 | 43 |
| `0x7b9d4abe40deb15f` | Rubble, group, small · Scaffolding · Scaffolding, set | Tequesta Retreat | -136.9 -886.1 151.9 | 166 |
| `0xd0ed49ff3e5d5030` | Scaffolding · Table, paints · Table | Tequesta Retreat | -157.2 -916.0 151.9 | 18 |
| `0x9338cc39a1c57f67` | Security camera | Tequesta Retreat | -11.1 -915.1 187.3 | 1 |
| `0xa1c66fd4a8aee8e5` | Statue · Ceiling light | Tequesta Retreat | -9.0 -916.5 167.3 | 85 |
| `0x892e79d5a1ce58e6` | Statue · Glass | Tequesta Retreat | -18.4 -915.1 183.4 | 58 |
| `0x3bdfead9ec8f5958` | Statue · Sofa · Coffee table | Tequesta Retreat | 10.8 -944.5 191.7 | 42 |
| `0xb3f63c410d9d641a` | Statue · Sofa · Coffee table | Tequesta Retreat | 12.1 -948.7 188.8 | 23 |
| `0x91466c1dab2a9daf` | Statue · Sun lounger · Coffee table | Tequesta Retreat | -11.4 -963.1 190.3 | 66 |
| `0x18e729166a745c56` | Statue · Table, paints · Stepladder | Tequesta Retreat | -18.6 -923.8 185.3 | 291 |
| `0x6c21806a6becf2a8` | Statue, lion · Pillar · Wall, sculpture | Tequesta Retreat | -12.7 -943.9 185.3 | 25 |
| `0xa577fb1cf1bdfb90` | Stool · Light | Tequesta Retreat | 3.5 -923.0 185.3 | 13 |
| `0x2e6fca9ac368aa23` | Studio, softbox · Floor lamp, tube · Trolley, flatbed | Tequesta Retreat | -2.9 -966.3 163.4 | 88 |
| `0x480c4493cdd6a861` | Stuffed animal, flat · Hanging lamp · Chair | Tequesta Retreat | -6.2 -919.6 188.5 | 75 |
| `0xb65e4b076b6edc7d` | Stuffed animal, flat · Hanging lamp · Potted plant, orchid | Tequesta Retreat | -8.4 -919.0 183.8 | 123 |
| `0xd9a103c220ddfb34` | Sun lounger · Beacon · Cushion | Tequesta Retreat | -11.1 -915.1 187.3 | 158 |
| `0x0d0e89b0cc84dea1` | Sun lounger · Coffee table · Candle, glass, lantern | Tequesta Retreat | 12.2 -948.3 183.3 | 4 |
| `0xf6759c9eaa2b20dd` | Sun lounger · Coffee table · Helipad | Tequesta Retreat | -13.9 -963.9 192.3 | 41 |
| `0x9474d037c318d660` | Sun lounger · Table · Sofa | Tequesta Retreat | -25.8 -903.4 131.3 | 32 |
| `0xbaeb40be965e8237` | Sun lounger · Table · Sofa | Tequesta Retreat | -26.2 -904.6 127.9 | 27 |
| `0x9e19fdc98a9fd584` | TV · Globe, lamp · Track light | Tequesta Retreat | -12.4 -935.1 187.4 | 24 |
| `0x79c751b8346dc335` | Table, modern · Stool · Candle, glass, lantern | Tequesta Retreat | 11.5 -924.2 183.3 | 17 |
| `0xf4d3c92b9ab76498` | Table, modern · Stool · Candle, glass, lantern | Tequesta Retreat | 11.3 -924.1 183.4 | 20 |
| `0x5f46ec1917369272` | Tower crane | Tequesta Retreat | -90.9 -868.2 207.7 | 1 |
| `0xc0515161cce31b42` | Tower crane | Tequesta Retreat | -8.3 -849.9 165.2 | 2 |
| `0xc9b9dc664910c1a2` | Tower crane | Tequesta Retreat | -90.9 -868.2 207.7 | 1 |
| `0xcf58f8ae5d6d0b50` | Tower crane · Tower crane, collar | Tequesta Retreat | -90.9 -868.2 187.8 | 3 |
| `0x283bc2e410ffe1c9` | Tower crane, distant version | Tequesta Retreat | -90.9 -868.2 207.7 | 1 |
| `0xa2a78db121608976` | Treadmill, gym · Bike · Track light | Tequesta Retreat | -2.4 -966.0 186.3 | 37 |
| `0x7770c0eaf9203ae3` | Tree · Fridge, cold room · Flat | Tequesta Retreat | 1.4 -939.1 187.3 | 2166 |
| `0xa275fb05185d0117` | Tree · Grill · Cladding | Tequesta Retreat | -9.1 -934.2 187.5 | 238 |
| `0x84eb3dc1d9dd3f79` | Tree · Sofa · Table, marble | Tequesta Retreat | -15.1 -927.8 183.9 | 145 |
| `0x3eeb2b887cb7770f` | Tree, damaged · Rubbish · Sofa | Tequesta Retreat | -14.9 -926.9 183.6 | 177 |
| `0xb5220473dd2b8aed` | Turntable · Champagne, Blêuter'd, cooler · Plate, stack | Tequesta Retreat | -8.5 -918.9 183.8 | 15 |
| `0x02ceb1e1ca5b389a` | Valkyrie, damaged · Rubbish · Lift | Tequesta Retreat | -106.2 -917.2 14.9 | 298 |
| `0xd5daa5ccc2094064` | Weight, rack · Towel, pile · Glass | Tequesta Retreat | -6.4 -971.7 185.2 | 62 |
| `0xf0e16cd7a29bb200` | Concrete barrier | Three Toe Lake | -3692.0 -526.5 10.6 | 53 |
| `0x788bc451d47a9dac` | Pallet box | Three Toe Lake | -3285.7 -11.2 3.8 | 3 |
| `0x00c9550e0366a0e7` | Concrete barrier · Plastic barrier | VCIA | -2378.8 -917.4 4.0 | 19 |
| `0x8d9efe17977705fc` | Loader, air cargo container · Stepladder · Air cargo container | VCIA | -2110.8 -1162.0 4.1 | 110 |
| `0xa103d82b94c3c5d8` | Loader, air cargo container · Trailer, stairs · Baggage loader | VCIA | -2080.5 -1222.5 4.3 | 56 |
| `0x32cb5ec21699152b` | Trailer, stairs · Traffic cone · Bollard | VCIA | -2134.3 -1124.3 4.1 | 55 |
| `0x9d6ec7eb4f85351b` | Drugs, commercial, cocaine, wrapped | Vespucci Island | 477.5 1204.3 2.7 | 2 |
| `0x01e9d6db9fb3868f` | Molotov cocktail · Cigar box, Macizo · Pills, commercial, bottle | Vespucci Island | 478.8 1204.9 10.4 | 3 |
| `0xf1e6312fb659c211` | Parasol · Sofa · Wicker chair | Vespucci Island | 475.9 1208.7 2.8 | 53 |
| `0x7ae3b735c3b62a49` | Piece of scenery | Vespucci Island | 477.7 1207.9 5.3 | 3 |
| `0xc07e87a74b10f77a` | Sofa · Wicker chair · Sun lounger | Vespucci Island | 476.4 1208.4 5.9 | 46 |
| `0x7ad8c198d7b0cb03` | Champagne, Blêuter'd, cooler · Tray, waiter · Pitcher | Vice Beach | 1487.5 1330.8 43.9 | 73 |
| `0x4e0b6a8c6df22f7c` | Picnic table · Garden gnome | Vice Beach | 1463.5 845.2 6.7 | 5 |
| `0x5349751504f945cc` | Piece of scenery | Vice Beach | 1485.4 838.3 6.9 | 2 |
| `0x475cacf999271bf9` | Rubbish | Vice Beach | 1135.3 1413.3 5.3 | 3 |
| `0x2aac0c13d2d1daec` | Rubbish · Rubbish, litter · Air freshener | Vice Beach | 1142.2 1423.1 5.9 | 9 |
| `0x289bee1d1c18ce04` | Rubbish · Scrap, car, fender · Wheel, muscle | Vice Beach | 1151.9 1429.9 6.0 | 16 |
| `0xc41c4b0fa2beb484` | Coat rack · Bin bag · Bin | Vinewood Beach | 643.8 3884.7 5.1 | 17 |
| `0xc94348d3dec5868b` | Gazebo · Parasol, beach · Sun lounger, bed | Washington Beach | 2184.8 1583.2 2.0 | 1686 |
| `0xde69c41fb8410fa7` | Path light | Washington Beach | 2039.5 1958.8 2.0 | 14 |
| `0xba54da10f377a24b` | Chair, camping · Gun case · Bag, empty, duffle bag | Washington Island | 1602.7 2542.9 194.6 | 8 |
| `0x4aa26c5034ec53f8` | Gazebo · Feather flag, Top Fun · Plastic table | Washington Island | 1345.6 2239.3 4.6 | 53 |
| `0x15ee3586f3a8bb26` | Gazebo · Parasol, beach · Sun lounger, bed | Washington Island | 1648.6 2657.2 1.2 | 713 |
| `0x10c9bb39849c7f44` | Gun case · Backpack · Food box, burger | Washington Island | 1481.8 2616.5 137.1 | 18 |
| `0x78e1431f443d4dcb` | Road block · Traffic drum · Traffic cone | Washington Island | 1582.0 2135.6 6.8 | 50 |
| `0x117a7ad962506d82` | Sign, for sale, garage | Washington Island | 1508.2 2051.4 6.9 | 1 |
| `0xa5a59dcdb36f2b27` | Sign, wet floor · Luggage · Towel, roll | Washington Island | 1675.2 2319.7 73.1 | 10 |
| `0x6a302f0faf06a9be` | Air cargo · Box of vegetables, orange, pile · Beer, stock | Waxman Island | 1291.6 -31.9 1.7 | 16 |
| `0xc922235d8e3f6b77` | Air cargo · Pallet box · Truck, pallet | Waxman Island | 248.8 -304.1 3.9 | 14 |
| `0xdf2de6a6a072e140` | Beach bag · Shopping bag · Bag, beach | Waxman Island | 568.0 348.3 3.9 | 118 |
| `0x8adb1c5bc9364eca` | Boat, Bombora · Cargo, military · Crate, military | Waxman Island | 1095.0 -34.9 4.0 | 73 |
| `0x1ec7d417f0ddad13` | Broom · Beer, Lavazas, pack · Cleaning product, spray | Waxman Island | 298.5 -285.1 36.8 | 33 |
| `0xec1f7a1cf42fd30b` | Hammer · Beer, Patriot, open bottle · Beer, Stronzo, open bottle | Waxman Island | 1119.5 -42.1 4.0 | 12 |
| `0x57c9034e6b2bedeb` | Lift · Cable drum · Trailer, gas | Waxman Island | 1149.5 1.9 4.8 | 6 |
| `0xdc1251782dbb1e76` | Pallet box · Truck, pallet · Pallet, bag | Waxman Island | 1313.6 -93.0 1.3 | 10 |
| `0xce4063d8e0078d57` | Pallet · Cocaine, bale | Waxman Island | 1101.3 -71.6 4.4 | 51 |
| `0xae7c2fe0638faa64` | Piece of scenery | Waxman Island | 443.3 -278.9 10.6 | 4 |
| `0xe7e4485b70e63005` | Piece of scenery | Waxman Island | 1135.4 53.1 1.1 | 2 |
| `0xe880384279f681b5` | Piece of scenery | Waxman Island | 391.5 -320.8 7.6 | 2 |
| `0xcfdc0726057c1778` | Rolling scaffold · Garden hose · Trolley, cage | Waxman Island | 424.8 -306.8 39.8 | 67 |
| `0xe57a0433349cff9c` | Rolling scaffold · Stepladder · Cleaning, trolley | Waxman Island | 402.4 -321.0 9.4 | 67 |
| `0x6daaea65d4ec6394` | Sofa · Potted plant, ZZ plant · Empty concrete planter, square | Waxman Island | 425.9 -302.1 39.8 | 45 |
| `0xe9b0c2788ab3f9e6` | Yacht, bridge, control · Sofa · Potted plant, yucca | Waxman Island | 1276.1 -17.7 4.1 | 248 |
| `0x206c0baba35b6190` | Yacht, seat · Potted plant, areca palm, small · Potted plant, areca palm | Waxman Island | 1285.3 -31.6 5.0 | 683 |

## Towns

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `tw10_02b_ec_yardsale01` | Yard sale | Gellhorn | -6521.9 2960.1 4.2 | 142 |
| `tw10_03_bowling_active` | Bowling alley, back yard | Port Gellhorn | -6362.2 3223.4 4.5 | 84 |
| `tw10_04d_koltvangarage_active` | Kolt gang garage, working | Port Gellhorn | -6510.3 3548.7 4.5 | 81 |
| `tw10_07b_crimescene` | Crime scene | Port Gellhorn | -6363.0 4324.4 13.2 | 2 |
| `tw10_07b_crimescene_02` | Crime scene, second part | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw10_07b_crimescene_broken` | Crime scene, broken glass | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `tw2_05_camino_01` | Camino, part 1 | Hamlet | -2591.4 -3175.4 10.7 | 3 |
| `tw2_05_camino_03` | Camino, part 3 | Hamlet | -2591.4 -3175.3 10.8 | 3 |
| `tw2_11_flip_clean` | House for sale, clean | Hamlet | -2879.0 -3323.5 6.6 | 38 |
| `tw2_14_junkyard_active` | Junkyard, in business | Hamlet | -2496.1 -3354.1 9.2 | 80 |
| `tw2_17_stuntjump05_ramp` | Stunt jump ramp | Boone Speedway | -2850.6 -3505.6 4.2 | 3 |
| `tw2_20_precinct_damaged` | Police station, damaged | Hamlet | -2651.1 -3518.3 12.7 | 3 |
| `tw2_20_precinct_intact` | Police station, intact | Hamlet | -2650.1 -3518.4 15.6 | 3 |
| `tw3_05_ec_jasonluciacarving_01` | Jason and Lucia's carving 1 | Ambrosia | -3354.6 4244.5 34.4 | 1 |
| `tw3_05_ec_jasonluciacarving_02` | Jason and Lucia's carving 2 | Ambrosia | -3354.6 4244.5 34.4 | 1 |
| `tw3_08_clubhouse_active` | Clubhouse, in business | Ambrosia | -3012.3 3954.1 21.2 | 46 |
| `tw3_08_clubhouse_cooldown` | Clubhouse, afterwards | Ambrosia | -3010.1 3956.6 21.3 | 11 |
| `tw3_09_billy_foodtrucks_closed` | Food trucks, closed | Ambrosia | -2981.4 4610.6 25.2 | 4 |
| `tw3_09_billy_foodtrucks_open` | Food trucks, open | Ambrosia | -2981.8 4609.2 25.0 | 3 |
| `tw3_23_carwash_active` | Car wash, in business | Ambrosia | -2773.9 4071.7 22.7 | 114 |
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
| `0x78679ee561edd254` | Jump ramp, 10° · Rubbish, tyre · Rubbish, tyre, pile | Ambrosia | -2971.0 4707.8 23.4 | 212 |
| `0x797b106f0e9f4266` | Lift, cherry picker · Track barrier · Plastic barrier | Ambrosia | -2886.0 4719.4 23.2 | 95 |
| `0xd85c2bdb8c149660` | Metal barrier · Police tape, door frame, cloth · Police tape, end, right | Ambrosia | -2973.2 4603.5 23.5 | 20 |
| `0xa0122d48735fb75f` | Picnic table · Garden hose · Bin | Ambrosia | -3007.3 4638.1 24.2 | 21 |
| `0x0b6ee1f2975586b0` | Piece of scenery | Ambrosia | -2933.9 4809.0 23.3 | 3 |
| `0x1a5c66aba87818f1` | Piece of scenery | Ambrosia | -2962.6 4722.7 28.1 | 3 |
| `0x21e7574dbe4ffd05` | Piece of scenery | Ambrosia | -2955.4 4721.7 27.3 | 3 |
| `0x46abbaf44738f258` | Piece of scenery | Ambrosia | -2776.0 4058.3 27.6 | 3 |
| `0x7f32c183dcc14aa4` | Piece of scenery | Ambrosia | -3028.2 3960.2 28.7 | 2 |
| `0xa0e50cd9b86ada7b` | Planks, wood · Repeatable piece, wood | Ambrosia | -3084.0 4141.8 24.2 | 5 |
| `0x99f7aef54809e990` | Racing tent · Cabin, portable · Racing tent, cheques | Ambrosia | -2959.6 4709.7 23.2 | 83 |
| `0xf3c81dfcbf487258` | Racing tent · Lift, cherry picker · Bleachers | Ambrosia | -2960.3 4719.5 23.3 | 280 |
| `0xee744255552ef0ac` | Rubbish, litter · Torn paper · Envelope | Ambrosia | -2740.1 4560.6 22.7 | 28 |
| `0xcf9ff1c2beaf3147` | Sign, for sale, Vice City | Ambrosia | -2668.9 4033.6 23.4 | 1 |
| `0x3976402c0d155624` | Sign, for sale, garage | Ambrosia | -2920.6 4218.2 24.7 | 1 |
| `0x571057c18369f454` | Sign, for sale, garage | Ambrosia | -2677.1 4029.4 25.3 | 1 |
| `0xc0d7122dbf13a156` | Trolley · Barrel, plastic · Pallet | Ambrosia | -2776.1 4071.7 22.9 | 43 |
| `0xc2c22944cdf7189a` | Gazebo · Table, display, cloth · Chair, metal | Belville | -1267.7 2712.6 10.6 | 10 |
| `0x6a1fa1ff4f7d584f` | Paper roll | Belville | -1016.7 2914.6 10.1 | 3 |
| `0x555c6a20c62edbb1` | Piece of scenery | Big Pine | -5310.8 -1999.6 0.7 | 1 |
| `0x0ea0dae2832e909c` | Container · Feather flag, grease, national · Feather flag, Boone, speedway | Boone Speedway | -3096.6 -3346.1 5.1 | 156 |
| `0x1ab50ba1114cca6b` | Container · Feather flag, grease, national · Feather flag, United States | Boone Speedway | -3096.6 -3409.2 7.2 | 125 |
| `0x83f484fd2b85da37` | Crate, water · Wooden crate · Keg | Boone Speedway | -3065.6 -3550.0 7.7 | 7 |
| `0x4695a581c9fc05ec` | Feather flag, oil · Feather flag, repair · Rubbish, tyre | Boone Speedway | -3120.0 -3434.5 5.8 | 21 |
| `0x57bf2809b9ac3204` | Can, energy drink · Hatch · Drug, bag, empty | Capri | -6843.8 -60.0 7.5 | 16 |
| `0x260ef7982b045206` | Dumpster · Bin bag · Cardboard box | Capri | -6827.0 -3.0 8.6 | 5 |
| `0x69aba431af282de8` | Hatch | Capri | -6839.8 -63.6 7.5 | 1 |
| `0x0113b458038c2f78` | Portable toilet · Cement, bags | Capri | -6982.3 -128.9 5.3 | 3 |
| `0x98b11ce0665939a5` | Sign, for sale, garage | Capri | -6835.6 13.6 10.5 | 1 |
| `0xbc22ebc8f7a127ab` | Air conditioner | Grassrivers | -4573.4 -2932.1 6.9 | 1 |
| `0x3474217908a220ee` | Ammo box, pistol · Pile of cash, commercial, used · Cash, commercial, roll | Grassrivers | -4990.4 -2569.5 2.4 | 3 |
| `0x93960b33278cea23` | Parasol · Crate, military · Wooden crate | Grassrivers | -4582.4 -2926.8 2.1 | 168 |
| `0x9f992cbc77591436` | Parasol · Table, ornate · Sun lounger | Grassrivers | -4586.1 -2926.0 1.6 | 96 |
| `0x6afca55267d0977a` | UFO, nuclear · UFO · UFO, planet | Grassrivers | -5100.3 -2428.4 150.0 | 317 |
| `0xa7fabacfed915cda` | Bench | Hamlet | -2692.6 -2946.5 11.0 | 1 |
| `0x0820b02660df81f5` | Bollard | Hamlet | -2645.4 -3512.6 8.1 | 1 |
| `0x9fe690e583c8ec4d` | Bollard | Hamlet | -2645.5 -3512.6 10.6 | 2 |
| `0x1f29f1187c8fc204` | Carport · Canopy, metal · Front porch | Hamlet | -2883.7 -3323.1 6.5 | 30 |
| `0x623029635032fb76` | Chair, wood · Plastic chair · House mailbox | Hamlet | -2873.3 -3339.5 6.4 | 10 |
| `0xad1f32c184a5adf5` | Fence, wood, board | Hamlet | -2607.7 -3134.3 8.2 | 3 |
| `0x34da1cacb9b8ca12` | Fuel, can · Bag, commercial, first aid kit · Ammo box, shotgun | Hamlet | -2494.9 -3354.5 9.8 | 15 |
| `0x1cf196a7a8954481` | Piece of scenery | Hamlet | -2479.0 -3232.7 12.9 | 3 |
| `0x395b01426aeecb07` | Piece of scenery | Hamlet | -2488.5 -3374.9 10.6 | 1 |
| `0x429308ba22120f4d` | Piece of scenery | Hamlet | -2513.6 -3606.9 6.8 | 3 |
| `0x4e3929a3d6b60b5b` | Piece of scenery | Hamlet | -2599.2 -3592.1 8.2 | 1 |
| `0x5d94f76d22980907` | Piece of scenery | Hamlet | -2594.4 -3583.9 8.2 | 1 |
| `0xc17437807cdd4020` | Piece of scenery | Hamlet | -2597.0 -3588.0 8.2 | 1 |
| `0xdfbb434451139e84` | Piece of scenery | Hamlet | -2590.0 -3566.5 8.2 | 1 |
| `0xefd52e47417eed86` | Piece of scenery | Hamlet | -2486.0 -3375.1 10.6 | 1 |
| `0xb3c2d8f7ed7bda5c` | Rubbish · Bag, construction site · Paint, tub | Hamlet | -2670.9 -3215.6 5.7 | 14 |
| `0x840caa2f4fa58ee4` | Rubbish · Dumpster, scrap · Rubbish, scrap | Hamlet | -2867.5 -3334.8 6.6 | 25 |
| `0xd44a5a5a3da257c5` | Rubbish · Rubbish, tyre, pile · Dumpster, scrap | Hamlet | -2872.1 -3338.0 6.5 | 146 |
| `0x3f853408c26c5664` | Rubbish, cardboard, flat · Poster, tube · Rubbish, polystyrene | Hamlet | -2548.9 -3010.4 11.3 | 38 |
| `0x9d25e00bf851f118` | Rubbish, tyre, pile · Truck, sack · Chair, camping | Hamlet | -2496.1 -3352.2 9.1 | 105 |
| `0xa6bbecb2b54feb60` | Satellite dish · Dumpster, scrap · Cement, bags | Hamlet | -2870.6 -3338.9 6.5 | 51 |
| `0x0b699dadfb1f3f09` | Sign, construction site · Plastic barrier · Traffic drum | Hamlet | -2624.4 -3502.1 8.0 | 23 |
| `0x9c7ced7f438fe16a` | Sign, construction site · Plastic barrier · Traffic drum | Hamlet | -2622.5 -3500.2 8.1 | 22 |
| `0x895db50770776077` | Sign, for sale | Hamlet | -2727.7 -3560.7 6.1 | 1 |
| `0xd22fa29563c7e1ed` | Sign, for sale, garage | Hamlet | -2349.6 -3423.1 10.3 | 1 |
| `0x0bcd0ace02b68f8c` | Sign, home for sale, Caminos | Hamlet | -2669.2 -3208.8 5.7 | 1 |
| `0xa5ed5eee079b8505` | Tarp, construction site, pallet · Dumpster · Portable toilet | Hamlet | -2663.8 -3437.7 7.7 | 57 |
| `0x71ea8ed20291fc0e` | Tool · Planks, wood · Tarp | Hamlet | -2664.0 -3218.7 5.9 | 41 |
| `0xde579f9be9b83b54` | Truck, sack · Chair, metal · Plastic crate | Hamlet | -2944.2 -2663.7 8.1 | 15 |
| `0x9a2f564c8568ac40` | Truck, sack · Rubbish, litter · Chair, metal | Hamlet | -2944.1 -2663.5 8.2 | 7 |
| `0xd08ecec665cd87c0` | Ammunition · Body armour · Bag, commercial, first aid kit | Port Gellhorn | -6855.7 3984.1 14.1 | 62 |
| `0xc9dd524a9b12d7fe` | Barrel | Port Gellhorn | -6532.5 4291.7 3.2 | 5 |
| `0xd3496bee8448279d` | Barrel, metal | Port Gellhorn | -6421.8 3355.6 3.9 | 3 |
| `0x52888101168b589c` | Cash, counter · Cash, commercial, roll · Lighter | Port Gellhorn | -6855.3 3980.6 16.9 | 12 |
| `0xe4bcfb352a1fc677` | Cigarettes, Redwood | Port Gellhorn | -6347.7 4307.4 12.0 | 1 |
| `0x4e9e30064a446d8f` | Cigarettes, Redwood · Pills, commercial, bottle | Port Gellhorn | -6359.5 3227.1 5.2 | 4 |
| `0x928fe00e8edf4ade` | Container | Port Gellhorn | -6170.3 3972.2 21.9 | 1 |
| `0xc3c6883c4aa8cac6` | Cool box · Cigarettes, Redwood | Port Gellhorn | -6337.0 4330.4 12.2 | 2 |
| `0xb2514b8758ea3416` | Devanity car · Wreck, Blista | Port Gellhorn | -6540.1 3930.3 9.1 | 2 |
| `0x35c359f7f790afc0` | Dumpster | Port Gellhorn | -6478.4 3573.6 4.5 | 1 |
| `0x635713d82b55cbca` | Dumpster | Port Gellhorn | -6478.2 3571.7 4.5 | 1 |
| `0xb2b678998099f5fd` | Dumpster · Dumpster, scrap · Rubbish | Port Gellhorn | -6548.5 3719.7 9.5 | 51 |
| `0x16af255986611ff2` | Dumpster · Rubbish, scrap · Metal barrier | Port Gellhorn | -6414.7 3319.7 4.0 | 50 |
| `0xf337fd3b823c5899` | Fence, wood, board · Barrel, crushed | Port Gellhorn | -6520.0 4343.9 2.0 | 2 |
| `0x6a23c36428f0ef96` | Fence, wood, board · Repeatable piece, wood · Rubbish, debris | Port Gellhorn | -6507.0 4298.6 8.2 | 8 |
| `0x6ef17ddd1900a22a` | Fence, wood, board · Sawhorse · Toolbox | Port Gellhorn | -6595.2 4255.0 3.0 | 4 |
| `0xa35ebd706dd4d5cf` | First aid kit · Cigarettes, Redwood · Pills, commercial, bottle | Port Gellhorn | -6568.7 4326.4 2.9 | 4 |
| `0xf3a3213692317552` | Gas tank · Fuel, can | Port Gellhorn | -6353.8 4322.6 11.2 | 3 |
| `0x3fc2edbc645a277a` | Gazebo · Pallet, pile · Plastic crate | Port Gellhorn | -6568.0 4306.9 2.4 | 182 |
| `0x6544702d2d229769` | Injector pen · Pills, commercial, bottle | Port Gellhorn | -6354.4 4330.1 12.4 | 2 |
| `0x47b8b144fe1f31a6` | Molotov cocktail · Cigarette, packet, open · Pills, commercial, bottle | Port Gellhorn | -6485.9 3567.0 5.4 | 4 |
| `0x54b219ad9d8efedd` | Oil, Grease Nation · Car, commercial, battery | Port Gellhorn | -6337.5 4320.2 11.2 | 2 |
| `0x530a9fc38721e46f` | Pallet, broken · Rubbish, litter · Cardboard box, fruit | Port Gellhorn | -6768.9 4104.6 1.6 | 41 |
| `0xaf31db8df5d7e2cf` | Pallet, pile · Rope, drums · Buoy, dock | Port Gellhorn | -6656.9 3715.3 3.5 | 7 |
| `0x1afaaab8fc22b2ff` | Parasol · Balloon, display · Plastic table | Port Gellhorn | -6947.5 3689.0 3.2 | 36 |
| `0x8e1cd2ae223e7908` | Parasol · Bin bag · Rubbish, litter | Port Gellhorn | -6947.9 3687.3 2.4 | 14 |
| `0xc38d6c86fe580066` | Parasol · Plastic table · Chair, camping | Port Gellhorn | -6308.2 4082.7 21.2 | 5 |
| `0x11f16d967d3e340f` | Parasol · Rubbish, tyre, pile · Wooden crate | Port Gellhorn | -6356.6 4315.3 11.2 | 75 |
| `0x6f39939580e8968b` | Partition, wood · Football, mini · Chute, construction site | Port Gellhorn | -6786.6 3817.1 6.0 | 12 |
| `0xea073c0cc631bfdf` | Picnic table · Armchair, worn · Rubbish, litter | Port Gellhorn | -6755.8 3849.7 2.2 | 29 |
| `0xef87a61c4770817c` | Picnic table · Rubbish, sofa · Bin bag | Port Gellhorn | -6759.1 3849.6 2.2 | 26 |
| `0x27c57cecbe823be9` | Picnic table · Rubbish, sofa · Chair, folded | Port Gellhorn | -6750.3 3853.2 2.9 | 17 |
| `0x12db5876d4ab86d3` | Piece of scenery | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `0x35eed94bf8a09379` | Piece of scenery | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `0x3b50070ee4de5e2c` | Piece of scenery | Port Gellhorn | -6288.4 3357.4 5.1 | 1 |
| `0x75198720356b0425` | Piece of scenery | Port Gellhorn | -6361.5 3590.6 7.9 | 1 |
| `0x8df648e176232911` | Piece of scenery | Port Gellhorn | -6359.9 3588.8 10.0 | 2 |
| `0xa72be7e90deb2141` | Piece of scenery | Port Gellhorn | -6363.0 4324.4 13.2 | 1 |
| `0xb597680866f3372c` | Piece of scenery | Port Gellhorn | -6277.2 4505.2 11.9 | 3 |
| `0xbac8024ca7cefe71` | Piece of scenery | Port Gellhorn | -6285.1 3361.7 5.1 | 1 |
| `0x93889b540f13d85d` | Pile of cash, commercial | Port Gellhorn | -6842.7 3997.6 7.9 | 5 |
| `0x9925b446672d5b93` | Pile of cash, commercial | Port Gellhorn | -6558.5 4292.6 2.5 | 2 |
| `0xe5b971900b7183dc` | Pipes, concrete | Port Gellhorn | -6167.0 3968.6 23.1 | 3 |
| `0x84786314fc8b2895` | Plastic table · Rubbish, tyre, pile · Rubbish, table | Port Gellhorn | -6348.4 4315.0 11.4 | 60 |
| `0xd06e4e97a52d6b8f` | Police tape, door, cloth | Port Gellhorn | -6186.3 4521.2 15.1 | 4 |
| `0x6f532a92b61254e9` | Rubbish, sofa · Armchair, worn · Bin | Port Gellhorn | -6770.9 4103.3 1.6 | 17 |
| `0x1b0f7277850aa8b1` | Rubbish, sofa · Bin · Pallet, broken | Port Gellhorn | -6769.7 4103.3 1.6 | 8 |
| `0x91262931a5bae25b` | Rubbish, sofa · Rubbish, blocks · Bin | Port Gellhorn | -6768.2 4103.5 1.6 | 12 |
| `0x106931cbe743deba` | Rubbish, tyre, pile · Trolley, flatbed · Trolley, cage | Port Gellhorn | -6382.8 3226.0 4.5 | 121 |
| `0x0309fe19ab2e799b` | Sandbag · Window | Port Gellhorn | -6571.5 4302.9 7.5 | 13 |
| `0x1f14e2199e7a4fac` | Sofa | Port Gellhorn | -6458.7 3679.7 7.9 | 1 |
| `0xabe082e5d576a771` | Sofa | Port Gellhorn | -6458.7 3679.7 9.7 | 1 |
| `0x8923235ad8184df4` | Speaker, stage · Speaker · Cable, roll | Port Gellhorn | -6517.5 4025.7 13.2 | 10 |
| `0x8954224d4a647d1c` | Stepladder · Scrap, car, seat · Barrel, metal | Port Gellhorn | -6499.1 3550.0 4.5 | 28 |
| `0x17cfb132879fd0b5` | Parasol · Plastic table · Chair, camping | Tortoise Lake | -6358.5 290.1 8.4 | 6 |
| `0xc3b4708e2e664b34` | Boat, hangar, window | Watson Bay | -5382.4 -3102.3 4.9 | 2 |
| `0xda4ccbd2b884ddb6` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Watson Bay | -4795.5 -3318.9 1.4 | 8 |
| `0xaaa360d2ad140a67` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Watson Bay | -4793.4 -3318.9 1.4 | 9 |
| `0x3d07dd11d58f0ccd` | Piece of scenery | Watson Bay | -4580.6 -2932.6 7.8 | 3 |
| `0x6a602fea6e6dcf42` | Planks, wood · Repeatable piece, wood | Watson Bay | -4793.5 -3323.3 1.4 | 5 |

## The Keys and the south

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `ec_exploding_boat_wreck` | Wreck of an exploded boat | Leonida Bay | -6080.4 -4655.7 -23.5 | 8 |
| `ky_32b_closed` | Terrace, closed | Key Lento | -2028.0 -5645.1 2.5 | 11 |
| `ky_32b_open` | Terrace, open | Key Lento | -2030.8 -5646.0 3.5 | 55 |
| `ky_34_yard_sale` | Yard sale | Gambit Bay | -2264.3 -5564.5 2.9 | 108 |
| `ky_34_yard_sale_c` | Yard sale, balloons | Gambit Bay | -2191.6 -5397.9 4.8 | 2 |
| `ky_35_dumpster_steps` | Dumpster by the steps | Gambit Bay | -2359.1 -5544.1 3.8 | 8 |
| `ky_35_dumpster_tarp` | Tarp over the dumpster | Gambit Bay | -2362.2 -5543.4 4.1 | 3 |
| `ky_35_during_new_boards_lower_stack` | Jason's house: stack of new boards | Gambit Bay | -2344.3 -5531.0 2.2 | 4 |
| `ky_35_player_broken_steps` | Jason's house: broken steps | Gambit Bay | -2345.3 -5532.6 3.3 | 3 |
| `ky_35_player_completed_roof` | Jason's house: finished roof | Gambit Bay | -2348.7 -5533.0 9.8 | 12 |
| `ky_35_player_completed_slats` | Jason's house: finished boards | Gambit Bay | -2351.2 -5521.8 6.5 | 3 |
| `ky_35_player_completed_steps` | Jason's house: finished steps | Gambit Bay | -2345.3 -5534.4 5.3 | 6 |
| `ky_35_player_fixed_steps` | Jason's house: repaired steps | Gambit Bay | -2345.3 -5532.6 3.3 | 1 |
| `ky_35_playerhouse_aftermath` | Jason's house, after the storm | Gambit Bay | -2346.3 -5531.0 3.2 | 11 |
| `ky_35_policetape` | Police tape | Gambit Bay | -2348.8 -5561.8 4.1 | 4 |
| `ky_35_punch_bag` | Punch bag | Gambit Bay | -2354.3 -5530.4 1.9 | 1 |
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
| `ky_44_donniestrailer_flagdown` | Donnie's trailer, flag down | Key Lento | -2686.5 -6048.5 4.9 | 2 |
| `ky_44_donniestrailer_flagup` | Donnie's trailer, flag up | Key Lento | -2686.5 -6048.6 7.0 | 2 |
| `ky_49_cal_tiki_bbq` | Cal's tiki barbecue | Key Lento | -2952.8 -6681.1 1.8 | 30 |
| `ky_50_flower_stall_closed` | Flower stall, closed | Key Lento | -2929.9 -6365.7 2.1 | 3 |
| `0x61018b492ddc1591` | Armchair, worn · Cart, shopping · Chair, camping | Abismo Key | -4352.9 -7416.4 1.5 | 103 |
| `0x12c8562cb3ec1169` | Effect piece, vehicle, wreck, fire | Belpoint | -8648.0 -332.2 0.9 | 4 |
| `0x6987a8bd58fafb48` | Piece of scenery | Belpoint | -8695.0 -104.5 2.3 | 3 |
| `0xcefd96c306bb81c0` | Piece of scenery | Belpoint | -8648.0 -332.2 0.9 | 3 |
| `0x205fb3849a6ef193` | Paraglider, dead | Bobcat Bight | -7335.8 -719.9 7.5 | 1 |
| `0xb4e9bbb17d363689` | Piece of scenery | Bobcat Bight | -7337.1 -721.1 20.1 | 3 |
| `0x235b657ffe280a3b` | Crate, water · Barrel, pile · Barrel, Brooks | Bobcat Key | -5778.7 -2599.5 1.6 | 12 |
| `0x902693f5be5079a3` | Piece of scenery | Bobcat Key | -6381.3 -2251.7 0.9 | 3 |
| `0x2be68b97e0d2e563` | Trailer, generator · Pallet box · Truck, pallet | Bobcat Key | -5932.1 -2416.4 1.6 | 14 |
| `0x81d5376bdc20687f` | Parasol, beach · Alligator, inflatable · Sun lounger | Capri | -7201.3 19.0 2.0 | 652 |
| `0x7848d1f85e298584` | Chandelier, close to the ceiling · Cabinet, display · Table, wood | Corsair Key | 1492.3 -7046.7 54.2 | 185 |
| `0xc460d38b30b85cac` | Cruise ship | Corsair Key | 1870.2 -7396.4 12.4 | 1 |
| `0x56adfc6766864856` | Grate, shipwreck | Corsair Key | -493.9 -5278.8 -29.9 | 1 |
| `0xe2a29ec3a4e558d1` | Grate, shipwreck | Corsair Key | -494.4 -5278.6 -27.2 | 1 |
| `0x0ee24dcbd7ddbc2e` | Piece of scenery | Corsair Key | -489.7 -5413.0 0.9 | 1 |
| `0x3d602b8c722e8077` | Pylon · Cypress bush, large · Utility pole | Corsair Key | 1475.5 -7057.3 52.5 | 885 |
| `0x10fbfa4114346e18` | Pylon · Pylon, rugs, bolts · Cypress bush, large | Corsair Key | 1932.1 -7047.6 72.1 | 464 |
| `0xe092a3f4af225fd5` | Pylon · Pylon, rugs, bolts · Cypress bush, large | Corsair Key | 1646.6 -7052.1 61.0 | 3221 |
| `0x41cddcaa4f17cd5a` | Sofa · Dining table · Cabinet, display | Corsair Key | 1449.8 -7050.1 53.7 | 214 |
| `0x4b4d936f458ec2ac` | Toy · Toy, boat · Toy, car | Corsair Key | 1480.9 -7050.3 52.5 | 4 |
| `0x5469d8ce6007005f` | Toy · Toy, boat · Toy, car | Corsair Key | 1479.0 -7050.0 52.5 | 4 |
| `0x4a427c5b2e2fd5e2` | Boat, row · Camping, tent · Homeless camp, tent | Cottonmouth Lake | -3841.2 -4643.3 1.2 | 67 |
| `0x1b041b794c7dad93` | Boat, row · Royal palm leaves, dead · Homeless camp, bed | Cottonmouth Lake | -3792.8 -5236.5 1.2 | 17 |
| `0x98bd29b37611b6c8` | Plastic table · Towel, pile · Lamp, salt | Cottonmouth Lake | -3494.9 -5071.6 0.9 | 10 |
| `0xdbc2bb5144f2c415` | Sun lounger, shade · Camera, digital · Plastic table, folding | Cottonmouth Lake | -3940.2 -5444.8 1.4 | 29 |
| `0x732035b91b45e842` | Tree log · Swamp lily | Cottonmouth Lake | -3255.7 -4696.3 0.8 | 7 |
| `0x5528c8524134fbc5` | Balloon, display | Gambit Bay | -2082.9 -5397.1 5.9 | 1 |
| `0x5194a42a8735acda` | Bed | Gambit Bay | -2348.0 -5533.2 10.3 | 4 |
| `0x46c8e73eb9c1cf02` | Broom · Bin bag · Rubbish, cardboard | Gambit Bay | -2266.0 -5265.3 3.7 | 74 |
| `0x66a1f6cc61898b4f` | Coffee table · Table, box · Crib, box | Gambit Bay | -2361.0 -5544.3 4.5 | 6 |
| `0x68156c2a5142c740` | Nail gun | Gambit Bay | -2352.3 -5521.2 5.0 | 1 |
| `0x6c30f208280ee7af` | Parasol, beach · Sun lounger · Trolley | Gambit Bay | -2299.6 -5537.4 2.2 | 8 |
| `0x0d67a2fa495b1687` | Piece of scenery | Gambit Bay | -2347.9 -5533.4 9.3 | 2 |
| `0x1ff441bc5f54b2f7` | Piece of scenery | Gambit Bay | -2345.3 -5536.2 5.2 | 3 |
| `0x3f3d0b170a9bbc57` | Piece of scenery | Gambit Bay | -2236.2 -5463.4 2.6 | 3 |
| `0x5b7d8c204c71b2f0` | Piece of scenery | Gambit Bay | -2345.4 -5534.4 6.0 | 2 |
| `0x628982cdf69754ad` | Piece of scenery | Gambit Bay | -2343.1 -5538.0 2.0 | 1 |
| `0x85117c758d87477c` | Piece of scenery | Gambit Bay | -2345.3 -5536.3 5.3 | 3 |
| `0x91af92116a0dcbe5` | Piece of scenery | Gambit Bay | -2343.5 -5533.4 2.0 | 1 |
| `0xde95394f40fd9583` | Piece of scenery | Gambit Bay | -2288.3 -5237.1 1.9 | 1 |
| `0xe4189b2b7cb33c99` | Piece of scenery | Gambit Bay | -2354.3 -5530.1 3.9 | 1 |
| `0xe92074ff9b7e0ebe` | Piece of scenery | Gambit Bay | -2360.7 -5543.9 3.8 | 3 |
| `0xf0ffe460d369d5a9` | Piece of scenery | Gambit Bay | -2344.1 -5531.9 2.0 | 3 |
| `0x3e38e20e78575e52` | Plank, wood | Gambit Bay | -2344.2 -5532.5 2.2 | 7 |
| `0x41283224703da440` | Plank, wood | Gambit Bay | -2352.1 -5521.8 5.4 | 5 |
| `0x6eb3f1a964f23721` | Plank, wood | Gambit Bay | -2345.4 -5534.4 4.5 | 3 |
| `0xa6f8ba76ad020385` | Poster | Gambit Bay | -2700.5 -5344.7 5.2 | 25 |
| `0x994ad33f2b503562` | Roof, tiles | Gambit Bay | -2349.7 -5531.5 10.1 | 49 |
| `0xb4f08ac777fa0164` | Rubbish · Rubbish, fridge · Plastic table | Gambit Bay | -2351.1 -5529.5 5.3 | 269 |
| `0xf049100ce9949325` | Rubbish, litter | Gambit Bay | -2000.0 -5465.4 4.5 | 6 |
| `0x2e4c4d8241503be9` | Table, parasol · Ladder · Pull-up bar | Gambit Bay | -2352.3 -5522.2 5.6 | 188 |
| `0x718abb5e8adb6e88` | Tree log · Swamp lily | Gambit Bay | -2989.5 -5170.5 1.8 | 5 |
| `0x084f4247a373a286` | Wardrobe · Bed · Mattress | Gambit Bay | -2348.2 -5532.3 6.8 | 209 |
| `0x8518040e646ea729` | Work light · Traffic cone | Gambit Bay | -2336.7 -5574.4 2.5 | 15 |
| `0x8c90f49ae23a081f` | Container · Cargo, military · Military | Goose Key | -7011.8 -7102.8 2.9 | 216 |
| `0x109ffd8d2ffbf6ca` | Piece of scenery | Goose Key | -7055.0 -7000.0 17.6 | 2 |
| `0x1999d11fc1c9bcaf` | Piece of scenery | Goose Key | -7160.2 -6921.9 3.0 | 9 |
| `0x4b98ce499854477f` | Bag, commercial, first aid kit · Cigarettes, Redwood | Key Lento | -2455.8 -5976.0 4.4 | 2 |
| `0x0081b304c0aa4a43` | Barbecue · Chair, camping · Rope, pile | Key Lento | -2955.0 -6681.8 1.3 | 27 |
| `0x1dd3bd2d070c4dbd` | Barbecue · Chair, camping · Wicker chair | Key Lento | -2954.7 -6681.6 1.3 | 15 |
| `0xa870f595a680b019` | Bin · Rubbish, litter · Bin bag | Key Lento | -2582.4 -6292.2 3.3 | 7 |
| `0x91b321aa643b39a9` | Chair, metal · Cool box · Beer, steamboat, open bottle | Key Lento | -2540.0 -5828.5 2.3 | 3 |
| `0x1565e26cfe014587` | Cool box | Key Lento | -2680.2 -6047.7 2.2 | 1 |
| `0x3c07d2e764aae096` | Cool box | Key Lento | -2680.2 -6047.7 2.2 | 1 |
| `0x3da2b7ac207a8757` | Feed bag · Chain-link gate · Trolley, cage | Key Lento | -2461.2 -5983.1 3.5 | 76 |
| `0x452dcd0960525f93` | Flower stand · Potted plant, golden pothos · Stool | Key Lento | -2929.9 -6365.1 3.2 | 16 |
| `0x951cae38a0eb728c` | Hay bale · Plastic chair · Barrel, plastic | Key Lento | -2460.3 -5983.9 3.5 | 28 |
| `0xe7025be2e11d31d0` | Ice, bucket · Beer, Lavazas, open bottle | Key Lento | -2741.3 -6418.8 5.1 | 2 |
| `0xdb14413a2f3fe8c7` | Keypad | Key Lento | -2949.0 -6365.4 2.1 | 1 |
| `0x7e87e63e4b42c38b` | Pallet box | Key Lento | -3229.4 -6747.3 2.0 | 2 |
| `0x2698e91163a32c51` | Pallet, soda · Trolley, flatbed · Truck, sack | Key Lento | -2160.0 -5777.7 3.9 | 11 |
| `0xdada416966f79517` | Parasol, beach · Sun lounger · Crate, beer, Pißwasser | Key Lento | -2964.6 -6664.0 2.0 | 7 |
| `0x3120e96778d9f609` | Piece of scenery | Key Lento | -2931.9 -6424.7 4.1 | 1 |
| `0xcfaa1cee771dc3c3` | Piece of scenery | Key Lento | -2532.0 -5818.1 2.2 | 3 |
| `0xcffb3c833ecfdc14` | Piece of scenery | Key Lento | -2950.0 -6374.3 3.6 | 2 |
| `0xccbf76af03931f02` | Plastic table · Cool box · Cannabis, box | Key Lento | -2955.4 -6682.9 2.1 | 12 |
| `0x1591375f952dbe0e` | Sun lounger · Plastic table · Parasol, beach | Key Lento | -2964.6 -6664.0 2.0 | 16 |
| `0x8b4d181946f432d6` | Wreck, pickup · Scrap, car, exhaust · Rubbish | Key Lento | -3069.5 -6633.2 2.0 | 7 |
| `0x18220281a2663738` | Drug, plane | Leonida Bay | -6488.9 -4510.5 -33.2 | 13 |
| `0xb2bf718e0def7176` | Balloon | Maroon Key | -4440.6 -6796.1 1.7 | 1 |
| `0xdffccbb994bb3fb5` | Bin bag · Rubbish, litter | Maroon Key | -3375.7 -6806.5 2.1 | 46 |
| `0xb008f294655189be` | Lighting tower trailer · Sign, construction site · Steel | Maroon Key | -3403.5 -6817.8 2.1 | 25 |
| `0xd3a0d2140ce59391` | Boat, row · Homeless camp, bed · Buoy, dock | Peregrine Bay | -1188.1 -4538.7 1.0 | 23 |
| `0x59883fd015576d81` | Parasol, beach · Sun lounger · Cool box | Peregrine Bay | -1406.1 -5088.5 0.2 | 18 |
| `0x3c75167adbad1466` | Piece of scenery | Peregrine Bay | -1185.5 -4539.7 0.9 | 3 |
| `0x1a532bca51128892` | Parasol · Parasol, beach · Flamingo, inflatable | Permit Keys | -5760.4 -6702.0 0.7 | 103 |
| `0xb5828f6021f259e0` | Parasol, beach · Cool box · Cigarettes, Redwood | Permit Keys | -5525.0 -5983.6 0.9 | 12 |
| `0x575ed0fb2475449a` | Debris · Life ring · Cocaine, bale, damaged | Riquezas Keys | -7402.7 -5294.4 -0.0 | 30 |
| `0xf51fad0ae4b9a7f6` | Bin · Traffic cone · Sign, wet floor | Shoeless Keys | -2650.7 -4733.2 1.8 | 29 |
| `0x1e652c1e9ff3d95b` | Road block · Metal barrier, tape · Metal barrier | Shoeless Keys | -2685.9 -4696.1 1.7 | 31 |
| `0xfd899483167da5f8` | Sign · Road block · Work light | Shoeless Keys | -2122.3 -5129.7 6.1 | 74 |
| `0x01c4506bca3f8e38` | Sun lounger · Door, Jason, frame · Plastic crate | Shoeless Keys | -1863.3 -5338.9 2.5 | 20 |
| `0xa0f9763d3dde0a61` | Sun lounger · Plastic table · Table, garden | Shoeless Keys | -1837.5 -5375.5 2.1 | 82 |
| `0xb75a27aad3c69305` | Sun lounger · Table, garden · Floatie | Shoeless Keys | -1834.1 -5366.0 2.0 | 10 |
| `0xc5c40740316a093d` | Table, tennis · Potted plant, bird of paradise, medium · Flamingo, inflatable | Shoeless Keys | -1866.1 -5341.6 2.6 | 626 |
| `0xc7d30faf0650723c` | Toy, teddy bear · Basket, flowers · Cardboard box | Shoeless Keys | -2707.2 -4725.6 2.9 | 38 |
| `0xa100cca9e7357ae4` | Wall · Terrarium · Tables | Shoeless Keys | -2652.5 -4727.8 2.7 | 457 |
| `0x3b7a7912c59cc6d5` | Hatch, tank | Tola Bay | -6645.0 -1699.7 0.4 | 1 |
| `0xca3c0bcfff83d7db` | Hatch, tank | Tola Bay | -6645.0 -1699.7 0.4 | 1 |
| `0x4dfc5331b5275813` | Backpack · Molotov cocktail · Cardboard box | Wetman Bay | -4459.5 -4436.9 1.8 | 17 |
| `0xbc37d681492934cb` | Mat, gym · Beach towel · Towel, pile | Wetman Bay | -4604.8 -4147.8 0.6 | 23 |
| `0x2223e04d7ff1e1da` | Pamphlet | Wetman Bay | -4809.8 -4242.0 3.2 | 1 |
| `0x31dc7e1d9c3ba6de` | Parasol · Pallet, pile · Plastic table | Wetman Bay | -4483.6 -4445.8 1.5 | 75 |
| `0x6998d5e8891b5ec8` | Parasol · Planks, wood · Plastic table | Wetman Bay | -4485.2 -4439.2 2.9 | 10 |
| `0xe2872228b9f172e3` | Planks, wood · Plank, wood | Wetman Bay | -4500.0 -4435.3 3.2 | 3 |

## Countryside

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `ec_atv_cottage_grgdoor_closed` | Cottage garage door, closed | Saint Attaway Islands | -3306.1 8344.4 10.9 | 2 |
| `ec_cheaterhouse_after` | Belongings thrown out of a house, after the quarrel | Port Gellhorn | -6947.8 3696.2 2.4 | 15 |
| `ec_doublecross_accident_01` | Road accident | Manifest Canyon | -4783.6 4939.7 65.6 | 1 |
| `ec_mudslide_car_closed` | Car in the mud, boot closed | Bonanza | -3902.7 8386.6 17.9 | 1 |
| `ec_mudslide_car_open` | Car in the mud, boot open | Bonanza | -3902.7 8386.6 17.9 | 1 |
| `ec_sinkhole_after` | Road collapsed into a hole | Leonida State Prison | -5555.7 898.0 50.2 | 10 |
| `ec_sinkhole_before` | Road before it collapses | Leonida State Prison | -5550.0 839.0 44.9 | 2 |
| `ec_sinkhole_start` | Road starting to collapse | Leonida State Prison | -5555.0 839.0 44.8 | 1 |
| `ec_sos_01` | SOS on a beach, with a fire | Leonida Bay | -7274.5 -3908.8 1.5 | 114 |
| `ec_yardsale_04` | Yard sale | Belville | -1488.2 2715.1 11.3 | 211 |
| `fh_shl_01_house4_burning` | House on fire | Grayson | -5561.7 6897.2 7.9 | 85 |
| `fh_shl_01_house4_repairing` | House being repaired | Grayson | -5554.5 6894.6 7.9 | 46 |
| `fh_shl_01_ruins_01` | Ruins | Grayson | -5348.5 6693.0 63.5 | 70 |
| `fh_shl_02_firewatch_tower_decal` | Marks on the watchtower | Mount Kalaga National Park | -4253.1 6546.4 279.8 | 1 |
| `fh_shl_03_jungle_airstrip` | Jungle airstrip, first piece | Mount Kalaga National Park | -3535.9 5872.5 198.7 | 1 |
| `fh_shl_05_motel_ground_exploded` | Motel ground, after the explosion | MacAlister Gold Mine | -4207.5 7343.7 48.5 | 3 |
| `fh_shl_05_motel_ground_not_exploded` | Motel ground, intact | MacAlister Gold Mine | -4207.5 7343.7 48.3 | 3 |
| `lo_afm_05_hut_entrance_01_closed` | Hut entrance, closed | Frogswater | -4786.3 4415.9 16.2 | 2 |
| `lo_afm_05_hut_entrance_01_open` | Hut entrance, open | Frogswater | -4786.8 4416.6 14.5 | 2 |
| `lo_dhl_02_jungle_airstrip` | Jungle airstrip, wrecks and fuel | Mount Kalaga National Park | -4120.8 5563.2 108.1 | 20 |
| `lo_dhl_03_jungle_airstrip` | Jungle airstrip, last piece | Lake Leonida | -2807.3 5550.3 135.5 | 3 |
| `lo_fts_06_gangways_mission` | Gangways | Draper Bay | -7444.6 4582.3 3.1 | 3 |
| `lo_int1_01_boarded_windows` | Boarded-up windows | Frogswater | -5346.6 3477.9 66.6 | 15 |
| `lo_int1_01_const_closed` | Roadworks, road closed | Port Gellhorn | -6051.5 3930.4 29.2 | 46 |
| `lo_int1_01_const_open` | Roadworks, road open | Frogswater | -5436.8 3659.4 66.3 | 29 |
| `lo_int1_01_intact_windows` | Windows, intact | Frogswater | -5347.0 3472.4 70.4 | 12 |
| `lo_int1_02_barn_doors_intact` | Barn doors, intact | Frogswater | -5065.7 3663.4 35.9 | 6 |
| `lo_int1_02_clean_poolwater` | Pool, clean water | Frogswater | -5021.1 3137.5 46.7 | 2 |
| `lo_int1_02_manure_cleanup` | Garden after the manure was cleaned up | Frogswater | -5005.4 3136.2 47.4 | 19 |
| `lo_int1_02_manure_frontofhouse` | Manure in front of the house | Frogswater | -5011.6 3117.7 49.8 | 3 |
| `lo_int1_02_manure_poolarea` | Manure around the pool | Frogswater | -5019.7 3138.7 50.0 | 5 |
| `lo_int1_02_manure_poolwater` | Pool, water full of manure | Frogswater | -5021.1 3137.5 46.7 | 2 |
| `lo_lr4_01_barrel_tables_default` | Tables made of barrels | Frogswater | -3780.9 4909.4 18.4 | 18 |
| `lo_pen_01_submerged_car_window_01_dirty` | Sunken car, dirty window | Port Gellhorn | -6948.7 3513.6 -0.2 | 1 |
| `lo_rtrk_02_pit` | Raceway pits | Gellhorn Raceway | -6729.9 2250.3 17.6 | 55 |
| `lo_rtrk_04_camping` | Camping at the raceway | Gellhorn | -6217.1 1683.9 50.5 | 133 |
| `lo_slv_01_dodo_pavilion` | Dodo pavilion | Emerald Springs | -4262.9 2685.7 10.2 | 221 |
| `lo_slv_02_ka_crashedplane_back` | Rear of a crashed plane | Emerald River | -4435.8 2154.3 6.2 | 8 |
| `lo_spl_05_bbd_02_defaced` | Defaced billboard | Belville | -1254.6 3252.2 30.9 | 2 |
| `ma_mar_03_mr_mangrove_footprint` | Footprint in the mangrove | Gullet Marsh | -4100.0 -3793.9 1.3 | 1 |
| `ma_mar_03_mr_mangrove_grd_col_mission` | Mangrove ground, during the mission | Gullet Marsh | -4118.4 -3809.2 0.4 | 1 |
| `ma_mar_03_mr_mangrove_grd_col_normal` | Mangrove ground, usual | Gullet Marsh | -4118.4 -3809.2 0.4 | 1 |
| `ma_mar_04_fracking_destroyed_01` | Gas drilling site, destroyed, part 1 | Watson Bay | -4461.7 -3745.5 8.6 | 64 |
| `ma_mar_04_fracking_destroyed_02` | Gas drilling site, destroyed, part 2 | Watson Bay | -4472.6 -3763.9 2.3 | 133 |
| `ma_mar_04_fracking_destroyed_03` | Gas drilling site, destroyed, part 3 | Watson Bay | -4471.3 -3762.4 2.5 | 168 |
| `ma_mar_04_fracking_intact` | Gas drilling site, intact | Watson Bay | -4462.2 -3746.2 6.1 | 75 |
| `nb_16_kiosk_day` | Beach kiosk, day | Washington Beach | 2179.7 1566.9 5.5 | 13 |
| `nb_lel_01_hangar_default` | Hangar, as usual | Waning Sands | -764.1 4376.2 19.7 | 79 |
| `nb_rnf_01_surv_electricfence_off` | Electric fence, off | Lake Leonida | -2596.9 5534.1 40.8 | 1 |
| `nb_rnf_01_surv_electricfence_on` | Electric fence, on | Lake Leonida | -2597.1 5534.8 40.8 | 1 |
| `nb_rnf_01_surv_fixed_fenceelectric_off` | Electric fence, off | Lake Leonida | -2596.9 5534.1 40.4 | 1 |
| `nb_rnf_01_surv_fixed_fenceelectric_on` | Electric fence, on | Lake Leonida | -2597.1 5534.8 40.4 | 1 |
| `sb_02_kiosks_day` | Beach kiosk, day | Little Hardin Island | 2202.2 6399.9 38.0 | 2 |
| `0xec928eae2f3ebf61` | Gazebo · Feather flag, Top Fun · Plastic table | Ambrosia | -2673.5 3241.2 12.3 | 48 |
| `0xd82dc9e500f70a82` | Lockbox · Pile of cash, commercial | Ambrosia | -2027.8 3913.9 25.3 | 2 |
| `0x44115934fd000f5d` | Molotov cocktail · Bag, commercial, first aid kit · Ammo box, shotgun | Ambrosia | -2029.9 3915.3 25.5 | 9 |
| `0x03c754abc6293ff8` | Oil, Grease Nation · Car, commercial, battery | Ambrosia | -2031.4 3933.4 25.3 | 2 |
| `0xcd4697c61f97a6ed` | Parasol · Parasol, Pißwasser · Speaker | Ambrosia | -2031.7 3914.5 24.6 | 116 |
| `0x2e64f312b4a911c9` | Parasol, Pißwasser · Parasol · Drum, kit | Ambrosia | -2031.4 3915.4 25.3 | 158 |
| `0x1da4db24b0ed8a1b` | Racing tent · Camping, tent · Gazebo | Ambrosia | -3531.6 4795.4 24.9 | 344 |
| `0x76bfc536729f58cc` | Racing tent · Feather flag, United States · Rubbish, tyre | Ambrosia | -2904.6 4718.4 25.6 | 539 |
| `0x070464c173a9da1f` | Racing tent · Racing tent, Boone · Racing tent, Chepalle | Ambrosia | -2908.7 4856.0 23.2 | 219 |
| `0xd8470c4a59d8e914` | Trailer · Fridge, commercial · Sink, steel | Ambrosia | -2979.2 4607.4 24.7 | 175 |
| `0x652140c1f785d84b` | Wall light · Rope | Ambrosia | -2962.6 4722.7 28.7 | 20 |
| `0x1b3ca9050074cdb8` | Paint, tub · Paint, tin · Paint, tray | Atlantic Island | 151.7 3383.1 2.9 | 10 |
| `0x7e063d491f72ca6d` | Police tape, end, right · Police tape, end, left | Atlantic Island | 152.7 3389.4 3.7 | 4 |
| `0x5358fe321b487258` | Boat, row · Homeless camp, bed · Oil, lamp | Belpoint | -8693.2 -102.2 2.8 | 21 |
| `0xf17853888a9534c2` | Camping, tent · Racing tent · Gazebo | Belpoint | -7961.9 -500.9 2.0 | 592 |
| `0xd29a1582ebc66aee` | Concrete barrier · Gate, frame · Utility pole | Belville | -1205.3 3723.6 34.8 | 25 |
| `0x05d6e5e5091d3fef` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1972.9 3420.7 20.5 | 244 |
| `0x6f55f98b76fd4680` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1977.7 3207.0 20.5 | 140 |
| `0x8af17877596aedc2` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -2019.3 3220.4 20.0 | 109 |
| `0xc94e9cd56182d9bb` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1952.7 3395.4 20.7 | 153 |
| `0xff1d74f7b0cc8af4` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -2019.8 3191.4 20.3 | 85 |
| `0xbf4f35c0326eb830` | Effect piece, sugar, smoke | Belville | -1943.2 3433.3 21.0 | 5 |
| `0xfe6b3a3366d0e24b` | Gate | Belville | -1189.9 3744.8 43.8 | 4 |
| `0xbbf133b81d901a56` | Glass | Belville | -1189.8 3749.3 43.9 | 3 |
| `0x4f2f866cfe114855` | Handbag, commercial · Make-up, powder · Make-up, foundation | Belville | -1370.1 4043.5 45.6 | 9 |
| `0x7486b1f778ed289c` | Parasol · Gate · Wooden crate | Belville | -1198.8 3729.7 35.0 | 166 |
| `0x0b58ea3acf4fea88` | Piece of scenery | Belville | -1254.6 3252.2 30.9 | 2 |
| `0x1b9181dcdd8a55c5` | Piece of scenery | Belville | -1189.8 3748.0 44.4 | 2 |
| `0xffa83bab605d7562` | Piece of scenery | Belville | -1189.8 3748.0 44.3 | 1 |
| `0x402ea4b732401f46` | Sign, for sale, Vice City | Belville | -1704.4 2631.8 12.8 | 1 |
| `0xbda5291c9799efac` | Sign, for sale, garage | Belville | -1705.4 2634.3 14.9 | 1 |
| `0x0b4f009c5c9ed567` | Stall, fruit | Belville | -1035.1 3656.0 38.6 | 4 |
| `0x09ed05f986bb6f2b` | Wreck · Wreck, sedan · Wreck, Blista | Belville | -1201.7 3728.2 34.7 | 157 |
| `0xf275c4239eedc797` | Dumpster · Concrete barrier · Traffic drum | Big Pine | -4719.9 -993.7 15.1 | 118 |
| `0xb777afccce2bedff` | Dumpster · Pallet, bag · Portable toilet | Big Pine | -5317.2 -1162.5 37.9 | 66 |
| `0x75375539a1898ce9` | Dumpster · Portable toilet · Barrel, metal | Big Pine | -5307.8 -1210.5 38.1 | 15 |
| `0xb59c08a71b5e3ac9` | Pallet, pile · Barrel, pile · Gas tank | Big Pine | -5472.7 -1093.3 40.3 | 7 |
| `0x5aaa21ccd87fe139` | Piece of scenery | Big Pine | -5290.9 -1166.8 41.4 | 5 |
| `0xd955ccf262ecd0cc` | Piece of scenery | Big Pine | -5108.5 -1847.0 4.2 | 2 |
| `0x6bc4ef93811e28c3` | Trolley, flatbed · Cage, animal | Bluegrass | -2409.7 -1679.2 3.2 | 4 |
| `0xd6bc5c98dd395744` | Wooden crate · Pallet, farm | Bluegrass | -2575.9 -2166.7 3.2 | 3 |
| `0xd05938c16c458867` | Boat, row · Homeless camp, bed · Equipment, pool | Bobcat Key | -6381.3 -2254.2 1.4 | 16 |
| `0xc6114d188214df58` | Chair, camping · Backpack · Cool box | Boone Speedway | -3284.2 -3611.1 0.4 | 14 |
| `0x73ffc0f64f05cddb` | Drugs, commercial, cocaine, wrapped | Boone Speedway | -3021.0 -3869.1 1.0 | 4 |
| `0x53cd8aa4c7e3bd70` | Rubbish, litter, event · Luggage · Rag, tattoo | Boone Speedway | -3019.6 -3872.1 1.1 | 27 |
| `0xb6f3a6ebc5a59328` | Rubbish, litter, event · Luggage · Rag, tattoo | Boone Speedway | -3020.0 -3870.3 1.0 | 14 |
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
| `0xa53c385688ce7aa5` | Pallet box · Pallet, fruit, box · Bag of compost | Buckskin Swamp | -3464.1 732.2 3.8 | 140 |
| `0xf4650ce9342b24e5` | Piece of scenery | Buckskin Swamp | -3775.8 1459.1 1.7 | 1 |
| `0x9d5b77c7c092f6ed` | Planks, wood · Pallet · Traffic cone | Buckskin Swamp | -3988.0 457.6 2.7 | 4 |
| `0xfe7a2839046b1d20` | Boat · Hatch, boat · Hanging rope | Corsair Key | -128.7 -3482.9 -13.2 | 13 |
| `0xf79d745f7361a3e0` | Concrete barrier | Corsair Key | -668.6 -3288.9 -5.8 | 1 |
| `0x139e86d06cdaa5e7` | Piece of scenery | Corsair Key | -133.8 -3471.6 -14.0 | 3 |
| `0x4b7698ddf95c3dfd` | Rubbish, concrete, debris | Corsair Key | -721.2 -3426.1 11.3 | 1 |
| `0x322ed5ed974de7af` | Clutter · Pot · Cocaine, bowl | Cottonmouth Lake | -3499.0 -4483.4 2.2 | 9 |
| `0x6cf788019cc0a20c` | Cool box · Crate, beer, Patriot · Gas tank | Cottonmouth Lake | -3472.0 -4483.4 2.1 | 58 |
| `0x86b4cfff1ed96b30` | Dumpster · Rubbish, tyre, pile · Barrel, pile | Cottonmouth Lake | -3455.4 -4418.9 1.5 | 21 |
| `0x02a3efb0a0351774` | Pallet, pile · Jerrycan · Container, plain | Cottonmouth Lake | -3501.9 -4494.3 1.4 | 4 |
| `0x8139842216f50309` | Piece of scenery | Cottonmouth Lake | -3500.4 -4453.5 3.0 | 3 |
| `0xfb4297bf84559622` | Piece of scenery | Cottonmouth Lake | -3793.8 -5237.8 0.6 | 3 |
| `0x45071057186b3983` | Planks, wood | Cottonmouth Lake | -3294.5 -5231.3 1.0 | 1 |
| `0xc2ccbf82107f610b` | Wheelbarrow · Rubbish, tyre, pile · Plastic table | Cottonmouth Lake | -3491.0 -4495.9 1.9 | 132 |
| `0xd43ded5edc1efaa3` | Wheelbarrow · Rubbish, tyre, pile · Plastic table | Cottonmouth Lake | -3488.1 -4479.4 1.7 | 57 |
| `0x9c8b8468b9e3e79f` | Effect piece, river | Dawson Dam | -2676.8 7304.9 54.7 | 301 |
| `0xb1c18cd15959e198` | Effect piece, river | Dawson Dam | -2671.1 7310.0 53.3 | 288 |
| `0x3e45eaf9cf814268` | Group of rocks | Dawson Dam | -3015.3 6971.6 134.6 | 1 |
| `0x2cc8d890ca0bbe34` | Log, book | Dawson Dam | -3053.9 7100.7 180.3 | 1 |
| `0x1f1b97d5ba1f29ef` | Missing tourist, crate, lid · Light | Dawson Dam | -3003.8 6904.3 71.3 | 4 |
| `0x16f4383f6fc56f5e` | Piece of scenery | Dawson Dam | -2753.1 7377.7 67.1 | 3 |
| `0x318c421faf5b476a` | Piece of scenery | Dawson Dam | -2753.1 7377.8 67.1 | 3 |
| `0x458f3d479f6f2ad9` | Piece of scenery | Dawson Dam | -2836.7 6868.7 90.4 | 3 |
| `0x9caae0b1ef82116b` | Piece of scenery | Dawson Dam | -2836.7 6868.7 91.3 | 3 |
| `0xa31d63e353d981b7` | Piece of scenery | Dawson Dam | -2789.1 7372.7 71.2 | 3 |
| `0xac098d1478c33808` | Piece of scenery | Dawson Dam | -2789.1 7372.7 71.2 | 3 |
| `0xcce9f623eb24efd0` | Piece of scenery | Dawson Dam | -2619.0 6815.7 158.9 | 1 |
| `0xec83ea6cb5290a3a` | Piece of scenery | Dawson Dam | -2790.4 7374.1 71.6 | 2 |
| `0x23ec3295c237c20c` | Sofa | Dawson Dam | -2771.4 6871.9 134.8 | 1 |
| `0x7e719fa1743b2705` | Sofa | Dawson Dam | -2769.5 6872.3 137.5 | 1 |
| `0xed07ced53827a819` | Wall light | Dawson Dam | -2767.7 7547.0 68.1 | 1 |
| `0xa7e6f8ff1e62c15c` | Equipment, box · Bag, parachute · Cone, beach | Downtown | -580.5 -337.0 177.0 | 99 |
| `0xf2246a30128f2ad8` | Dumpster, scrap | Draper Bay | -7838.1 4125.4 3.6 | 1 |
| `0x1782768dfa4fe137` | Container | Draper Island | -7857.9 4714.7 5.2 | 1 |
| `0xdd564d146eda410b` | Crate, water · Wooden crate · Plank, wood | Draper Island | -8479.3 4832.1 4.2 | 4 |
| `0x89aee9cb306daee0` | Gazebo · Feather flag, Top Fun · Plastic table | Draper Island | -7420.5 5067.5 4.6 | 53 |
| `0x180d183f92346ab2` | Piece of scenery | Draper Island | -8021.4 4858.4 9.2 | 6 |
| `0xf558013a273fdd1b` | Stepladder · Toolbox · Rubbish | Draper Island | -8018.5 4857.9 6.7 | 10 |
| `0x63363740d95ff983` | Boat, row · Picnic table · Crate, water | Emerald River | -4295.5 1936.9 9.5 | 333 |
| `0xabc17a01d074fae6` | Door · Fridge, half · Broom | Emerald River | -4747.8 2469.6 17.1 | 39 |
| `0x97a61eda7f6f6a1b` | Drugs, commercial, cocaine, wrapped · Drugs, commercial, wrapped | Emerald River | -4436.2 2154.2 5.7 | 4 |
| `0x3f27608a086ed367` | Gazebo · Plastic table · Generator | Emerald River | -4760.8 2483.5 9.9 | 377 |
| `0x65d765a5fd9cbcca` | Gazebo · Plastic table · Generator | Emerald River | -4760.8 2483.4 9.9 | 381 |
| `0x3d0f28e96b272cd8` | Gazebo · Sign, Hollow Earth · Pallet, pile | Emerald River | -4760.4 2486.0 18.1 | 308 |
| `0x104036a477e4da1b` | Piece of scenery | Emerald River | -4726.2 2480.3 16.1 | 3 |
| `0x40935232229eaecb` | Piece of scenery | Emerald River | -4726.2 2480.3 16.1 | 3 |
| `0xc98301e24fff502d` | Piece of scenery | Emerald River | -4726.2 2480.3 16.1 | 6 |
| `0xdc9056019c7c38a3` | Potted plant, areca palm, medium · Boat, row · Picnic table | Emerald River | -4306.2 1927.5 9.6 | 634 |
| `0xb7d5a49669ebfd7d` | Sign, Hollow Earth · Pallet, pile · Pallet box | Emerald River | -4760.5 2486.0 18.1 | 299 |
| `0x56e39e7bd90e50ac` | Handbag, commercial · Make-up, powder · Make-up, foundation | Emerald Springs | -4504.3 2601.4 10.9 | 7 |
| `0x18baeb436bc16447` | Nursery pot bag, large, group · Nursery pot bag, large · Door, houseboat | Emerald Springs | -4259.6 2701.9 10.9 | 90 |
| `0xd700ab9b492231b4` | Wall light | Emerald Springs | -4471.1 2782.4 22.0 | 1 |
| `0xa33a7b0b73cd820f` | Beer, Barracho, open can | Frampton Islands | -1889.3 7995.3 2.8 | 3 |
| `0x2569d40b5039a798` | Boat, row · Homeless camp, bed · Beach ball | Frampton Islands | -1017.9 8309.5 1.1 | 15 |
| `0x6092c7fe1872bdfc` | Parasol, beach · Plastic table · Chair, metal | Frampton Islands | -1890.5 7930.2 2.4 | 29 |
| `0x8bba3a32173dc4c1` | Rubbish, scrap · Barrel, plastic · Pallet | Frampton Islands | -1663.5 8439.7 30.4 | 6 |
| `0x022730ed02ba3552` | Bale, racing · Track marker, post | Frogswater | -4217.7 4424.7 45.4 | 157 |
| `0x35b4d17e526468f3` | Bale, racing · Track marker, post | Frogswater | -4135.5 4459.7 44.7 | 209 |
| `0x4c9266714a16cc45` | Bale, racing · Track marker, post | Frogswater | -4161.6 4463.9 43.8 | 280 |
| `0x74ee43e415e45704` | Bale, racing · Track marker, post | Frogswater | -4102.1 4466.5 44.5 | 202 |
| `0xc42a58b920ab49fc` | Bale, racing · Track marker, post | Frogswater | -4162.9 4457.0 44.7 | 189 |
| `0xfe6b261b8b02caa5` | Barrel, pile · Wooden crate · Rubbish | Frogswater | -5052.3 3647.2 35.9 | 11 |
| `0x3055be9a8ef40dbd` | Beer, Patriot, pack | Frogswater | -3850.7 4969.0 18.8 | 130 |
| `0x9c32725639e99921` | Body armour · Bag, commercial, first aid kit · Ammo box, assault rifle | Frogswater | -4736.9 4154.2 42.8 | 5 |
| `0x60e3001944918ff9` | Chair, folded · Chair, metal · Plastic table, folding | Frogswater | -5363.1 3484.2 66.4 | 13 |
| `0xca5549ca0258eccd` | Cleaning, trolley · Laundry, cart · Traffic drum | Frogswater | -5337.2 3445.6 65.8 | 29 |
| `0x1f1445ccbf5ed6cc` | Concrete barrier, stack · Road block · Traffic drum | Frogswater | -5276.5 3452.1 64.7 | 35 |
| `0x9c508fd9d317959d` | Container · Wreck, pickup · Rubbish, fridge | Frogswater | -4976.0 4585.9 6.2 | 59 |
| `0x106fb30c0847a87d` | Door, barn · Door, house · Barrel, crushed | Frogswater | -5051.4 3645.3 36.0 | 26 |
| `0x2e9c358e16440ca2` | Feather flag, grease, national · Feather flag, United States · Plastic barrier | Frogswater | -3863.1 5025.2 15.5 | 100 |
| `0x0642546abeee6943` | Feather flag, grease, national · Feather flag, United States · Road block | Frogswater | -3861.8 5053.6 15.5 | 447 |
| `0xe1f2da4b4af97579` | Mannequin, base | Frogswater | -4776.6 4441.2 15.3 | 4 |
| `0x3c5ce5b9b50f6c1b` | Pallet, pile · Rubbish, tyre, pile · Pallet box | Frogswater | -4737.0 4153.9 42.3 | 66 |
| `0x105d909075b67c3b` | Picnic table · Crisps, bag, open · Cup, polystyrene | Frogswater | -3778.4 4910.8 18.1 | 5 |
| `0x33312a2ab0c2f798` | Piece of scenery | Frogswater | -3963.8 4030.2 47.1 | 3 |
| `0x492fa621a7172b79` | Piece of scenery | Frogswater | -5026.7 3114.8 49.7 | 3 |
| `0x6d8fc295bdd42649` | Piece of scenery | Frogswater | -5205.2 3872.8 8.1 | 2 |
| `0x7fd1b768a3632191` | Piece of scenery | Frogswater | -3966.5 4032.0 45.0 | 3 |
| `0x85828a00b77d1d65` | Piece of scenery | Frogswater | -3961.8 4032.7 47.1 | 3 |
| `0x9196e8dabf90dd66` | Piece of scenery | Frogswater | -5028.8 3126.3 49.5 | 3 |
| `0xcd03dc2aea6a53f1` | Piece of scenery | Frogswater | -3963.5 4028.9 47.1 | 3 |
| `0xec1b5f96a2f772a0` | Piece of scenery | Frogswater | -5003.8 3134.3 49.6 | 3 |
| `0xceacfe6fd6c686ac` | Pipes, plastic, stack · Generator · Road block | Frogswater | -5285.7 3468.7 64.7 | 58 |
| `0x18c1495d9a30e4c7` | Pipes, plastic, stack · Road block · Traffic drum | Frogswater | -5283.8 3548.6 64.8 | 42 |
| `0xd54747763d87e8ee` | Pipes, plastic, stack · Road block · Traffic drum | Frogswater | -5280.2 3450.2 64.7 | 41 |
| `0x23abbcb224aedab7` | Plastic barrier · Hay bale | Frogswater | -3952.3 5038.2 15.2 | 39 |
| `0x812a8247f65c9040` | Plastic barrier · Hay bale · Bale, racing | Frogswater | -4157.6 4460.4 44.9 | 231 |
| `0xa2b9c2c9666e8be9` | Plastic chair · Rubbish, plastic chair · Rubbish, litter | Frogswater | -5316.6 3472.9 65.0 | 20 |
| `0x662bd8a77cc98652` | Plastic table · Plastic chair · Chair, metal | Frogswater | -5334.2 3447.2 66.5 | 33 |
| `0x62f3bfff6f2eb6ea` | Plastic table · Rubbish, tyre, pile · Pallet, pile | Frogswater | -4736.5 4149.1 41.9 | 69 |
| `0xd87dbef28334ac9f` | Police tape, end, left · Police tape, end, right · Police tape, door frame, cloth | Frogswater | -3962.5 4026.9 46.3 | 8 |
| `0x0c48ea13304661a5` | Pumpkin, hanging | Frogswater | -5067.9 4567.4 5.0 | 1 |
| `0x2037e1557eaabeea` | Racing tent · Racing tent, Thrillbilly · Gazebo | Frogswater | -3775.5 4967.4 16.8 | 752 |
| `0x63e0bfe59d80cd62` | Racing tent, Thrillbilly · Camping, tent · Lift, cherry picker | Frogswater | -4099.4 4690.8 31.8 | 572 |
| `0x3d41d9dfb40ba94f` | Rubbish, litter · Plastic chair · Rubbish, litter, strip, 4 m | Frogswater | -5314.5 3473.7 65.1 | 16 |
| `0xbfa6e29cfa8801ad` | Sign, for sale, garage | Frogswater | -5448.2 3597.5 69.2 | 1 |
| `0x4b3cb3c49200c668` | Sofa | Frogswater | -5069.3 3885.9 1.6 | 1 |
| `0xaf771fbddfe2d924` | Sofa | Frogswater | -5068.8 3885.8 3.8 | 1 |
| `0x84c1976c66d26c97` | Table, garden · Bench · Parasol | Frogswater | -5021.9 3132.9 47.3 | 58 |
| `0xb277df8ad431dee7` | Wooden crate · Rubbish, cardboard · Pumpkin | Frogswater | -5059.5 4573.2 4.0 | 14 |
| `0x015f8ece91a6397d` | Wooden crate · Rubbish, plastic chair · Pumpkin | Frogswater | -4961.0 4557.4 7.1 | 3 |
| `0x169ab1a359dd4f60` | Barrel, metal · Luggage · Pumpkin, hanging | Gellhorn | -5674.6 1727.8 51.1 | 26 |
| `0x32a6b121e551ac49` | Barrel, metal · Luggage · Pumpkin, hanging | Gellhorn | -6033.0 1350.8 48.6 | 12 |
| `0x0d6d54052eca9ec9` | Container · Boat, row · Rubbish, fridge | Gellhorn | -6078.7 1409.9 45.9 | 96 |
| `0x4eae39916ff4e0b0` | Container · Wreck, pickup · Animal target | Gellhorn | -5636.1 1820.9 54.0 | 84 |
| `0x4087dd448165c04d` | Handbag, commercial · Make-up, powder · Make-up, foundation | Gellhorn | -5430.4 2331.3 42.6 | 7 |
| `0x65f1928c6e1348a7` | Handbag, commercial · Make-up, powder · Make-up, foundation | Gellhorn | -6143.3 1241.9 42.2 | 7 |
| `0x42d364c4078fcc8a` | Beer, inflatable, ice · Gazebo · Parasol, beach | Gellhorn Raceway | -6605.0 2187.2 17.7 | 261 |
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
| `0xa0bb21f89a463186` | Track barrier | Gellhorn Raceway | -6565.1 2514.5 17.6 | 8 |
| `0xd9e7bb370b271e9b` | Track barrier · Concrete barrier · Traffic cone | Gellhorn Raceway | -6993.4 1967.7 15.7 | 437 |
| `0xde26bdb913784243` | Track barrier · Concrete barrier · Traffic cone | Gellhorn Raceway | -6977.3 2124.0 17.6 | 392 |
| `0xe527e53c6fd1a159` | Track barrier · Concrete barrier · Traffic cone | Gellhorn Raceway | -6965.1 2139.9 17.6 | 165 |
| `0x65631fbd544455fa` | Track barrier · Tyre wall, block · Concrete barrier | Gellhorn Raceway | -7008.9 2114.2 17.4 | 309 |
| `0x54aff530126a607b` | Track barrier · Tyres, off-road · Concrete barrier | Gellhorn Raceway | -6926.0 2003.5 17.6 | 512 |
| `0x919bdca41bed0274` | Track barrier · Tyres, off-road · Concrete barrier | Gellhorn Raceway | -6986.4 1976.0 17.6 | 496 |
| `0x057b2418cc09a915` | Tyre wall, block · Concrete barrier · Tyre wall, double | Gellhorn Raceway | -7066.5 1961.1 16.0 | 392 |
| `0x3e740501059e1348` | Whale | Gellhorn Raceway | -7220.7 1466.0 1.6 | 4 |
| `0x08f9ba9965c92fb1` | Chair, camping · Plastic chair · Chair, metal | Grassrivers | -4658.0 -2480.3 1.1 | 23 |
| `0x3e8a09fdbff6219e` | Container · Pallet, broken · Rubbish, tyre | Grassrivers | -3935.8 -2062.5 27.4 | 11 |
| `0x1689c838229b5b00` | Handbag, commercial · Make-up, powder · Make-up, foundation | Grassrivers | -4381.6 -2455.0 3.4 | 8 |
| `0x09843795c3f81041` | Piece of scenery | Grassrivers | -4078.8 -2475.7 24.5 | 4 |
| `0x2dff92087b76350e` | Piece of scenery | Grassrivers | -4078.8 -2475.7 24.6 | 4 |
| `0x4102a45ddc84f041` | Piece of scenery | Grassrivers | -4078.8 -2475.7 24.5 | 4 |
| `0x7cf4d9de369486f9` | Piece of scenery | Grassrivers | -4078.8 -2475.7 24.6 | 4 |
| `0xb1d7e702be425156` | Piece of scenery | Grassrivers | -4078.8 -2475.4 24.5 | 4 |
| `0xc4d63bdbefd14c10` | Piece of scenery | Grassrivers | -4078.8 -2475.7 24.6 | 4 |
| `0x29a83e38d6314db4` | Plastic crate · Bin bag · Truck, sack | Grassrivers | -4966.0 -2556.4 1.9 | 56 |
| `0x851f755533986cab` | Truck, sack · Chair, camping · Barrel, metal | Grassrivers | -4969.2 -2540.6 1.9 | 42 |
| `0x3434d40de58c4eb2` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Grayson | -5640.5 6766.2 16.3 | 8 |
| `0x96fcd27485deaf07` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Grayson | -5640.4 6766.2 16.3 | 9 |
| `0x06e12b1515ea8642` | Outboard motor, rack · Pallet, pile · Rubbish, cardboard | Grayson | -5561.4 6898.1 7.9 | 81 |
| `0xa34f60fe9dde1a83` | Parasol, beach · Plastic table · Chair, metal | Grayson | -5675.1 6805.5 7.3 | 25 |
| `0xbe1796521c859ceb` | Parasol, beach · Plastic table · Chair, metal | Grayson | -5675.2 6805.5 7.3 | 27 |
| `0x2265a4af623c04fa` | Piece of scenery | Grayson | -4962.8 7111.2 4.5 | 3 |
| `0x458fce1b617f02f3` | Piece of scenery | Grayson | -5346.2 6688.8 65.9 | 4 |
| `0x583808c874e53727` | Piece of scenery | Grayson | -5591.2 6603.0 44.4 | 1 |
| `0xba6aacc21ed6a6b1` | Piece of scenery | Grayson | -5590.5 6598.4 47.0 | 3 |
| `0xe170efd19e527db8` | Piece of scenery | Grayson | -5348.2 6688.8 65.8 | 8 |
| `0xa6af04e56d21bbb9` | Planks, wood · Repeatable piece, wood | Grayson | -5639.0 6763.8 16.3 | 5 |
| `0xc778208feabec57c` | Sign · Sign, do not enter · Sign, MyWays, give way | Grayson | -5080.3 7054.6 31.8 | 93 |
| `0x5a8c3130773fba29` | Speed limit sign · Route number sign · Turn sign, left hairpin | Grayson | -5215.5 7005.0 27.3 | 31 |
| `0xbf15f380da3ecaa1` | Turn sign, left | Grayson | -5347.1 6694.4 65.8 | 9 |
| `0x34148d7708986b46` | Utility pole · Wall light | Grayson | -5786.9 6219.3 38.6 | 2 |
| `0x5ea2c7a8ce1d5481` | Wall light | Grayson | -5559.5 6895.0 10.4 | 10 |
| `0x220adf55c21397d6` | Rubbish, fruit · Horse | Gullet Marsh | -3800.7 -3562.7 1.0 | 9 |
| `0x55d15703372cb245` | Rubbish, fruit · Horse | Gullet Marsh | -3840.6 -3593.2 0.6 | 7 |
| `0xc5e7d6cdf9f936d9` | Swamp lily | Gullet Marsh | -3737.8 -3655.3 1.6 | 4 |
| `0x1109935d7ac43f02` | Swamp lily · Horse | Gullet Marsh | -3816.9 -3584.2 1.0 | 8 |
| `0x7e0933d1d4deaa74` | Swamp lily · Horse | Gullet Marsh | -3850.5 -3571.9 0.8 | 8 |
| `0x1cacf1198119521b` | Tree log · Swamp lily · Ivy, dry | Gullet Marsh | -3890.8 -3573.0 0.6 | 27 |
| `0x2f69f96c2a7016fe` | Carport · Canopy, metal · Front porch | Hamlet | -2879.5 -3325.8 6.6 | 69 |
| `0xe87bcc24647bef38` | Gazebo · Feather flag, Top Fun · Plastic table | Hamlet | -2245.7 -3334.0 9.6 | 54 |
| `0xf8c1b51bcd538e01` | Plastic barrier · Traffic drum | Hamlet | -2415.6 -3113.3 13.0 | 5 |
| `0xf3bf4c804ce220fb` | Container · Office desk · Wooden crate | Hyde Island | -2543.6 9080.5 7.1 | 104 |
| `0x7f5be334a19f47a7` | Book, log | Kalaga Reservoir | -2680.8 6541.5 173.8 | 1 |
| `0xd44f36b6f3360d5f` | Book, log | Kalaga Reservoir | -2557.1 6286.7 233.2 | 1 |
| `0x8663a924400b08c9` | Camping, tent · Plastic table · Chair, camping | Kalaga Reservoir | -3151.0 6300.4 314.7 | 55 |
| `0x1891d97621b2dafa` | Piece of scenery | Kalaga Reservoir | -2898.0 6752.0 107.0 | 36 |
| `0x6aa7a5ad95ed8edb` | Piece of scenery | Kalaga Reservoir | -2912.0 6751.6 112.0 | 53 |
| `0x6f9f5be363eb8caa` | Piece of scenery | Kalaga Reservoir | -2886.8 6752.0 102.0 | 33 |
| `0x734a5bd91444a289` | Piece of scenery | Kalaga Reservoir | -2261.5 6165.3 107.4 | 2 |
| `0x8808581d8752db36` | Piece of scenery | Kalaga Reservoir | -2457.9 6187.2 149.5 | 2 |
| `0x06937937bc00d656` | Wreck, pickup | Kalaga Reservoir | -2457.9 5884.8 70.0 | 2 |
| `0x08cfe66f2a8f92ba` | Piece of scenery | La Perle | -1239.9 1677.2 2.5 | 1 |
| `0x50d192b1366dfa02` | Electric fence | Lake Leonida | -2597.2 5535.7 45.3 | 2 |
| `0x28b75873771d8b02` | Piece of scenery | Lake Leonida | -2478.0 5589.1 54.5 | 3 |
| `0x44beefea3d3471cd` | Piece of scenery | Lake Leonida | -2478.1 5589.3 56.3 | 3 |
| `0x90b68cda5b34a4ae` | Piece of scenery | Lake Leonida | -2433.8 5473.7 38.1 | 3 |
| `0xfafe6cb8cb9a8a35` | Piece of scenery | Lake Leonida | -2597.2 5535.2 43.7 | 3 |
| `0xb7575f0751f76221` | Sign, for sale, Vice City | Lake Leonida | -2008.3 5356.8 21.0 | 1 |
| `0x7ca47a7d7794a541` | Container · Tarp, farm, rolled · Metal shelf | Lake Tallaloko | -1421.7 7057.3 95.7 | 105 |
| `0x42dc324f0a9f5f0b` | Container · Work light · Metal shelf | Lake Tallaloko | -1408.3 7066.4 30.8 | 47 |
| `0xca64dd4300c38330` | Container · Work light · Tarp, farm, rolled | Lake Tallaloko | -1408.9 7067.0 31.1 | 37 |
| `0xd42490fd3be3f7b9` | Log, kit · Container · Wreck, pickup, Duneloader | Lake Tallaloko | -1401.8 7015.8 96.8 | 1427 |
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
| `0x904fca2e4f17915c` | Container · Speaker · Generator | Leith River | -114.9 3462.2 3.1 | 22 |
| `0x430fcf04ffd64143` | Container · Speaker · Modern chair | Leith River | -114.9 3459.9 3.4 | 34 |
| `0xc05aa25668b2e77c` | Dining table · Barbecue · Speaker | Leith River | 270.4 3957.4 3.2 | 105 |
| `0x4be753fd99bf6901` | Gazebo · Feather flag, Top Fun · Plastic table | Leith River | -299.4 3649.8 7.3 | 51 |
| `0x693e056a29c7d4fa` | Paint, tub · Paint, tin · Handcuffs | Leith River | 8.4 3411.7 2.7 | 21 |
| `0x27a7afd8ee4d7491` | Parasol · Chair, folded · Cool box | Leith River | -64.2 3593.6 3.2 | 9 |
| `0x023d48fdbf7cb129` | Piece of scenery | Leith River | 103.3 3571.8 4.2 | 5 |
| `0x16041783ccabcee8` | Piece of scenery | Leith River | -114.9 3460.5 4.4 | 3 |
| `0x19c58fa2c9244d1e` | Piece of scenery | Leith River | -341.3 3752.3 9.8 | 3 |
| `0x30348bb389a8371d` | Piece of scenery | Leith River | -341.3 3752.3 9.1 | 3 |
| `0x6ed3877e30237d6a` | Police tape, door, cloth · Police tape, door frame, breakable · Police tape, end, right | Leith River | 103.3 3571.8 3.8 | 6 |
| `0x4bf800a580f8b822` | Police tape, door, cloth · Police tape, end, left · Police tape, door frame, cloth | Leith River | 7.9 3408.6 3.8 | 6 |
| `0x02b06e64604a622c` | Police tape, door, cloth · Police tape, end, right · Police tape, door frame, cloth | Leith River | -73.8 3597.6 3.8 | 5 |
| `0xcc5c473f5964cd46` | Roof vent · Rubbish · Rubbish, rubble | Leith River | 319.6 4432.8 25.6 | 47 |
| `0x942e5a5609a39e8c` | Toolbox · Bag, beach · Pipe | Leith River | 3.2 3502.5 3.3 | 9 |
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
| `0x0a09e75f3a2a969c` | Cargo ship · Cargo ship, bridge · Cargo ship, stern | Leonida Bay | -6488.5 -4367.8 10.3 | 1172 |
| `0x759c5152382c3352` | Cargo ship · Cargo ship, bridge · Cargo ship, stern | Leonida Bay | -6470.4 -4342.2 -20.4 | 943 |
| `0xa8f4c18811deed15` | Cargo ship · Cargo ship, bridge · Cargo ship, stern | Leonida Bay | -6486.7 -4371.3 7.5 | 1319 |
| `0xd8636b4f60507106` | Cargo ship, glass, bridge · Cargo ship, breakable, window | Leonida Bay | -6494.9 -4391.0 -0.8 | 44 |
| `0x128c4149e33e19c2` | Cargo, container | Leonida Bay | -6465.5 -4329.8 3.9 | 8 |
| `0x45742e93c45b710d` | Cargo, container | Leonida Bay | -6465.5 -4329.8 3.9 | 17 |
| `0x4c26c1582c634ac4` | Cargo, container | Leonida Bay | -6465.5 -4329.8 3.9 | 4 |
| `0x8444903721aad4c0` | Cargo, container · Cargo, crane · Cargo, barge | Leonida Bay | -6465.5 -4329.8 3.9 | 10 |
| `0x00f1bad117b60289` | Console · Console, end · Bookshelves | Leonida Bay | -6497.1 -4396.0 5.4 | 167 |
| `0x2fac75360fde6b47` | Console · Console, end · Bookshelves | Leonida Bay | -6503.4 -4395.1 29.9 | 159 |
| `0xd10b56629f63daba` | Console · Console, end · Bookshelves | Leonida Bay | -6499.9 -4396.6 27.6 | 167 |
| `0x732be22062d8fbcb` | Container | Leonida Bay | -6470.9 -4355.9 11.0 | 8 |
| `0xc7b3b2104c0fb711` | Container | Leonida Bay | -6465.1 -4330.0 7.3 | 6 |
| `0xd060beb3fa930c9a` | Container · Container, Jetsam | Leonida Bay | -6438.8 -4299.4 7.1 | 17 |
| `0xbbc85be6c10f8fa5` | Container · Container, tank | Leonida Bay | -6443.5 -4311.7 10.7 | 4 |
| `0xd0b5df926c04061c` | Container · Container, tank | Leonida Bay | -6444.6 -4311.6 15.9 | 6 |
| `0xee99dde912b3c6c1` | Container, Bilgeco · Container · Buoy, dock | Leonida Bay | -6490.4 -4369.2 0.3 | 140 |
| `0x03a5b6c6822826ed` | Container, tank · Container | Leonida Bay | -6460.6 -4342.0 8.8 | 4 |
| `0x4b99100ec99b4441` | Crane, dock · Container · Container, tank | Leonida Bay | -6498.6 -4432.5 0.9 | 65 |
| `0x2e6506378a8b4970` | Crane, dock · Rubbish · Rubbish, scrap | Leonida Bay | -6495.1 -4421.0 -24.6 | 55 |
| `0xb7f254e7029c27ab` | Crane, dock · Rubbish · Rubbish, scrap | Leonida Bay | -6511.7 -4443.3 1.4 | 72 |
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
| `0xf50616789ddee9b7` | Oil, container | Leonida State Prison | -5555.0 839.0 44.8 | 1 |
| `0x62fbad80da35052a` | Sign | Leonida State Prison | -4946.0 1741.8 25.0 | 1 |
| `0x1ffef88f7c70ced4` | Piece of scenery | MacAlister Gold Mine | -4450.6 7425.0 26.1 | 1 |
| `0x80479164980e7b2e` | Rubbish, fridge · Animal target · Tyre wall, double | MacAlister Gold Mine | -3819.1 7448.7 39.8 | 73 |
| `0x11d4dd36b450ccb2` | Utility pole · Wall light | MacAlister Gold Mine | -4683.8 7173.0 54.2 | 2 |
| `0x7cfe2bc585a51c83` | Wall light | MacAlister Gold Mine | -3924.5 7447.9 63.9 | 1 |
| `0xef879030cc2dcca7` | Wooden crate · Dog, animal, cage door · Rubbish, litter | MacAlister Gold Mine | -3820.0 7448.4 39.0 | 11 |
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
| `0x134dd0b67e0aa68f` | Piece of scenery | Manifest Canyon | -5455.8 5582.8 123.7 | 3 |
| `0x4a45dadfe9259ad5` | Piece of scenery | Manifest Canyon | -5455.8 5582.8 123.7 | 3 |
| `0x64b3b264207aef64` | Piece of scenery | Manifest Canyon | -5404.4 4598.9 2.4 | 6 |
| `0xae76e5f02aab4c28` | Piece of scenery | Manifest Canyon | -4885.2 5268.5 120.4 | 2 |
| `0xb54b774d577fc03f` | Piece of scenery | Manifest Canyon | -4703.7 5890.8 218.1 | 1 |
| `0xcb071096a103ee5b` | Piece of scenery | Manifest Canyon | -5871.3 5542.6 122.3 | 2 |
| `0xec5ef225a1b3702b` | Rubbish, fridge · Rubbish, table · Hay bale | Manifest Canyon | -5763.0 4551.4 17.0 | 27 |
| `0xe9c6158d580c6ac6` | Rubbish, scrap · Pills, press · Fire extinguisher | Manifest Canyon | -5454.4 5586.9 123.4 | 24 |
| `0xf6e56738ea3e5542` | Satellite dish · Rubbish | Manifest Canyon | -5406.5 4598.8 2.2 | 17 |
| `0x476216f8654ead62` | Wreck, pickup | Manifest Canyon | -5866.0 4530.6 11.7 | 4 |
| `0x60ddef7af4f2b880` | Wreck, sedan · Wreck, Blista · Rubbish, cardboard, flat | Manifest Canyon | -5907.8 4513.2 11.3 | 56 |
| `0x08c015c45ca5ab65` | Garage door, 3.5 × 3 m · Door, house · Door frame, 1.1 m | Millport | -1039.6 6364.3 30.8 | 8 |
| `0xf1d2f116a1033b21` | Garage door, frame, 3.5 × 3 m · Garage door, 3.5 × 3 m · Door, house | Millport | -1039.6 6364.3 30.8 | 9 |
| `0x4b6c9dd9fa60ae16` | Gazebo · Feather flag, Top Fun · Plastic table | Millport | -735.6 6152.2 19.8 | 49 |
| `0x1b301fcf1811dc87` | Piece of scenery | Millport | -1095.4 6450.3 39.3 | 1 |
| `0x1ea7047aaeeb04ef` | Planks, wood · Repeatable piece, wood | Millport | -1044.0 6362.9 30.8 | 5 |
| `0xa0fa43dbc713fd16` | Basket · Barrel · Barrel, metal | Millport Basin | -694.8 6644.3 1.8 | 9 |
| `0xb626f17e4e8727d3` | Gazebo · Feather flag, Top Fun · Picnic table | Moreau | -3510.8 7557.8 73.1 | 97 |
| `0xfbc4c9f92da33c54` | Piece of scenery | Moreau | -3651.4 8233.2 69.7 | 3 |
| `0x2148d5378e73e1f3` | Rail car, box · Rail car · Rubbish | Moreau | -3455.2 7727.9 71.0 | 51 |
| `0x52c68a6764df42bc` | Satellite dish · Rubbish | Moreau | -3650.7 8233.7 70.9 | 14 |
| `0x9d7ff09ab05b99fd` | Driftwood, large · Wreck, bus · Barrel, pile | Moreau River | -2554.2 7684.2 54.7 | 64 |
| `0xda61a654be792227` | Piece of scenery | Moreau River | -2522.4 7716.3 55.4 | 3 |
| `0xe52bfaa296dab42b` | Piece of scenery | Moreau River | -2276.8 7966.8 3.4 | 2 |
| `0xb43ddb0abb04ee74` | Satellite dish · Rubbish | Moreau River | -2521.4 7710.6 55.4 | 14 |
| `0xfc36b243576e0176` | Flag, hand | Mount Kalaga National Park | -3443.8 6475.1 394.2 | 1 |
| `0x8fc795fdca8b7aa6` | Piece of scenery | Mount Kalaga National Park | -4704.2 6282.4 262.7 | 3 |
| `0xdb1eaaa9ea0c15a5` | Piece of scenery | Mount Kalaga National Park | -3353.2 6233.2 360.5 | 3 |
| `0xdb4f19fec45df512` | Planks, wood · Rubbish, cardboard · Rubbish, tyre, pile | Mount Kalaga National Park | -4308.2 5586.1 108.1 | 8 |
| `0x5419b80df4ac5057` | Racing tent · Gazebo · Camera, video | Mount Kalaga National Park | -4357.8 5542.2 123.1 | 332 |
| `0x3d81bdb3ea40229e` | Irrigation | Nehrling River | -5688.4 409.7 10.3 | 21 |
| `0x116bff849d567dee` | Pallet box · Rubbish, debris | Nehrling River | -5480.8 -559.5 3.7 | 4 |
| `0x4e3f8e30b3b88375` | Cable drum · Rubbish, debris | Peacock Estates | -1479.7 -2658.4 5.0 | 2 |
| `0xae254d77640c3bce` | Container · Picnic table · Vending machine, soda | Pelican River | -4159.4 -2942.4 1.7 | 17 |
| `0xa6d058823b249aa6` | Gazebo · Container · Feather flag, Stanley | Pelican River | -4131.4 -2932.6 2.2 | 429 |
| `0x253eabff937c5d3a` | Gazebo · Deck chair · Chair, camping | Pelican River | -4408.4 -3327.5 3.4 | 46 |
| `0x72bb0c4195adad00` | Paint, tub · Rubbish, litter | Pelican River | -3742.0 -2711.0 58.1 | 2 |
| `0xc7f1175a27951e01` | Piece of scenery | Pelican River | -3726.1 -3160.4 3.0 | 1 |
| `0x9518999c7a0cda1c` | Planks, wood · Plastic chair | Pelican River | -4148.0 -2980.4 2.0 | 2 |
| `0x7934116ad7142ba1` | Racing tent · Feather flag · Plastic table | Pelican River | -4042.0 -2913.4 1.7 | 67 |
| `0x5bf8c5b993fc4c85` | Tarp · Chair, camping · Rubbish, litter | Pelican River | -4403.0 -3326.7 3.5 | 20 |
| `0x6112326bd0f253e9` | Tree log · Swamp lily | Pelican River | -3636.6 -3217.3 1.4 | 5 |
| `0x8bd20919542cef57` | Cage, animal · Rubbish, table · Wooden crate | Pelican Valley | -3569.4 -4082.0 1.4 | 22 |
| `0x5daff93d975ca5b6` | Cool box · Life jacket · Rubbish, debris | Pelican Valley | -3320.8 -4068.8 0.6 | 20 |
| `0xfb3f9d90aa393d7c` | Door, house | Pelican Valley | -3017.6 -4118.9 1.8 | 1 |
| `0x8e5ac7a2a7cd2dba` | Piece of scenery | Pelican Valley | -3019.8 -4120.8 1.7 | 2 |
| `0xd88dfa40639a06bc` | Plastic table · Chair, wood · Plastic chair | Pelican Valley | -3030.7 -4118.0 2.0 | 35 |
| `0xe53e73006b364011` | Plastic table · Chair, wood · Plastic chair | Pelican Valley | -3022.5 -4118.1 1.8 | 13 |
| `0xa058d9e19c313a7f` | Rubbish · Luggage · Bag, laptop | Pelican Valley | -4109.8 -3964.1 0.4 | 27 |
| `0x8c151a39d2936199` | Workbench, wood · Rubbish, litter · Cage, animal | Pelican Valley | -3569.8 -4084.4 1.5 | 81 |
| `0xa8532bbda55d8a26` | Cable drum · Planks, wood · Rubbish, debris | Peregrine Bay | -1878.8 -4056.3 1.3 | 3 |
| `0xe6f57075b6c32d1d` | Armchair, worn · Rubbish, cardboard, flat · Plastic chair | Port Gellhorn | -6771.6 4118.0 1.5 | 35 |
| `0x21a49669cab4a43e` | Arrow sign | Port Gellhorn | -6766.6 4031.6 2.9 | 1 |
| `0x378c20e09dfb2d48` | Arrow sign | Port Gellhorn | -6766.7 4032.1 2.9 | 1 |
| `0x50de3d6e12bb65c1` | Arrow sign | Port Gellhorn | -6766.8 4032.0 2.9 | 1 |
| `0x6c8d2104d11d3ae3` | Arrow sign | Port Gellhorn | -6767.3 4031.9 2.9 | 1 |
| `0x5d1595d988e99c8c` | Chair, camping · Dining table · Rubbish, litter | Port Gellhorn | -6754.3 4105.6 1.7 | 15 |
| `0x904ed6e15521c9a8` | Dumpster · Bricks, rubble · Bin bag | Port Gellhorn | -6527.9 4038.2 9.2 | 37 |
| `0xea688a836e4cc6b2` | Fire, beach · Chair, camping · Rubbish, litter | Port Gellhorn | -6772.1 4136.8 1.0 | 9 |
| `0x57688360ec513896` | Gazebo · Parasol · Pallet, stack | Port Gellhorn | -6559.8 4305.2 3.0 | 314 |
| `0xe4917dd574fc8783` | Handbag, commercial · Make-up, powder · Make-up, foundation | Port Gellhorn | -5689.5 3333.8 67.8 | 9 |
| `0xf4b3b6788a819730` | Handbag, commercial · Make-up, powder · Make-up, foundation | Port Gellhorn | -5635.5 3607.5 82.2 | 7 |
| `0x224a83fc9f594d87` | Homeless camp, tent · Homeless camp, cart · Rubbish, cardboard | Port Gellhorn | -6866.5 3962.6 14.4 | 332 |
| `0x00f9b25d92177b92` | Pallet, broken · Rubbish, litter · Fire, beach | Port Gellhorn | -6766.6 4102.4 1.6 | 7 |
| `0x6f9f62c73424be96` | Parasol · Bin bag · Rubbish, litter | Port Gellhorn | -6945.5 3690.9 2.4 | 55 |
| `0x7f533c6b01a5bec9` | Picnic table · Armchair, worn · Chair, camping | Port Gellhorn | -6755.8 3849.6 2.2 | 18 |
| `0x03f14e37aa9c98e4` | Picnic table · Rubbish, sofa · Table, cloth | Port Gellhorn | -6755.8 3850.3 2.2 | 88 |
| `0xc96d5626c44f42b3` | Picnic table · Rubbish, sofa · Table, cloth | Port Gellhorn | -6755.9 3850.2 2.6 | 162 |
| `0x192a746cc52fb162` | Piece of scenery | Port Gellhorn | -5719.3 4242.7 23.7 | 3 |
| `0x65f0c3812f9fca38` | Piece of scenery | Port Gellhorn | -5719.3 4242.7 23.7 | 3 |
| `0xedf39cc42a7e045e` | Piece of scenery | Port Gellhorn | -6948.7 3513.6 -0.2 | 1 |
| `0x26d03d3ff95d0520` | Pile of plant pots · Tarp · Rubbish, cardboard | Port Gellhorn | -6870.4 3959.6 13.1 | 178 |
| `0x27b56bb6fb819ac3` | Pumpkin · Watermelon | Port Gellhorn | -6127.6 3823.3 34.4 | 9 |
| `0xf300072ee02949f3` | Rubbish, cardboard, flat · Rubbish, litter · Plastic crate | Port Gellhorn | -6770.1 4103.3 1.5 | 16 |
| `0x139209b04cc7beba` | Rubbish, litter · Fire, beach · Cool box | Port Gellhorn | -6791.9 4092.7 1.0 | 6 |
| `0x471b4cfbf7d6a2fa` | Rubbish, sofa · Cardboard box, flat · Scrap, car, seat | Port Gellhorn | -6768.8 4105.9 1.6 | 79 |
| `0x7168b38868a3daf1` | Wreck, pickup · Barrel, pile · Rubbish, cardboard, flat | Port Gellhorn | -6047.4 3753.0 42.0 | 66 |
| `0x7db63cb374f95338` | Wreck, pickup · Boat, row · Rubbish, fridge | Port Gellhorn | -6093.7 3806.8 38.1 | 49 |
| `0x37c9a6d1733dab03` | Boat, row · Homeless camp, bed · Beach ball | Richard Barebone State Park | 234.4 5415.6 1.5 | 15 |
| `0x09c78854c7dd73d3` | Piece of scenery | Saint Attaway Islands | -3369.4 8322.9 9.5 | 2 |
| `0xb94c7abbcac1d9a7` | Boat, row · Royal palm leaves, dead · Homeless camp, bed | San Malo Bay | -6628.5 6794.0 1.3 | 19 |
| `0xbcad4d8317441528` | Boat, row · Homeless camp, bed · Beach ball | Sandbars | -9284.2 3685.0 1.5 | 21 |
| `0x6442e56933e995be` | Driftwood, medium · Group of coastal rocks · Palm tree props, medium | Sandbars | -9459.7 2407.8 1.4 | 48 |
| `0x72fb2818b5b865f6` | Piece of scenery | Shoeless Keys | -2820.9 -4492.7 1.4 | 2 |
| `0xdb3a0241b56bfcd9` | Piece of scenery | Shoeless Keys | -2810.6 -4498.1 1.4 | 2 |
| `0x1c2683e36a731e14` | Crate, water · Pallet box · Pot, Roman | Southside | -2165.9 -2419.2 3.2 | 4 |
| `0xdc373f99f4f3b36b` | Crate, water · Barrel, plastic · Barrel, plastic, crushed | Stockyard | -831.7 2246.3 5.6 | 9 |
| `0xb76c54dc3158dd59` | Backpack · Bottle | Tallaloko | -2025.5 7615.0 20.5 | 2 |
| `0x12b387cbd296c9a3` | Piece of scenery | Tallaloko | -2295.6 7635.2 16.9 | 3 |
| `0x31e2a203405d70fd` | Piece of scenery | Tallaloko | -2373.4 7400.7 65.9 | 2 |
| `0x952e73cacb9a9d5f` | Piece of scenery | Tallaloko | -2388.1 7609.3 33.2 | 162 |
| `0xf1350d82b2b04f54` | Piece of scenery | Tallaloko | -2294.6 7631.1 12.0 | 3 |
| `0xf7b9b25c0552ed47` | Piece of scenery | Tallaloko | -2384.7 7610.5 32.6 | 154 |
| `0x1eca6069fac445b9` | Utility pole · Wall light | Tallaloko | -2047.6 7523.0 55.0 | 2 |
| `0x4ffb9356c4a5085d` | Barge · Jump ramp, papaya, Vice City · Dredger | Three Toe Lake | -3804.5 -357.7 6.5 | 63 |
| `0xa614cb3860d9f7c7` | Pipes, plastic, stack · Pipes, stack · Sign | Three Toe Lake | -3643.8 -666.8 10.6 | 20 |
| `0x3154bf620310f2ce` | Backpack · Plank, wood · Dumbbell | Tortoise Lake | -6127.7 391.4 59.5 | 18 |
| `0x3daf38709ab4cdbe` | Barrel, plastic · Cool box · Chainsaw | Tortoise Lake | -6633.0 786.8 2.5 | 25 |
| `0x14de3a3f613bd9bb` | Gazebo · Feather flag, Top Fun · Plastic table | Tortoise Lake | -6468.8 489.9 7.9 | 52 |
| `0x91c22e06ad153771` | Hay bale | Tortoise Lake | -6237.5 1143.8 34.7 | 9 |
| `0x4683be0f2cf86f10` | Work light · Camera, digital · Police tape, door, cloth | Tortoise Lake | -6640.4 788.9 1.8 | 37 |
| `0x98694c7dda397fb9` | Garden hose · Paddling pool · Wheelchair, broken | Vinewood Beach | 647.8 3879.2 5.2 | 235 |
| `0x097f1c35b66881d1` | Bridge · Kudzu, dry, round · Motorway sign, straight on | Waning Sands | -161.9 5052.6 23.1 | 16 |
| `0xd84158503bde2554` | Equipment, box · Traffic cone | Waning Sands | -807.8 4410.6 19.1 | 3 |
| `0x39d6a6ba0e7db306` | Metal shelf · Stepladder · Drawer | Waning Sands | -769.7 4378.2 19.8 | 136 |
| `0x80b13c3dc0684611` | Motorway sign, straight on · Motorway sign, exit direction · Highway, sign | Waning Sands | -162.3 5052.3 23.5 | 14 |
| `0x1b32b54c08fe3de2` | Parasol · Fridge · Barbecue | Waning Sands | -327.4 4341.2 3.8 | 27 |
| `0x46c1040935839c13` | Safe, reinforced, large | Waning Sands | -762.9 4373.3 19.1 | 1 |
| `0xad4b64289c813112` | Sign, for sale, garage | Waning Sands | -807.5 4409.7 22.3 | 1 |
| `0x20247a34f113a17d` | Bag, parachute · Light, airport, warning · Wall light | Watson Bay | -4457.9 -3745.4 36.4 | 26 |
| `0x1f103e4a924a287e` | Gazebo · Lobster, boxes · Concrete barrier | Watson Bay | -5374.3 -3120.6 2.4 | 160 |
| `0x185ae1805faf41c9` | Gazebo · Lobster, boxes · Wooden crate | Watson Bay | -5373.9 -3109.8 2.4 | 170 |
| `0xceb391193f501a46` | Piece of scenery | Watson Bay | -4456.4 -3744.8 36.0 | 3 |
| `0x1ec3c7182d86481b` | Tower · Pipes | Watson Bay | -4455.2 -3746.2 13.8 | 12 |
| `0x693a795ab24a24ad` | Tower · Pipes · Drill | Watson Bay | -4455.2 -3746.2 13.8 | 14 |
| `0x0104885a15199c7c` | Tree log · Swamp lily | Watson Bay | -4649.5 -3569.4 1.5 | 5 |
| `0x97ae04a48a6e6140` | Cool box · Toolbox · Crisps, bag, open | Wetman Bay | -3897.7 -4768.9 1.6 | 9 |
| `0x37ddac512f6cadff` | Chair, camping · Chair, folded · Rubbish, litter | Wild Hog Point | -7146.8 3152.2 1.4 | 60 |
| `0x1958a1ad4d555637` | Chair, folded · Plastic table, folding · Cool box | Wild Hog Point | -7144.5 3153.9 1.5 | 40 |
| `0xf2d1e2be495d63f6` | Container · Wooden crate · Pallet box | Wild Hog Point | -7752.2 3202.0 1.1 | 38 |
| `0xc8a238a30569558b` | Floatie · Rubbish, litter · Fire, beach | Wild Hog Point | -7148.8 3155.9 1.4 | 10 |
| `0x024c183b0f3f0684` | Piece of scenery | Zephyr Islands | -7506.5 6481.9 125.1 | 2 |
| `0xd0b4f0e38f224221` | Tree log · Open hut · Rubble, group | Zephyr Islands | -7510.1 6468.2 124.7 | 297 |

## At sea and mini-games

| Layer | What it puts in place | Near | Place | Objects |
|---|---|---|---|---|
| `0x20dd08c493551677` | Bridge, stairs · Cargo ship, doors · Door, ship | Dalton Island | 4583.1 -3665.9 9.9 | 71 |
| `0x444181adc629b113` | Bridge, stairs · Cargo ship, doors · Door, ship | Dalton Island | 4583.2 -3665.9 23.2 | 71 |
| `0x5ce1aba46bb024f9` | Bridge, stairs · Cargo ship, doors · Door, ship | Dalton Island | 4583.1 -3665.9 13.3 | 71 |
| `0x622fbe7664c92c4e` | Bridge, stairs · Cargo ship, doors · Door, ship | Dalton Island | 4583.2 -3665.9 16.6 | 71 |
| `0x9ee4aebac51f4c82` | Bridge, stairs · Cargo ship, doors · Door, ship | Dalton Island | 4583.2 -3665.9 19.9 | 71 |
| `0xce5ec528897f460b` | Bridge, stairs · Cargo ship, doors · Door, ship | Dalton Island | 4583.2 -3665.9 26.5 | 71 |
| `0xc7289965973b17b9` | Cargo ship · Cargo ship, bridge · Cargo ship, stern | Dalton Island | 4622.2 -3695.8 10.2 | 1246 |
| `0x12c5b21ccdbb4e66` | Cargo ship, doors · Cargo, door frame | Dalton Island | 4661.8 -3721.1 7.3 | 4 |
| `0x34f067cac80eedcb` | Cargo ship, doors · Cargo, door frame | Dalton Island | 4674.1 -3731.4 7.3 | 4 |
| `0x4085c6b194128b1a` | Cargo ship, doors · Cargo, door frame | Dalton Island | 4634.7 -3698.4 7.3 | 4 |
| `0x98bbb9a33b9cd10a` | Cargo ship, doors · Cargo, door frame | Dalton Island | 4607.7 -3675.8 7.3 | 4 |
| `0xda519eaddd5873ea` | Cargo ship, stern · Cargo ship · Cargo ship, hatch | Dalton Island | 4674.4 -3704.5 5.3 | 338 |
| `0x770a63779fb4772d` | Console · Console, end · Bookshelves | Dalton Island | 4584.2 -3667.1 29.9 | 167 |
| `0xa17e7276459c7b89` | Console · Console, end · Unit | Dalton Island | 4700.8 -3724.4 20.5 | 91 |
| `0xd3a4ca0a6251bb2b` | Pipes, bridge · Pipes, corridor · Locker room | Dalton Island | 4581.8 -3664.2 5.3 | 85 |
