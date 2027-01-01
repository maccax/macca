# Doors

The 3,570 doors of the map. [SetDoorLocked](functions/SetDoorLocked.md) and [SetDoorOpen](functions/SetDoorOpen.md) take the first column, from the server for everyone or from a client; [GetDoors](functions/GetDoors.md) gives those around a place.

The last column is the layer of the map a door comes with: the door is there only when this layer is in place. Give it to [RequestIpl](functions/RequestIpl.md); [map-layers.md](map-layers.md) says what each layer brings. Empty: the door is always there.

The functions of the game itself work another way: [GetDoorIdFromHash](natives/OBJECT/GetDoorIdFromHash.md) takes the first column too and gives the door its number, which the other functions of doors take. A door answers only when the player is close enough
for the game to have loaded it: [DoorSystemGetIsPhysicsLoaded](natives/OBJECT/DoorSystemGetIsPhysicsLoaded.md) says so. Ask only for the doors near the player, never for the whole list: the game keeps a place for each one until it closes, and has a fixed number of them.

```lua
-- client: is the door of the vault closed?
local door = GetDoorIdFromHash(0x0001776E)
if DoorSystemGetIsPhysicsLoaded(door) then print(IsDoorClosed(door)) end
```

## Inside a building

| Door | What it is | Near | Place | Model | Layer |
|---|---|---|---|---|---|
| `0x40500CA2` | Hog Stars: door, 1.1 m | Acacia St, Ambrosia | -2782.80 4054.04 22.66 | `mint_door_36a_1m1_xx_b` |  |
| `0xA6A82EF0` | Bridge Control: door, 1.1 m | Admiral Cswy, Starfish Island | 1179.44 70.45 18.09 | `mint_door_07b_1m1_xx_b` |  |
| `0x048D9B03` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1084.91 -27.21 4.03 | `mint_door_36a_1m_st_b` |  |
| `0x05638B31` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1088.91 -17.57 4.03 | `mint_door_40a_1m_xx_b` |  |
| `0x2E314D93` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1088.91 -36.84 4.03 | `mint_door_36a_1m_st_b` |  |
| `0x413482DA` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1090.69 -16.65 4.03 | `mint_door_40a_1m_xx_b` |  |
| `0x876F2563` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1089.57 -22.52 4.03 | `mint_door_36a_1m_ut_l` |  |
| `0xA9CB40D9` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1083.99 -25.43 4.03 | `mint_door_36a_1m_st_b` |  |
| `0xB71C001D` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1087.98 -35.06 4.03 | `mint_door_36a_1m_st_b` |  |
| `0xF4BBFB5C` | National Coast Guard: door, 1 m | Admiral Cswy, Waxman Island | 1090.50 -24.30 4.03 | `mint_door_36a_1m_ut_r` |  |
| `0x116533D5` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1074.19 -11.70 4.03 | `mint_door_36a_1m1_of_l` |  |
| `0x204A527C` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1083.38 -30.60 4.03 | `mint_door_36a_1m1_st_b` |  |
| `0x2C0569F2` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1080.97 -21.70 4.03 | `mint_door_36a_1m1_ba_l` |  |
| `0x8B33A7CB` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1085.59 -34.85 7.03 | `mint_door_36a_1m1_st_b` |  |
| `0x9B25A680` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1082.40 -22.37 4.03 | `mint_door_36a_1m1_to_l` |  |
| `0xA9516488` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1085.59 -34.85 4.03 | `mint_door_36a_1m1_st_b` |  |
| `0xAB86C742` | National Coast Guard: door, 1.1 m | Admiral Cswy, Waxman Island | 1089.91 -38.75 4.03 | `mint_door_36a_1m1_sr_l` |  |
| `0x625BAFF0` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2971.10 4644.88 28.78 | `mint_door_18a_1m1_xx_b` |  |
| `0x7D5D23ED` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2981.76 4646.56 28.78 | `mint_door_36a_1m1_of_l` |  |
| `0x826CF012` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2974.10 4645.76 28.78 | `mint_door_18a_1m1_xx_b` |  |
| `0xED2B5B68` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2978.19 4646.96 28.78 | `mint_door_43a_1m1_xx_b` |  |
| `0xA77D76A2` | Xero Gas + 247: door, 1.1 m | Atlantic Ave, Atlantic Island | 938.22 2916.10 5.57 | `mint_door_36a_1m1_ba_l` |  |
| `0xFC5F196F` | Xero Gas + 247: door, 1.1 m | Atlantic Ave, Atlantic Island | 946.84 2907.97 5.57 | `mint_door_36a_1m1_of_l` |  |
| `0x07142986` | Flat, Ocean Beach: door, 1.1 m | Atlantic Ave, Ocean Beach | 1804.43 21.69 2.01 | `mint_door_26a_1m1_xx_b` |  |
| `0x931615D0` | Gabriel Wexler: door, 1.1 m | Atlantic Ave, Ocean Beach | 1826.29 601.97 3.12 | `mint_door_41a_1m1_of_l` |  |
| `0x347E9D81` | ¡Superprecios! Market: door, 1.1 m | Atlantic Ave, Ocean Beach | 1803.63 38.12 2.50 | `mint_door_36a_1m1_sr_r` |  |
| `0x5B897853` | Doigt d'Or: door, 1.1 m | Atlantic Ave, Oldby Island | 1965.89 1172.21 4.71 | `mint_door_36a_1m1_to_l` |  |
| `0x61E38517` | Doigt d'Or: door, 1.1 m | Atlantic Ave, Oldby Island | 1965.89 1173.14 4.71 | `mint_door_36a_1m1_to_r` |  |
| `0x62674B95` | Roof access, Tequesta: door, 1 m | Barentine Dr, Tequesta | -857.83 -1557.90 116.50 | `mint_door_37a_1m_fo_b` |  |
| `0x88471754` | Roof access, Tequesta: door, 1 m | Barentine Dr, Tequesta | -856.54 -1559.43 116.50 | `mint_door_37a_1m_fo_b` |  |
| `0x8D069B83` | Roof access, Tequesta: door, 1 m | Barentine Dr, Tequesta | -867.94 -1566.39 116.50 | `mint_door_37a_1m_fo_b` |  |
| `0xFAF9F768` | Roof access, Tequesta: door, 1 m | Barentine Dr, Tequesta | -866.65 -1567.92 116.50 | `mint_door_37a_1m_fo_b` |  |
| `0x43257786` | Ayoka Jewelers: door, 1.1 m | Barlow St, Oldby Island | 1659.88 1356.59 2.04 | `mint_door_41a_1m1_ba_r` |  |
| `0x4F5B5F9F` | Y Hotel: door, 1.1 m | Barlow St, Oldby Island | 1993.09 1583.22 24.78 | `mint_door_30a_1m1_fr_l` |  |
| `0x5DA4FC32` | Y Hotel: door, 1.1 m | Barlow St, Oldby Island | 1963.09 1583.22 24.78 | `mint_door_30a_1m1_fr_l` |  |
| `0x6D9A72A7` | Y Hotel: door, 1.1 m | Barlow St, Oldby Island | 2004.69 1589.89 24.78 | `mint_door_54a_1m1_xx_b` |  |
| `0x74566666` | Y Hotel: door, 1.1 m | Barlow St, Oldby Island | 1999.10 1586.40 24.78 | `mint_door_30b_1m1_fr_l` |  |
| `0xD5989C5B` | Y Hotel: door, 1.1 m | Barlow St, Oldby Island | 2007.11 1588.45 24.78 | `mint_door_54a_1m1_xx_b` |  |
| `0xFF5F1632` | Y Hotel: door, 1.1 m | Barlow St, Oldby Island | 1999.76 1589.07 24.78 | `mint_door_54a_1m1_xx_b` |  |
| `0x5ABF2A5B` | First Pointe: door, 1.1 m | Barlow St, Vice Beach | 1360.34 1381.26 11.31 | `mint_door_36a_1m1_xx_b` |  |
| `0x82994A7B` | First Pointe: door, 1.1 m | Barlow St, Vice Beach | 1354.14 1381.77 11.31 | `mint_door_26a_1m1_fr_b` |  |
| `0x8833403D` | Urban Edge: door, glass | Barlow St, Vice Beach | 1498.08 1339.92 2.81 | `prop_am_door_glass_01a_r` |  |
| `0xB3E197AD` | Urban Edge: door, glass | Barlow St, Vice Beach | 1498.31 1337.98 2.81 | `prop_am_door_glass_01a_l` |  |
| `0x0F18DEA2` | Watson Bay Safehouse: door, 1.1 m | Baypoint Rd, Watson Bay | -4585.20 -2933.85 5.23 | `mint_door_31a_1m1_xx_b` |  |
| `0x80CBFB94` | Xero Gas Station: door, 1.1 m | Bayside Dr, Tequesta | -1111.48 -879.29 1.72 | `mint_door_36a_1m1_ba_l` |  |
| `0x409D17D9` | Pegassi Residences: door, 1.1 m | Bayside Dr, Tequesta Retreat | 4.67 -956.46 183.76 | `mint_door_47a_1m1_xx_b` | `bk_04_int_pent_a` |
| `0x95160109` | Pegassi Residences: door, 1.1 m | Bayside Dr, Tequesta Retreat | 3.56 -955.83 183.34 | `mint_door_47a_1m1_xx_b` | `bk_04_int_pent_a` |
| `0x98D0C83B` | Pegassi Residences: door, 1.1 m | Bayside Dr, Tequesta Retreat | 6.94 -956.32 183.76 | `mint_door_47a_1m1_xx_b` | `bk_04_int_pent_a` |
| `0x710F4121` | Pegassi Residences: door, flat | Bayside Dr, Tequesta Retreat | 6.78 -928.39 183.33 | `mint_bk04_apt_1_door_cold_room` | `bk_04_int_pent_a` |
| `0x121A5977` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 5.87 -942.00 183.33 | `mint_bk04_penthouse_door_02a` | `bk_04_int_pent_a` |
| `0x1452ACF8` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -2.37 -938.84 183.33 | `mint_bk04_penthouse_door_01b` | `bk_04_int_pent_a` |
| `0x29B82B10` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 0.86 -957.26 183.33 | `mint_bk04_penthouse_door_01a` | `bk_04_int_pent_a` |
| `0x59215BCF` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 3.22 -958.56 183.34 | `mint_bk04_penthouse_door_01a` | `bk_04_int_pent_a` |
| `0x643DCCCD` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -7.41 -944.81 183.33 | `mint_bk04_penthouse_door_01b` | `bk_04_int_pent_a` |
| `0x739863F8` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 4.63 -952.69 188.33 | `mint_bk04_penthouse_door_02a` | `bk_04_int_pent_a` |
| `0x73C68CD6` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 0.21 -961.38 193.53 | `mint_bk04_penthouse_door_01b` | `bk_04_int_pent_a` |
| `0x8191286B` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -9.09 -962.67 193.53 | `mint_bk04_penthouse_door_01a` | `bk_04_int_pent_a` |
| `0x8CC6C48A` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -9.09 -962.68 193.53 | `mint_bk04_penthouse_door_01a` | `bk_04_int_pent_b` |
| `0xB13A1597` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 6.59 -944.50 188.33 | `mint_bk04_penthouse_door_01b` | `bk_04_int_pent_a` |
| `0xC2D73AF2` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 4.71 -936.83 183.33 | `mint_bk04_penthouse_door_01b` | `bk_04_int_pent_a` |
| `0xCB15C44E` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 6.86 -940.62 188.33 | `mint_bk04_penthouse_door_01a` | `bk_04_int_pent_a` |
| `0xF59F22C9` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 5.94 -933.96 183.33 | `mint_bk04_penthouse_door_01d` | `bk_04_int_pent_a` |
| `0xFC1ADA1E` | Globe Oil + Randy's: door, 1.1 m | Beaumont Ave, Watson Bay | -4842.45 -3373.55 2.20 | `mint_door_36a_1m1_ba_r` |  |
| `0x05EA9D26` | Cecilia's Mansion: door, 0.825 m | Belville | -1422.22 3376.91 36.71 | `mint_door_20b_m825_xx_b` |  |
| `0x33017FD5` | Cecilia's Mansion: door, 0.825 m | Belville | -1421.66 3375.36 36.71 | `mint_door_20b_m825_xx_b` |  |
| `0x557A37DD` | Cecilia's Mansion: door, 0.825 m | Belville | -1423.97 3374.12 32.71 | `mint_door_20a_m825_xx_b` |  |
| `0xF7947A8B` | Cecilia's Mansion: door, 0.825 m | Belville | -1425.52 3373.56 32.71 | `mint_door_20a_m825_xx_b` |  |
| `0x1821E0AE` | Factory, Big Pine: door, 1.1 m | Big Pine | -5421.80 -1097.81 51.17 | `mint_door_36a_1m1_ut_b` |  |
| `0x006E578D` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2654.73 -4165.91 -8.98 | `mint_bunker_door_01` |  |
| `0x295BC2EA` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2659.95 -4191.39 -8.98 | `mint_bunker_door_01` |  |
| `0x43281755` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2671.65 -4216.72 -8.98 | `mint_bunker_door_01` |  |
| `0x501E23A2` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2653.47 -4201.61 -8.98 | `mint_bunker_door_01` |  |
| `0x93C8E965` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2662.77 -4203.98 -8.97 | `mint_bunker_door_01` |  |
| `0xBFCD1F8E` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2640.74 -4210.49 -8.98 | `mint_bunker_door_01` |  |
| `0xF3220E23` | Abandoned Site: bunker, door | Boundary Rd, Shoeless Keys | -2657.63 -4204.73 -8.98 | `mint_bunker_door_01` |  |
| `0xA0F2AD7D` | Abandoned Site: door | Boundary Rd, Shoeless Keys | -2643.65 -4160.79 -8.97 | `prop_am_door_comind_04a_l` |  |
| `0xF6BC21A6` | Abandoned Site: door, bunker, 1.1 m | Boundary Rd, Shoeless Keys | -2644.98 -4159.02 -1.28 | `mint_door_bunker_1m1_xx_b` |  |
| `0x098F347B` | Chatfield Storage: door, 1.1 m | Bowsprit St, Panos Plaza | 117.75 361.66 6.14 | `mint_door_42a_1m1_xx_b` |  |
| `0x0D40140D` | House, Hamlet: door, 1.1 m | Bush Ct, Hamlet | -2867.48 -3343.97 6.64 | `mint_door_26a_1m1_xx_b` |  |
| `0x872936BA` | House, Hamlet: door, 1.1 m | Bush Ct, Hamlet | -2866.60 -3349.05 6.64 | `mint_door_26a_1m1_xx_b` |  |
| `0x71D1BA73` | House, Tortoise Lake: door, 1.1 m | Cassia St, Tortoise Lake | -6534.43 13.23 7.22 | `mint_door_26a_1m1_xx_b` |  |
| `0xC834F443` | House, Tortoise Lake: door, 1.1 m | Cassia St, Tortoise Lake | -6532.77 2.51 7.22 | `mint_door_26a_1m1_xx_b` |  |
| `0x094653CA` | Waste Water Plant: door, 1 m | Catalan Bay | 476.80 -1256.42 -3.26 | `mint_door_36a_1m_ut_l` |  |
| `0x23D508E7` | Waste Water Plant: door, 1 m | Catalan Bay | 476.97 -1258.41 -3.26 | `mint_door_36a_1m_ut_r` |  |
| `0x8C4891C4` | Lombank: door, 1.1 m | Catalan Blvd, Bayside | -360.72 1609.17 1.94 | `mint_door_36a_1m1_of_l` |  |
| `0x44F37EDB` | VC Heights Apts: door, 1.1 m | Catalan Blvd, Bayside | -481.75 1223.92 7.09 | `mint_door_26a_1m1_fr_b` |  |
| `0x92764246` | VC Heights Apts: door, 1.1 m | Catalan Blvd, Bayside | -475.31 1230.96 7.09 | `mint_door_26a_1m1_fr_b` |  |
| `0xC5DB809D` | VC Heights Apts: door, 1.1 m | Catalan Blvd, Bayside | -479.94 1225.32 7.09 | `mint_door_26a_1m1_fr_b` |  |
| `0x1751D56E` | Megamundo: gate | Catalan Blvd, Downtown | -463.02 -292.08 3.07 | `prop_am_gate_dn28_off_1_01a` |  |
| `0x65877200` | Megamundo: gate | Catalan Blvd, Downtown | -463.18 -291.16 3.07 | `prop_am_gate_dn28_off_1_01a` |  |
| `0x91997A3D` | Megamundo: gate | Catalan Blvd, Downtown | -462.83 -293.16 3.07 | `prop_am_gate_dn28_off_1_01a` |  |
| `0xAABBAC8D` | Megamundo: gate | Catalan Blvd, Downtown | -462.99 -292.25 3.07 | `prop_am_gate_dn28_off_1_01a` |  |
| `0x06FBEA45` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -470.60 -281.86 84.46 | `mint_door_50a_1m1` |  |
| `0x67F955C7` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -478.31 -277.95 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x68D1AAA9` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -477.18 -284.38 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x813BAC45` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -467.91 -283.74 96.34 | `mint_door_15a_1m1_xx_b` |  |
| `0x93A58838` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -471.37 -276.73 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0xD64D680A` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -470.23 -283.16 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0xE8A3E602` | Offices, Downtown: door, 1.1 m | Catalan Blvd, Downtown | -469.53 -283.26 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0x1975477B` | Pronto Art: door, 1.1 m | Catalan Blvd, Stockyard | -333.85 1679.02 5.20 | `mint_door_40a_1m1_xx_b` |  |
| `0x203AC0D0` | Pronto Art: door, 1.1 m | Catalan Blvd, Stockyard | -319.19 1667.90 2.13 | `mint_door_40x_1m1_xx_b` |  |
| `0x7C3F10F5` | Pronto Art: door, 1.1 m | Catalan Blvd, Stockyard | -333.32 1675.33 5.20 | `mint_door_40a_1m1_xx_b` |  |
| `0x2473E889` | Elm Row Treatment: door, 1 m | Catalan Key | -377.55 -2643.49 2.40 | `mint_door_39a_1m_xx_b` |  |
| `0x3070FF9F` | Elm Row Treatment: door, 1 m | Catalan Key | -376.31 -2645.06 2.40 | `mint_door_39a_1m_xx_b` |  |
| `0x16CF64DB` | Elm Row Treatment: door, 1.1 m | Catalan Key | -361.09 -2637.15 6.40 | `mint_door_39a_1m1_xx_b` |  |
| `0x6E630964` | Elm Row Treatment: door, 1.1 m | Catalan Key | -363.03 -2641.67 2.40 | `mint_door_47a_1m1_xx_b` |  |
| `0xEFB8AEC8` | Elm Row Treatment: door, 1.1 m | Catalan Key | -369.81 -2644.02 6.40 | `mint_door_39a_1m1_xx_b` |  |
| `0xFA4DC3F2` | Elm Row Treatment: door, 1.1 m | Catalan Key | -367.45 -2642.16 6.40 | `mint_door_39a_1m1_xx_b` |  |
| `0xFB0DB216` | Dale's Shopwell: door, 1.1 m | Cavalry St, Port Gellhorn | -6335.83 3303.18 4.45 | `mint_door_36a_1m1_ba_l` |  |
| `0x6C198B52` | Pearl Hair Salon: door, metal bars | Cavalry St, Port Gellhorn | -6334.43 3280.16 4.45 | `prop_am_door_metalbars_01a_l` |  |
| `0x748A42D1` | Druthers State Bank: door, 1.1 m | Chastity Ave, Belville | -1383.35 2790.18 9.82 | `mint_door_26a_1m1_ba_r` |  |
| `0x7B280E20` | Druthers State Bank: door, 1.1 m | Chastity Ave, Belville | -1389.84 2785.22 9.82 | `mint_door_26a_1m1_ba_l` |  |
| `0x2302B628` | Druthers State Bank: vault door, 1.1 m | Chastity Ave, Belville | -1398.25 2783.74 9.82 | `mint_door_vault_01b_1m1_r` |  |
| `0xF4E07F06` | Peewees: door, 1.1 m | Chastity Ave, Belville | -1381.82 2886.69 10.12 | `mint_door_36a_1m1_to_l` |  |
| `0x44087D77` | Caminos Associates: door, 1.1 m | Cicada Ave, Hamlet | -2597.08 -3177.17 8.18 | `mint_door_30a_1m1_xx_b` |  |
| `0x5D093DEB` | LTD Gas Station: door, 1.1 m | Cicada Ave, Hamlet | -2577.87 -3053.83 10.15 | `mint_door_36a_1m1_ba_l` |  |
| `0x3A2DAFF9` | Sound4Sound: door, 1.1 m | Coral Ave, Stockyard | -393.20 1911.74 2.44 | `mint_door_36a_1m1_fo_b` |  |
| `0x6E2D489A` | Sound4Sound: door, 1.1 m | Coral Ave, Stockyard | -401.50 1904.68 2.44 | `mint_door_36a_1m1_sr_l` |  |
| `0xB7DB2B56` | Sound4Sound: door, 1.1 m | Coral Ave, Stockyard | -395.87 1907.03 2.44 | `mint_door_36a_1m1_fo_b` |  |
| `0xFEC0B920` | Sound4Sound: door, 1.1 m | Coral Ave, Stockyard | -395.06 1905.35 2.44 | `mint_door_36a_1m1_xx_b` |  |
| `0x78D6C264` | Leonida Carrier Ltd: roller door, 3 × 2.7 m | Criollo Way, Balsero | -2322.08 691.87 3.33 | `prop_am_door_roller_02a_3mx2m7xm5_pl` |  |
| `0xBD606DDC` | Sipster: door, 1.1 m | Crockett Ter, Decor District | -332.08 2297.97 2.15 | `mint_door_36a_1m1_of_l` |  |
| `0xB109B164` | ShoreFront: door, 1.1 m | D St, Vice Beach | 1787.26 1158.74 3.09 | `mint_door_36a_1m1_of_l` |  |
| `0xEDA418A8` | ShoreFront: door, 1.1 m | D St, Vice Beach | 1787.26 1152.34 3.12 | `mint_door_36a_1m1_to_r` |  |
| `0xF64DC477` | ShoreFront: door, 1.1 m | D St, Vice Beach | 1789.01 1162.59 3.09 | `mint_door_36a_1m1_fo_b` |  |
| `0x609C7A49` | ShoreFront: vault door, 1.1 m | D St, Vice Beach | 1787.57 1166.63 3.09 | `mint_door_vault_01b_1m1_r` |  |
| `0xC8D6F415` | Drip Drops: door, 1.1 m | Del Rio Blvd, La Perle | -1004.40 1490.43 3.50 | `mint_door_36a_1m1_ba_l` |  |
| `0x7A4880EE` | Lockup: door, 1.1 m | Del Rio Blvd, La Perle | -987.80 1346.64 3.64 | `mint_door_36a_1m1_ut_b` |  |
| `0x37B5C7D1` | Palmis Liquor: door, 1.1 m | Del Rio Blvd, La Perle | -1071.72 1260.41 4.18 | `mint_door_36a_1m1_ba_r` |  |
| `0x94740803` | Vetiver Minimarket: door, 1 m | Del Rio Blvd, La Perle | -1002.47 1540.68 3.56 | `mint_door_36a_1m_ba_r` |  |
| `0xE8DCCCBA` | Vetiver Minimarket: door, refrigeration, 1.1 m | Del Rio Blvd, La Perle | -994.54 1537.95 3.56 | `mint_door_refrigeration_02b_1m1_xx` |  |
| `0x5498302D` | Blessed Market: door, 1.1 m | Del Rio Blvd, Rockridge | -1097.33 1210.58 4.42 | `mint_door_36a_1m1_ba_l` |  |
| `0x01E3514E` | Druthers State Bank: door, 1.1 m | Discovery St, Belville | -1403.02 2800.66 13.94 | `mint_door_20a_1m1_xx_b` |  |
| `0xFC9327EA` | Druthers State Bank: door, 1.1 m | Discovery St, Belville | -1406.12 2790.81 9.82 | `mint_door_26a_1m1_ba_r` |  |
| `0x0802C939` | Paper Boys: door, 1.1 m | Discovery St, Belville | -998.55 2957.10 11.07 | `mint_door_36a_1m1_of_r` |  |
| `0x257A69E5` | Paper Boys: door, 1.1 m | Discovery St, Belville | -1040.94 2936.15 11.07 | `mint_door_36a_1m1_ba_r` |  |
| `0x975E8E61` | Paper Boys: door, 1.1 m | Discovery St, Belville | -1039.80 2942.37 17.07 | `mint_door_36a_1m1_of_l` |  |
| `0xD16BC047` | Paper Boys: door, 1.1 m | Discovery St, Belville | -987.85 2941.34 11.07 | `mint_door_36a_1m1_sr_l` |  |
| `0x3A213FE4` | 247 Gas Station: door, 1.1 m | Discovery St, Emerald Springs | -3379.49 2817.53 11.66 | `mint_door_36a_1m1_sr_l` |  |
| `0x794B1F7E` | 247 Gas Station: door, 1.1 m | Discovery St, Emerald Springs | -3376.22 2822.56 11.66 | `mint_door_36a_1m1_xx_b` |  |
| `0x8DAF4846` | 247 Gas Station: door, 1.1 m | Discovery St, Emerald Springs | -3380.12 2813.71 11.66 | `mint_door_36a_1m1_ba_l` |  |
| `0x9C206528` | 247 Gas Station: door, 1.1 m | Discovery St, Emerald Springs | -3372.98 2824.69 11.66 | `mint_door_36a_1m1_ba_r` |  |
| `0x425BF3CD` | House, Gambit Bay: door, 1.1 m | Dolphin Dr, Gambit Bay | -1940.47 -5446.87 2.31 | `mint_door_26a_1m1_xx_b` |  |
| `0xE238D68C` | House, Gambit Bay: door, 1.1 m | Dolphin Dr, Gambit Bay | -1937.56 -5436.43 2.31 | `mint_door_26a_1m1_xx_b` |  |
| `0xB3EB1045` | Island Dreams: door, 1.1 m | Dolphin Dr, Key Lento | -2005.86 -5708.02 1.22 | `mint_door_26a_1m1_of_l` |  |
| `0xED5EC4D1` | Sweetbay Inn: door, 1.1 m | East Buckley Dr, Capri | -6792.02 143.77 14.32 | `mint_door_39a_1m1_xx_b` |  |
| `0x02FFE951` | Temner Technologies: door, house | East Buckley Dr, Tortoise Lake | -6619.90 494.67 15.99 | `prop_am_door_res_16a_l` |  |
| `mint_door_36a_1m1_of_l` | ICEGEM: door, 1.1 m | East Royale St, Downtown | -617.14 -154.73 2.50 | `mint_door_36a_1m1_of_l` |  |
| `0xEE3EA2BD` | Payday Loans Store: door, 1.1 m | El Joven Blvd, Southside | -1661.44 -2046.69 4.03 | `mint_door_40a_1m1_ba_l` |  |
| `0xCEEA6B9E` | Redshaw's Store: door, 1.1 m | Forest Mill Rd, Dawson Dam | -3163.39 6966.14 138.77 | `mint_door_36a_1m1_ba_l` |  |
| `0x374FD6E6` | House, Capri: door, 1.1 m | Fortuna St, Capri | -6743.16 24.59 9.84 | `mint_door_26a_1m1_xx_b` |  |
| `0x65C483F1` | House, Capri: door, 1.1 m | Fortuna St, Capri | -6742.60 35.41 9.84 | `mint_door_26a_1m1_xx_b` |  |
| `0xD1790AB4` | House, Tortoise Lake: door, 1.1 m | Fortuna St, Tortoise Lake | -6634.32 80.67 8.48 | `mint_door_26a_1m1_xx_b` |  |
| `0x196F5D20` | Mansion, Peacock Estates: door, 0.825 m | Gable Dr, Peacock Estates | -1032.53 -2671.32 2.59 | `mint_door_20b_m825_xx_b` |  |
| `0xE1F6EE1C` | Mansion, Peacock Estates: door, 0.825 m | Gable Dr, Peacock Estates | -1031.47 -2672.58 2.59 | `mint_door_20c_m825_xx_l` |  |
| `0x1DDDC843` | Whisler Motorsport: door, 1.1 m | Gellhorn | -6433.80 2593.34 16.67 | `mint_door_36a_1m1_of_r` |  |
| `0x2EF45928` | Whisler Motorsport: door, 1.1 m | Gellhorn | -6438.91 2593.76 16.67 | `mint_door_36a_1m1_of_r` |  |
| `0x2A16879F` | Cash Flow Loans: door, 1.1 m | Gellhorn Ave, Port Gellhorn | -6408.77 3916.23 16.70 | `mint_door_40a_1m1_ba_r` |  |
| `0x26145D06` | Hank's Waffles: door, 1.1 m | Gellhorn Ave, Port Gellhorn | -6187.44 4541.00 13.92 | `mint_door_36a_1m1_of_l` |  |
| `0x346DF9B9` | Hank's Waffles: door, 1.1 m | Gellhorn Ave, Port Gellhorn | -6181.43 4541.84 13.92 | `mint_door_36a_1m1_of_l` |  |
| `0x5D5116A2` | Hank's Waffles: door, 1.1 m | Gellhorn Ave, Port Gellhorn | -6186.96 4533.49 13.92 | `mint_door_36a_1m1_xx_b` |  |
| `0x8C5D299A` | Hank's Waffles: door, 1.1 m | Gellhorn Ave, Port Gellhorn | -6183.62 4531.55 13.92 | `mint_door_36a_1m1_ba_r` |  |
| `0x71215DBF` | National Coast Guard: door, 1.1 m | Gellhorn Raceway | -7567.89 1963.44 5.80 | `mint_door_30a_1m1_of_r` |  |
| `0x3BA143E3` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6382.81 3586.84 6.69 | `mint_door_26a_1m1_xx_b` |  |
| `0x58C13624` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6377.34 3586.38 6.69 | `mint_door_20a_1m1_to_l` |  |
| `0x70D1AE47` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6380.90 3578.73 6.69 | `mint_door_40a_1m1_kt_b` |  |
| `0xC51AEEF8` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6379.31 3593.88 6.70 | `mint_door_40c_1m1_st_b` |  |
| `0xE498907C` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6385.47 3586.02 6.69 | `mint_door_40a_1m1_kt_b` |  |
| `0xF0FF00DF` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6361.18 3565.05 6.69 | `mint_door_26a_1m1_xx_b` |  |
| `0xF9F9C396` | Delights Cabaret: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6366.74 3592.13 6.69 | `mint_door_26a_1m1_xx_b` |  |
| `0x1117F2D7` | Delights Cabaret: shop counter, door | Glenwood Ave, Port Gellhorn | -6376.58 3579.95 7.28 | `mint_counter_retail_door_01b` |  |
| `0x56817F5F` | June Import & Export: door, 1.1 m | Glenwood Ave, Port Gellhorn | -6496.15 3563.83 4.20 | `mint_door_36a_1m1_to_r` |  |
| `0x0A187EFC` | Aqua Stadium: door, 1.1 m | Gloriana Key Rd, Gloriana Key | 589.82 -1828.85 1.97 | `mint_door_40a_1m1_xx_b` |  |
| `0x642BC463` | House, Belville: door, 1.1 m | Grace Ave, Belville | -1436.45 2997.01 14.24 | `mint_door_26a_1m1_xx_b` |  |
| `0x766C2F6D` | House, Belville: door, house | Grace Ave, Belville | -1440.50 2999.71 14.24 | `prop_am_door_res_12b_r` |  |
| `0xD741F117` | House, Belville: door, house | Grace Ave, Belville | -1443.10 2999.71 14.24 | `prop_am_door_res_12b_l` |  |
| `0x14B5F4FB` | Warehouse, Ocean Beach: door, 1.1 m | Grape St, Ocean Beach | 1806.96 602.46 3.34 | `mint_door_26a_1m1_of_l` |  |
| `0x55E8F188` | Warehouse, Ocean Beach: door, 1.1 m | Grape St, Ocean Beach | 1816.86 607.75 3.34 | `mint_door_07a_1m1_xx_b` |  |
| `0x50C1698B` | UFO, Grassrivers: bunker, door | Grassrivers | -4943.43 -2427.89 150.00 | `mint_bunker_door_01` | `int_ufo_1` |
| `0xC02D0942` | UFO, Grassrivers: bunker, door | Grassrivers | -4945.36 -2435.23 150.00 | `mint_bunker_door_01` | `int_ufo_1` |
| `0xF7930CE1` | UFO, Grassrivers: bunker, door | Grassrivers | -4945.90 -2420.71 150.00 | `mint_bunker_door_01` | `int_ufo_1` |
| `0xAA4EA41F` | UFO, Grassrivers: door, UFO, black | Grassrivers | -5124.82 -2430.36 150.00 | `prop_am_door_ufo_black_to_black_01a` | `int_ufo_1` |
| `0xD93E2949` | UFO, Grassrivers: door, UFO, black | Grassrivers | -5010.92 -2426.41 150.00 | `prop_am_door_ufo_black_to_black_01a` | `int_ufo_1` |
| `0xDECCBE80` | UFO, Grassrivers: door, UFO, black | Grassrivers | -4980.82 -2430.36 150.00 | `prop_am_door_ufo_black_to_black_01a` | `int_ufo_1` |
| `0x5C368176` | UFO, Grassrivers: door, UFO, black, white | Grassrivers | -5082.92 -2426.42 150.00 | `prop_am_door_ufo_black_to_white_01a` | `int_ufo_1` |
| `0x845B9885` | UFO, Grassrivers: door, UFO, black, white | Grassrivers | -5052.72 -2430.35 150.00 | `prop_am_door_ufo_black_to_white_01a` | `int_ufo_1` |
| `0xBC1F564F` | UFO, Grassrivers: door, UFO, white, black | Grassrivers | -5154.92 -2426.42 150.00 | `prop_am_door_ufo_white_to_black_01a` | `int_ufo_1` |
| `0x917AA684` | Righto Cash & Carry: door, 1 m | Grisette Ave, Hamlet | -2759.12 -3364.64 3.50 | `mint_door_36a_1m_ba_r` |  |
| `0xAAC35915` | Righto Cash & Carry: door, 1 m | Grisette Ave, Hamlet | -2757.13 -3364.82 3.50 | `mint_door_36a_1m_ba_l` |  |
| `0x5AF54AD0` | Righto Cash & Carry: reinforced shop door | Grisette Ave, Hamlet | -2747.51 -3356.73 3.50 | `prop_am_door_shop_secure_01a_l` |  |
| `0x17C4EC54` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 244.04 -332.07 4.01 | `mint_door_36a_1m_sr_r` |  |
| `0x3CA27828` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 244.97 -328.59 4.01 | `mint_door_36a_1m_sr_l` |  |
| `0x3E8AEBE1` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 235.92 -329.89 4.01 | `mint_door_36a_1m_sr_r` |  |
| `0x5F303D43` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 246.90 -329.11 4.01 | `mint_door_36a_1m_sr_r` |  |
| `0x5FB62E37` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 237.85 -330.41 4.01 | `mint_door_36a_1m_sr_l` |  |
| `0x663C4A3B` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 238.79 -326.93 4.01 | `mint_door_36a_1m_sr_r` |  |
| `0xD4CBA75C` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 236.85 -326.42 4.01 | `mint_door_36a_1m_sr_l` |  |
| `0xEEFCDF02` | Port VC Terminal: door, 1 m | Gulf St, Waxman Island | 245.97 -332.58 4.01 | `mint_door_36a_1m_sr_l` |  |
| `0x609B0823` | Port VC Terminal: door, 1.1 m | Gulf St, Waxman Island | 250.83 -319.86 4.01 | `mint_door_36a_1m1_sr_l` |  |
| `0x667E0D03` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2785.36 -2910.34 11.35 | `mint_door_40a_1m1_xx_b` |  |
| `0x65E74A4C` | The Borough Condos: door, 1.1 m | Harbor Sound Dr, Tequesta | -844.11 -1539.31 7.46 | `mint_door_27a_1m1_xx_b` |  |
| `0x344EE413` | Lombank: door, 1.1 m | Harborside Ave, Ocean Beach | 1400.40 369.71 2.71 | `mint_door_36a_1m1_ba_l` |  |
| `0x0F557C6C` | Lombank: door, reinforced | Harborside Ave, Ocean Beach | 1402.52 370.38 2.71 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x506CACDE` | Lombank: vault door, 1.1 m | Harborside Ave, Ocean Beach | 1397.32 371.05 2.71 | `mint_door_vault_01b_1m1_l` |  |
| `0x69743B6C` | Cellerica Center: door, 1 m | Harmony Dr, Belville | -1290.85 2684.06 9.88 | `mint_door_36a_1m_fo_b` |  |
| `0xDEC6589E` | Cellerica Center: door, 1 m | Harmony Dr, Belville | -1288.85 2684.06 9.88 | `mint_door_36a_1m_fo_b` |  |
| `0xBF1976B0` | Cellerica Center: door, 1.1 m | Harmony Dr, Belville | -1297.87 2693.46 9.88 | `mint_door_36a_1m1_of_r` |  |
| `0xC21379BF` | Fleeca Bank: door, reinforced | Huevo St, Ocean Beach | 1797.62 517.72 2.46 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x2A549214` | Jacob's Tavern: door, 1.1 m | Jackson Lane, Millport | -1106.30 6497.10 29.61 | `mint_door_40a_1m1_to_l` |  |
| `0x707DC8AF` | Jacob's Tavern: door, 1.1 m | Jackson Lane, Millport | -1103.27 6490.59 29.61 | `mint_door_40a_1m1_ba_l` |  |
| `0xA9C9624C` | Jacob's Tavern: door, 1.1 m | Jackson Lane, Millport | -1100.16 6480.22 29.61 | `mint_door_40a_1m1_xx_b` |  |
| `0xAC69CF7F` | Jacob's Tavern: door, 1.1 m | Jackson Lane, Millport | -1101.61 6483.84 34.01 | `mint_door_17a_1m1_xx_b` |  |
| `mint_toilet_stall_door_01a` | Jacob's Tavern: toilet stall, door | Jackson Lane, Millport | -1102.64 6495.95 29.92 | `mint_toilet_stall_door_01a` |  |
| `0x52ECF508` | Flat, Ocean Beach: door, 1.1 m | Jasmina Blvd, Ocean Beach | 1805.89 21.60 2.01 | `mint_door_26a_1m1_xx_b` |  |
| `0x10C6D16C` | Avery Pawn: door, 1.1 m | Kindly Way, Port Gellhorn | -6381.11 3846.51 16.66 | `mint_door_36a_1m1_of_l` |  |
| `0xC7C04DE0` | Avery Pawn: door, 1.1 m | Kindly Way, Port Gellhorn | -6378.46 3843.56 16.66 | `mint_door_36a_1m1_ba_l` |  |
| `0x77B37493` | Cash Flow Loans: door, 1.1 m | Kindly Way, Port Gellhorn | -6418.88 3912.57 16.70 | `mint_door_37a_1m1_xx_b` |  |
| `0x68FFD72C` | Cash Flow Loans: door, reinforced | Kindly Way, Port Gellhorn | -6411.98 3912.87 16.70 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x448A2F43` | Uncle Jack's Liquor: door, 1 m | Kindly Way, Port Gellhorn | -6379.79 3865.08 16.66 | `mint_door_36a_1m_ba_r` |  |
| `0xC8803729` | Uncle Jack's Liquor: door, 1 m | Kindly Way, Port Gellhorn | -6379.79 3863.08 16.66 | `mint_door_36a_1m_ba_l` |  |
| `0xB9171857` | Uncle Jack's Liquor: door, 1.1 m | Kindly Way, Port Gellhorn | -6391.14 3861.68 16.66 | `mint_door_36a_1m1_of_r` |  |
| `0x3B268686` | Fleeca Bank: door, 1.1 m | Laguna Ln, Key Lento | -2695.90 -6140.45 3.88 | `mint_door_18a_1m1_xx_b` |  |
| `0x9812A722` | Fleeca Bank: door, 1.1 m | Laguna Ln, Key Lento | -2700.83 -6143.60 3.88 | `mint_door_36a_1m1_of_l` |  |
| `0xA420DCFE` | Fleeca Bank: door, 1.1 m | Laguna Ln, Key Lento | -2695.66 -6141.90 3.88 | `mint_door_36a_1m1_ba_r` |  |
| `0xD0727968` | Fleeca Bank: door, reinforced | Laguna Ln, Key Lento | -2699.65 -6146.73 3.88 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0xB4C1C86C` | Bunker, Lake Leonida: door | Lake Leonida | -2543.09 5450.79 33.67 | `prop_am_door_metalbunker_01a_r` |  |
| `0x1FFCDF8D` | Bunker, Lake Leonida: door, 1.1 m | Lake Leonida | -2534.66 5448.24 33.49 | `mint_door_40a_1m1_xx_b` |  |
| `0x9110B375` | Bunker, Lake Leonida: door, 1.1 m | Lake Leonida | -2563.16 5446.45 33.67 | `mint_door_43a_1m1_ba_b` |  |
| `0x8E5D97C4` | Bunker, Lake Leonida: door, 1.3 m | Lake Leonida | -2546.58 5449.95 33.67 | `mint_door_36a_1m3_xx_b` |  |
| `0x305FEB5E` | House, Ambrosia: door, 1.1 m | Lakewood Way, Ambrosia | -2694.40 4304.57 22.25 | `mint_door_26a_1m1_xx_b` |  |
| `0x07591219` | Food Court: door, commercial | Leith River | -205.64 3997.97 5.62 | `prop_am_door_com_01a_l` |  |
| `0x1F7E106D` | Food Court: door, commercial | Leith River | -205.64 4016.17 5.62 | `prop_am_door_com_18a_r` |  |
| `0x314098E9` | Food Court: door, commercial | Leith River | -205.64 3976.57 5.62 | `prop_am_door_com_01a_r` |  |
| `0x3C827358` | Food Court: door, commercial | Leith River | -180.32 4008.16 5.62 | `prop_am_door_com_01a_l` |  |
| `0x3FEBFA2F` | Food Court: door, commercial | Leith River | -180.32 4006.16 5.62 | `prop_am_door_com_01a_r` |  |
| `0x7C8C4A8C` | Food Court: door, commercial | Leith River | -205.64 4014.17 5.62 | `prop_am_door_com_18a_l` |  |
| `0xA935556F` | Food Court: door, commercial | Leith River | -205.64 3999.97 5.62 | `prop_am_door_com_01a_r` |  |
| `0xDE2272AA` | Food Court: door, commercial | Leith River | -205.64 3974.57 5.62 | `prop_am_door_com_01a_l` |  |
| `0x95F8E248` | Skala: door, 1.1 m | Leith River | -126.15 3976.68 5.62 | `mint_door_36a_1m1_ba_r` |  |
| `0xFE365ED7` | House, Leonida State Prison: door, 1.1 m | Leonida State Prison | -5614.23 1085.27 53.54 | `mint_door_26a_1m1_xx_b` |  |
| `0x4175ABA8` | H J Edwards Airport: door, 1 m | Loggerhead Rd, Bobcat Key | -5902.21 -2448.23 1.73 | `mint_door_36a_1m_xx_b` |  |
| `0xA5A6740C` | H J Edwards Airport: door, 1 m | Loggerhead Rd, Bobcat Key | -5903.87 -2449.35 1.73 | `mint_door_36a_1m_xx_b` |  |
| `0x5E466545` | H J Edwards Airport: door, 1.1 m | Loggerhead Rd, Bobcat Key | -5918.14 -2437.94 1.70 | `mint_door_44a_1m1_xx_b` |  |
| `0xEEDBFEC5` | H J Edwards Airport: door, 1.1 m | Loggerhead Rd, Bobcat Key | -5934.21 -2405.03 1.69 | `mint_door_48a_1m1_xx_b` |  |
| `0xCE5BB1FD` | Jim's Mini Mart: reinforced shop door | Longship Dr, Watson Bay | -5147.41 -3191.82 2.52 | `prop_am_door_shop_secure_01a_l` |  |
| `0x3E428EA1` | House, Leith River: door, 1.1 m | Mamey Cir, Leith River | -1.59 3512.48 2.68 | `mint_door_26a_1m1_xx_b` |  |
| `0x5388FB9C` | House, Leith River: door, 1.1 m | Mamey Cir, Leith River | -2.89 3512.71 2.68 | `mint_door_26a_1m1_xx_b` |  |
| `0x83EC3FFE` | Ambrosia Liquors: door, 1.1 m | Maple Ln, Ambrosia | -3223.38 4245.55 27.43 | `mint_door_36a_1m1_ba_l` |  |
| `0x9789BAAA` | Ambrosia Liquors: door, 1.1 m | Maple Ln, Ambrosia | -3220.84 4249.80 27.43 | `mint_door_36a_1m1_ba_r` |  |
| `0x72B7AFBA` | Port VC Terminal: door, 1.1 m | Mariner's Hwy, Waxman Island | 380.33 -367.03 4.01 | `mint_door_36a_1m1_of_l` |  |
| `0xA523801B` | Port VC Terminal: door, 1.1 m | Mariner's Hwy, Waxman Island | 381.94 -373.78 4.01 | `mint_door_36a_1m1_sr_l` |  |
| `0x05C8AF2D` | Ship, Waxman Island: door, 1.1 m | Mariner's Hwy, Waxman Island | 238.53 -270.53 6.53 | `mint_door_40a_1m1_st_b` |  |
| `0x35F24671` | Waxman Island: door | Mariner's Hwy, Waxman Island | 333.51 -470.45 -28.74 | `prop_am_door_comind_01a_l` |  |
| `0x3F55FB04` | Dutch Courage: door, 1.1 m | Mirimar Dr, Crosstown | -658.51 1211.72 2.00 | `mint_door_36a_1m1_ba_l` |  |
| `0x4D1C1690` | Dutch Courage: door, 1.1 m | Mirimar Dr, Crosstown | -660.82 1208.96 2.00 | `mint_door_36a_1m1_sr_l` |  |
| `0x2E23589F` | Dutch Courage: reinforced shop door | Mirimar Dr, Crosstown | -665.15 1222.56 2.00 | `prop_am_door_shop_secure_01a_l` |  |
| `0x274DB4AB` | Jack of Hearts: door, 1.1 m | Mirimar Dr, Crosstown | -676.57 1205.29 2.26 | `mint_door_40a_1m1_ba_l` |  |
| `0xC9AB284A` | Jack of Hearts: door, 1.1 m | Mirimar Dr, Crosstown | -675.48 1205.01 5.62 | `mint_door_40a_1m1_xx_b` |  |
| `0xD12D892A` | Jack of Hearts: door, 1.1 m | Mirimar Dr, Crosstown | -669.10 1197.24 2.26 | `mint_door_40a_1m1_st_b` |  |
| `0xECBDD72E` | Jack of Hearts: door, 1.1 m | Mirimar Dr, Crosstown | -674.77 1227.37 1.78 | `mint_door_40a_1m1_ba_l` |  |
| `0x5268996D` | Mount Hailes Club: door, 1.1 m | Mount Hailes Club | -1154.76 5338.65 34.34 | `mint_door_27a_1m1_fo_b` |  |
| `0x18603302` | Quick Buck: door, 1.1 m | NE 13th St, La Perle | -625.35 1638.51 2.24 | `mint_door_40a_1m1_ba_r` |  |
| `0x57D49C5C` | Lombank: door, 1.1 m | NE 14th St, Bayside | -364.91 1616.33 1.94 | `mint_door_36a_1m1_ba_l` |  |
| `0x1F5FB882` | Lombank: door, reinforced | NE 14th St, Bayside | -364.33 1618.47 1.94 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0xBC8435E1` | Lombank: vault door, 1.1 m | NE 14th St, Bayside | -367.69 1614.44 1.93 | `mint_door_vault_01b_1m1_l` |  |
| `0x0B8D95AE` | Lucretia Law Group: door, 1 × 2.8 m | NE 1st Ave, Downtown | -546.58 197.83 1.56 | `mint_door_49a_1mx2m8_b` |  |
| `0x6846CF1F` | Lucretia Law Group: door, 1 × 2.8 m | NE 1st Ave, Downtown | -548.51 198.35 1.56 | `mint_door_49a_1mx2m8_b` |  |
| `0xAA7EB0BF` | Lucretia Law Group: door, 1 × 2.8 m | NE 1st Ave, Downtown | -544.34 202.36 1.56 | `mint_door_49a_1mx2m8_b` |  |
| `0xE75188CC` | Lucretia Law Group: door, 1 × 2.8 m | NE 1st Ave, Downtown | -543.82 204.29 1.56 | `mint_door_49a_1mx2m8_b` |  |
| `0x1572DD37` | Galina Opera House: door, 1 m | NE 1st Ave, Panos Plaza | -525.66 690.85 20.73 | `mint_door_41a_1m_st_b` |  |
| `0x26E39E57` | Galina Opera House: door, 1 m | NE 1st Ave, Panos Plaza | -527.91 698.79 20.73 | `mint_door_41a_1m_fo_b` |  |
| `0x3576C414` | Galina Opera House: door, 1 m | NE 1st Ave, Panos Plaza | -526.51 692.32 14.74 | `mint_door_41a_1m_st_b` |  |
| `0x3894A386` | Galina Opera House: door, 1 m | NE 1st Ave, Panos Plaza | -523.93 691.84 20.73 | `mint_door_41a_1m_st_b` |  |
| `0xEFEEB91D` | Galina Opera House: door, 1 m | NE 1st Ave, Panos Plaza | -524.77 693.31 14.74 | `mint_door_41a_1m_st_b` |  |
| `0xFACCC626` | Galina Opera House: door, 1 m | NE 1st Ave, Panos Plaza | -529.64 697.80 20.73 | `mint_door_41a_1m_fo_b` |  |
| `0x5F69C91C` | Big House Storage: roller door, 2 × 2.7 m | NE 2nd Ave, Crosstown | -629.52 718.89 26.14 | `prop_am_door_roller_02b_2mx2m7xm5` |  |
| `0x465A0A7D` | Vice City Pawn: door, 1.1 m | NE 3rd Ave, Crosstown | -672.02 1181.53 2.33 | `mint_door_36a_1m1_ba_r` |  |
| `0x547D26C3` | Vice City Pawn: door, 1.1 m | NE 3rd Ave, Crosstown | -675.34 1183.30 2.34 | `mint_door_36a_1m1_to_l` |  |
| `0x6A97D2F8` | Vice City Pawn: door, 1.1 m | NE 3rd Ave, Crosstown | -679.58 1179.06 2.34 | `mint_door_36a_1m1_of_l` |  |
| `0x79F971BB` | Vice City Pawn: door, 1.1 m | NE 3rd Ave, Crosstown | -677.04 1176.51 2.34 | `mint_door_36a_1m1_sr_l` |  |
| `0x3DDB4898` | Vice City Pawn: reinforced shop door | NE 3rd Ave, Crosstown | -667.90 1177.84 2.34 | `prop_am_door_shop_secure_01a_l` |  |
| `0xCFC556E6` | Lucretia Law Group: door, 1.1 m | NE 3rd St, Downtown | -543.48 194.44 6.21 | `mint_door_37a_1m1_fo_b` |  |
| `0xF71EBC34` | Lucretia Law Group: door, 1.1 m | NE 3rd St, Downtown | -534.15 199.82 6.21 | `mint_door_37a_1m1_fo_b` |  |
| `0xFE7C6411` | Lucretia Law Group: door, 1.1 m | NE 3rd St, Downtown | -537.69 197.36 10.45 | `mint_door_37a_1m1_fo_b` |  |
| `0x03D9FC24` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -681.94 1202.89 5.62 | `mint_door_40a_1m1_xx_b` |  |
| `0x0A2A75AA` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -679.62 1203.40 2.26 | `mint_door_40a_1m1_to_r` |  |
| `0x10797FAD` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -691.70 1197.74 5.62 | `mint_door_36a_1m1_xx_b` |  |
| `0x222C3F69` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -679.02 1196.96 2.26 | `mint_door_40a_1m1_xx_b` |  |
| `0x36414D39` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -689.35 1229.49 2.62 | `mint_door_40a_1m1_st_b` |  |
| `0x38A65458` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -697.88 1200.11 2.62 | `mint_door_40a_1m1_ba_l` |  |
| `0x56E17317` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -679.62 1210.06 5.80 | `mint_door_40a_1m1_xx_b` |  |
| `0x6F62BD4A` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -689.47 1205.66 5.62 | `mint_door_36a_1m1_fo_b` |  |
| `0x72A58D7B` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -693.23 1230.61 5.62 | `mint_door_40a_1m1_st_b` |  |
| `0x809287D9` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -682.80 1208.68 5.63 | `mint_door_36a_1m1_of_r` |  |
| `0x85F5B2F2` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -689.36 1229.47 5.62 | `mint_door_40a_1m1_st_b` |  |
| `0x889B2840` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -698.08 1212.88 5.62 | `mint_door_40a_1m1_sr_r` |  |
| `0x91520160` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -693.88 1208.45 5.62 | `mint_door_40a_1m1_sr_l` |  |
| `0xA7102CDC` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -695.57 1217.52 5.62 | `mint_door_40a_1m1_xx_b` |  |
| `0xABB72096` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -689.36 1229.47 9.02 | `mint_door_40a_1m1_st_b` |  |
| `0xBF44C089` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -693.37 1217.52 5.62 | `mint_door_40a_1m1_xx_b` |  |
| `0xC45CA559` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -679.61 1210.05 2.62 | `mint_door_40a_1m1_xx_b` |  |
| `0xC6685608` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -691.34 1225.57 5.62 | `mint_door_40a_1m1_xx_b` |  |
| `0xCBEE7698` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -689.34 1202.85 5.62 | `mint_door_36a_1m1_fo_b` |  |
| `0xCF4231C9` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -680.68 1213.54 2.78 | `mint_door_48a_1m1_xx_b` |  |
| `0xD2EA2387` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -683.67 1228.19 2.62 | `mint_door_40a_1m1_ba_l` |  |
| `0xD9B1121D` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -691.15 1200.18 5.62 | `mint_door_40a_1m1_xx_b` |  |
| `0xDE3C3EC5` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -678.97 1200.15 2.26 | `mint_door_40a_1m1_to_l` |  |
| `0xE91DA14F` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -694.22 1192.11 3.02 | `mint_door_40a_1m1_st_b` |  |
| `0xF7CC3BF5` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -681.36 1206.92 2.62 | `mint_door_40a_1m1_ba_l` |  |
| `0xF89F82EA` | Jack of Hearts: door, 1.1 m | NE 4th Ave, Crosstown | -685.84 1235.61 1.90 | `mint_door_40a_1m1_ba_r` |  |
| `0x51585B25` | Xero Gas Station: door, 1.1 m | NE 4th Ave, Crosstown | -705.17 1161.51 2.24 | `mint_door_36a_1m1_ba_l` |  |
| `0x1359ED19` | Kirkwood Distribution: door, 1.1 m | NE 4th Ave, La Perle | -673.92 1347.82 1.61 | `mint_door_40a_1m1_xx_b` |  |
| `0x28173F04` | Kirkwood Distribution: door, 1.1 m | NE 4th Ave, La Perle | -660.08 1350.24 1.61 | `mint_door_40a_1m1_sr_l` |  |
| `0x0CF51BCC` | NINE1NINE: toilet stall, door | NE 6th St, Crosstown | -673.07 467.12 6.95 | `mint_toilet_stall_door_01a` |  |
| `0x7EE6FFAE` | NINE1NINE: toilet stall, door | NE 6th St, Crosstown | -672.95 465.73 6.95 | `mint_toilet_stall_door_01a` |  |
| `0x170CD511` | Lombank: door, 1.1 m | NE Vice Ct, Downtown | -604.67 -287.89 2.44 | `mint_door_36a_1m1_of_r` |  |
| `0x1CC884EC` | Lombank: door, 1.1 m | NE Vice Ct, Downtown | -595.40 -290.27 2.44 | `mint_door_18a_1m1_xx_b` |  |
| `0x37FABB50` | Lombank: door, 1.1 m | NE Vice Ct, Downtown | -601.40 -290.23 2.44 | `mint_door_18a_1m1_xx_b` |  |
| `0x2EF427A3` | Payday Loans Store: door, 1.1 m | NW 10th Ave, Rockridge | -1156.24 1011.55 5.84 | `mint_door_40a_1m1_ba_r` |  |
| `0x21065422` | Delgado & Sons: door, 1 m | NW 14th Ave, Salton | -1837.97 363.13 2.35 | `mint_door_36a_1m_sr_l` |  |
| `0x8BB1297E` | Delgado & Sons: door, 1 m | NW 14th Ave, Salton | -1838.15 365.12 2.35 | `mint_door_36a_1m_sr_r` |  |
| `0xEE8C6C62` | Delgado & Sons: door, 1.1 m | NW 14th Ave, Salton | -1837.83 368.96 2.35 | `mint_door_36a_1m1_ba_r` |  |
| `0xF96D8CB3` | Delgado & Sons: door, 1.1 m | NW 14th Ave, Salton | -1835.98 367.87 2.35 | `mint_door_36a_1m1_of_l` |  |
| `0xB833EBE4` | RON Gas Station: door, 1.1 m | NW 15th Ave, Salton | -1971.69 184.22 2.50 | `mint_door_36a_1m1_ba_l` |  |
| `0x1DCF9CB6` | The Vault: door, 1 m | NW 1st Ave, Crosstown | -781.80 482.29 12.06 | `mint_door_31b_1m_fo_b` |  |
| `0xC314E73E` | The Vault: door, 1 m | NW 1st Ave, Crosstown | -783.80 482.29 12.06 | `mint_door_31b_1m_fo_b` |  |
| `0x0DC119CB` | The Vault: door, 1.1 m | NW 1st Ave, Crosstown | -781.35 478.25 3.42 | `mint_door_40a_1m1_xx_b` |  |
| `0x01B39E16` | Vice Civic Center: door | NW 1st Ave, Downtown | -850.17 77.65 10.98 | `prop_am_door_comind_01a_r` |  |
| `0x1766FE69` | Vice Civic Center: door | NW 1st Ave, Downtown | -856.59 90.96 2.00 | `prop_am_door_comind_01a_r` |  |
| `0x3CBDAC5C` | Vice Civic Center: door | NW 1st Ave, Downtown | -858.09 85.16 2.00 | `prop_am_door_comind_01a_r` |  |
| `0xABF27291` | Vice Civic Center: door | NW 1st Ave, Downtown | -857.97 77.65 10.98 | `prop_am_door_comind_01a_r` |  |
| `0xC54B5A33` | Vice Civic Center: door | NW 1st Ave, Downtown | -856.59 85.16 2.00 | `prop_am_door_comind_01a_r` |  |
| `0xE78D0234` | Vice Civic Center: door | NW 1st Ave, Downtown | -858.09 90.96 2.00 | `prop_am_door_comind_01a_r` |  |
| `0x5ECE265F` | Vice Civic Center: door, 1.1 m | NW 1st Ave, Downtown | -853.67 101.39 10.98 | `mint_door_36a_1m1_of_l` |  |
| `0x1A3DA0F1` | Vice Civic Center: door, commercial | NW 1st Ave, Downtown | -856.39 99.39 2.00 | `prop_am_door_com_01a_r` |  |
| `0x187E3931` | Xero Gas Station: door, 1.1 m | NW 20th St, Salton | -1562.90 -87.01 2.44 | `mint_door_36a_1m1_of_l` |  |
| `0x7E995C7E` | Xero Gas Station: door, 1.1 m | NW 20th St, Salton | -1562.28 -89.07 2.44 | `mint_door_36a_1m1_ba_r` |  |
| `0xE5540FB7` | Hugo's Quick-Mart: door, 1.1 m | NW 2nd Ave, Crosstown | -891.27 886.80 2.53 | `mint_door_36a_1m1_ba_r` |  |
| `0xB49AA5D0` | RON Gas Station: door, 1.1 m | NW 3rd Ave, Little Cuba | -1059.46 219.89 2.23 | `mint_door_36a_1m1_ba_l` |  |
| `0x95AA97C9` | Vice Civic Center: door, commercial | NW 3rd St, Downtown | -858.39 99.39 2.00 | `prop_am_door_com_01a_l` |  |
| `0x1F68ADCD` | 247: door, 1.1 m | NW 3rd St, Little Cuba | -897.91 111.04 10.98 | `mint_door_36a_1m1_of_l` |  |
| `0x473C58D2` | 247: door, 1.1 m | NW 3rd St, Little Cuba | -894.86 109.79 10.98 | `mint_door_36a_1m1_ba_l` |  |
| `0x6CAAF4DA` | RON Gas Station: door, 1.1 m | NW 3rd St, Little Cuba | -1045.71 216.94 2.23 | `mint_door_36a_1m1_sr_r` |  |
| `0x947CA9A0` | RON Gas Station: door, 1.1 m | NW 3rd St, Little Cuba | -1047.86 222.29 2.23 | `mint_door_36a_1m1_of_l` |  |
| `0x04F5657B` | Roof access, Little Cuba: door, 1 m | NW 3rd St, Little Cuba | -879.98 72.61 148.98 | `mint_door_36a_1m_st_b` |  |
| `0xE66BA868` | Roof access, Little Cuba: door, 1 m | NW 3rd St, Little Cuba | -879.98 70.61 148.98 | `mint_door_36a_1m_st_b` |  |
| `0x1DC6ECF8` | Vice Civic Center: door | NW 3rd St, Little Cuba | -901.27 93.35 10.98 | `prop_am_door_comind_01a_r` |  |
| `0xCBD14912` | Vice Civic Center: door | NW 3rd St, Little Cuba | -895.47 93.34 10.98 | `prop_am_door_comind_01a_r` |  |
| `0x371D84C8` | Vice Civic Center: door, commercial | NW 3rd St, Little Cuba | -895.98 99.39 2.01 | `prop_am_door_com_01a_r` |  |
| `0xE9AE69EF` | Vice Civic Center: door, commercial | NW 3rd St, Little Cuba | -897.98 99.39 2.01 | `prop_am_door_com_01a_l` |  |
| `0x37FFD5F7` | Vice Civic Center: door, gas station | NW 3rd St, Little Cuba | -897.99 101.69 10.98 | `prop_am_door_gasstation_02a_l` |  |
| `0x6B06BC04` | Vice Civic Center: door, gas station | NW 3rd St, Little Cuba | -895.98 101.69 10.98 | `prop_am_door_gasstation_02a_r` |  |
| `0x808E3F89` | Fast Cash: door, 1.1 m | NW 4th Ave, Little Cuba | -1177.87 229.76 0.58 | `mint_door_36a_1m1_ba_l` |  |
| `0x01024D42` | Payday Loans Store: door, 1.1 m | NW 4th Ave, Little Cuba | -1290.69 446.64 5.36 | `mint_door_40a_1m1_ba_r` |  |
| `0x331423F7` | Payday Loans Store: door, 1.1 m | NW 4th Ave, Little Cuba | -1294.86 450.73 1.36 | `mint_door_36a_1m1_of_l` |  |
| `0xA5829640` | Payday Loans Store: door, 1.1 m | NW 4th Ave, Little Cuba | -1298.34 453.17 5.36 | `mint_door_40a_1m1_ba_l` |  |
| `0xEE344089` | Payday Loans Store: door, 1.1 m | NW 4th Ave, Little Cuba | -1292.90 451.94 5.36 | `mint_door_36a_1m1_ba_r` |  |
| `0x4C447CF0` | Tropik Haze: door, 1.1 m | NW 4th Ave, Little Cuba | -1229.40 83.86 0.22 | `mint_door_48a_1m1_xx_b` |  |
| `0x50192214` | Tropik Haze: door, 1.1 m | NW 4th Ave, Little Cuba | -1221.24 89.22 0.11 | `mint_door_36a_1m1_to_l` |  |
| `0xC26899A5` | Tropik Haze: door, 1.1 m | NW 4th Ave, Little Cuba | -1218.76 86.31 0.11 | `mint_door_36a_1m1_ba_r` |  |
| `0xC5A37C88` | Tropik Haze: door, 1.1 m | NW 4th Ave, Little Cuba | -1222.02 85.41 0.11 | `mint_door_36a_1m1_sr_l` |  |
| `0x101111E6` | Peewees: door, 1.1 m | NW 4th Ave, Rockridge | -1340.08 520.70 1.83 | `mint_door_36a_1m1_ba_r` |  |
| `0xDE63E43A` | Peewees: door, 1.1 m | NW 4th Ave, Rockridge | -1339.62 522.92 1.83 | `mint_door_36a_1m1_to_l` |  |
| `0xCA546170` | Venture Apts: door, 1.1 m | NW 4th Ave, Rockridge | -1350.21 622.84 26.48 | `mint_door_26a_1m1_xx_b` |  |
| `0x9B6D06BB` | Rico's Convenience Store: reinforced shop door | NW 5th St, Rockridge | -1280.75 800.58 5.53 | `prop_am_door_shop_secure_01a_l` |  |
| `0x01F4A9E7` | Vice City Hospital: door, 1.1 m | NW 6th Ave, Rockridge | -1106.46 922.02 6.04 | `mint_door_30a_1m1_sr_l` |  |
| `0x90785E98` | Vice City Hospital: door, 1.1 m | NW 6th Ave, Rockridge | -1086.66 935.54 5.48 | `mint_door_30a_1m1_st_b` |  |
| `0x970704C3` | Vice City Hospital: door, 1.1 m | NW 6th Ave, Rockridge | -1109.18 930.97 5.49 | `mint_door_30a_1m1_st_b` |  |
| `0x09327391` | The Vault: door, 1 m | NW 6th St, Crosstown | -760.32 483.34 3.42 | `mint_door_40a_1m_xx_b` |  |
| `0x6ECD785F` | The Vault: door, 1 m | NW 6th St, Crosstown | -780.35 468.70 3.42 | `mint_door_40a_1m_xx_b` |  |
| `0x861F4C9E` | The Vault: door, 1 m | NW 6th St, Crosstown | -784.67 475.01 3.42 | `mint_door_40a_1m_xx_b` |  |
| `0x88A7AC1B` | The Vault: door, 1 m | NW 6th St, Crosstown | -780.35 466.70 3.42 | `mint_door_40a_1m_xx_b` |  |
| `0x9E961E5A` | The Vault: door, 1 m | NW 6th St, Crosstown | -758.32 483.34 3.42 | `mint_door_40a_1m_xx_b` |  |
| `0xAB98178F` | The Vault: door, 1 m | NW 6th St, Crosstown | -784.67 473.01 3.42 | `mint_door_40a_1m_xx_b` |  |
| `0x44555CEA` | The Vault: door, 1.1 m | NW 6th St, Crosstown | -753.66 477.92 11.52 | `mint_door_40a_1m1_to_l` |  |
| `0x68B5A5BA` | The Vault: door, 1.1 m | NW 6th St, Crosstown | -753.66 460.50 11.52 | `mint_door_40a_1m1_to_r` |  |
| `0xEA4CDBC8` | The Vault: door, 1.1 m | NW 6th St, Crosstown | -756.51 481.07 11.52 | `mint_door_40a_1m1_xx_b` |  |
| `0xF7C05243` | The Vault: door, 1.1 m | NW 6th St, Crosstown | -792.12 466.31 3.42 | `mint_door_40a_1m1_xx_b` |  |
| `0x1B35C327` | The Vault: toilet stall, door | NW 6th St, Crosstown | -755.66 474.15 11.89 | `mint_toilet_stall_door_dn02b_clb_1_01a` |  |
| `0x2B28630C` | The Vault: toilet stall, door | NW 6th St, Crosstown | -755.66 472.72 11.89 | `mint_toilet_stall_door_dn02b_clb_1_01a` |  |
| `0x50F42EA3` | The Vault: toilet stall, door | NW 6th St, Crosstown | -755.66 475.58 11.89 | `mint_toilet_stall_door_dn02b_clb_1_01a` |  |
| `0xFD7E87B9` | The Vault: toilet stall, door | NW 6th St, Crosstown | -755.66 471.32 11.89 | `mint_toilet_stall_door_dn02b_clb_1_01a` |  |
| `0x399DDCFC` | The Vault: door, 1.1 m | NW 7th St, Crosstown | -764.00 488.62 11.52 | `mint_door_36a_1m1_xx_b` |  |
| `0xC4C5A209` | The Vault: door, 1.1 m | NW 7th St, Crosstown | -756.51 485.70 11.52 | `mint_door_36a_1m1_xx_b` |  |
| `0x4BBD5C1D` | White Sand Pawn: door, 1.1 m | NW 8th Ave, Rockridge | -1169.08 1107.80 4.32 | `mint_door_36a_1m1_ba_l` |  |
| `0x3025620F` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1342.37 619.81 5.48 | `mint_door_26x_1m1_fr_b` |  |
| `0x43456476` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1310.72 650.63 2.48 | `mint_door_07a_1m1_xx_b` |  |
| `0x992C86A7` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1315.79 658.87 2.48 | `mint_door_07a_1m1_xx_b` |  |
| `0x9D84A925` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1304.93 659.37 8.48 | `mint_door_26a_1m1_fr_b` |  |
| `0x9E38B500` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1342.37 619.81 8.48 | `mint_door_26a_1m1_xx_b` |  |
| `0xE2578929` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1311.08 653.83 2.48 | `mint_door_07a_1m1_xx_b` |  |
| `0xE427542A` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1323.12 638.86 2.48 | `mint_door_07a_1m1_xx_b` |  |
| `0xE7F6320C` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1305.84 660.90 8.48 | `mint_door_26a_1m1_xx_b` |  |
| `0x0A764F5E` | Venture Apts: door, construction site | NW 8th Pl, Rockridge | -1310.71 650.62 5.48 | `prop_am_door_construction_01a_l` |  |
| `0x5B0FF0D2` | Venture Apts: door, construction site | NW 8th Pl, Rockridge | -1325.35 635.13 8.49 | `prop_am_door_construction_01a_l` |  |
| `0x1A7E06B7` | Big House Storage: door, 1.1 m | NW 8th St, Crosstown | -613.97 730.92 2.08 | `mint_door_36a_1m1_ba_r` |  |
| `0x8ED53686` | Big House Storage: door, 1.1 m | NW 8th St, Crosstown | -619.53 710.79 26.14 | `mint_door_40a_1m1_st_b` |  |
| `0xE97F9E7A` | Crosstown: door | NW 8th St, Crosstown | -652.91 659.37 8.31 | `prop_am_door_comind_05a_l` |  |
| `0x01BF99EE` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1010.71 890.66 4.79 | `mint_door_30a_1m1_st_b` |  |
| `0x11DC39CF` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1015.20 914.39 4.79 | `mint_door_40a_1m1_st_b` |  |
| `0x1E635335` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1016.30 912.48 4.79 | `mint_door_40a_1m1_st_b` |  |
| `0x20228E2D` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1032.33 911.60 5.49 | `mint_door_40a_1m1_st_b` |  |
| `0x301C2E20` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1020.88 894.97 4.79 | `mint_door_40a_1m1_ba_r` |  |
| `0x30A4F7B8` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1008.79 889.59 4.79 | `mint_door_30a_1m1_st_b` |  |
| `0x53D8F599` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1031.23 913.50 5.49 | `mint_door_40a_1m1_st_b` |  |
| `0x72BFEB4E` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1016.99 891.30 4.79 | `mint_door_40a_1m1_ba_l` |  |
| `0xD261D637` | Vice City Hospital: door, 1.1 m | NW 9th Ave, Rockridge | -1015.36 897.00 4.79 | `mint_door_30a_1m1_st_b` |  |
| `0xB1F9CA2B` | Gibson Brothers Bank: door, 1.1 m | North Cunningham Dr, Capri | -6938.83 275.07 13.34 | `mint_door_37a_1m1_of_l` |  |
| `0xC0AEE795` | Gibson Brothers Bank: door, 1.1 m | North Cunningham Dr, Capri | -6935.53 295.62 13.35 | `mint_door_39a_1m1_st_b` |  |
| `0x4E678300` | Gibson Brothers Bank: door, reinforced | North Cunningham Dr, Capri | -6937.60 287.46 13.35 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0xC08B963C` | Gibson Brothers Bank: vault door, 1.1 m | North Cunningham Dr, Capri | -6940.16 288.78 13.39 | `mint_door_vault_01b_1m1_l` |  |
| `0xDCA01C6A` | Globe Oil: door, 1.1 m | North Vice Ave, Crosstown | -763.51 653.93 2.13 | `mint_door_36a_1m1_ba_l` |  |
| `0x57782C2C` | XYZ Market: door, 1.1 m | North Vice Ave, Crosstown | -786.01 983.94 2.07 | `mint_door_36a_1m1_ba_l` |  |
| `0xC25E81FB` | XYZ Market: door, 1.1 m | North Vice Ave, Crosstown | -786.66 982.69 2.07 | `mint_door_36a_1m1_of_l` |  |
| `0xD040B242` | House, Downtown: door, 1.1 m | North Vice Ave, Downtown | -694.77 -122.64 98.70 | `mint_door_26a_1m1_fr_b` | `dn_20_int_hse_14` |
| `0x303C1AB9` | Warehouse, Little Cuba: door, 1.1 m | Northbrook Dr, Little Cuba | -1431.81 185.38 1.56 | `mint_door_30a_1m1_ba_r` |  |
| `0xFAFCFAEC` | Warehouse, Little Cuba: door, 1.1 m | Northbrook Dr, Little Cuba | -1432.94 177.96 2.16 | `mint_door_30a_1m1_of_l` |  |
| `0xDDB0A363` | Parlor Apts: door, 1.1 m | Northbrook Dr, Rockridge | -1335.43 704.18 3.74 | `mint_door_36a_1m1_xx_b` |  |
| `0x42EB7AE5` | ShoreFront: door, 1.1 m | Northbrook Dr, Rockridge | -1360.53 810.56 3.66 | `mint_door_36a_1m1_fo_b` |  |
| `0x4A6BD0DB` | ShoreFront: door, 1.1 m | Northbrook Dr, Rockridge | -1358.16 810.48 3.66 | `mint_door_36a_1m1_of_l` |  |
| `0x8D4275F8` | ShoreFront: door, reinforced | Northbrook Dr, Rockridge | -1358.92 808.61 3.66 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0xE512EE25` | ShoreFront: vault door, 1.1 m | Northbrook Dr, Rockridge | -1365.36 811.73 3.66 | `mint_door_vault_01b_1m1_l` |  |
| `0x0CA294D6` | Apartment building, Washington Island: door, 1.1 m | Northside Ave, Washington Island | 1492.83 2647.05 125.94 | `mint_door_41a_1m1_st_b` |  |
| `0x7A9E1254` | Apartment building, Washington Island: door, 1.1 m | Northside Ave, Washington Island | 1484.37 2623.50 125.94 | `mint_door_40a_1m1_st_b` |  |
| `0x45FBABC7` | Raul's Houseboat: door | Ocean Beach | 1304.90 -49.64 1.32 | `prop_am_door_int_hsb_closetdoor_01a` | `raulshouseboat_02_int` |
| `0xD80BCFC5` | Raul's Houseboat: door | Ocean Beach | 1304.33 -50.80 1.32 | `prop_am_door_int_hsb_closetdoor_01a` | `raulshouseboat_02_int` |
| `0x693FDCCB` | Elm Row Treatment: door, 1.1 m | Ocean Sound Rd, Catalan Key | -358.24 -2639.13 2.40 | `mint_door_47a_1m1_xx_b` |  |
| `0x16B20915` | Marbles: door, 1.1 m | Ocean Sound Rd, Shoeless Keys | -1989.05 -5340.86 5.21 | `mint_door_40a_1m1_ba_r` |  |
| `0x07A97975` | Ship, Off Dalton Island: door, ship | Off Dalton Island | 4585.04 -3661.70 13.91 | `mint_door_ship_01a` | `sea_city_01_cship_med_int7` |
| `0xD5E215E7` | Ship, Off Dalton Island: door, ship | Off Dalton Island | 4579.59 -3668.22 13.91 | `mint_door_ship_01a` | `sea_city_01_cship_med_int7` |
| `mint_door_40a_1m1_xx_b` | Grassrivers Center: door, 1.1 m | Old Fort Rd, Shoeless Keys | -2642.11 -4731.74 1.81 | `mint_door_40a_1m1_xx_b` | `tr_sby_01_billionaire_pickup_default` |
| `0x2B945836` | Grassrivers Center: door, 1.1 m | Old Fort Rd, Shoeless Keys | -2656.77 -4722.87 1.81 | `mint_door_36a_1m1_xx_b` | `tr_sby_01_billionaire_pickup_default` |
| `0xEFFB3F1E` | Doigt d'Or: door, 1 m | Oldby Island | 1977.97 1180.69 4.71 | `mint_door_40a_1m_xx_b` |  |
| `0xFC7ED825` | Doigt d'Or: door, 1 m | Oldby Island | 1975.97 1180.69 4.71 | `mint_door_40a_1m_xx_b` |  |
| `0x45E30FFB` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 2009.80 1157.14 1.11 | `mint_door_36a_1m_xx_b` |  |
| `0x475AAC51` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 2011.06 1190.69 4.71 | `mint_door_36a_1m_xx_b` |  |
| `0x7342FDF7` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 2009.70 1182.23 1.11 | `mint_door_36a_1m_sr_r` |  |
| `0xA4A3AEED` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 2013.06 1190.69 4.71 | `mint_door_36a_1m_xx_b` |  |
| `0xB367CC17` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 1986.98 1178.11 4.71 | `mint_door_36a_1m_xx_b` |  |
| `0xD923C9BF` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 2009.08 1180.33 1.11 | `mint_door_36a_1m_sr_l` |  |
| `0xE9CE38E3` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 1986.98 1180.11 4.71 | `mint_door_36a_1m_xx_b` |  |
| `0xEC9A5D67` | Nightclub, Oldby Island: door, 1 m | Oldby Island | 2009.08 1159.00 1.11 | `mint_door_36a_1m_xx_b` |  |
| `0x0388B404` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1985.61 1180.69 8.31 | `mint_door_36a_1m1_st_b` |  |
| `0x275D8A8F` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 2015.96 1193.93 4.71 | `mint_door_36a_1m1_sr_r` |  |
| `0x445A31F4` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 2028.22 1167.05 1.11 | `mint_door_36a_1m1_xx_b` |  |
| `0x452C697F` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1985.61 1180.69 4.71 | `mint_door_36a_1m1_st_b` |  |
| `0x5C0A1A23` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1992.38 1176.57 8.31 | `mint_door_36a_1m1_st_b` |  |
| `0x80548D8E` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1987.03 1175.49 8.31 | `mint_door_36a_1m1_st_b` |  |
| `0x906FC212` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1998.08 1161.34 1.11 | `mint_door_36a_1m1_xx_b` |  |
| `0xAD2334DF` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1994.38 1184.86 10.11 | `mint_door_36a_1m1_st_b` |  |
| `0xB3A675E4` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1985.76 1162.54 8.31 | `mint_door_36a_1m1_st_b` |  |
| `0xB425897D` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 1995.70 1179.67 1.11 | `mint_door_36a_1m1_xx_b` |  |
| `0xC7199959` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 2028.22 1172.19 1.11 | `mint_door_36a_1m1_xx_b` |  |
| `0xD7803A26` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 2025.41 1178.29 1.11 | `mint_door_36a_1m1_xx_b` |  |
| `0xE4B5ABE9` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 2022.24 1160.16 1.11 | `mint_door_36a_1m1_xx_b` |  |
| `0xF07F7105` | Nightclub, Oldby Island: door, 1.1 m | Oldby Island | 2022.24 1179.07 1.11 | `mint_door_36a_1m1_sr_r` |  |
| `0xDCF3E6E7` | Nightclub, Oldby Island: toilet stall, door | Oldby Island | 1984.53 1163.91 1.11 | `mint_toilet_stall_door_02a` |  |
| `0x9A7F967E` | RON Gas Station: door, 1.1 m | Oleander Blvd, Oldby Island | 1652.77 1733.24 3.22 | `mint_door_36a_1m1_of_l` |  |
| `0xD2E15859` | RON Gas Station: door, 1.1 m | Oleander Blvd, Oldby Island | 1653.38 1731.17 3.22 | `mint_door_36a_1m1_ba_r` |  |
| `0xAA372565` | Caliber Jewelry: door | Oleander Blvd, Washington Island | 1542.80 2082.70 5.36 | `prop_am_door_comind_09a_l` |  |
| `0x9CF73A00` | Caliber Jewelry: door, glass | Oleander Blvd, Washington Island | 1538.02 2081.14 8.60 | `prop_am_door_glass_01a_l` |  |
| `0x26B1E61F` | Leonida Auto World: door, 1.1 m | Omega Pkwy, Balsero | -2643.52 839.69 2.54 | `mint_door_30a_1m1_of_l` |  |
| `0x5729584B` | Leonida Auto World: door, 1.1 m | Omega Pkwy, Balsero | -2644.50 844.94 2.54 | `mint_door_30a_1m1_st_b` |  |
| `0x347A3A22` | Leonida Truck Stop: door, 1.1 m | Palmetto Ave, Boone Speedway | -3283.47 -2943.82 7.94 | `mint_door_36a_1m1_ba_r` |  |
| `0x57377F9C` | Leonida Truck Stop: door, 1.1 m | Palmetto Ave, Boone Speedway | -3283.17 -2966.22 7.94 | `mint_door_36a_1m1_ba_l` |  |
| `0x9EEE1F01` | Hamlet Police Dept.: door, 1 m | Palmetto Ave, Hamlet | -2640.48 -3526.12 13.74 | `mint_door_30b_1m_fo_b` |  |
| `0xF7142FA3` | Hamlet Police Dept.: door, 1 m | Palmetto Ave, Hamlet | -2640.71 -3528.11 13.74 | `mint_door_30b_1m_fo_b` |  |
| `0x14D1A7C8` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2674.18 -3521.07 9.42 | `mint_door_30a_1m1_of_l` |  |
| `0x16346F7F` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2651.54 -3525.60 9.42 | `mint_door_30b_1m1_fo_b` |  |
| `0x20D04F6F` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2670.11 -3531.05 9.42 | `mint_door_30a_1m1_ba_r` |  |
| `0x35D5C7C6` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2629.95 -3533.71 9.41 | `mint_door_30a_1m1_ba_l` |  |
| `0x4E5CAAE3` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2676.98 -3529.81 9.42 | `mint_door_30a_1m1_ba_r` |  |
| `0x53D0D9EC` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2681.07 -3517.90 9.42 | `mint_door_36a_1m1_st_b` |  |
| `0x7622AED7` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2677.27 -3526.42 9.42 | `mint_door_36a_1m1_st_b` |  |
| `0x7F585834` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2644.42 -3522.76 9.42 | `mint_door_30a_1m1_of_l` |  |
| `0x9D379373` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2641.23 -3532.64 13.74 | `mint_door_30b_1m1_fo_b` |  |
| `0xA8A05719` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2658.21 -3523.47 13.74 | `mint_door_30b_1m1_fo_b` |  |
| `0xAF1F908C` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2676.95 -3523.04 9.42 | `mint_door_36a_1m1_of_l` |  |
| `0xB4E41C5E` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2673.76 -3524.43 9.42 | `mint_door_30a_1m1_st_b` |  |
| `0xC325B8E1` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2668.60 -3525.02 9.42 | `mint_door_30a_1m1_st_b` |  |
| `0xC5BFE91B` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2666.70 -3522.33 9.42 | `mint_door_30a_1m1_xx_b` |  |
| `0xDB9E90D7` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2643.22 -3525.60 9.42 | `mint_door_30a_1m1_ba_r` |  |
| `0xF84C4A32` | Hamlet Police Dept.: door, 1.1 m | Palmetto Ave, Hamlet | -2633.99 -3531.48 9.42 | `mint_door_30b_1m1_fo_b` |  |
| `0x0AC3EF21` | Hamlet Police Dept.: door, reinforced | Palmetto Ave, Hamlet | -2648.15 -3524.53 13.74 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x03844D44` | McClane Ventilation: door, 1 m | Palmetto Ave, Hamlet | -2338.02 -3428.33 8.15 | `mint_door_40a_1m_st_b` |  |
| `0x54C8811F` | McClane Ventilation: door, 1 m | Palmetto Ave, Hamlet | -2338.02 -3426.33 8.15 | `mint_door_40a_1m_st_b` |  |
| `0x29A6AE16` | Eris: door, 1 m | Paradiso Cir, Panos Plaza | -214.08 405.35 6.25 | `mint_door_40a_1m_st_b` |  |
| `0x96528774` | Eris: door, 1 m | Paradiso Cir, Panos Plaza | -214.08 407.35 6.25 | `mint_door_40a_1m_st_b` |  |
| `0x368D3A29` | Eris: door, 1.1 m | Paradiso Cir, Panos Plaza | -211.71 401.57 6.61 | `mint_door_40a_1m1_ba_l` |  |
| `0xB8A3ED46` | Jason's House: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2349.20 -5533.88 5.98 | `mint_door_26a_1m1_xx_b` | `ky_35_playerhouse_interior` |
| `0x23E48559` | Residential House: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2203.41 -5455.45 2.65 | `mint_door_26a_1m1_xx_b` |  |
| `0x4080F4AB` | Residential House: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2204.44 -5456.53 2.65 | `mint_door_26a_1m1_xx_b` |  |
| `0x684E5E97` | Residential House: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2204.49 -5454.42 2.65 | `mint_door_26a_1m1_xx_b` |  |
| `0xAE18661F` | Residential House: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2203.72 -5452.38 2.65 | `mint_door_26a_1m1_xx_b` |  |
| `0xB44872AA` | Residential House: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2206.57 -5453.22 2.65 | `mint_door_26a_1m1_xx_b` |  |
| `0x3321AF85` | The Rusty Anchor: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2250.37 -5270.30 2.96 | `mint_door_26b_1m1_xx_b` |  |
| `0x3B000B53` | The Rusty Anchor: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2255.96 -5256.89 2.96 | `mint_door_26a_1m1_xx_b` |  |
| `0x5EFF686A` | The Rusty Anchor: door, 1.1 m | Peach Palm Dr, Gambit Bay | -2248.63 -5264.02 2.96 | `mint_door_26b_1m1_xx_b` |  |
| `0xA1B15FAC` | The Rusty Anchor: toilet stall, door | Peach Palm Dr, Gambit Bay | -2245.58 -5265.03 3.27 | `mint_toilet_stall_door_01a` |  |
| `0xD7D33D59` | The Rusty Anchor: toilet stall, door | Peach Palm Dr, Gambit Bay | -2247.33 -5269.85 3.27 | `mint_toilet_stall_door_01a` |  |
| `0xFE3D72F0` | The Rusty Anchor: toilet stall, door | Peach Palm Dr, Gambit Bay | -2246.86 -5268.54 3.27 | `mint_toilet_stall_door_01a` |  |
| `0x95837351` | Research Facility: door, 1.1 m | Pelican Valley | -3956.76 -4094.25 2.42 | `mint_door_44a_1m1_xx_b` |  |
| `0x271C2898` | St. Vitus Medical: door, 1 m | Penmarch Isle | 1033.67 2103.38 2.03 | `mint_door_30a_1m_st_b` |  |
| `0x9DF39645` | St. Vitus Medical: door, 1 m | Penmarch Isle | 1035.64 2103.69 2.03 | `mint_door_30a_1m_st_b` |  |
| `0x54794682` | St. Vitus Medical: door, 1.1 m | Penmarch Isle | 1019.47 2116.50 2.03 | `mint_door_30a_1m1_st_b` |  |
| `0xD9004F8A` | St. Vitus Medical: door, 1.1 m | Penmarch Isle | 1019.96 2119.26 2.03 | `mint_door_30a_1m1_st_b` |  |
| `0x42E2BD0B` | Hamlet Storage: door, 1.1 m | Penny Bun St, Hamlet | -2509.30 -3614.64 6.85 | `mint_door_40a_1m1_sr_l` |  |
| `0xDC100DEE` | Recovery Center: door, 1.1 m | Pitchpole Rd, Gellhorn Raceway | -7539.87 2013.17 1.78 | `mint_door_36a_1m1_ba_r` |  |
| `0x4557A7A7` | Brooks Boatworks: door | Port Gellhorn | -6551.73 4319.75 4.89 | `prop_am_door_comind_10b_l` |  |
| `0x6D3BBBDB` | Brooks Boatworks: door, 1.1 m | Port Gellhorn | -6565.96 4328.78 4.89 | `mint_door_07a_1m1_xx_b` |  |
| `0x08500A87` | Lombank: door, 1.1 m | Portside Ln, Ocean Beach | 1398.77 363.48 2.71 | `mint_door_36a_1m1_to_r` |  |
| `0xA7C990CE` | Lombank: door, 1.1 m | Portside Ln, Ocean Beach | 1396.62 362.34 2.71 | `mint_door_36a_1m1_of_l` |  |
| `0x171FE3D0` | Breakwater Yard: door, 1.1 m | Powderhouse Rd, Watson Bay | -5260.05 -3017.66 2.27 | `mint_door_40a_1m1_sr_r` |  |
| `0x3C9C42DD` | Breakwater Yard: door, 1.1 m | Powderhouse Rd, Watson Bay | -5267.58 -3006.23 2.27 | `mint_door_40a_1m1_sr_l` |  |
| `0xBB8E2CAE` | Breakwater Yard: door, 1.1 m | Powderhouse Rd, Watson Bay | -5275.19 -3007.23 2.27 | `mint_door_36a_1m1_of_l` |  |
| `0xE8E20755` | Breakwater Yard: door, 1.1 m | Powderhouse Rd, Watson Bay | -5271.01 -3015.16 2.27 | `mint_door_40a_1m1_sr_l` |  |
| `0xFF74DDF8` | Breakwater Yard: door, 1.1 m | Powderhouse Rd, Watson Bay | -5259.16 -3022.66 2.27 | `mint_door_07a_1m1_xx_b` |  |
| `0x257838ED` | Lisandra's Clothing: door | Pusley Ln, Hamlet | -2619.54 -3356.61 8.18 | `prop_am_door_comind_02a_l` |  |
| `0x47A4E283` | House, Ambrosia: door, 1.1 m | Reservoir St, Ambrosia | -2581.61 4093.45 22.22 | `mint_door_26a_1m1_xx_b` |  |
| `0x4BBE9353` | House, Ambrosia: door, 1.1 m | Reservoir St, Ambrosia | -2577.56 4251.20 22.21 | `mint_door_39a_1m1_xx_b` |  |
| `0x834E076D` | House, Ambrosia: door, 1.1 m | Reservoir St, Ambrosia | -2589.20 4101.19 22.22 | `mint_door_26a_1m1_xx_b` |  |
| `0x842EA60C` | House, Ambrosia: door, 1.1 m | Reservoir St, Ambrosia | -2632.09 4351.38 22.23 | `mint_door_26a_1m1_xx_b` |  |
| `0xB5B6B5A6` | House, Ambrosia: door, 1.1 m | Reservoir St, Ambrosia | -2639.37 4359.41 22.23 | `mint_door_26a_1m1_xx_b` |  |
| `0xEC056AC8` | House, Ambrosia: door, 1.1 m | Reservoir St, Ambrosia | -2578.39 4241.42 22.21 | `mint_door_39a_1m1_xx_b` |  |
| `0x47028B41` | XYZ Market: reinforced shop door | Rialto Cswy, Crosstown | -784.98 988.56 2.07 | `prop_am_door_shop_secure_01a_l` |  |
| `0x18667D7B` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1029.01 975.21 11.57 | `mint_door_30a_1m1_st_b` |  |
| `0x258A995A` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1051.30 969.87 11.57 | `mint_door_40a_1m1_st_b` |  |
| `0x50E50B50` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1061.96 973.21 11.57 | `mint_door_30a_1m1_to_l` |  |
| `0x7BE6CB62` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1024.86 949.97 5.27 | `mint_door_40a_1m1_st_b` |  |
| `0x8A0E6260` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1043.39 971.71 5.49 | `mint_door_40b_1m1_st_b` |  |
| `0x8FD77815` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1030.99 946.85 5.86 | `mint_door_36a_1m1_sr_l` |  |
| `0xA0D28AA1` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1060.54 967.93 11.57 | `mint_door_30a_1m1_st_b` |  |
| `0xAC0AA4C5` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1017.33 974.56 11.57 | `mint_door_40a_1m1_st_b` |  |
| `0xAE00AF99` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1027.00 949.45 5.27 | `mint_door_40a_1m1_st_b` |  |
| `0xBE724B27` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1038.55 970.48 11.57 | `mint_door_40a_1m1_st_b` |  |
| `0xBEA7C9FF` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1025.80 973.13 11.57 | `mint_door_40b_1m1_st_b` |  |
| `0xD0596D62` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1026.30 975.27 11.57 | `mint_door_40a_1m1_st_b` |  |
| `0xD0B2EFA8` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1042.89 969.57 5.49 | `mint_door_40b_1m1_st_b` |  |
| `0xDA4D02E0` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1050.80 967.72 11.57 | `mint_door_40b_1m1_st_b` |  |
| `0xE2B0120F` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1034.09 937.55 5.95 | `mint_door_30a_1m1_st_b` |  |
| `0xE96EA123` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1039.04 972.63 11.57 | `mint_door_40c_1m1_st_b` |  |
| `0xFCED3A2D` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1033.55 974.16 11.57 | `mint_door_30a_1m1_st_b` |  |
| `0x46CC580A` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1042.70 919.76 5.47 | `mint_door_40c_1m1_st_b` |  |
| `0x5E36225A` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1078.37 953.82 5.48 | `mint_door_30a_1m1_st_b` |  |
| `0x81AB6928` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1085.05 966.13 5.49 | `mint_door_30a_1m1_st_b` |  |
| `0x9798951E` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1089.21 962.13 5.48 | `mint_door_30a_1m1_st_b` |  |
| `0xA0383773` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1043.17 916.44 5.47 | `mint_door_40a_1m1_st_b` |  |
| `0xA55A30A1` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1085.63 960.84 5.48 | `mint_door_30a_1m1_st_b` |  |
| `0xAE71D3E6` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1041.23 915.39 5.47 | `mint_door_40a_1m1_st_b` |  |
| `0xDCFC8478` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1043.78 917.84 5.47 | `mint_door_40a_1m1_st_b` |  |
| `0x544B16C9` | Mansion, Vespucci Island: door, 1.1 m | Rialto Cswy, Vespucci Island | 495.14 1215.30 5.90 | `mint_door_41a_1m1_xx_b` |  |
| `0x663DFF49` | Mansion, Vespucci Island: door, 1.1 m | Rialto Cswy, Vespucci Island | 483.04 1213.62 5.90 | `mint_door_41b_1m1_fo_b` |  |
| `0x994117C8` | Mansion, Vespucci Island: door, 1.1 m | Rialto Cswy, Vespucci Island | 492.10 1213.36 5.90 | `mint_door_41b_1m1_fo_b` |  |
| `0xF347F960` | Mansion, Vespucci Island: door, 1.1 m | Rialto Cswy, Vespucci Island | 484.29 1208.98 5.90 | `mint_door_41a_1m1_xx_b` |  |
| `0x57CDFB00` | Otaria: door, 1.1 m | Rialto Islands | 363.44 1706.01 1.75 | `mint_door_30a_1m1_xx_b` | `billionare_fun_calypso_yacht_milo` |
| `0xE0F6D689` | Presidential Bunker: door | Richard Barebone State Park | 139.21 5279.41 -0.06 | `prop_am_door_comind_04a_l` |  |
| `0x16ABC1F2` | Presidential Bunker: door, 1.1 m | Richard Barebone State Park | 141.71 5279.41 -0.06 | `mint_door_36a_1m1_ut_b` |  |
| `0xCC7C2D94` | Presidential Bunker: door, 1.1 m | Richard Barebone State Park | 136.19 5279.46 0.14 | `mint_door_36a_1m1_xx_b` |  |
| `0x62E88468` | Grayson Motel: door | Rockledge Rd, MacAlister Gold Mine | -4207.02 7353.99 39.59 | `prop_am_door_synthetics_cook_01a_l` |  |
| `0x1AC9BB56` | Grayson Motel: door, 1.1 m | Rockledge Rd, MacAlister Gold Mine | -4235.44 7351.20 46.18 | `mint_door_30a_1m1_xx_b` |  |
| `0x59BB8BC3` | Grayson Motel: door, 1.1 m | Rockledge Rd, MacAlister Gold Mine | -4242.67 7351.09 49.58 | `mint_door_30a_1m1_xx_b` |  |
| `0x69A9D915` | Grayson Motel: door, 1.1 m | Rockledge Rd, MacAlister Gold Mine | -4235.86 7353.58 46.18 | `mint_door_30a_1m1_xx_b` |  |
| `0x937D7F46` | Grayson Motel: door, 1.1 m | Rockledge Rd, MacAlister Gold Mine | -4239.08 7350.90 49.58 | `mint_door_30a_1m1_ba_r` |  |
| `0x111602BD` | Lombank: door, 1.1 m | SE 1st St, Downtown | -607.37 -301.59 2.44 | `mint_door_36a_1m1_fo_b` |  |
| `0x45D5C7F1` | Lombank: door, 1.1 m | SE 1st St, Downtown | -608.87 -291.99 2.44 | `mint_door_40c_1m1_st_b` |  |
| `0x4E07F6A5` | Lombank: door, 1.1 m | SE 1st St, Downtown | -615.82 -298.94 2.44 | `mint_door_36a_1m1_to_r` |  |
| `0x65247997` | Lombank: door, 1.1 m | SE 1st St, Downtown | -609.82 -294.44 2.44 | `mint_door_36a_1m1_of_l` |  |
| `0xCFAA799C` | Lombank: door, 1.1 m | SE 1st St, Downtown | -613.92 -298.94 2.44 | `mint_door_36a_1m1_of_l` |  |
| `0xE564DAB9` | Lombank: vault door, 1.1 m | SE 1st St, Downtown | -606.14 -292.40 2.44 | `mint_door_vault_01b_1m1_l` |  |
| `0x736FD5B9` | Megamundo: door, 1.1 m | SE 1st St, Downtown | -470.26 -295.47 3.00 | `mint_door_41a_1m1_ba_l` |  |
| `0x470C7946` | Megamundo: gate | SE 1st St, Downtown | -473.40 -294.08 3.07 | `prop_am_gate_dn28_off_1_01a` |  |
| `0xDC3C23AB` | Megamundo: gate | SE 1st St, Downtown | -473.24 -295.00 3.07 | `prop_am_gate_dn28_off_1_01a` |  |
| `0x06B30C1B` | Offices, Downtown: door, 0.825 m | SE 1st St, Downtown | -478.13 -302.69 84.46 | `mint_door_15a_m825_xx_r` |  |
| `0x73ADD450` | Offices, Downtown: door, 0.825 m | SE 1st St, Downtown | -480.82 -287.44 84.46 | `mint_door_15a_m825_xx_l` |  |
| `0x968399FF` | Offices, Downtown: door, 0.825 m | SE 1st St, Downtown | -479.88 -286.09 84.46 | `mint_door_15a_m825_xx_r` |  |
| `0x07BF8BA0` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -472.53 -310.76 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x0D962F1B` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -477.09 -297.43 88.42 | `mint_door_15a_1m1_xx_b` |  |
| `0x197E2F1D` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -473.66 -304.33 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x1A1A4194` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -479.29 -299.37 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0x1E7D6462` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -485.95 -290.58 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x2160ADA1` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -484.42 -289.95 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0x4520065B` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -475.14 -298.94 88.42 | `mint_door_36a_1m1_ut_b` |  |
| `0x55DFB8FD` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -466.72 -303.10 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x5C36914B` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -486.49 -287.53 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x89606460` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -463.67 -309.24 88.42 | `mint_door_15a_1m1_xx_b` |  |
| `0x8BC63B62` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -477.09 -297.43 96.34 | `mint_door_15a_1m1_xx_b` |  |
| `0x9766ACCC` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -481.29 -301.37 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0xA270BA75` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -484.02 -301.50 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0xA862DBD6` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -486.02 -290.23 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0xB3FAB994` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -474.42 -311.14 88.42 | `mint_door_15a_1m1_xx_b` |  |
| `0xB80604C7` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -466.09 -302.75 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0xC4C35B25` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -474.70 -304.63 88.42 | `mint_door_15a_1m1_xx_b` |  |
| `0xCF76708B` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -465.63 -303.03 88.42 | `mint_door_15a_1m1_xx_b` |  |
| `0xEA39E607` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -480.77 -290.95 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0xFB052C25` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -482.89 -301.65 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0x7AB4CB67` | B. E. Warehouse: door, 1.1 m | SR-120, Balsero | -2607.09 1390.92 7.57 | `mint_door_40a_1m1_xx_b` |  |
| `0x337733EC` | Black Eagle: door, 1.1 m | SR-120, Balsero | -2583.03 1366.53 7.57 | `mint_door_36a_1m1_ba_r` |  |
| `0x36A56B7A` | Kowalski: door, 1.1 m | SR-120, Leith River | -198.96 4074.77 5.62 | `mint_door_36a_1m1_ba_r` |  |
| `0x9ECEF889` | Kowalski: door, 1.1 m | SR-120, Leith River | -200.06 4077.17 5.62 | `mint_door_41a_1m1_of_l` |  |
| `0x0A55BC02` | Leonida Auto World: door, 1.1 m | SR-25, Balsero | -2632.02 827.26 2.54 | `mint_door_18a_1m1_xx_b` |  |
| `0x0BEB3258` | Leonida Auto World: door, 1.1 m | SR-25, Balsero | -2633.78 828.70 2.54 | `mint_door_40a_1m1_xx_b` |  |
| `0xE4CE98A3` | The Thirsty Wolf: door, 1.1 m | SR-27, Ambrosia | -2026.64 3911.61 25.08 | `mint_door_26a_1m1_to_l` |  |
| `0x50FC3E3D` | The Thirsty Wolf: door, peephole | SR-27, Ambrosia | -2019.79 3912.10 25.08 | `prop_am_door_peephole_01a_l` |  |
| `0x005FAA34` | Globe Oil + Hucks: door, 1.1 m | SR-45, Grayson | -5755.58 6622.51 13.83 | `mint_door_36a_1m1_ba_l` |  |
| `0xF2850C02` | Globe Oil + Hucks: door, 1.1 m | SR-45, Grayson | -5756.46 6623.25 13.83 | `mint_door_37a_1m1_of_l` |  |
| `0xA5709442` | Quick Picks Mini Mart: door, 1.1 m | SW 1st Ave, Downtown | -790.48 -280.06 2.12 | `mint_door_36a_1m1_ba_r` |  |
| `0xCC8AA67B` | Shady Grove Mall: door, 1.1 m | SW 1st Ave, Downtown | -783.34 -275.58 2.12 | `mint_door_36a_1m1_st_b` |  |
| `0x6F839741` | House, Southside: door, 1.1 m | SW 3rd Ave, Southside | -1869.59 -2073.14 4.83 | `mint_door_26a_1m1_xx_b` |  |
| `0x206FFC7E` | Sound4Sound: door, 1.1 m | SW 4th St, Stockyard | -392.82 1916.41 2.44 | `mint_door_36x_1m1_xx_b` |  |
| `0x7FA83AE1` | Sound4Sound: door, 1.1 m | SW 4th St, Stockyard | -395.28 1919.74 2.44 | `mint_door_36x_1m1_xx_b` |  |
| `0xEF2619EB` | Sound4Sound: door, 1.1 m | SW 4th St, Stockyard | -404.64 1907.40 2.44 | `mint_door_36a_1m1_sr_r` |  |
| `0x24A4912C` | Xero Gas Station: door, 1.1 m | SW 4th St, Stockyard | -620.41 1924.35 2.15 | `mint_door_36a_1m1_sr_r` |  |
| `0x9562F2A7` | Xero Gas Station: door, 1.1 m | SW 4th St, Stockyard | -624.83 1924.60 2.15 | `mint_door_36a_1m1_ba_l` |  |
| `0xD8CB384F` | Xero Gas Station: door, 1.1 m | SW 4th St, Stockyard | -614.80 1916.18 2.15 | `mint_door_36a_1m1_ba_r` |  |
| `0x03B94E88` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -939.50 -1081.66 1.64 | `mint_door_36a_1m1_of_r` |  |
| `0x148A7423` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -935.75 -1080.05 1.64 | `mint_door_36a_1m1_to_r` |  |
| `0x27851DDB` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -945.90 -1092.37 1.64 | `mint_door_36a_1m1_of_l` |  |
| `0x3D34078C` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -936.12 -1082.90 1.64 | `mint_door_36a_1m1_sr_l` |  |
| `0x64BD81DD` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -938.26 -1086.99 1.64 | `mint_door_18a_1m1_xx_b` |  |
| `0x657F8AEB` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -936.10 -1075.18 1.64 | `mint_door_36a_1m1_fo_b` |  |
| `0x829B926D` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -932.57 -1075.78 1.64 | `mint_door_40b_1m1_st_b` |  |
| `0xAA76D8C4` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -941.27 -1088.17 1.64 | `mint_door_18a_1m1_xx_b` |  |
| `0xB6A4E4A5` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -940.89 -1094.69 1.64 | `mint_door_18a_1m1_xx_b` |  |
| `0xE07D65F9` | Fleeca Bank: door, 1.1 m | SW 4th St, Tequesta | -937.17 -1095.39 1.64 | `mint_door_18a_1m1_xx_b` |  |
| `0x950DA96B` | Fleeca Bank: door, reinforced | SW 4th St, Tequesta | -945.03 -1094.77 1.64 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0xB1F01BE1` | Fleeca Bank: door, reinforced | SW 4th St, Tequesta | -943.46 -1092.57 1.64 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x7DB9D6F4` | Fleeca Bank: vault door, 1.1 m | SW 4th St, Tequesta | -947.59 -1089.07 1.64 | `mint_door_vault_01b_1m1_r` |  |
| `0xB93287B7` | Transport Security: door, 1.1 m | SW 4th St, VCIA | -1864.12 -982.92 3.80 | `mint_door_30a_1m1_st_b` |  |
| `0xFDB6EBD4` | Fleeca Bank: vault door, 1.1 m | SW 5th Ave, Peacock Bay | -1289.28 -1684.93 2.98 | `mint_door_vault_01b_1m1_r` |  |
| `0xEAD6DEF7` | Lombank: door, 1.1 m | SW 5th Ave, Peacock Bay | -1318.25 -1797.19 3.01 | `mint_door_36a_1m1_ba_r` |  |
| `0x197E6545` | Lombank: vault door, 1.1 m | SW 5th Ave, Peacock Bay | -1321.09 -1792.56 3.01 | `mint_door_vault_01b_1m1_r` |  |
| `0x7C9D1002` | Apartment building, Tequesta: door, 1 m | SW 5th Ave, Tequesta | -1051.37 -1302.27 137.13 | `mint_door_36a_1m_ut_r` |  |
| `0x8EFBB4BF` | Apartment building, Tequesta: door, 1 m | SW 5th Ave, Tequesta | -1050.69 -1300.39 137.13 | `mint_door_36a_1m_ut_l` |  |
| `0xCF8074E7` | Grand Majestic: door, 1 m | SW 5th Ave, Tequesta | -1059.29 -1296.53 2.78 | `mint_door_36a_1m_ba_r` |  |
| `0xD6F553A9` | Grand Majestic: door, 1 m | SW 5th Ave, Tequesta | -1058.60 -1294.66 2.78 | `mint_door_36a_1m_ba_l` |  |
| `0xE3E709C0` | Frank's Waffles: door, 1.1 m | SW 5th St, Tequesta | -1209.95 -1211.66 2.01 | `mint_door_36a_1m1_to_l` |  |
| `0x441BA941` | Residential House: door, 1.1 m | SW 7th Ave, Tequesta | -1347.02 -732.27 2.74 | `mint_door_26a_1m1_xx_b` |  |
| `0x6AED0B89` | Residential House: door, 1.1 m | SW 7th Ave, Tequesta | -1349.33 -731.38 2.74 | `mint_door_26a_1m1_xx_b` |  |
| `0x6BEFAFCA` | Residential House: door, 1.1 m | SW 7th Ave, Tequesta | -1355.51 -734.46 2.74 | `mint_door_26a_1m1_xx_b` |  |
| `0x78BE830F` | Slator Towing Inc: door, 1.1 m | SW 7th Ave, Tequesta | -1437.07 -1350.06 3.01 | `mint_door_40a_1m1_ba_l` |  |
| `0xF2C2B0C3` | Slator Towing Inc: door, 1.1 m | SW 7th Ave, Tequesta | -1438.52 -1352.14 3.01 | `mint_door_40a_1m1_sr_l` |  |
| `0x5DD71D20` | Southside Storage: door, 1 m | SW 8th Ave, Tequesta | -1405.96 -1309.68 1.97 | `mint_door_36a_1m_of_l` |  |
| `0x760C4A5F` | Southside Storage: door, 1 m | SW 8th Ave, Tequesta | -1405.19 -1302.61 1.97 | `mint_door_40a_1m_xx_b` |  |
| `0xAB88355E` | Southside Storage: door, 1 m | SW 8th Ave, Tequesta | -1403.31 -1303.30 1.97 | `mint_door_40a_1m_xx_b` |  |
| `0xEC2F39D2` | Southside Storage: door, 1 m | SW 8th Ave, Tequesta | -1407.83 -1308.99 1.97 | `mint_door_36a_1m_of_r` |  |
| `0x1CB0214E` | Lombank: door, 1.1 m | SW 9th Ave, Peacock Bay | -1330.31 -1789.31 3.01 | `mint_door_36a_1m1_of_l` |  |
| `0xA90BA2BF` | Lombank: door, reinforced | SW 9th Ave, Peacock Bay | -1328.20 -1794.27 3.01 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x4060ACE6` | House, Southside: door, 1.1 m | SW 9th Ave, Southside | -1878.64 -1922.66 4.59 | `mint_door_26a_1m1_xx_b` |  |
| `0xA29A895C` | House, Southside: door, 1.1 m | SW 9th Ave, Southside | -1871.25 -1920.51 4.59 | `mint_door_26a_1m1_xx_b` |  |
| `0xB84E4B93` | House, Southside: door, 1.1 m | SW 9th Ave, Southside | -1877.50 -1921.69 4.59 | `mint_door_26a_1m1_xx_b` |  |
| `0xC0A748DF` | House, Southside: door, 1.1 m | SW 9th Ave, Southside | -1876.28 -1923.42 4.59 | `mint_door_26a_1m1_xx_b` |  |
| `0xF036F1CD` | RON Gas Station: door, 1.1 m | SW 9th Ave, Southside | -1714.14 -1780.18 5.76 | `mint_door_36a_1m1_sr_l` |  |
| `0x0A4C54BA` | Mansion, Starfish Island: door, 1 m | Sabal Cir, Starfish Island | 586.21 376.77 -0.23 | `mint_door_31b_1m_fo_b` |  |
| `0x3070A11A` | Mansion, Starfish Island: door, 1 m | Sabal Cir, Starfish Island | 587.96 377.74 -0.23 | `mint_door_31b_1m_fo_b` |  |
| `0x685AA4F0` | Mansion, Starfish Island: door, 1 m | Sabal Cir, Starfish Island | 573.09 389.51 7.77 | `mint_door_41a_1m_fo_b` |  |
| `0x801CD474` | Mansion, Starfish Island: door, 1 m | Sabal Cir, Starfish Island | 572.12 391.26 7.77 | `mint_door_41a_1m_fo_b` |  |
| `0x01D74F42` | Mansion, Starfish Island: door, 1.1 m | Sabal Cir, Starfish Island | 576.56 387.61 -0.47 | `mint_door_39a_1m1_xx_b` |  |
| `0x428B5791` | Mansion, Starfish Island: door, 1.1 m | Sabal Cir, Starfish Island | 573.43 385.87 -0.48 | `mint_door_39a_1m1_xx_b` |  |
| `0x8E571766` | Mansion, Starfish Island: door, 1.1 m | Sabal Cir, Starfish Island | 574.47 382.70 -0.48 | `mint_door_39a_1m1_xx_b` |  |
| `0x1D2467AE` | Mansion, Starfish Island: door, closet | Sabal Cir, Starfish Island | 595.89 395.96 7.88 | `prop_am_door_int_vi08_closet` |  |
| `0x52A752E7` | Mansion, Starfish Island: door, closet | Sabal Cir, Starfish Island | 594.63 398.23 7.88 | `prop_am_door_int_vi08_closet` |  |
| `0x78752EC5` | Rico's Convenience Store: door, 1.1 m | Santiago Ave, Rockridge | -1283.81 800.25 5.53 | `mint_door_36a_1m1_ba_l` |  |
| `0x2A906749` | Chuck's Tackle & Shot: shop counter, door | Scuttlebutt Dr, Gambit Bay | -2147.87 -5536.32 4.63 | `mint_counter_retail_door_01b` |  |
| `0xFF55729F` | Chuck's Tackle & Shot: shop counter, door | Scuttlebutt Dr, Gambit Bay | -2146.27 -5529.34 4.63 | `mint_counter_retail_door_01b` |  |
| `0xA23EBE70` | Keyline Painters: door, 1 m | Scuttlebutt Dr, Gambit Bay | -2243.43 -5648.22 3.53 | `mint_door_40a_1m_xx_b` |  |
| `0xB0725AD7` | Keyline Painters: door, 1 m | Scuttlebutt Dr, Gambit Bay | -2242.60 -5650.04 3.53 | `mint_door_40a_1m_xx_b` |  |
| `0xE563C5B0` | Keyline Painters: door, 1.1 m | Scuttlebutt Dr, Gambit Bay | -2242.95 -5640.59 3.53 | `mint_door_36a_1m1_of_l` |  |
| `0x7894F128` | Calder House: door, 1.1 m | Shore Ct, Ocean Beach | 1865.30 365.45 6.75 | `mint_door_28x_1m1_fo_b` |  |
| `0xFDD31113` | Sunlite Motel: door, 1.1 m | Shore Ct, Ocean Beach | 1916.70 423.65 6.18 | `mint_door_26a_1m1_xx_b` |  |
| `0xB16B5EF4` | Ocean Bay Apts: door, 1.1 m | Shore Dr, Ocean Beach | 2041.99 976.57 54.79 | `mint_door_30a_1m1_ut_b` |  |
| `0xDF1B3A53` | Ocean Bay Apts: door, 1.1 m | Shore Dr, Ocean Beach | 2044.39 979.17 54.79 | `mint_door_30a_1m1_ut_b` |  |
| `0x3B678096` | Y Hotel: door, 1.1 m | Shorebeach Rd, Oldby Island | 1907.09 1578.92 24.78 | `mint_door_30a_1m1_fr_l` |  |
| `0x13F81A92` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1972.45 1819.23 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0x71A455A5` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1984.60 1822.06 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0x7BEF6A3B` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1990.86 1822.06 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0x95691D32` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1993.64 1820.63 16.07 | `mint_door_30a_1m1_fr_r` |  |
| `0x9F2F30BE` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1966.19 1819.23 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0xAAA547AA` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1978.71 1819.24 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0xCE330EC5` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1984.97 1819.24 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0xD868232F` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1972.02 1822.06 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0xFBE8EA30` | Albany Hotel: door, 1.1 m | Shorebeach Rd, Washington Beach | 1978.28 1822.06 16.07 | `mint_door_30a_1m1_fr_l` |  |
| `0xEB375C8D` | Legendary Jewelry: door, 1.1 m | Shorefront Ave, Ocean Beach | 1559.97 228.77 8.00 | `mint_door_31a_1m1_ba_l` |  |
| `0x99215B4A` | Sweetbay Inn: door, 1.1 m | South Cunningham Dr, Capri | -6821.68 134.24 11.10 | `mint_door_39a_1m1_xx_b` |  |
| `0xC0840BDE` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -956.19 -1218.32 3.96 | `prop_am_door_snb_01a_l` |  |
| `0xEDF266BA` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -958.07 -1217.63 3.96 | `prop_am_door_snb_01a_r` |  |
| `0x18F6BA04` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -959.07 -1255.00 4.68 | `mint_door_18b_1m_xx_b` |  |
| `0x1E46E7C2` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -964.83 -1236.53 -1.12 | `mint_door_43a_1m_sc_b_r` |  |
| `0x2BA55F61` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -958.38 -1253.12 4.68 | `mint_door_18b_1m_xx_b` |  |
| `0x337E9235` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -966.71 -1235.84 -1.12 | `mint_door_43a_1m_sc_b_l` |  |
| `0x46BF2A1F` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -969.39 -1243.17 -1.12 | `mint_door_43a_1m_sc_b_r` |  |
| `0x62955FB9` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -967.51 -1243.85 -1.12 | `mint_door_43a_1m_sc_b_l` |  |
| `0x651B64C5` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -976.74 -1241.44 -1.12 | `mint_door_43a_1m_sc_b_r` |  |
| `0x7B32130C` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -979.86 -1243.28 -1.12 | `mint_door_43b_1m_sc_b_l` |  |
| `0x9B424B4D` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -951.21 -1233.48 4.68 | `mint_door_18b_1m_xx_b` |  |
| `0xA8DB667F` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -951.89 -1235.36 4.68 | `mint_door_18b_1m_xx_b` |  |
| `0xAF307B08` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -979.17 -1241.40 -1.12 | `mint_door_43b_1m_sc_b_r` |  |
| `0xB95D310C` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -959.50 -1251.36 -1.12 | `mint_door_36a_1m_sr_r` |  |
| `0xC60B4A68` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -958.81 -1249.48 -1.12 | `mint_door_36a_1m_sr_l` |  |
| `0xFE011692` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -974.86 -1242.13 -1.12 | `mint_door_43a_1m_sc_b_l` |  |
| `0x020E396A` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -949.03 -1254.18 3.96 | `mint_door_43a_1m1_xx_b` |  |
| `0x0BF0B271` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -969.83 -1251.68 -1.12 | `mint_door_36a_1m1_ut_b` |  |
| `0x24505F41` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -964.29 -1257.57 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0x31804365` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -966.56 -1223.40 12.68 | `mint_door_30a_1m1_xx_b` |  |
| `0x31CEFA3E` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -967.79 -1259.51 8.68 | `mint_door_30a_1m1_ba_r` |  |
| `0x467FC418` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -974.40 -1252.48 4.68 | `mint_door_30a_1m1_ba_r` |  |
| `0x5BD2D446` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -984.46 -1238.62 -1.12 | `mint_door_36a_1m1_st_b` |  |
| `0x65A4F97A` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -971.96 -1225.90 8.68 | `mint_door_18b_1m1_xx_b` |  |
| `0x72B01302` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -959.07 -1255.00 12.68 | `mint_door_18b_1m1_xx_b` |  |
| `0x79D8FC5B` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -956.95 -1248.03 -1.12 | `mint_door_36a_1m1_xx_b` |  |
| `0x84FEB79F` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -966.00 -1252.89 12.68 | `mint_door_18b_1m1_xx_b` |  |
| `0x8D85B7B3` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -984.46 -1238.62 4.68 | `mint_door_30a_1m1_st_b` |  |
| `0x92715316` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -956.69 -1248.48 8.68 | `mint_door_18b_1m1_xx_b` |  |
| `0x966BDA79` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -964.84 -1228.08 12.68 | `mint_door_18b_1m1_xx_b` |  |
| `0xA8717E84` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -951.21 -1233.48 12.68 | `mint_door_18b_1m1_xx_b` |  |
| `0xB0458E2C` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -971.96 -1225.90 12.68 | `mint_door_18b_1m1_xx_b` |  |
| `0xB6B10404` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -955.09 -1227.59 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0xC51AA0D7` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -954.97 -1224.42 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0xCB7047C2` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -967.83 -1230.32 -1.12 | `mint_door_36a_1m1_of_l` |  |
| `0xD88B1271` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -961.41 -1230.16 -1.12 | `mint_door_36a_1m1_xx_b` |  |
| `0xD95FE3AD` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -973.23 -1233.14 -1.12 | `mint_door_36a_1m1_of_l` |  |
| `0xDCA2EE7B` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -951.83 -1250.36 8.68 | `mint_door_18a_1m1_xx_b` |  |
| `0xEEC13EDD` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -963.20 -1235.26 -1.12 | `mint_door_36a_1m1_to_l` |  |
| `0xF44C9DE7` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -944.06 -1240.58 3.96 | `mint_door_43a_1m1_xx_b` |  |
| `0xF84450EE` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -964.29 -1257.57 12.68 | `mint_door_30a_1m1_xx_b` |  |
| `0x6CBBA7C2` | ShoreFront: door, 1.1 m | Spoonbill Ln, Watson Bay | -5056.61 -3284.13 2.24 | `mint_door_36a_1m1_of_l` |  |
| `0x9720C73A` | ShoreFront: vault door, 1.1 m | Spoonbill Ln, Watson Bay | -5052.91 -3284.39 2.24 | `mint_door_vault_01b_1m1_r` |  |
| `0x6E8603B6` | Brian's Marina: door | Sunbelt Hwy, Key Lento | -2544.16 -5862.03 2.29 | `prop_am_door_comind_06a_r` |  |
| `0x08F49F67` | Brian's Marina: door, 1.1 m | Sunbelt Hwy, Key Lento | -2546.68 -5859.36 5.69 | `mint_door_30a_1m1_ba_r` |  |
| `0x51A0667A` | Brian's Marina: door, 1.1 m | Sunbelt Hwy, Key Lento | -2550.13 -5856.51 5.69 | `mint_door_30a_1m1_ba_r` |  |
| `0x66D17610` | Brian's Marina: door, 1.1 m | Sunbelt Hwy, Key Lento | -2546.42 -5865.33 5.69 | `mint_door_30a_1m1_ba_r` |  |
| `0x0F980A6E` | The Siren's Chest: gate, jewellery | Sunbelt Hwy, Key Lento | -3175.56 -6669.56 2.31 | `prop_am_gate_jewel_02a` |  |
| `0x45DA2ABA` | The Siren's Chest: gate, jewellery | Sunbelt Hwy, Key Lento | -3174.47 -6668.77 2.31 | `prop_am_gate_jewel_02a` |  |
| `0x3562AF54` | Three Sheets Liquor: door, 1.1 m | Sunbelt Hwy, Key Lento | -2474.10 -5977.02 3.39 | `mint_door_36a_1m1_ba_r` |  |
| `0x9DF98376` | Three Sheets Liquor: door, 1.1 m | Sunbelt Hwy, Key Lento | -2478.59 -5975.92 3.39 | `mint_door_36a_1m1_ba_r` |  |
| `0xC2679F0E` | Three Sheets Liquor: door, 1.1 m | Sunbelt Hwy, Key Lento | -2472.44 -5981.40 3.39 | `mint_door_36a_1m1_sr_r` |  |
| `0xD427C28E` | Three Sheets Liquor: door, 1.1 m | Sunbelt Hwy, Key Lento | -2467.77 -5973.13 3.39 | `mint_door_36a_1m1_sr_l` |  |
| `0x81C3AECE` | Mobile home, Key Lento: cupboard door | Sunset Dr, Key Lento | -2680.15 -6053.14 4.37 | `prop_am_ld_ky44_trl_cupboarddoor_01a` |  |
| `0xE7506C09` | Moonstone Boutique: door, metal bars | Sunset Dr, Key Lento | -2952.99 -6365.34 2.07 | `prop_am_door_metalbars_01a_l` |  |
| `0xDD359678` | Jim's Mini Mart: door, 1.1 m | Sweetbay Rd, Watson Bay | -5147.37 -3188.75 2.52 | `mint_door_36a_1m1_ba_l` |  |
| `0xDEF4D57D` | Zenith: door, 1.1 m | Tequesta | -840.58 -556.59 1.97 | `mint_door_41a_1m1_xx_b` |  |
| `0x16A7D114` | Fleeca Bank: door, 1.1 m | Thompson Ave, Ocean Beach | 1702.26 54.71 2.36 | `mint_door_36a_1m1_of_r` |  |
| `0x9529CC82` | Lombank: door, 1.1 m | Thompson Ave, Ocean Beach | 1638.97 40.09 2.16 | `mint_door_36a_1m1_ba_r` |  |
| `0xC777FD8A` | Ocean Beach Liquor: door, 1.1 m | Thompson Ave, Ocean Beach | 1668.77 392.00 2.35 | `mint_door_36a_1m1_ba_l` |  |
| `0x80C977BF` | ShoreFront: door, 1.1 m | Thompson Ave, Ocean Beach | 1622.55 241.59 8.00 | `mint_door_36b_1m1_of_b` |  |
| `0x013EE4F3` | Lombank: door, 1.1 m | Thompson Ave, Oldby Island | 1760.04 1316.63 2.85 | `mint_door_18a_1m1_xx_b` |  |
| `0x44BB95C6` | Lombank: door, 1.1 m | Thompson Ave, Oldby Island | 1763.70 1304.49 2.85 | `mint_door_36a_1m1_of_r` |  |
| `0xB96C80A6` | Lombank: door, 1.1 m | Thompson Ave, Oldby Island | 1762.44 1299.16 2.85 | `mint_door_36a_1m1_fo_b` |  |
| `0xC16163BD` | Lombank: door, 1.1 m | Thompson Ave, Oldby Island | 1757.37 1308.82 2.85 | `mint_door_36a_1m1_ba_l` |  |
| `0xF90F95FA` | Lombank: door, 1.1 m | Thompson Ave, Oldby Island | 1755.50 1297.22 2.85 | `mint_door_36a_1m1_of_r` |  |
| `0x58D7A85A` | Lombank: door, reinforced | Thompson Ave, Oldby Island | 1754.29 1297.95 2.85 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0xC8F8EE35` | Lombank: door, reinforced | Thompson Ave, Oldby Island | 1756.76 1299.54 2.85 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x4D8A1B56` | Lombank: vault door, 1.1 m | Thompson Ave, Oldby Island | 1758.19 1310.24 2.85 | `mint_door_vault_01b_1m1_r` |  |
| `0x1C3A7942` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1769.56 1167.14 3.09 | `mint_door_36a_1m1_to_l` |  |
| `0x621EFFE3` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1776.46 1167.14 3.09 | `mint_door_36a_1m1_fo_b` |  |
| `0x9131CAA2` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1778.42 1146.59 3.09 | `mint_door_18b_1m1_xx_b` |  |
| `0x941B3E27` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1773.93 1165.92 3.09 | `mint_door_18a_1m1_xx_b` |  |
| `0xE31E12F5` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1771.79 1169.48 3.09 | `mint_door_18a_1m1_xx_b` |  |
| `0xE782B5A2` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1784.26 1166.14 3.09 | `mint_door_36a_1m1_of_r` |  |
| `0x310BA103` | Lombank: vault door, 1.1 m | Thompson Ct, Ocean Beach | 1627.57 39.93 2.16 | `mint_door_vault_01b_1m1_r` |  |
| `0xF356D9F6` | Ocean Beach Liquor: door, 1.1 m | Thompson Ct, Ocean Beach | 1660.81 394.13 2.35 | `mint_door_36a_1m1_sr_l` |  |
| `0x0A552363` | IAA Black Site: door, 1 m | Tola Bay | -5687.80 -1631.31 4.28 | `mint_door_36a_1m_xx_b` |  |
| `0x6499D7EB` | IAA Black Site: door, 1 m | Tola Bay | -5686.39 -1629.90 4.28 | `mint_door_36a_1m_xx_b` |  |
| `0x08AC2F83` | IAA Black Site: door, 1.1 m | Tola Bay | -5661.48 -1619.55 4.28 | `mint_door_40a_1m1_xx_b` |  |
| `0x3D48286C` | IAA Black Site: door, 1.1 m | Tola Bay | -5686.77 -1634.80 4.28 | `mint_door_40a_1m1_xx_b` |  |
| `0xFB6114ED` | IAA Black Site: door, 1.1 m | Tola Bay | -5667.67 -1628.43 4.28 | `mint_door_40a_1m1_xx_b` |  |
| `0x54040CE1` | Laboratory, Tola Bay: door, 1 m | Tola Bay | -5731.88 -1523.52 -18.44 | `mint_door_40a_1m_xx_b` |  |
| `0x84D4EE82` | Laboratory, Tola Bay: door, 1 m | Tola Bay | -5713.38 -1556.56 -18.44 | `mint_door_40a_1m_xx_b` |  |
| `0xD8D286E4` | Laboratory, Tola Bay: door, 1 m | Tola Bay | -5729.88 -1523.52 -18.44 | `mint_door_40a_1m_xx_b` |  |
| `0xEB1DAB7A` | Laboratory, Tola Bay: door, 1 m | Tola Bay | -5715.38 -1556.56 -18.44 | `mint_door_40a_1m_xx_b` |  |
| `0x2205B315` | Garage, Tortoise Lake: cage door, animal, small | Tortoise Lake | -6658.71 823.31 2.29 | `prop_am_animal_cagedoor_small` |  |
| `0x33C9887E` | Garage, Tortoise Lake: cage door, animal, small | Tortoise Lake | -6657.38 824.61 2.29 | `prop_am_animal_cagedoor_small` |  |
| `0xCE5EF8DF` | Garage, Tortoise Lake: cage door, animal, small | Tortoise Lake | -6661.01 824.70 2.29 | `prop_am_animal_cagedoor_small` |  |
| `0xD613A23E` | Garage, Tortoise Lake: cage door, animal, small | Tortoise Lake | -6659.90 825.58 2.29 | `prop_am_animal_cagedoor_small` |  |
| `0x40BCD395` | RON Gas Station: door, 1.1 m | US-10, Stockyard | -62.19 1938.26 2.91 | `mint_door_36a_1m1_of_r` |  |
| `0x4D0EEC39` | RON Gas Station: door, 1.1 m | US-10, Stockyard | -65.21 1932.87 2.91 | `mint_door_36a_1m1_sr_l` |  |
| `0x726AB6F0` | RON Gas Station: door, 1.1 m | US-10, Stockyard | -66.31 1941.16 2.31 | `mint_door_36a_1m1_ba_l` |  |
| `0x083D1EC6` | Gray Storage: door, 1 m | US-183, Emerald River | -4700.50 1840.87 10.59 | `mint_door_36a_1m_ut_l` |  |
| `0x1197317A` | Gray Storage: door, 1 m | US-183, Emerald River | -4700.50 1838.87 10.59 | `mint_door_36a_1m_ut_r` |  |
| `0x23A8D59D` | Gray Storage: door, 1 m | US-183, Emerald River | -4704.90 1842.57 10.59 | `mint_door_36a_1m_xx_b` |  |
| `0x2CDBE803` | Gray Storage: door, 1 m | US-183, Emerald River | -4706.90 1842.57 10.59 | `mint_door_36a_1m_xx_b` |  |
| `0x519A826E` | Gray Storage: door, 1.1 m | US-183, Emerald River | -4720.49 1846.57 10.59 | `mint_door_36a_1m1_st_b` |  |
| `0xABA8F51C` | Starlet Motel: door, 1.1 m | US-183, Frogswater | -5349.66 3510.59 65.80 | `mint_door_36a_1m1_ut_b` |  |
| `0xE8810083` | Starlet Motel: door, 1.1 m | US-183, Frogswater | -5369.05 3480.80 65.80 | `mint_door_44a_1m1_xx_b` |  |
| `0xB2A84BD7` | Big Day Motel: door, 1.1 m | US-35, Ambrosia | -2806.79 4508.77 22.89 | `mint_door_36a_1m1_xx_b` |  |
| `0xF9A6244A` | Cane Grocery: door, 1.1 m | US-35, Ambrosia | -2790.08 4374.77 22.28 | `mint_door_36a_1m1_ba_l` |  |
| `0xCA0FD928` | ShoreFront: door, reinforced | US-35, Ambrosia | -2768.09 4381.88 22.28 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x3801FA7D` | RON Gas Station: door, 1.1 m | US-35, Balsero | -2761.29 910.16 3.22 | `mint_door_36a_1m1_ba_l` |  |
| `0x65C4C379` | 247: door, 1.1 m | US-628, MacAlister Gold Mine | -4049.80 7173.97 64.76 | `mint_door_36a_1m1_sr_l` |  |
| `0x68C01BBF` | 247: door, 1.1 m | US-628, MacAlister Gold Mine | -4047.65 7169.72 64.76 | `mint_door_36a_1m1_of_l` |  |
| `0x8D655C1E` | 247 Gas Station: door, 1.1 m | US-628, Millport | -1428.67 6368.05 40.24 | `mint_door_36a_1m1_ba_r` |  |
| `0xF61BC6A2` | 247 Gas Station: door, 1.1 m | US-628, Millport | -1433.32 6372.48 40.24 | `mint_door_36a_1m1_sr_l` |  |
| `0xCD7EA4D2` | House, Frogswater: door, 1.1 m | US-70, Frogswater | -5119.75 4261.91 15.22 | `mint_door_26a_1m1_xx_b` |  |
| `0x595A3AD8` | Xero Gas Station: door, 1.1 m | US-70, Leith River | 162.57 4045.11 3.59 | `mint_door_36a_1m1_of_l` |  |
| `0xF210995C` | Xero Gas Station: door, 1.1 m | US-70, Leith River | 152.28 4039.23 3.59 | `mint_door_36a_1m1_ba_l` |  |
| `0x1A747807` | Dept. Of Corrections: door, 1.1 m | US-82, Hamlet | -2780.41 -2911.37 11.35 | `mint_door_07a_1m1_xx_b` |  |
| `0x8A8B550D` | Dept. Of Corrections: door, 1.1 m | US-82, Hamlet | -2777.26 -2916.39 11.35 | `mint_door_07a_1m1_xx_b` |  |
| `0x9BAE7763` | Dept. Of Corrections: door, 1.1 m | US-82, Hamlet | -2777.26 -2913.62 11.35 | `mint_door_07a_1m1_xx_b` |  |
| `0xBC86BC2D` | Dept. Of Corrections: door, 1.1 m | US-82, Hamlet | -2788.86 -2918.22 11.35 | `mint_door_36x_1m1_xx_b` |  |
| `0xE8F7150D` | Dept. Of Corrections: door, 1.1 m | US-82, Hamlet | -2784.44 -2913.30 11.35 | `mint_door_40a_1m1_xx_b` |  |
| `0x5AFE448A` | Eager Beaver: reinforced shop door | US-9, Gellhorn | -6341.18 2737.97 11.55 | `prop_am_door_shop_secure_01a_l` |  |
| `0x6CFE8EE3` | Brooks Boatworks: door, 1.1 m | US-9, Port Gellhorn | -6574.25 4290.51 6.21 | `mint_door_26a_1m1_to_l` |  |
| `0x85FECDF4` | Buck's Pawn Shop: door, 1.1 m | US-9, Port Gellhorn | -6430.79 3059.55 4.80 | `mint_door_36a_1m1_ba_l` |  |
| `0xA1FE3AA5` | Buck's Pawn Shop: door, 1.1 m | US-9, Port Gellhorn | -6436.37 3066.16 4.80 | `mint_door_36a_1m1_sr_l` |  |
| `0xAC9C2E97` | Kingpin Bowling: door, 1.1 m | US-9, Port Gellhorn | -6369.29 3218.32 4.35 | `mint_door_36a_1m1_sr_r` |  |
| `0x0362A7D4` | Station or terminal, VCIA: toilet stall, door | VCIA | -2424.82 -762.45 12.04 | `mint_toilet_stall_door_02a` |  |
| `0xDC315972` | Station or terminal, VCIA: toilet stall, door | VCIA | -2425.82 -763.44 12.04 | `mint_toilet_stall_door_02a` |  |
| `0x287B2881` | Transport Security: door, 1.1 m | VCIA | -1855.43 -992.45 3.80 | `mint_door_30a_1m1_xx_b` |  |
| `0xCB07894E` | Transport Security: door, 1.1 m | VCIA | -1853.61 -996.68 7.46 | `mint_door_30a_1m1_of_r` |  |
| `0xB7888B4E` | VCIA Central Terminal: door, 1 m | VCIA | -2397.68 -763.71 9.98 | `mint_door_40a_1m_xx_b` |  |
| `0x45515FD9` | VCIA Central Terminal: vault door | VCIA | -2398.77 -770.93 -2.07 | `mint_door_vault_04a` |  |
| `0x9F0500C6` | Fleeca Bank: door, 1.1 m | VCIA Circular, Salton | -1736.08 -493.67 3.71 | `mint_door_36a_1m1_of_l` |  |
| `0xA9CE4101` | Fleeca Bank: door, 1.1 m | VCIA Circular, Salton | -1731.04 -504.44 3.71 | `mint_door_36a_1m1_ba_l` |  |
| `0xBC898AB4` | Fleeca Bank: door, 1.1 m | VCIA Circular, Salton | -1733.93 -494.81 3.71 | `mint_door_36a_1m1_of_l` |  |
| `0xFFFDA524` | Fleeca Bank: door, 1.1 m | VCIA Circular, Salton | -1736.40 -508.96 3.71 | `mint_door_36a_1m1_ba_l` |  |
| `0x5A0804E2` | Fleeca Bank: vault door, 1.1 m | VCIA Circular, Salton | -1741.03 -496.28 3.71 | `mint_door_vault_01b_1m1_r` |  |
| `0x5E5763F4` | Station or terminal, VCIA: door, 1 m | VCIA Circular, VCIA | -2319.59 -838.71 4.67 | `mint_door_40a_1m_st_b` |  |
| `0xEBE2FF09` | Station or terminal, VCIA: door, 1 m | VCIA Circular, VCIA | -2321.59 -838.71 4.67 | `mint_door_40a_1m_st_b` |  |
| `0x0FC4DAAF` | Station or terminal, VCIA: door, 1.1 m | VCIA Circular, VCIA | -2329.24 -810.37 5.87 | `mint_door_36a_1m1_to_r` |  |
| `0x3CDDFB98` | Station or terminal, VCIA: door, 1.1 m | VCIA Circular, VCIA | -2329.94 -811.57 5.87 | `mint_door_36a_1m1_of_r` |  |
| `0x4AC0175C` | Station or terminal, VCIA: door, 1.1 m | VCIA Circular, VCIA | -2331.76 -810.37 5.87 | `mint_door_36a_1m1_of_r` |  |
| `0x577BB0D3` | Station or terminal, VCIA: door, 1.1 m | VCIA Circular, VCIA | -2341.54 -818.48 5.87 | `mint_door_36a_1m1_xx_b` |  |
| `0x0791B8E2` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2385.09 -759.36 9.98 | `mint_door_40a_1m_xx_b` |  |
| `0x296467AF` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2368.38 -774.51 -2.77 | `mint_door_36a_1m_xx_b` |  |
| `0x414DEDDB` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2344.26 -779.84 -2.77 | `mint_door_43b_1m_sc_b_r` |  |
| `0x47B39122` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2356.33 -758.91 -2.77 | `mint_door_40a_1m_xx_b` |  |
| `0x502628FB` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2359.29 -767.96 -2.77 | `mint_door_43b_1m_sc_b_l` |  |
| `0x5597C6F2` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2395.68 -763.71 9.98 | `mint_door_40a_1m_xx_b` |  |
| `0x648FB45E` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2344.26 -781.84 -2.77 | `mint_door_43b_1m_sc_b_l` |  |
| `0x64A046F2` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2357.28 -776.26 -2.77 | `mint_door_43a_1m_sc_b_r` |  |
| `0x70707A06` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2327.55 -788.53 -2.77 | `mint_door_40a_1m_xx_b` |  |
| `0x952E5415` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2383.09 -759.36 9.98 | `mint_door_40a_1m_xx_b` |  |
| `0xBB324571` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2332.50 -799.68 -2.77 | `mint_door_40a_1m_st_b` |  |
| `0xCBC3A030` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2357.28 -767.96 -2.77 | `mint_door_43b_1m_sc_b_r` |  |
| `0xD71CABF5` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2359.28 -776.26 -2.77 | `mint_door_43a_1m_sc_b_l` |  |
| `0xDA4DB658` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2356.33 -760.91 -2.77 | `mint_door_40a_1m_xx_b` |  |
| `0xDD0AD33D` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2327.55 -790.54 -2.77 | `mint_door_40a_1m_xx_b` |  |
| `0xDF97D413` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2366.38 -774.51 -2.77 | `mint_door_36a_1m_xx_b` |  |
| `0xE50E1994` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2334.50 -799.68 -2.77 | `mint_door_40a_1m_st_b` |  |
| `0x9646802B` | VCIA Central Terminal: door, 1.1 m | VCIA Circular, VCIA | -2352.86 -775.46 -2.77 | `mint_door_40a_1m1_ba_r` |  |
| `0xC820BBE6` | VCIA Central Terminal: door, 1.1 m | VCIA Circular, VCIA | -2347.42 -725.60 4.04 | `mint_door_40a_1m1_xx_b` |  |
| `0xEE787AF3` | VCIA Central Terminal: door, 1.1 m | VCIA Circular, VCIA | -2337.79 -704.84 4.04 | `mint_door_36a_1m1_of_l` |  |
| `0xFB30E285` | VCIA Central Terminal: door, 1.1 m | VCIA Circular, VCIA | -2343.88 -707.77 4.04 | `mint_door_40a_1m1_xx_b` |  |
| `0x70122C4E` | VCIA Central Terminal: vault door | VCIA Circular, VCIA | -2362.97 -770.29 -2.77 | `mint_door_vault_03a_r` |  |
| `0xDF440AA0` | VCIA Central Terminal: vault door | VCIA Circular, VCIA | -2362.97 -773.92 -2.77 | `mint_door_vault_03a_l` |  |
| `0xBDE1620D` | LTD Gas Station: door, 1.1 m | Vela Rota Dr, Capri | -6841.55 547.22 1.75 | `mint_door_36a_1m1_ba_l` |  |
| `0xDAD44B0F` | LTD Gas Station: door, 1.1 m | Vela Rota Dr, Capri | -6845.77 534.01 1.75 | `mint_door_36a_1m1_ba_l` |  |
| `0x676F2E8A` | Uncle Jack's Liquor: door, 1.1 m | Velo Fino Dr, Bayside | -398.09 1270.54 2.11 | `mint_door_40a_1m1_sr_r` |  |
| `0xEAE2C158` | Uncle Jack's Liquor: door, 1.1 m | Velo Fino Dr, Bayside | -400.74 1267.05 2.11 | `mint_door_30a_1m1_ba_l` |  |
| `0x0002EF5E` | Ajax Gym: door, 1 m | Vickery Dr, Oldby Island | 1443.87 1752.43 4.71 | `mint_door_36a_1m_xx_b` |  |
| `0x09560208` | Ajax Gym: door, 1 m | Vickery Dr, Oldby Island | 1445.87 1752.43 4.71 | `mint_door_36a_1m_xx_b` |  |
| `0x25BBAC10` | Ajax Gym: door, 1 m | Vickery Dr, Oldby Island | 1428.54 1735.06 9.50 | `mint_door_36a_1m_xx_b` |  |
| `0x3075C184` | Ajax Gym: door, 1 m | Vickery Dr, Oldby Island | 1428.54 1737.06 9.50 | `mint_door_36a_1m_xx_b` |  |
| `0x1F68B455` | Ajax Gym: door, 1.1 m | Vickery Dr, Oldby Island | 1430.72 1739.58 12.70 | `mint_door_36a_1m1_ba_r` |  |
| `0x21027C5D` | Ajax Gym: door, 1.1 m | Vickery Dr, Oldby Island | 1427.82 1735.48 12.70 | `mint_door_36a_1m1_xx_b` |  |
| `0x2EB2DC9A` | Ajax Gym: door, 1.1 m | Vickery Dr, Oldby Island | 1448.84 1734.95 4.70 | `mint_door_36a_1m1_xx_b` |  |
| `0x4D41167C` | Ajax Gym: door, 1.1 m | Vickery Dr, Oldby Island | 1456.72 1735.73 5.70 | `mint_door_36a_1m1_xx_b` |  |
| `0xEBB111BB` | Ajax Gym: door, 1.1 m | Vickery Dr, Oldby Island | 1425.62 1735.48 12.70 | `mint_door_36a_1m1_xx_b` |  |
| `0x036AF5E6` | Ajax Gym: shower stall door | Vickery Dr, Oldby Island | 1427.12 1737.32 6.30 | `mint_shower_stall_door_01a_r` |  |
| `0x38E8774E` | Fleeca Bank: door, 1.1 m | Vickery Dr, Oldby Island | 1512.98 1834.92 4.92 | `mint_door_36a_1m1_ba_l` |  |
| `0x6F6E6459` | Fleeca Bank: vault door, 1.1 m | Vickery Dr, Oldby Island | 1517.12 1830.88 4.92 | `mint_door_vault_01b_1m1_l` |  |
| `0x3F1A91E3` | Ajax Gym: door, 1 m | Vineyard Dr, Oldby Island | 1422.52 1751.86 6.30 | `mint_door_36a_1m_xx_b` |  |
| `0x5085649E` | Ajax Gym: door, 1 m | Vineyard Dr, Oldby Island | 1408.03 1748.28 6.30 | `mint_door_36a_1m_xx_b` |  |
| `0x70B97520` | Ajax Gym: door, 1 m | Vineyard Dr, Oldby Island | 1422.52 1749.86 6.30 | `mint_door_36a_1m_xx_b` |  |
| `0x9E08FFA4` | Ajax Gym: door, 1 m | Vineyard Dr, Oldby Island | 1410.03 1748.28 6.30 | `mint_door_36a_1m_xx_b` |  |
| `0xDAF3B300` | Ajax Gym: door, 1 m | Vineyard Dr, Oldby Island | 1405.71 1748.28 6.30 | `mint_door_36a_1m_xx_b` |  |
| `0xF8CBEEB0` | Ajax Gym: door, 1 m | Vineyard Dr, Oldby Island | 1407.71 1748.28 6.30 | `mint_door_36a_1m_xx_b` |  |
| `0x0DA910D6` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1429.42 1747.63 12.70 | `mint_door_36a_1m1_ba_l` |  |
| `0x41B2A15A` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1420.92 1748.28 6.30 | `mint_door_36a_1m1_xx_b` |  |
| `0x5BF7150A` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1412.42 1753.63 16.30 | `mint_door_36a_1m1_xx_b` |  |
| `0x5C29B939` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1414.56 1749.52 12.70 | `mint_door_36a_1m1_xx_b` |  |
| `0x815539FA` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1406.12 1741.48 10.30 | `mint_door_36a_1m1_xx_b` |  |
| `0xDE644F71` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1412.14 1741.46 6.30 | `mint_door_36a_1m1_xx_b` |  |
| `0xDFED1D03` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1414.88 1766.01 6.30 | `mint_door_36x_1m1_xx_b` |  |
| `0xF62617C4` | Ajax Gym: door, 1.1 m | Vineyard Dr, Oldby Island | 1422.59 1741.46 6.30 | `mint_door_36a_1m1_xx_b` |  |
| `0x0AFBFE07` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1421.42 1743.02 12.70 | `prop_am_door_com_06c_l` |  |
| `0x209DD684` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1409.47 1748.71 10.30 | `prop_am_door_com_06a_l` |  |
| `0x2E687219` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1411.47 1748.71 10.30 | `prop_am_door_com_06a_l` |  |
| `0xD0362079` | Caliber Jewelry: door, glass | Vineyard Dr, Washington Island | 1536.96 2082.78 8.60 | `prop_am_door_glass_01a_r` |  |
| `0x166A5A0A` | Fleeca Bank: door, 1.1 m | Viola St, Ocean Beach | 1718.02 58.93 2.36 | `mint_door_36a_1m1_fo_b` |  |
| `0x6801E041` | Fleeca Bank: door, 1.1 m | Viola St, Ocean Beach | 1713.82 61.23 2.36 | `mint_door_36a_1m1_fo_b` |  |
| `0x6CFAEE77` | Fleeca Bank: door, 1.1 m | Viola St, Ocean Beach | 1709.83 62.18 2.36 | `mint_door_36a_1m1_st_b` |  |
| `0x9F5E54AC` | Fleeca Bank: door, 1.1 m | Viola St, Ocean Beach | 1721.79 59.68 2.36 | `mint_door_36a_1m1_of_l` |  |
| `0xFEE077FC` | Fleeca Bank: door, 1.1 m | Viola St, Ocean Beach | 1719.77 60.96 2.36 | `mint_door_36a_1m1_to_r` |  |
| `0x28F275A9` | Fleeca Bank: door, reinforced | Viola St, Ocean Beach | 1706.47 61.24 2.36 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x0001776E` | Fleeca Bank: vault door, 1.1 m | Viola St, Ocean Beach | 1703.74 61.67 2.36 | `mint_door_vault_01b_1m1_l` |  |
| `0x34D3F9F3` | House, Tortoise Lake: door, 1.1 m | Viola St, Tortoise Lake | -6634.29 69.83 8.48 | `mint_door_26a_1m1_xx_b` |  |
| `0x0D085D53` | National Coast Guard: door, 1 m | Waxman Island | 1097.58 -46.99 4.03 | `mint_door_36a_1m_sr_r` |  |
| `0x1F012814` | National Coast Guard: door, 1 m | Waxman Island | 1097.90 -39.61 4.03 | `mint_door_36a_1m_xx_b` |  |
| `0x2F3821DA` | National Coast Guard: door, 1 m | Waxman Island | 1096.65 -45.22 4.03 | `mint_door_36a_1m_sr_l` |  |
| `0xAA183E4C` | National Coast Guard: door, 1 m | Waxman Island | 1096.13 -40.53 4.03 | `mint_door_36a_1m_xx_b` |  |
| `0x2DA5C500` | Hair By Clair: door, 1.1 m | West Mariana Ave, Capri | -6949.61 165.41 13.26 | `mint_door_36a_1m1_xx_b` |  |
| `0x6FFD2136` | Hair By Clair: door, 1.1 m | West Mariana Ave, Capri | -6947.65 168.54 13.26 | `mint_door_31a_1m1_ba_r` |  |
| `0x39A39B99` | Fleeca Bank: door, 1.1 m | West Royale St, Downtown | -727.62 -142.31 2.01 | `mint_door_36a_1m1_fo_b` |  |
| `0xA0548FEA` | Fleeca Bank: door, 1.1 m | West Royale St, Downtown | -726.48 -153.96 2.00 | `mint_door_36a_1m1_of_r` |  |
| `0xABD923F1` | Fleeca Bank: door, 1.1 m | West Royale St, Downtown | -722.78 -142.31 2.00 | `mint_door_36a_1m1_of_l` |  |
| `0xB7D84C1B` | Fleeca Bank: door, 1.1 m | West Royale St, Downtown | -722.03 -147.11 2.00 | `mint_door_36a_1m1_to_r` |  |
| `0xBEAD9A30` | Fleeca Bank: door, reinforced | West Royale St, Downtown | -724.13 -154.91 2.00 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x5262E8A6` | Fleeca Bank: vault door, 1.1 m | West Royale St, Downtown | -725.66 -157.64 2.00 | `mint_door_vault_01b_1m1_l` |  |
| `0x86617B93` | Liquor Store: door, 1.1 m | Westbrook Dr, Little Cuba | -1299.32 -405.26 2.34 | `mint_door_36a_1m1_ba_l` |  |
| `0x0DE1045B` | Vice-Dale Water Dept.: door, 1.1 m | Westbrook Dr, Little Cuba | -1249.31 -414.42 3.34 | `mint_door_40a_1m1_ba_l` |  |
| `0x13BA1AF1` | Vice-Dale Water Dept.: door, 1.1 m | Westbrook Dr, Little Cuba | -1229.10 -405.69 2.34 | `mint_door_36a_1m1_ba_l` |  |
| `0x302ED3D6` | Vice-Dale Water Dept.: door, 1.1 m | Westbrook Dr, Little Cuba | -1232.44 -408.60 3.34 | `mint_door_36a_1m1_st_b` |  |
| `0x4171765B` | Vice-Dale Water Dept.: door, 1.1 m | Westbrook Dr, Little Cuba | -1236.79 -410.63 3.34 | `mint_door_36a_1m1_st_b` |  |
| `0x42E3F944` | Vice-Dale Water Dept.: door, 1.1 m | Westbrook Dr, Little Cuba | -1227.59 -408.93 2.34 | `mint_door_36a_1m1_ut_b` |  |
| `0x4946A51E` | Vice-Dale Water Dept.: door, 1.1 m | Westbrook Dr, Little Cuba | -1233.97 -408.27 7.34 | `mint_door_36a_1m1_st_b` |  |
| `0xC4862E2E` | Saber Shipping: door, 1.1 m | Westbrook Dr, Rockridge | -1557.58 597.16 7.72 | `mint_door_30a_1m1_of_l` |  |
| `0x1767C8F2` | Radio Station: door | Wild Hog Point | -7495.69 3269.54 36.04 | `prop_am_door_comind_10b_l` |  |

## Outside

| Door | What it is | Near | Place | Model | Layer |
|---|---|---|---|---|---|
| `0x273438A3` | Hog Stars: door | Acacia St, Ambrosia | -2783.47 4063.66 22.66 | `prop_am_door_comind_06a_l` |  |
| `0x359C453D` | Hog Stars: door | Acacia St, Ambrosia | -2788.33 4054.97 22.66 | `prop_am_door_comind_05a_l` |  |
| `0x3FEAF90E` | Ocean Beach: compound gate | Admiral Cswy, Ocean Beach | 1497.15 195.30 2.08 | `prop_am_gate_compound_02b_l` |  |
| `0x0D0679C6` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -259.53 669.00 7.78 | `prop_am_door_com_17a_r` |  |
| `0x651FA9FF` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -244.08 667.45 7.78 | `prop_am_door_com_17a_l` |  |
| `0x7A2CD419` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -242.15 666.93 7.78 | `prop_am_door_com_17a_r` |  |
| `0xAE693C91` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -259.29 668.93 7.78 | `prop_am_door_com_17a_l` |  |
| `0xBC52D864` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -257.36 668.42 7.78 | `prop_am_door_com_17a_r` |  |
| `0xD3FB07B4` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -257.12 668.32 7.78 | `prop_am_door_com_17a_l` |  |
| `0xE1B5A329` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -255.19 667.81 7.78 | `prop_am_door_com_17a_r` |  |
| `0xFE50DC5B` | Panos Plaza: door, commercial | Admiral Cswy, Panos Plaza | -261.46 669.52 7.78 | `prop_am_door_com_17a_l` |  |
| `0x1DD0F5DB` | Bridge Control: door | Admiral Cswy, Starfish Island | 1177.27 71.59 18.09 | `prop_am_door_comind_04a_r` |  |
| `0xF0E87F3C` | Electrical substation, Waxman Island: door | Admiral Cswy, Waxman Island | 1113.05 60.36 4.45 | `prop_am_door_comind_12a_l` |  |
| `0x488D3AF4` | National Coast Guard: door | Admiral Cswy, Waxman Island | 1083.62 -30.47 10.03 | `prop_am_door_comind_01a_l` |  |
| `0xAB6C7A53` | National Coast Guard: door | Admiral Cswy, Waxman Island | 1090.17 -0.28 4.03 | `prop_am_door_comind_05a_l` |  |
| `0xD13B154B` | Storeroom, Waxman Island: door | Admiral Cswy, Waxman Island | 439.19 190.38 1.54 | `prop_am_door_comind_02a_l` |  |
| `0x57539C3B` | A. C. Refinery: door | Ambrosia | -2963.45 3406.16 14.74 | `prop_am_door_comind_02a_l` |  |
| `0x23C1BE45` | Ambrosia Raceway Park: door, commercial | Ambrosia | -2973.19 4640.58 27.88 | `prop_am_door_com_09a_l` |  |
| `0x98A2BCA8` | Ambrosia: door | Ambrosia | -3033.27 3523.44 19.77 | `prop_am_door_comind_06a_r` |  |
| `0x2D6D987C` | Ambrosia: door, food truck | Ambrosia | -2981.43 4610.62 23.88 | `prop_am_door_billy_foodtruck_01a_l` | `tw3_09_billy_foodtrucks_closed` |
| `0x527F27EC` | Ambrosia: gate | Ambrosia | -2968.01 4580.31 23.99 | `prop_am_gate_swing_02a` |  |
| `0xE0552A85` | Ambrosia: gate | Ambrosia | -3016.39 4610.13 23.16 | `prop_am_gate_swing_02a` |  |
| `0x509E6645` | Ambrosia: gate, wire fence | Ambrosia | -2179.39 3990.24 27.17 | `prop_am_gate_fencewire_01c` |  |
| `0x74AE9A21` | Ambrosia: gate, wire fence | Ambrosia | -3012.67 4873.36 23.17 | `prop_am_gate_fencewire_01a` |  |
| `0xB6F732F9` | Ambrosia: gate, wire fence | Ambrosia | -2180.85 3981.94 27.17 | `prop_am_gate_fencewire_01c` |  |
| `0xC6703DAF` | Ambrosia: gate, wire fence | Ambrosia | -3013.41 4865.31 23.19 | `prop_am_gate_fencewire_01a` |  |
| `0x1822BA29` | Garage, Ambrosia: door, house | Ambrosia | -3592.87 3988.83 49.55 | `prop_am_door_res_07a_l` |  |
| `0xCB61D8F3` | Garage, Ambrosia: door, house | Ambrosia | -3178.12 3752.31 23.85 | `prop_am_door_res_04a_l` |  |
| `0xA03B8E39` | Boone Speedway: gate, security | Aminita Rd, Boone Speedway | -3012.93 -4112.67 1.88 | `prop_am_gate_security_06a` |  |
| `0x193DF7E1` | Manatee Motel: door, house | Aminita Rd, Pelican Valley | -3027.36 -4114.20 1.85 | `prop_am_door_res_07a_r` |  |
| `0x6B00333A` | Manatee Motel: door, house | Aminita Rd, Pelican Valley | -3017.56 -4118.86 1.85 | `prop_am_door_res_07a_r` | `0xfb3f9d90aa393d7c` |
| `0x413C068C` | 247: door, gas station | Atlantic Ave, Ocean Beach | 1806.32 314.82 2.85 | `prop_am_door_gasstation_02a_r` |  |
| `0xD8E1B026` | 247: door, gas station | Atlantic Ave, Ocean Beach | 1806.09 312.83 2.85 | `prop_am_door_gasstation_02a_l` |  |
| `0x7BEE21DE` | Calique: door, commercial | Atlantic Ave, Ocean Beach | 1911.66 823.08 14.48 | `prop_am_door_com_06c_l` |  |
| `0x35DECAE4` | Doigt d'Or: door, 1.1 m | Atlantic Ave, Ocean Beach | 1987.32 1131.63 5.52 | `mint_door_36a_1m1_fo_b` |  |
| `0x4E3645C7` | Flat, Ocean Beach: door, house | Atlantic Ave, Ocean Beach | 1804.00 26.88 5.06 | `prop_am_door_res_01a_r` |  |
| `0x8AE07A7E` | Flat, Ocean Beach: door, house | Atlantic Ave, Ocean Beach | 1804.00 26.88 2.01 | `prop_am_door_res_01a_r` |  |
| `0x60E2B582` | Ocean Beach: door, commercial | Atlantic Ave, Ocean Beach | 1969.43 1125.30 6.05 | `prop_am_door_com_18a_l` |  |
| `0xC7A60307` | Ocean Beach: door, commercial | Atlantic Ave, Ocean Beach | 1971.43 1125.30 6.05 | `prop_am_door_com_18a_r` |  |
| `0x74792058` | Ocean Beach: gate, security | Atlantic Ave, Ocean Beach | 1790.99 32.44 1.82 | `prop_am_gate_security_06a` |  |
| `0xF8E7A933` | Ocean Beach: gate, security | Atlantic Ave, Ocean Beach | 1791.49 35.02 1.82 | `prop_am_gate_security_06a` |  |
| `0x41A845BF` | ¡Superprecios! Market: door | Atlantic Ave, Ocean Beach | 1810.78 35.85 2.10 | `prop_am_door_comind_07a_r` |  |
| `0x4F51E112` | ¡Superprecios! Market: door | Atlantic Ave, Ocean Beach | 1810.38 33.89 2.10 | `prop_am_door_comind_07a_l` |  |
| `0x00AC487C` | Doigt d'Or: door | Atlantic Ave, Oldby Island | 1958.88 1193.15 7.05 | `prop_am_door_comind_10a_l` |  |
| `0xF46D2FEE` | Doigt d'Or: door | Atlantic Ave, Oldby Island | 1956.88 1193.15 7.05 | `prop_am_door_comind_10a_r` |  |
| `0x09BF4AC8` | Doigt d'Or: door, 1 m | Atlantic Ave, Oldby Island | 1975.46 1163.63 4.71 | `mint_door_45a_1m_fr_b` |  |
| `0x651B818F` | Doigt d'Or: door, 1 m | Atlantic Ave, Oldby Island | 1975.46 1161.63 4.71 | `mint_door_45a_1m_fr_b` |  |
| `0x96A74549` | Doigt d'Or: door, commercial | Atlantic Ave, Oldby Island | 1941.93 1154.61 4.17 | `prop_am_door_com_18a_r` |  |
| `0xA9AE7EC3` | Doigt d'Or: door, commercial | Atlantic Ave, Oldby Island | 1941.93 1154.40 4.17 | `prop_am_door_com_18a_l` |  |
| `0x74F01547` | Oldby Island: door, commercial | Atlantic Ave, Oldby Island | 1941.93 1152.40 4.17 | `prop_am_door_com_18a_r` |  |
| `0x84D8A1AC` | Oldby Island: door, commercial | Atlantic Ave, Oldby Island | 1941.93 1156.61 4.17 | `prop_am_door_com_18a_l` |  |
| `0xB0CE75F0` | Catalan Key: gate, fence, wire | Barentine Dr, Catalan Key | 15.53 -1829.04 3.59 | `prop_am_gate_fence_wire_03a_l` |  |
| `0x1C0E0F9D` | Roof access, Tequesta: door | Barentine Dr, Tequesta | -866.46 -1568.15 120.50 | `prop_am_door_comind_10a_l` |  |
| `0xCDDAF33C` | Roof access, Tequesta: door | Barentine Dr, Tequesta | -867.74 -1566.62 120.50 | `prop_am_door_comind_10a_r` |  |
| `0xC067524C` | Hotel, Oldby Island: door, 1.1 m | Barlow St, Oldby Island | 1938.14 1578.90 72.03 | `mint_door_43a_1m1_xx_b` |  |
| `0x3FC2E619` | Hotel, Oldby Island: door, commercial | Barlow St, Oldby Island | 1935.39 1579.55 72.03 | `prop_am_door_com_19a_l` |  |
| `0x65511D8C` | Oldby Island: gate, house | Barlow St, Oldby Island | 2024.58 1573.25 3.20 | `prop_am_gate_res_31b_r` |  |
| `0x795C3FBE` | Oldby Island: gate, house | Barlow St, Oldby Island | 2006.70 1563.20 3.19 | `prop_am_gate_res_31b_r` |  |
| `0x48CF88EE` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1961.41 1572.08 3.60 | `prop_am_door_com_23a_r` |  |
| `prop_am_door_com_19a_r` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1996.79 1582.09 3.60 | `prop_am_door_com_19a_r` |  |
| `0x67F0B1DD` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1958.05 1572.07 3.60 | `prop_am_door_com_23a_l` |  |
| `0x6CDC4290` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1996.79 1576.85 3.60 | `prop_am_door_com_19a_r` |  |
| `0x75ACCD55` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1962.76 1572.08 3.60 | `prop_am_door_com_23a_r` |  |
| `0x76FDE54A` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1959.41 1572.08 3.60 | `prop_am_door_com_23a_l` |  |
| `0xA9CD3C75` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1996.79 1574.65 3.60 | `prop_am_door_com_19a_l` |  |
| `prop_am_door_com_19a_l` | Y Hotel: door, commercial | Barlow St, Oldby Island | 1996.79 1579.89 3.60 | `prop_am_door_com_19a_l` |  |
| `0x84DF1388` | Y Hotel: door, commercial, narrow | Barlow St, Oldby Island | 1935.07 1582.85 24.78 | `prop_am_door_com_06a_nrrw_r` |  |
| `0xDA9DBF04` | Y Hotel: door, commercial, narrow | Barlow St, Oldby Island | 1946.67 1590.86 24.78 | `prop_am_door_com_06a_nrrw_l` |  |
| `0xE95D5C83` | Y Hotel: door, commercial, narrow | Barlow St, Oldby Island | 1945.02 1590.86 24.78 | `prop_am_door_com_06a_nrrw_r` |  |
| `0xF61D7603` | Y Hotel: door, commercial, narrow | Barlow St, Oldby Island | 1935.07 1584.49 24.78 | `prop_am_door_com_06a_nrrw_l` |  |
| `0x4FA6F8AE` | Effluvia: door, glass | Barlow St, Vice Beach | 1469.72 1352.45 42.19 | `prop_am_door_glass_01a_l` |  |
| `0x5683867B` | Effluvia: door, glass | Barlow St, Vice Beach | 1471.65 1352.72 42.19 | `prop_am_door_glass_01a_r` |  |
| `0x50D14D33` | First Pointe: door, house | Barlow St, Vice Beach | 1364.41 1383.15 11.31 | `prop_am_door_res_03a_l` |  |
| `0x964FD837` | First Pointe: door, house | Barlow St, Vice Beach | 1364.33 1385.14 11.31 | `prop_am_door_res_03a_r` |  |
| `0x2B3351D6` | Urban Edge: door, commercial | Barlow St, Vice Beach | 1508.28 1352.34 2.44 | `prop_am_door_com_01a_r` |  |
| `0x3760DEB9` | Urban Edge: door, commercial | Barlow St, Vice Beach | 1509.50 1341.98 2.44 | `prop_am_door_com_01a_r` |  |
| `0x88FC0D6A` | Urban Edge: door, commercial | Barlow St, Vice Beach | 1508.51 1350.35 2.44 | `prop_am_door_com_01a_l` |  |
| `0xCF620EB9` | Urban Edge: door, commercial | Barlow St, Vice Beach | 1509.73 1339.99 2.44 | `prop_am_door_com_01a_l` |  |
| `0x33A7D832` | Vice Beach: door, glass | Barlow St, Vice Beach | 1498.58 1327.89 42.23 | `prop_am_door_glass_01a_r` |  |
| `0x5A5CA5B7` | Vice Beach: door, glass | Barlow St, Vice Beach | 1498.35 1329.82 42.23 | `prop_am_door_glass_01a_l` |  |
| `0xCC01B214` | Garage, Port Gellhorn: door | Bastion St, Port Gellhorn | -6848.15 3781.20 2.55 | `prop_am_door_comind_04a_r` |  |
| `0x0D334F1F` | Garage, Grassrivers: door | Baypoint Rd, Grassrivers | -4562.52 -2932.33 1.66 | `prop_am_door_ky35_01a_r` |  |
| `0x6C857FA1` | Grassrivers: gate, security | Baypoint Rd, Grassrivers | -4605.16 -2908.64 1.03 | `prop_am_gate_security_06a` |  |
| `0x6E38B4D6` | Watson Bay Safehouse: door | Baypoint Rd, Grassrivers | -4582.00 -2926.68 5.23 | `prop_am_door_ky35_01a_l` |  |
| `0xCB6E5DC3` | Watson Bay Safehouse: door, house | Baypoint Rd, Watson Bay | -4579.89 -2938.15 5.23 | `prop_am_door_res_01a_l` |  |
| `0x96EC4D79` | Mobile home, Tequesta: door, trailer, truck | Bayside Dr, Tequesta | -1504.98 -738.82 3.08 | `prop_am_door_trailer_truck_01a_r` |  |
| `0xA51AE9D6` | Mobile home, Tequesta: door, trailer, truck | Bayside Dr, Tequesta | -1502.66 -743.24 3.08 | `prop_am_door_trailer_truck_01a_r` |  |
| `0x238A4B6D` | Synthetics Lab: door, metal bars | Bayside Dr, Tequesta | -1518.36 -704.87 2.80 | `prop_am_door_metalbars_01a_r` | `ss_40_druglab_intact_int` |
| `0xEB015806` | Synthetics Lab: door, metal bars | Bayside Dr, Tequesta | -1523.65 -698.53 2.80 | `prop_am_door_metalbars_01a_r` | `ss_40_druglab_intact_int` |
| `0x4AAFE6A3` | Xero Gas Station: door | Bayside Dr, Tequesta | -1092.64 -881.76 1.72 | `prop_am_door_comind_06a_r` |  |
| `0x58818246` | Xero Gas Station: door | Bayside Dr, Tequesta | -1107.02 -875.81 1.72 | `prop_am_door_comind_06a_r` |  |
| `0x6F22AF88` | Xero Gas Station: door | Bayside Dr, Tequesta | -1116.66 -880.21 1.72 | `prop_am_door_comind_06a_r` |  |
| `0x4EB45A8F` | Xero Gas Station: door, gas station | Bayside Dr, Tequesta | -1106.87 -887.67 1.72 | `prop_am_door_gasstation_01a_r` |  |
| `0xD3EEE502` | Xero Gas Station: door, gas station | Bayside Dr, Tequesta | -1108.75 -887.00 1.72 | `prop_am_door_gasstation_01a_l` |  |
| `0x2AEF6592` | Pegassi Residences: door | Bayside Dr, Tequesta Retreat | -13.60 -953.36 198.29 | `prop_am_door_comind_01a_l` | `bk_04_int_stairs_a` |
| `0xA90C1FAD` | Pegassi Residences: door | Bayside Dr, Tequesta Retreat | -13.60 -953.36 198.29 | `prop_am_door_comind_01a_l` | `bk_04_int_stairs_b` |
| `0x1CE9D54C` | Pegassi Residences: door, commercial | Bayside Dr, Tequesta Retreat | -27.02 -942.54 8.64 | `prop_am_door_com_06d_r` |  |
| `0x5007BB8F` | Pegassi Residences: door, commercial | Bayside Dr, Tequesta Retreat | -27.61 -940.63 8.64 | `prop_am_door_com_06d_l` |  |
| `0x83CE20CB` | Pegassi Residences: door, commercial | Bayside Dr, Tequesta Retreat | -28.31 -938.33 8.64 | `prop_am_door_com_06d_l` |  |
| `0xFF171757` | Pegassi Residences: door, commercial | Bayside Dr, Tequesta Retreat | -27.72 -940.24 8.64 | `prop_am_door_com_06d_r` |  |
| `0x00E6E3AF` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.08 193.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_a` |
| `0x14A06924` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.08 188.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_a` |
| `0x26D60D8F` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.50 188.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_a` |
| `0x38DF02A6` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.52 193.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_b` |
| `0x6CAA4265` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.50 193.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_a` |
| `0x8EC510E9` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.50 183.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_a` |
| `0x9D0CDFAA` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.08 193.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_b` |
| `0xA07AB454` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.08 183.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_a` |
| `0xC06E9C0B` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.52 188.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_b` |
| `0xCEBC38A6` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.07 188.33 | `mint_bk04_penthouse_door_01e` | `bk_04_int_pent_b` |
| `0xE2A87873` | Pegassi Residences: penthouse, door | Bayside Dr, Tequesta Retreat | 0.94 -952.24 188.33 | `mint_bk04_penthouse_door_01b` | `bk_04_int_pent_a` |
| `0xD95AA2B3` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 7.04 -946.43 188.36 | `mint_bk04_penthouse_sliding_door_04` | `bk_04_int_pent_a` |
| `0x46B35F03` | Sky Garage: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.06 167.34 | `mint_bk04_penthouse_door_01e` | `bk_04_int_sky_a` |
| `0x533777FF` | Sky Garage: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.48 167.34 | `mint_bk04_penthouse_door_01e` | `bk_04_int_sky_a` |
| `0x96C4094C` | Sky Garage: penthouse, door | Bayside Dr, Tequesta Retreat | -12.51 -953.48 163.34 | `mint_bk04_penthouse_door_01e` | `bk_04_int_sky_a` |
| `0xA7812AC6` | Sky Garage: penthouse, door | Bayside Dr, Tequesta Retreat | -14.18 -958.06 163.34 | `mint_bk04_penthouse_door_01e` | `bk_04_int_sky_a` |
| `0xA97366A8` | Hair By Clair: door, commercial | Beacon Cir, Capri | -6935.72 178.28 13.27 | `prop_am_door_com_19a_l` |  |
| `0x4E6A5DE9` | Garage, Watson Bay: garage door, frame, 3.5 × 3 m | Beaumont Ave, Watson Bay | -4793.44 -3323.14 1.41 | `prop_am_door_gar_03a_3m5x3mx4m5_frame` | `0xaaa360d2ad140a67` |
| `0xB69369B6` | Watson Bay: door | Beaumont Ave, Watson Bay | -4776.70 -3323.77 2.12 | `prop_am_door_tw4_26_01a_r` |  |
| `0x52D22F49` | Cecilia's Mansion: door, house | Belville | -1417.22 3366.69 32.71 | `prop_am_door_res_10a_l` |  |
| `0xE13E5E7A` | Cecilia's Mansion: door, house | Belville | -1417.91 3368.57 32.71 | `prop_am_door_res_10a_r` |  |
| `0xB304BF39` | Farmfix: door | Belville | -1176.32 3735.98 34.46 | `prop_am_door_comind_04a_r` |  |
| `0x08DFE11C` | Hangar, Belville: door, house, hangar, 16.5 × 5 m | Belville | -1621.63 3303.90 27.68 | `prop_am_door_res_hangar_01a_16m5x5m` |  |
| `0x108D8167` | Paper Boys: door | Belville | -999.72 2965.42 11.07 | `prop_am_door_comind_02a_l` |  |
| `0x34709F87` | Big Pine: gate, farm | Big Pine | -5139.29 -1784.97 5.83 | `prop_am_gate_farm_04a` |  |
| `0x73E91E6B` | Big Pine: gate, farm | Big Pine | -5026.94 -1739.71 3.05 | `prop_am_gate_farm_04a` |  |
| `0xB73E3D3E` | Big Pine: gate, farm | Big Pine | -5021.05 -1743.60 3.05 | `prop_am_gate_farm_04a` |  |
| `0x6B126B27` | Factory, Big Pine: door | Big Pine | -5419.78 -1091.88 47.76 | `prop_am_door_comind_09a_r` |  |
| `0x82A24462` | Factory, Big Pine: door | Big Pine | -5325.35 -1169.84 60.74 | `prop_am_door_comind_09a_r` |  |
| `0x62D787B2` | Hornback Farm: door, swimming pool | Big Pine | -5108.83 -1791.50 6.31 | `prop_am_door_swimmingpool_01a_l` |  |
| `0x29A69332` | Bluegrass: chain-link gate | Bluegrass | -2520.39 -2341.97 2.23 | `prop_am_gate_fencechainlink_06a` |  |
| `0x3BE537AF` | Bluegrass: chain-link gate | Bluegrass | -2522.11 -2336.15 2.23 | `prop_am_gate_fencechainlink_06a` |  |
| `0x7A4993B5` | Bluegrass: compound gate | Bluegrass | -3522.83 -1987.08 2.65 | `prop_am_gate_compound_02b_l` |  |
| `0xEBF97713` | Bluegrass: compound gate | Bluegrass | -3514.82 -1991.46 2.65 | `prop_am_gate_compound_02b_r` |  |
| `0x33CDFC5F` | Bluegrass: gate, farm | Bluegrass | -3308.44 -1961.54 2.94 | `prop_am_gate_farm_04a` |  |
| `0x3DD5EFAB` | Bluegrass: gate, farm | Bluegrass | -3321.67 -1962.05 3.08 | `prop_am_gate_farm_04a` |  |
| `0xC697063C` | Bluegrass: gate, farm | Bluegrass | -2597.19 -1750.46 2.39 | `prop_am_gate_farm_04a` |  |
| `0x203ECD70` | Bluegrass: gate, security | Bluegrass | -2508.63 -1624.09 2.88 | `prop_am_gate_security_06a` |  |
| `0x2E7069D3` | Bluegrass: gate, security | Bluegrass | -2532.55 -1631.43 2.88 | `prop_am_gate_security_06a` |  |
| `0xFEE18AB6` | Bluegrass: gate, security | Bluegrass | -2549.97 -1614.89 2.88 | `prop_am_gate_security_06a` |  |
| `0xB4967085` | Abandoned Shed: door, barn | Bonanza | -4004.67 8296.65 51.54 | `prop_am_door_barn_02a_r` |  |
| `0xE38A955C` | Abandoned Shed: door, barn | Bonanza | -4006.86 8293.94 51.54 | `prop_am_door_barn_02a_l` |  |
| `0x2CF37888` | Abandoned Shed: door, house | Bonanza | -4004.64 8298.37 51.53 | `prop_am_door_res_16a_l` |  |
| `0x68F39BA6` | Abandoned Hangar: roller door, 3 × 2.7 m | Boundary Rd, Shoeless Keys | -2747.32 -4270.52 1.26 | `prop_am_door_roller_02a_3mx2m7xm5_pl` |  |
| `0x3A809952` | Abandoned Site: door | Boundary Rd, Shoeless Keys | -2648.58 -4171.72 1.72 | `prop_am_door_comind_07a_r` |  |
| `0x95F4E7BB` | Abandoned Site: door | Boundary Rd, Shoeless Keys | -2650.23 -4170.58 1.72 | `prop_am_door_comind_07a_l` |  |
| `0x0F43FA24` | Shoeless Keys: chain-link gate | Boundary Rd, Shoeless Keys | -2687.65 -4183.78 1.87 | `prop_am_gate_fencechainlink_06a_nc` |  |
| `0x46D5B204` | Shoeless Keys: chain-link gate | Boundary Rd, Shoeless Keys | -2664.29 -4133.71 2.15 | `prop_am_gate_fencechainlink_06a_nc` |  |
| `0xB895958A` | Shoeless Keys: chain-link gate | Boundary Rd, Shoeless Keys | -2667.64 -4138.78 2.15 | `prop_am_gate_fencechainlink_06a_nc` |  |
| `0xD3C40321` | Shoeless Keys: chain-link gate | Boundary Rd, Shoeless Keys | -2686.26 -4189.70 1.87 | `prop_am_gate_fencechainlink_06a_nc` |  |
| `0x3DEB827D` | Chatfield Storage: door | Bowsprit St, Panos Plaza | 120.19 361.53 6.14 | `prop_am_door_comind_01a_r` |  |
| `0x97ADB604` | Chatfield Storage: door | Bowsprit St, Waxman Island | 121.56 354.80 6.14 | `prop_am_door_comind_01a_r` |  |
| `0x1AD77AF1` | Waxman Island: chain-link gate | Bowsprit St, Waxman Island | 111.60 292.06 1.91 | `prop_am_gate_fencechainlink_04a` |  |
| `0x4AA68BB8` | Goliath Global: door | Breakwater Quarry | -3754.92 -995.33 23.43 | `prop_am_door_comind_12a_l` |  |
| `0x6812A0C8` | Crosstown: door, house | Briarwood Ct, Crosstown | -768.95 1077.89 2.04 | `prop_am_door_res_01a_l` |  |
| `0xB1CE0DDC` | Private Residence: door, house | Briarwood Ct, Crosstown | -782.81 1129.76 2.06 | `prop_am_door_res_01a_l` |  |
| `0xFD4AE6F0` | Private Residence: door, house | Briarwood Ct, Crosstown | -788.60 1136.69 2.06 | `prop_am_door_res_07a_r` |  |
| `0x63D22386` | Buckskin Swamp: door | Buckskin Swamp | -3882.48 708.45 4.08 | `prop_am_door_comind_01a_l` |  |
| `0x98D9D93B` | House, Hamlet: door, house | Bush Ct, Hamlet | -2870.14 -3336.44 6.64 | `prop_am_door_res_01a_l` |  |
| `0xE3CD69F4` | House, Hamlet: door, house | Bush Ct, Hamlet | -2862.24 -3347.03 6.64 | `prop_am_door_res_01a_l` |  |
| `0x07A48B0E` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3422.06 -4498.21 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0x084F04C8` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3406.76 -4502.83 1.76 | `prop_am_animal_cagedoor_large` |  |
| `0x19EF2FA3` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3418.81 -4500.09 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0x23384235` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3415.66 -4491.85 1.59 | `prop_am_animal_cagedoor_large` |  |
| `0x23CBB735` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3425.31 -4496.33 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0x28F64616` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3412.41 -4493.73 1.59 | `prop_am_animal_cagedoor_large` |  |
| `0x31795290` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3428.55 -4494.45 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0x32C9E158` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3413.49 -4489.31 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0x987AACBC` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3418.91 -4489.98 1.59 | `prop_am_animal_cagedoor_large` |  |
| `0xA8E94D99` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3403.74 -4494.94 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0xCE259811` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3406.98 -4493.07 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0xD7962353` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3425.21 -4483.40 1.87 | `prop_am_animal_cagedoor_large` |  |
| `0xD98022E3` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3452.37 -4483.43 1.55 | `prop_am_animal_cagedoor_large` |  |
| `0xDF18ADD0` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3457.49 -4466.28 1.61 | `prop_am_animal_cagedoor_large` |  |
| `0xEBB2532A` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3409.16 -4495.61 1.59 | `prop_am_animal_cagedoor_large` |  |
| `0xEBD1C786` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3455.89 -4469.70 1.62 | `prop_am_animal_cagedoor_large` |  |
| `0xECEB4975` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3479.50 -4481.13 1.83 | `prop_am_animal_cagedoor_large` |  |
| `0xFD0CE9FC` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3421.80 -4484.27 1.87 | `prop_am_animal_cagedoor_large` |  |
| `0xFD17F5F5` | Cottonmouth Lake: cage door, animal, large | Bushwack Rd, Cottonmouth Lake | -3410.24 -4491.19 1.54 | `prop_am_animal_cagedoor_large` |  |
| `0x0CE58969` | Cottonmouth Lake: cage door, animal, small | Bushwack Rd, Cottonmouth Lake | -3447.17 -4484.38 1.56 | `prop_am_animal_cagedoor_small` |  |
| `0x198EA747` | Cottonmouth Lake: cage door, animal, small | Bushwack Rd, Cottonmouth Lake | -3460.90 -4468.22 1.46 | `prop_am_animal_cagedoor_small` |  |
| `0x3A99695C` | Cottonmouth Lake: cage door, animal, small | Bushwack Rd, Cottonmouth Lake | -3400.62 -4494.86 1.48 | `prop_am_animal_cagedoor_small` |  |
| `0x6BBD4BA3` | Cottonmouth Lake: cage door, animal, small | Bushwack Rd, Cottonmouth Lake | -3460.07 -4469.28 1.46 | `prop_am_animal_cagedoor_small` |  |
| `0xB2E7556E` | Cottonmouth Lake: cage door, animal, small | Bushwack Rd, Cottonmouth Lake | -3421.68 -4489.11 1.53 | `prop_am_animal_cagedoor_small` |  |
| `0xC129F1F3` | Cottonmouth Lake: cage door, animal, small | Bushwack Rd, Cottonmouth Lake | -3422.57 -4490.63 1.52 | `prop_am_animal_cagedoor_small` |  |
| `0x3EF383E1` | Cottonmouth Lake: chain-link gate | Bushwack Rd, Cottonmouth Lake | -3447.60 -4396.95 1.67 | `prop_am_gate_fencechainlink_06a` |  |
| `0xDC3D7D4E` | Cottonmouth Lake: chain-link gate | Bushwack Rd, Cottonmouth Lake | -3442.63 -4400.44 1.68 | `prop_am_gate_fencechainlink_06a` |  |
| `0x10845597` | Kingfishers Dock: door | Bushwack Rd, Cottonmouth Lake | -3473.48 -4553.46 1.40 | `prop_am_door_comind_gr_05a_r` |  |
| `0x68A3FBB7` | Kingfishers Dock: door | Bushwack Rd, Cottonmouth Lake | -3477.49 -4561.35 1.40 | `prop_am_door_comind_01a_r` |  |
| `0x3C85B800` | Kingfishers Shack: door, house | Bushwack Rd, Cottonmouth Lake | -3465.94 -4467.91 2.25 | `prop_am_door_res_16a_l` |  |
| `0x6057D553` | Kingfishers Shack: door, house | Bushwack Rd, Cottonmouth Lake | -3467.21 -4477.38 2.25 | `prop_am_door_res_16a_l` |  |
| `0x68283708` | Kingfishers Shack: door, house | Bushwack Rd, Cottonmouth Lake | -3496.39 -4453.16 1.41 | `prop_am_door_res_16a_l` |  |
| `0xD0DF1385` | Kingfishers Shack: door, house | Bushwack Rd, Cottonmouth Lake | -3466.09 -4469.86 2.26 | `prop_am_door_res_04a_l` |  |
| `0x3CB08584` | Kingfishers Shack: gate | Bushwack Rd, Cottonmouth Lake | -3506.01 -4456.42 1.38 | `prop_am_gate_bearlake_01a_l` |  |
| `0xD227B074` | Kingfishers Shack: gate | Bushwack Rd, Cottonmouth Lake | -3503.10 -4457.78 1.38 | `prop_am_gate_bearlake_01a_r` |  |
| `0x268B1F7A` | Kingfishers Trailer: door, house | Bushwack Rd, Cottonmouth Lake | -3496.52 -4518.72 2.39 | `prop_am_door_res_07a_r` |  |
| `0xC0CE3C14` | Kingfishers Trailer: door, house | Bushwack Rd, Cottonmouth Lake | -3493.98 -4513.23 2.39 | `prop_am_door_res_07a_l` |  |
| `0x04932607` | Pelican Valley: chain-link gate | Bushwack Rd, Pelican Valley | -3380.32 -4343.83 1.20 | `prop_am_gate_fencechainlink_06a` |  |
| `0x7CD381EA` | Pelican Valley: chain-link gate | Bushwack Rd, Pelican Valley | -3381.86 -4337.94 1.20 | `prop_am_gate_fencechainlink_06a` |  |
| `0xE2A77E09` | Port Gellhorn: chain-link gate | Butternut Rd, Port Gellhorn | -6322.93 3201.07 4.31 | `prop_am_gate_fencechainlink_02a_nc` |  |
| `0x43117B11` | Frogswater: gate, farm | CR 62, Frogswater | -4753.59 3413.19 38.64 | `prop_am_gate_farm_01c` |  |
| `0x7AC26A4A` | Frogswater: gate, farm | CR 62, Frogswater | -4753.58 3422.29 38.64 | `prop_am_gate_farm_01c` |  |
| `0xBA4257AA` | Starlet Motel: door | CR 62, Frogswater | -5344.68 3450.22 65.80 | `prop_am_door_lo_int101_01a_l` |  |
| `0xEA99B858` | Starlet Motel: door | CR 62, Frogswater | -5343.56 3448.21 65.80 | `prop_am_door_lo_int101_01a_r` |  |
| `0xB0959694` | Starlet Motel: door, Vicki | CR 62, Frogswater | -5349.92 3459.72 65.80 | `prop_am_door_lo_int101_vicki_01a_l` |  |
| `0x9530447F` | Starlet Motel: door, commercial | CR 62, Frogswater | -5326.20 3443.43 65.83 | `prop_am_door_com_03f_l` |  |
| `0xA3B9E192` | Starlet Motel: door, commercial | CR 62, Frogswater | -5332.00 3443.59 65.83 | `prop_am_door_com_03b_r` |  |
| `0x0A285BE8` | Flat, Vice Beach: door, house | Cabega St, Vice Beach | 1484.30 1165.28 6.13 | `prop_am_door_res_01a_r` |  |
| `0xB78AC2D7` | Flat, Vice Beach: door, house | Cabega St, Vice Beach | 1501.42 1170.74 3.13 | `prop_am_door_res_04a_l` |  |
| `0x1E0E292A` | Bayside: gate, wire fence | Caledonia Blvd, Bayside | -546.23 1345.42 2.07 | `prop_am_gate_fencewire_01a` |  |
| `0x8441758F` | Bayside: gate, wire fence | Caledonia Blvd, Bayside | -550.84 1352.08 2.11 | `prop_am_gate_fencewire_01a` |  |
| `0x667E5319` | La Perle: barrier, bridge | Caledonia Blvd, La Perle | -958.73 1802.62 8.18 | `prop_am_barrier_bridge_01c_r` |  |
| `0xAD4AA978` | La Perle: barrier, bridge | Caledonia Blvd, La Perle | -909.59 1765.12 8.04 | `prop_am_barrier_bridge_01c_r` |  |
| `0x648626D3` | Synthetics Lab: door, trailer, truck | Caledonia Blvd, La Perle | -689.50 1558.16 2.82 | `prop_am_door_trailer_truck_01a_l` | `sn_13_druglab_intact_int` |
| `0xC6FEEF30` | Synthetics Lab: door, trailer, truck | Caledonia Blvd, La Perle | -689.53 1549.91 2.82 | `prop_am_door_trailer_truck_01a_l` | `sn_13_druglab_intact_int` |
| `0x438AAA96` | J. F. Seaplane Base: door | Caravel Ct, Lake Leonida | -1517.65 4499.88 20.86 | `prop_am_door_nm01_01a_l` |  |
| `0xB8715F0A` | J. F. Seaplane Base: door | Caravel Ct, Lake Leonida | -1515.26 4477.25 20.85 | `prop_am_door_nm01_01a_l` |  |
| `0x3ABC4EE4` | Balsero: gate, wire fence | Cargo Rd, Balsero | -1915.35 1583.16 2.65 | `prop_am_gate_fencewire_01c` |  |
| `0xA4BAA2E7` | Balsero: gate, wire fence | Cargo Rd, Balsero | -1917.67 1575.01 2.49 | `prop_am_gate_fencewire_01c` |  |
| `0x41FE10F2` | Bluegrass: gate, security | Cargo Rd, Bluegrass | -2503.43 -1600.71 2.87 | `prop_am_gate_security_06a` |  |
| `0x7D2B874C` | Bluegrass: gate, security | Cargo Rd, Bluegrass | -2544.73 -1591.49 2.88 | `prop_am_gate_security_06a` |  |
| `0xC3A29439` | Bluegrass: gate, security | Cargo Rd, Bluegrass | -2520.80 -1584.16 2.88 | `prop_am_gate_security_06a` |  |
| `0x5916F4DD` | La Perle: gate, wire fence | Cargo Rd, La Perle | -1717.71 1713.26 2.92 | `prop_am_gate_fencewire_01c` |  |
| `0xF4FF2CAB` | La Perle: gate, wire fence | Cargo Rd, La Perle | -1725.48 1710.07 2.99 | `prop_am_gate_fencewire_01c` |  |
| `0x6436A7F8` | Southside: chain-link gate | Cargo Rd, Southside | -1910.15 -1570.47 4.59 | `prop_am_gate_fencechainlink_06a` |  |
| `0x7C6632E1` | Southside: chain-link gate | Cargo Rd, Southside | -1913.39 -1575.61 4.58 | `prop_am_gate_fencechainlink_06a` |  |
| `0xB07E4E43` | Capri Classic: garage door | Cassia St, Capri | -6623.29 -129.77 6.97 | `prop_am_door_garage_05b_l` |  |
| `0x9038A74D` | House, Tortoise Lake: door, house | Cassia St, Tortoise Lake | -6528.87 11.47 7.22 | `prop_am_door_res_01a_r` |  |
| `0x927C69FF` | House, Tortoise Lake: door, house | Cassia St, Tortoise Lake | -6540.22 6.36 7.22 | `prop_am_door_res_01a_r` |  |
| `0xA27ECBD9` | House, Tortoise Lake: door, house | Cassia St, Tortoise Lake | -6527.68 7.78 7.22 | `prop_am_door_res_03b_r` |  |
| `0xB4576F8A` | House, Tortoise Lake: door, house | Cassia St, Tortoise Lake | -6527.06 2.91 7.22 | `prop_am_door_res_03b_r` |  |
| `0xB0C8B1A5` | Catalan Bay: chain-link gate | Catalan Bay | 1243.21 -538.71 4.31 | `prop_am_gate_fencechainlink_01d` |  |
| `0xB478B90D` | Catalan Bay: chain-link gate | Catalan Bay | 1252.29 -546.11 4.35 | `prop_am_gate_fencechainlink_01d` |  |
| `0xEEDC0B50` | Catalan Bay: chain-link gate | Catalan Bay | 1148.13 -360.86 4.02 | `prop_am_gate_fencechainlink_01d` |  |
| `0x62443A5C` | Catalan Bay: gate, fence, wire | Catalan Bay | 453.12 -1230.93 3.57 | `prop_am_gate_fence_wire_03a_r` |  |
| `0xB2DF1851` | Warehouse, Catalan Bay: door | Catalan Bay | 1287.49 -582.76 4.27 | `prop_am_door_nm01_01a_l` |  |
| `0x22BA97E4` | Waste Water Plant: door | Catalan Bay | 463.55 -1232.57 3.54 | `prop_am_door_comind_07a_r` |  |
| `0x676D2144` | Waste Water Plant: door | Catalan Bay | 465.54 -1232.39 3.54 | `prop_am_door_comind_07a_l` |  |
| `0xB563B491` | Bayside: compound gate | Catalan Blvd, Bayside | -425.26 1446.46 1.98 | `prop_am_gate_compound_02b_r` |  |
| `0xE25D8E90` | Bayside: compound gate | Catalan Blvd, Bayside | -422.70 1455.21 1.98 | `prop_am_gate_compound_02b_l` |  |
| `0xB547082D` | Lombank: door, commercial | Catalan Blvd, Bayside | -349.31 1611.91 1.94 | `prop_am_door_com_03b_l` |  |
| `0x5BCB74CF` | VC Heights Apts: door, commercial | Catalan Blvd, Bayside | -466.99 1233.10 2.90 | `prop_am_door_com_03b_r` |  |
| `0xCB5B53F1` | VC Heights Apts: door, commercial | Catalan Blvd, Bayside | -467.17 1231.10 2.90 | `prop_am_door_com_03b_l` |  |
| `0x1E0A90EE` | VC Heights Apts: door, house | Catalan Blvd, Bayside | -479.54 1234.56 2.89 | `prop_am_door_res_07a_l` |  |
| `0x452193E5` | VC Heights Apts: door, house | Catalan Blvd, Bayside | -466.77 1237.21 2.89 | `prop_am_door_res_07a_l` |  |
| `0xE0DB08CF` | VC Heights Apts: door, house | Catalan Blvd, Bayside | -482.22 1224.00 2.89 | `prop_am_door_res_07a_l` |  |
| `0xF8350D38` | VC Heights Apts: door, house | Catalan Blvd, Bayside | -475.95 1233.84 26.98 | `prop_am_door_res_07a_l` |  |
| `0x077611CE` | Megamundo: door | Catalan Blvd, Downtown | -480.80 -283.94 3.01 | `prop_am_door_slidingc_01a_l` |  |
| `0x242BB8AC` | Megamundo: door | Catalan Blvd, Downtown | -480.80 -283.94 3.01 | `prop_am_door_slidingc_01a_l` |  |
| `0x90D8A4D1` | Megamundo: door | Catalan Blvd, Downtown | -480.80 -283.94 3.02 | `prop_am_door_slidingc_01a_r` |  |
| `0x9DFC5F94` | Megamundo: door | Catalan Blvd, Downtown | -480.80 -283.94 3.02 | `prop_am_door_slidingc_01a_r` |  |
| `0x4F352EC0` | Megamundo: door, commercial | Catalan Blvd, Downtown | -477.98 -283.43 3.00 | `prop_am_door_com_06c_l` |  |
| `0x0505F3CB` | Offices, Downtown: door | Catalan Blvd, Downtown | -474.08 -286.53 110.20 | `prop_am_door_comind_10b_r` |  |
| `0xCA40D266` | Galina Opera House: door, commercial | Catalan Blvd, Panos Plaza | -492.44 702.23 8.73 | `prop_am_door_com_01a_r` |  |
| `0xFA0631EC` | Galina Opera House: door, commercial | Catalan Blvd, Panos Plaza | -491.43 700.50 8.73 | `prop_am_door_com_01a_l` |  |
| `0x59C6EE30` | Café or deli, Stockyard: door, commercial | Catalan Blvd, Stockyard | -247.67 1801.64 2.31 | `prop_am_door_com_01a_r` |  |
| `0xB8F336DD` | Chido!: door, commercial | Catalan Blvd, Stockyard | -255.23 1788.57 2.31 | `prop_am_door_com_01a_r` |  |
| `0xA32213A1` | Stockyard: door | Catalan Blvd, Stockyard | -317.11 1670.33 1.88 | `prop_am_door_comind_gr_04a_r` |  |
| `0x170AF30B` | Stockyard: door, commercial | Catalan Blvd, Stockyard | -256.24 1786.84 2.31 | `prop_am_door_com_01a_l` |  |
| `0x332F060C` | Tequesta Retreat: door | Catalan Blvd, Tequesta Retreat | -521.22 -724.18 1.79 | `prop_am_door_comind_07a_l` |  |
| `0x0A0C8CC9` | Catalan Key: gate, fence, wire | Catalan Key | 68.25 -1799.32 2.85 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x17488928` | Catalan Key: gate, fence, wire | Catalan Key | 40.26 -1786.20 3.30 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x36DF96EA` | Catalan Key: gate, fence, wire | Catalan Key | 25.40 -1822.73 2.75 | `prop_am_gate_fence_wire_03a_l` |  |
| `0xB0950A57` | Catalan Key: gate, fence, wire | Catalan Key | 28.69 -1821.37 2.74 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x15A30E73` | Catalan Key: turnstile | Catalan Key | -37.01 -1691.23 3.36 | `prop_am_turnstile_01a` |  |
| `0x3294C29D` | Catalan Key: turnstile | Catalan Key | -40.30 -1683.41 3.36 | `prop_am_turnstile_01a` |  |
| `0x388B543F` | Catalan Key: turnstile | Catalan Key | -36.10 -1690.69 3.36 | `prop_am_turnstile_01a` |  |
| `0x439764AE` | Catalan Key: turnstile | Catalan Key | -41.21 -1683.95 3.36 | `prop_am_turnstile_01a` |  |
| `0x94E59FA4` | Catalan Key: turnstile | Catalan Key | -40.38 -1687.24 3.36 | `prop_am_turnstile_01a` |  |
| `0xA626C226` | Catalan Key: turnstile | Catalan Key | -39.53 -1688.68 3.36 | `prop_am_turnstile_01a` |  |
| `0x4CB08231` | Elm Row Treatment: door, house | Catalan Key | -365.23 -2630.11 6.40 | `prop_am_door_res_12a_l` |  |
| `0x806DD2DA` | Elm Row Treatment: door, house | Catalan Key | -377.18 -2652.10 2.40 | `prop_am_door_res_12a_l` |  |
| `0xB18577F4` | Elm Row Treatment: door, house | Catalan Key | -382.60 -2644.92 2.40 | `prop_am_door_res_12b_r` |  |
| `0xC2FB1AE3` | Elm Row Treatment: door, house | Catalan Key | -379.70 -2642.63 2.40 | `prop_am_door_res_12b_l` |  |
| `0x526708C0` | Kingfishers Stilt House: door, house | Catalan Key | 80.19 -3044.91 4.90 | `prop_am_door_res_07a_r` |  |
| `0xCDDE4BAE` | Dale's Shopwell: door | Cavalry St, Port Gellhorn | -6338.56 3307.41 4.45 | `prop_am_door_comind_01a_r` |  |
| `0xCF93A3E0` | Pearl Hair Salon: door | Cavalry St, Port Gellhorn | -6337.81 3277.45 4.45 | `prop_am_door_comind_01a_r` |  |
| `0x7E438449` | Pearl Hair Salon: door, commercial | Cavalry St, Port Gellhorn | -6324.34 3285.15 4.45 | `prop_am_door_com_03e_r` |  |
| `0x2D415A47` | Port Gellhorn: door, commercial | Cavalry St, Port Gellhorn | -6326.18 3306.48 4.46 | `prop_am_door_com_03c_r` |  |
| `0xFCF3E6CB` | Watkins Auto Parts: door | Cavalry St, Port Gellhorn | -6445.03 3281.74 3.58 | `prop_am_door_nm01_01a_l` |  |
| `0xE77654E3` | House, Ambrosia: door, house | Cedar St, Ambrosia | -3257.86 4079.15 28.98 | `prop_am_door_res_02a_l` |  |
| `0x501B2E1E` | Belville: gate | Chastity Ave, Belville | -1273.59 3334.54 26.19 | `prop_am_gate_nb_lel02_01a_r` |  |
| `0xC7161C12` | Belville: gate | Chastity Ave, Belville | -1274.63 3328.59 26.19 | `prop_am_gate_nb_lel02_01a_r` |  |
| `0xFC5E8C43` | Belville: gate, fence, wire | Chastity Ave, Belville | -1250.71 3713.68 34.54 | `prop_am_gate_fence_wire_03a_l` |  |
| `0xA4BCC9EC` | Druthers State Bank: door, reinforced | Chastity Ave, Belville | -1379.31 2789.79 9.82 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x9C628009` | Farmfix: door | Chastity Ave, Belville | -1194.68 3736.00 34.45 | `prop_am_door_comind_04a_l` |  |
| `0x3BB1B4B1` | Garage, Millport: garage door, frame, 3.5 × 3 m | Chestnut Dr, Millport | -1043.66 6362.31 30.84 | `prop_am_door_gar_03a_3m5x3mx4m5_frame` | `0xf1d2f116a1033b21` |
| `0x60008C6A` | Millport: door, house | Chestnut Dr, Millport | -1047.42 6384.12 30.90 | `prop_am_door_res_02a_l` |  |
| `0x8F2A35E7` | Powell's Construction: door | Chickweed St, Port Gellhorn | -6229.73 3450.28 7.71 | `prop_am_door_comind_06a_r` |  |
| `0x36B6DD19` | Bluegrass: door, house | Cicada Ave, Bluegrass | -2393.41 -2550.65 2.88 | `prop_am_door_res_01a_l` |  |
| `0x58F77E85` | Caminos Associates: door, commercial | Cicada Ave, Hamlet | -2592.21 -3177.67 8.19 | `prop_am_door_com_05a_l` |  |
| `0xA709D8DD` | Garage, Hamlet: door, house | Cicada Ave, Hamlet | -2822.25 -3331.51 3.46 | `prop_am_door_res_16a_l` |  |
| `0x32F4BB00` | Hamlet: door | Cicada Ave, Hamlet | -2613.74 -3348.18 8.44 | `prop_am_door_comind_10b_l` |  |
| `0x4E5276A5` | Lisandra's Clothing: door | Cicada Ave, Hamlet | -2618.69 -3351.82 8.18 | `prop_am_door_comind_06a_l` |  |
| `0x7A958B49` | Mobile home, Hamlet: door | Cicada Ave, Hamlet | -2831.22 -3345.21 4.85 | `prop_am_door_comind_07a_r` |  |
| `0x454F9C38` | Southside: barrier, bridge | Cicada Ave, Southside | -2117.29 -2303.79 5.18 | `prop_am_barrier_bridge_01c_l` |  |
| `0xCA6CCB1D` | Southside: door, commercial | Cicada Ave, Southside | -1718.57 -2276.73 3.97 | `prop_am_door_com_06a_l` |  |
| `0xFEDCB408` | Southside: door, commercial | Cicada Ave, Southside | -1717.04 -2275.45 3.97 | `prop_am_door_com_06a_r` |  |
| `0x68C41BC7` | Southside: gate, wire fence | Cicada Ave, Southside | -2237.80 -2363.77 3.07 | `prop_am_gate_fencewire_01a` |  |
| `0x6089C648` | RON Gas Station: door | Coral Ave, Stockyard | -71.85 1918.36 2.31 | `prop_am_door_comind_01a_l` |  |
| `0x9E22959D` | RON Gas Station: door | Coral Ave, Stockyard | -59.78 1928.45 2.91 | `prop_am_door_comind_01a_l` |  |
| `0xACB8E5FA` | Xero Gas Station: door, gas station | Coral Ave, Stockyard | -624.87 1916.41 2.15 | `prop_am_door_gasstation_01a_l` |  |
| `0xC2841194` | Xero Gas Station: door, gas station | Coral Ave, Stockyard | -623.33 1915.12 2.15 | `prop_am_door_gasstation_01a_r` |  |
| `0x6E93C25A` | Leonida Carrier Ltd: door | Criollo Way, Balsero | -2336.41 688.21 3.33 | `prop_am_door_comind_02a_r` |  |
| `0x48B3A547` | Decor District: door | Crockett Ter, Decor District | -332.69 2312.79 2.15 | `prop_am_door_pg_medcenter_01a_r` |  |
| `0x8E24B00C` | Decor District: door | Crockett Ter, Decor District | -330.70 2312.98 2.15 | `prop_am_door_pg_medcenter_01a_l` |  |
| `0x06E6ADC9` | Decor District: gate, flea market | Crockett Ter, Decor District | -349.58 2168.57 2.14 | `prop_am_gate_fleamarket_01a_l` |  |
| `0x41DC3D98` | Decor District: gate, flea market | Crockett Ter, Decor District | -347.90 2149.64 2.09 | `prop_am_gate_fleamarket_01a_l` |  |
| `0x6B64F6C4` | Decor District: gate, flea market | Crockett Ter, Decor District | -349.02 2161.55 2.14 | `prop_am_gate_fleamarket_01a_r` |  |
| `0x9EFACE76` | Decor District: gate, flea market | Crockett Ter, Decor District | -351.26 2189.11 2.13 | `prop_am_gate_fleamarket_01a_r` |  |
| `0xED306AE8` | Decor District: gate, flea market | Crockett Ter, Decor District | -351.80 2196.13 2.13 | `prop_am_gate_fleamarket_01a_l` |  |
| `0x1D7C4ED5` | Sipster: door, 1.1 m | Crockett Ter, Decor District | -334.02 2302.09 2.15 | `mint_door_28a_1m1_ut_b` |  |
| `0x014B48F3` | ShoreFront: door | D St, Vice Beach | 1787.91 1146.69 3.09 | `prop_am_door_comind_02a_l` |  |
| `0x52743AD3` | ShoreFront: door, 1.1 m | D St, Vice Beach | 1787.91 1149.99 3.09 | `mint_door_36a_1m1_ba_l` |  |
| `0x91502606` | ShoreFront: door, reinforced | D St, Vice Beach | 1785.16 1155.34 3.09 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x246D1FF6` | Dalton Island: compound gate | Dalton Island | 1994.09 -1199.41 7.59 | `prop_am_gate_compound_02b_l` |  |
| `0x9605BA62` | Dalton Island: compound gate | Dalton Island | 1874.83 -1114.83 4.01 | `prop_am_gate_compound_02b_l` |  |
| `0xF9439226` | Blessed Market: door | Del Rio Blvd, La Perle | -1093.22 1212.25 4.42 | `prop_am_door_comind_06a_r` |  |
| `prop_am_door_com_03f_l` | Drip Drops: door, commercial | Del Rio Blvd, La Perle | -1013.25 1492.54 3.50 | `prop_am_door_com_03f_l` |  |
| `0x991B1909` | La Perle: chain-link gate | Del Rio Blvd, La Perle | -994.56 1244.64 3.86 | `prop_am_gate_fencechainlink_02a` |  |
| `0xD3700DB2` | La Perle: chain-link gate | Del Rio Blvd, La Perle | -1034.01 1245.61 3.95 | `prop_am_gate_fencechainlink_02a` |  |
| `0x477B9803` | La Perle: door, construction site | Del Rio Blvd, La Perle | -1082.96 1486.49 4.27 | `prop_am_door_construction_01a_l` |  |
| `0x47EE156E` | La Perle: gate, fence, wire | Del Rio Blvd, La Perle | -1060.01 1486.95 3.61 | `prop_am_gate_fence_wire_03a_l` |  |
| `0x956DB070` | La Perle: gate, fence, wire | Del Rio Blvd, La Perle | -1060.14 1483.82 3.61 | `prop_am_gate_fence_wire_03a_l` |  |
| `0xCADC4568` | La Perle: gate, wire fence | Del Rio Blvd, La Perle | -1059.93 1491.33 3.71 | `prop_am_gate_fencewire_01a` |  |
| `0xE90581BA` | La Perle: gate, wire fence | Del Rio Blvd, La Perle | -1059.76 1499.43 3.63 | `prop_am_gate_fencewire_01a` |  |
| `0x54E5405A` | Lockup: door | Del Rio Blvd, La Perle | -984.25 1353.18 3.64 | `prop_am_door_comind_06a_l` |  |
| `0xB3BFBFE7` | Palmis Liquor: door | Del Rio Blvd, La Perle | -1075.19 1256.81 4.18 | `prop_am_door_comind_06a_l` |  |
| `0xE6BFA642` | Ship Shapes: door | Del Rio Blvd, La Perle | -1036.14 1602.46 3.59 | `prop_am_door_comind_06a_r` |  |
| `0xEB81F6A3` | Blessed Market: door | Del Rio Blvd, Rockridge | -1100.83 1211.29 4.42 | `prop_am_door_comind_06a_l` |  |
| `0x648B607A` | Blessed Market: door, gas station | Del Rio Blvd, Rockridge | -1093.46 1206.67 4.42 | `prop_am_door_gasstation_02a_r` |  |
| `0xC8AA7B05` | La Perle Coin Laundry: door, house | Del Rio Blvd, Rockridge | -1183.84 1179.69 3.91 | `prop_am_door_res_07a_r` |  |
| `0x52F144F2` | Rockridge: door, commercial | Del Rio Blvd, Rockridge | -1205.97 1165.82 4.68 | `prop_am_door_com_03b_r` |  |
| `0xCEA2D283` | Rockridge: door, commercial | Del Rio Blvd, Rockridge | -1207.39 1164.41 4.68 | `prop_am_door_com_03b_l` |  |
| `0x76A484AC` | Rockridge: door, gas station | Del Rio Blvd, Rockridge | -1094.52 1204.98 4.42 | `prop_am_door_gasstation_02a_l` |  |
| `0x2BE38CA9` | Rockridge: gate, security | Del Rio Blvd, Rockridge | -1289.65 1190.90 3.00 | `prop_am_gate_security_06a` |  |
| `0x11100923` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 538.34 2286.21 3.37 | `prop_am_gate_res_06a_l` |  |
| `0x32155E0C` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 563.55 2287.06 3.26 | `prop_am_gate_res_04b_l` |  |
| `0x5ED52E37` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 512.92 2213.50 2.94 | `prop_am_gate_res_06a_r` |  |
| `0x73AC4E5A` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 536.68 2286.15 3.37 | `prop_am_gate_res_06a_r` |  |
| `0x7B5BD70E` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 515.11 2252.71 2.84 | `prop_am_gate_res_04a_l` |  |
| `0x8949ED60` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 511.37 2285.27 3.26 | `prop_am_gate_res_04b_r` |  |
| `0x8FF519D2` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 559.52 2286.87 3.26 | `prop_am_gate_res_04b_r` |  |
| `0xC0806152` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 511.60 2252.53 2.84 | `prop_am_gate_res_04a_r` |  |
| `0xEEB14DED` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 514.58 2213.59 2.94 | `prop_am_gate_res_06a_l` |  |
| `0xF5E6468F` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 515.40 2285.46 3.26 | `prop_am_gate_res_04b_l` |  |
| `0x36BD87D8` | Leaf Links: gate, wire fence | Delamore Dr, Leaf Links | 261.05 2353.74 5.37 | `prop_am_gate_fencewire_01a` |  |
| `0x924BDA80` | Leaf Links: gate, wire fence | Delamore Dr, Leaf Links | 267.69 2349.18 5.37 | `prop_am_gate_fencewire_01a` |  |
| `0x3B931A1D` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 544.31 2219.44 3.52 | `prop_am_door_res_12c_r` |  |
| `0x401FBEE8` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 543.21 2206.33 3.52 | `prop_am_door_res_12c_l` |  |
| `0x452E52E6` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 537.21 2206.11 3.52 | `prop_am_door_res_12c_r` |  |
| `0x808FC9B4` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 535.56 2206.06 3.52 | `prop_am_door_res_12c_l` |  |
| `0x8A2352F2` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 544.86 2206.38 3.52 | `prop_am_door_res_12c_r` |  |
| `0x93B6ABAB` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 536.87 2219.15 3.52 | `prop_am_door_res_12c_r` |  |
| `0xA65DD085` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 535.22 2219.10 3.52 | `prop_am_door_res_12c_l` |  |
| `0xE6B6F05E` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 542.66 2219.39 3.52 | `prop_am_door_res_12c_l` |  |
| `0xF5C556E1` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 541.04 2206.25 3.52 | `prop_am_door_res_12c_r` |  |
| `0xFB59620D` | Mansion, Leaf Links: door, house | Delamore Dr, Leaf Links | 539.40 2206.20 3.52 | `prop_am_door_res_12c_l` |  |
| `0x8CF80F67` | Belville: chain-link gate | Discovery St, Belville | -1016.03 2884.96 9.91 | `prop_am_gate_fencechainlink_01d` |  |
| `0xD6572224` | Belville: chain-link gate | Discovery St, Belville | -1027.56 2883.01 9.87 | `prop_am_gate_fencechainlink_01d` |  |
| `0xBDB44DB2` | Druthers State Bank: door, house | Discovery St, Belville | -1399.13 2803.26 13.94 | `prop_am_door_res_03b_r` |  |
| `0x2C6E03AE` | Paper Boys: door | Discovery St, Belville | -1034.50 2929.48 11.07 | `prop_am_door_comind_07a_r` |  |
| `0x560656DE` | Paper Boys: door | Discovery St, Belville | -1036.48 2929.20 11.07 | `prop_am_door_comind_07a_l` |  |
| `0x62ECCADC` | Paper Boys: door | Discovery St, Belville | -1005.66 2922.17 11.07 | `prop_am_door_comind_06a_l` |  |
| `0xC569C4B5` | Paper Boys: door | Discovery St, Belville | -979.22 2921.65 10.47 | `prop_am_door_comind_06a_l` |  |
| `0x53EE2137` | 247 Gas Station: door | Discovery St, Emerald Springs | -3382.56 2823.16 11.66 | `prop_am_door_comind_04a_r` |  |
| `0xC13D62FC` | 247 Gas Station: door, commercial | Discovery St, Emerald Springs | -3371.12 2815.97 11.66 | `prop_am_door_com_10a_r` |  |
| `0x48BD63D8` | A. C. Warehouse: door | Dogwood St, Ambrosia | -2896.25 3717.66 17.10 | `prop_am_door_comind_07a_l` |  |
| `0xB33CB8D9` | A. C. Warehouse: door | Dogwood St, Ambrosia | -2895.17 3719.34 17.10 | `prop_am_door_comind_07a_r` |  |
| `0x0EB7160D` | House, Gambit Bay: door, house | Dolphin Dr, Gambit Bay | -1932.92 -5443.96 2.31 | `prop_am_door_res_01a_l` |  |
| `0xAD291629` | House, Gambit Bay: door, house | Dolphin Dr, Gambit Bay | -1944.26 -5442.02 2.31 | `prop_am_door_res_02a_l` |  |
| `0xD195B588` | Island Dreams: door, house | Dolphin Dr, Key Lento | -2002.32 -5711.72 1.22 | `prop_am_door_res_12a_l` |  |
| `0xE28F60E2` | Island Dreams: door, house | Dolphin Dr, Key Lento | -2012.11 -5711.70 1.22 | `prop_am_door_res_12a_r` |  |
| `0x4B9E226D` | Garage, Shoeless Keys: door | Dolphin Dr, Shoeless Keys | -1861.03 -5333.59 2.50 | `prop_am_door_comind_02a_l` |  |
| `0xA1B1D03D` | House, Shoeless Keys: door, house | Dolphin Dr, Shoeless Keys | -1870.40 -5335.27 6.77 | `prop_am_door_res_06a_l` | `ex_keylento_party_after` |
| `0xBE53BD1E` | House, Shoeless Keys: door, house | Dolphin Dr, Shoeless Keys | -1871.08 -5346.06 6.77 | `prop_am_door_res_12a_l` | `ex_keylento_party_after` |
| `0x8C293AA0` | Shoeless Keys: door, commercial | Dolphin Dr, Shoeless Keys | -1994.62 -5186.38 3.77 | `prop_am_door_com_01a_l` |  |
| `0x9165C519` | Shoeless Keys: door, commercial | Dolphin Dr, Shoeless Keys | -1996.35 -5185.38 3.77 | `prop_am_door_com_01a_r` |  |
| `0x2A6E1EEF` | Shoeless Keys: gate, house | Dolphin Dr, Shoeless Keys | -1868.14 -5380.67 2.43 | `prop_am_gate_res_21a_r` |  |
| `0xBDF4C5FE` | Shoeless Keys: gate, house | Dolphin Dr, Shoeless Keys | -1868.07 -5376.16 2.43 | `prop_am_gate_res_21a_l` |  |
| `0x27B8CAF6` | Draper Island: barrier, mechanical | Draper Island | -7641.69 4756.79 5.08 | `prop_am_barrier_mechanical_02b` |  |
| `0x1B27C657` | Leonida Customs: door | Draper Island | -7664.13 4690.67 5.05 | `prop_am_door_comind_01a_r` |  |
| `0x51048542` | Capri: door, Andrews | East Buckley Dr, Capri | -6847.04 185.92 12.53 | `prop_am_door_andrews_antiques_01a_r` |  |
| `0x1437FF3A` | Capri: door, house | East Buckley Dr, Capri | -6796.34 138.93 14.32 | `prop_am_door_res_01a_r` |  |
| `0x27B1262C` | Capri: door, house | East Buckley Dr, Capri | -6792.49 147.75 11.08 | `prop_am_door_res_01a_r` |  |
| `0xDD4C9168` | Capri: door, house | East Buckley Dr, Capri | -6796.34 138.93 11.08 | `prop_am_door_res_01a_r` |  |
| `0xEF643597` | Capri: door, house | East Buckley Dr, Capri | -6794.42 143.34 11.08 | `prop_am_door_res_01a_r` |  |
| `0xEF8D35E5` | Capri: door, house | East Buckley Dr, Capri | -6792.49 147.75 14.32 | `prop_am_door_res_01a_r` |  |
| `0xD34DB459` | Sweetbay Inn: door, house | East Buckley Dr, Capri | -6794.42 143.34 14.32 | `prop_am_door_res_01a_r` |  |
| `0x0F332D70` | Temner Technologies: door, haunted house | East Buckley Dr, Tortoise Lake | -6618.58 494.47 10.77 | `prop_am_door_comind_haunted_r` |  |
| `0x4BB3A648` | Temner Technologies: door, haunted house | East Buckley Dr, Tortoise Lake | -6620.23 494.62 10.77 | `prop_am_door_comind_haunted_l` |  |
| `0xD3958DC4` | Krystal Inc Electronics: door, metal bars | El Joven Blvd, Southside | -1695.18 -1828.15 5.03 | `prop_am_door_metalbars_01a_r` |  |
| `0x0893F813` | Payday Loans Store: door, commercial | El Joven Blvd, Southside | -1653.94 -2047.94 4.03 | `prop_am_door_com_03b_l` |  |
| `0x550510F4` | Payday Loans Store: door, commercial | El Joven Blvd, Southside | -1653.98 -2045.94 4.03 | `prop_am_door_com_03b_r` |  |
| `0x80AF3DA5` | RON Gas Station: door | El Joven Blvd, Southside | -1710.41 -1783.89 5.76 | `prop_am_door_comind_02a_r` |  |
| `0xDB5F6C90` | RON Gas Station: door, gas station | El Joven Blvd, Southside | -1709.91 -1771.55 5.75 | `prop_am_door_gasstation_01a_r` |  |
| `0xEBBC8D56` | RON Gas Station: door, gas station | El Joven Blvd, Southside | -1709.38 -1773.48 5.75 | `prop_am_door_gasstation_01a_l` |  |
| `0xB92B10CE` | Emerald Springs: door, houseboat | Emerald Springs | -4284.07 2686.39 9.43 | `prop_am_door_houseboat_01a_r` | `lo_slv_01_dodo_pavilion` |
| `0xDDE6DA1D` | Emerald Springs: door, houseboat | Emerald Springs | -4284.69 2679.38 9.43 | `prop_am_door_houseboat_01a_r` | `lo_slv_01_dodo_pavilion` |
| `0x67AD8F89` | Apollo Aggregates: door | Emory Ave, Peacock Estates | -1819.42 -2881.34 3.95 | `prop_am_door_comind_08a_l` |  |
| `0xA4E30F82` | Apollo Aggregates: door | Emory Ave, Peacock Estates | -1822.84 -2889.18 3.95 | `prop_am_door_comind_02a_l` |  |
| `0xC5B0D770` | Apollo Aggregates: door | Emory Ave, Peacock Estates | -1819.73 -2879.37 3.95 | `prop_am_door_comind_08a_r` |  |
| `0xA911279A` | Mount Hailes Club: barrier, train | Fairview Dr, Mount Hailes Club | -1289.63 5093.90 27.90 | `prop_am_barrier_train_01c` |  |
| `0xD5B9D8B3` | Mount Hailes Club: barrier, train | Fairview Dr, Mount Hailes Club | -1260.78 5090.55 28.28 | `prop_am_barrier_train_01c` |  |
| `0xE7779387` | Waning Sands: gate | Fairview Dr, Waning Sands | -796.58 4522.79 20.54 | `prop_am_gate_swing_02a` |  |
| `0x08007697` | Xero Gas Station: door | Faith Rd, Belville | -1408.61 2523.67 13.74 | `prop_am_door_comind_06a_r` |  |
| `0x9C24B0A4` | Xero Gas Station: door | Faith Rd, Belville | -1423.04 2529.50 13.74 | `prop_am_door_comind_06a_r` |  |
| `0x01D959E1` | Bluegrass: gate, farm | Farmers Walk, Bluegrass | -2421.26 -2648.25 5.77 | `prop_am_gate_farm_01c` |  |
| `0xA101E0C5` | Bluegrass: gate, farm | Farmers Walk, Bluegrass | -2658.25 -2452.35 2.34 | `prop_am_gate_farm_01c` |  |
| `0xD166C13E` | Bluegrass: gate, farm | Farmers Walk, Bluegrass | -2548.37 -2566.50 2.30 | `prop_am_gate_farm_01c` |  |
| `0x194F721C` | Calique: door, commercial, narrow | Fig St, Ocean Beach | 1921.84 820.67 14.49 | `prop_am_door_com_07a_nrrw_r` |  |
| `0xCB4255FF` | Calique: door, commercial, narrow | Fig St, Ocean Beach | 1921.25 819.12 14.49 | `prop_am_door_com_07a_nrrw_l` |  |
| `0x0778E79D` | Raul's Houseboat: door | Flamingo Pkwy, Vinewood Beach | 595.11 3684.51 1.30 | `prop_am_door_dn_14_01b_l` | `nb_01_raulshouseboat_int` |
| `0xA9D2C051` | Raul's Houseboat: door | Flamingo Pkwy, Vinewood Beach | 581.90 3705.13 1.30 | `prop_am_door_dn_14_01b_r` | `nb_01_raulshouseboat_int` |
| `0x38A9232C` | Vinewood Beach: door, villa | Flamingo Pkwy, Vinewood Beach | 655.78 3790.55 5.27 | `prop_am_door_ws_villa_01_r` |  |
| `0x42BD84A7` | Vinewood Beach: door, villa | Flamingo Pkwy, Vinewood Beach | 654.90 3791.94 5.27 | `prop_am_door_ws_villa_01_l` |  |
| `0x371D1538` | Vinewood Beach: gate, house | Flamingo Pkwy, Vinewood Beach | 598.45 3758.53 3.04 | `prop_am_gate_res_21b_l` |  |
| `0x63FFA5ED` | Vinewood Beach: gate, house | Flamingo Pkwy, Vinewood Beach | 600.45 3755.05 3.04 | `prop_am_gate_res_21b_r` |  |
| `0x9D5D422F` | Garage, Waning Sands: door, house | Flamingo Pkwy, Waning Sands | 178.41 4868.92 3.72 | `prop_am_door_res_02a_r` |  |
| `0x7B801B96` | Redshaw's Store: door, commercial | Forest Mill Rd, Dawson Dam | -3168.30 6971.67 138.77 | `prop_am_door_com_25a_l` |  |
| `0xBA1F5532` | Jacob's Tavern: door, house | Forest Mill Rd, Millport | -1098.33 6479.56 29.61 | `prop_am_door_res_07a_r` |  |
| `0x4E9BEE4B` | Flat, Hamlet: door, house | Formosa Ave, Hamlet | -2661.47 -3179.77 8.80 | `prop_am_door_res_07a_r` |  |
| `0x64C0CAC5` | Flat, Hamlet: door, house | Formosa Ave, Hamlet | -2687.33 -3177.26 8.66 | `prop_am_door_res_07a_r` |  |
| `0xF581125B` | Flat, Hamlet: door, house | Formosa Ave, Hamlet | -2693.60 -3176.71 8.66 | `prop_am_door_res_07a_r` |  |
| `0x83092D13` | House, Hamlet: door, house | Formosa Ave, Hamlet | -2664.58 -3234.94 6.05 | `prop_am_door_res_03b_r` |  |
| `0xB4CE11B0` | House, Hamlet: door, house | Formosa Ave, Hamlet | -2667.53 -3226.89 6.05 | `prop_am_door_res_01a_l` |  |
| `0x1C7386BE` | Capri: door, swimming pool | Fortuna St, Capri | -6737.85 23.74 9.69 | `prop_am_door_swimmingpool_01a_l` |  |
| `0xE1EC91C5` | Capri: door, swimming pool | Fortuna St, Capri | -6731.65 33.22 9.69 | `prop_am_door_swimmingpool_01a_r` |  |
| `0xD828F557` | House, Capri: door, house | Fortuna St, Capri | -6749.69 29.88 9.84 | `prop_am_door_res_01a_r` |  |
| `0xEFCCAD85` | House, Capri: door, house | Fortuna St, Capri | -6737.86 31.52 9.84 | `prop_am_door_res_06a_l` |  |
| `0xF289C094` | Bunker, Frampton Islands: door | Frampton Islands | -1781.54 8534.57 5.96 | `prop_am_door_metalbunker_01b_r` |  |
| `0x1633AB4E` | Frogswater: door, barn | Frogswater | -5065.75 3666.91 35.88 | `prop_am_door_barn_01a_l` | `lo_int1_02_barn_doors_intact` |
| `0x2C265737` | Frogswater: door, barn | Frogswater | -5070.00 3663.35 35.87 | `prop_am_door_barn_01a_r` | `lo_int1_02_barn_doors_intact` |
| `0x6499DDBD` | Frogswater: door, barn | Frogswater | -5055.15 3645.69 35.89 | `prop_am_door_barn_01a_l` | `lo_int1_02_barn_doors_intact` |
| `0xF8E08650` | Frogswater: door, barn | Frogswater | -5050.91 3649.25 35.87 | `prop_am_door_barn_01a_r` | `lo_int1_02_barn_doors_intact` |
| `0x25ABED33` | Frogswater: door, house | Frogswater | -5068.22 3664.71 39.85 | `prop_am_door_res_17a_r` | `lo_int1_02_barn_doors_intact` |
| `0xF3D4196F` | Frogswater: door, house | Frogswater | -3996.00 4006.25 46.92 | `prop_am_door_res_01a_r` |  |
| `0x01BF8732` | Frogswater: gate, farm | Frogswater | -4738.65 3327.86 37.75 | `prop_am_gate_farm_01c` |  |
| `0x104D190D` | Frogswater: gate, farm | Frogswater | -4738.64 3392.03 38.01 | `prop_am_gate_farm_01c` |  |
| `0x2A97D8E2` | Frogswater: gate, farm | Frogswater | -4747.72 3327.99 37.94 | `prop_am_gate_farm_01c` |  |
| `0x75D0E2A7` | Frogswater: gate, farm | Frogswater | -4747.87 3360.52 38.22 | `prop_am_gate_farm_01c` |  |
| `0x93F81EF1` | Frogswater: gate, farm | Frogswater | -4747.89 3351.44 38.22 | `prop_am_gate_farm_01c` |  |
| `0xAD03DC0C` | Frogswater: gate, farm | Frogswater | -4683.08 3308.20 37.68 | `prop_am_gate_farm_01c` |  |
| `0xCA820D78` | Frogswater: gate, farm | Frogswater | -4747.71 3391.96 38.27 | `prop_am_gate_farm_01c` |  |
| `0x7BE66E53` | McKittrick Farm: door | Frogswater | -3965.49 4024.56 45.11 | `prop_am_door_comind_01a_r` |  |
| `0xA97CFCF0` | McKittrick Farm: door | Frogswater | -3943.38 4024.31 45.12 | `prop_am_door_comind_01a_l` |  |
| `0xBC6F0C9E` | Shed, Frogswater: door, house | Frogswater | -4738.79 4143.65 42.04 | `prop_am_door_res_17a_r` |  |
| `0x9470DAD5` | Walker Farm: door, house | Frogswater | -4710.90 4141.88 41.69 | `prop_am_door_res_17a_r` |  |
| `0x026F3408` | Garage, Peacock Estates: door, mansion | Gable Dr, Peacock Estates | -1044.18 -2674.02 2.06 | `prop_am_door_mansion_ds_42_01a` |  |
| `0xC0330034` | Mansion, Peacock Estates: door, mansion | Gable Dr, Peacock Estates | -1034.56 -2664.23 2.23 | `prop_am_door_mansion_ds_42_01a` |  |
| `0xF0D6B8F3` | Hamlet: door | Galerina St, Hamlet | -2612.70 -3336.31 9.28 | `prop_am_door_comind_10b_l` |  |
| `0x91A57431` | Warehouse, Hamlet: door | Galerina St, Hamlet | -2480.80 -3400.27 8.92 | `prop_am_door_comind_02a_l` |  |
| `0xD3FB2679` | Warehouse, Hamlet: door | Galerina St, Hamlet | -2489.94 -3401.27 8.92 | `prop_am_door_comind_05a_l` |  |
| `0x7A337A33` | Whisler Motorsport: door | Gellhorn | -6424.49 2610.28 16.67 | `prop_am_door_comind_07a_r` |  |
| `0x8EC32352` | Whisler Motorsport: door | Gellhorn | -6423.98 2608.35 16.67 | `prop_am_door_comind_07a_l` |  |
| `0x2E7A4B57` | Cash Flow Loans: door, commercial | Gellhorn Ave, Port Gellhorn | -6402.98 3912.26 16.71 | `prop_am_door_com_03e_l` |  |
| `0x390CC5F7` | Garage, Port Gellhorn: door | Gellhorn Ave, Port Gellhorn | -6429.20 4354.16 10.25 | `prop_am_door_comind_05a_l` |  |
| `0x1B9AA436` | Hank's Waffles: door | Gellhorn Ave, Port Gellhorn | -6177.92 4543.80 13.92 | `prop_am_door_comind_01a_l` |  |
| `0x57120D94` | Hank's Waffles: door, commercial | Gellhorn Ave, Port Gellhorn | -6197.34 4521.04 13.92 | `prop_am_door_com_18b_r` |  |
| `0x9F412E47` | Hank's Waffles: door, commercial | Gellhorn Ave, Port Gellhorn | -6186.53 4517.32 13.92 | `prop_am_door_com_18c_l` |  |
| `0xCEDD7D51` | Hank's Waffles: door, commercial | Gellhorn Ave, Port Gellhorn | -6199.15 4521.88 13.92 | `prop_am_door_com_18b_l` |  |
| `0xE6343CA0` | Hank's Waffles: door, commercial | Gellhorn Ave, Port Gellhorn | -6185.69 4519.13 13.92 | `prop_am_door_com_18b_r` |  |
| `0x9777E08E` | Illegal Campsite: door, house | Gellhorn Ave, Port Gellhorn | -6338.14 4555.46 9.91 | `prop_am_door_res_05a_l` |  |
| `0xDE6A9289` | Illegal Campsite: door, trailer, truck | Gellhorn Ave, Port Gellhorn | -6332.50 4555.17 9.91 | `prop_am_door_trailer_truck_01a_r` |  |
| `0x08BCB2BC` | Mobile home, Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6764.02 3777.17 2.95 | `prop_am_door_res_16a_l` |  |
| `0x55E7A0C1` | Mobile home, Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6422.67 4390.00 9.88 | `prop_am_door_res_07a_r` |  |
| `0x6BA9CC45` | Mobile home, Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6427.61 4389.32 9.88 | `prop_am_door_res_07a_r` |  |
| `0xC8F97EFB` | Mobile home, Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6761.68 3801.77 3.21 | `prop_am_door_res_04a_l` |  |
| `0xCCF457D6` | Mobile home, Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6756.93 3807.12 3.20 | `prop_am_door_res_04a_l` |  |
| `0xD4097D6E` | Mobile home, Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6768.72 3778.85 2.95 | `prop_am_door_res_16a_r` |  |
| `0x50C28A1A` | Port Gellhorn: compound gate | Gellhorn Ave, Port Gellhorn | -6320.74 4487.75 10.28 | `prop_am_gate_compound_02b_l` |  |
| `0x6D6A4369` | Port Gellhorn: compound gate | Gellhorn Ave, Port Gellhorn | -6324.10 4479.29 10.29 | `prop_am_gate_compound_02b_r` |  |
| `0x33832D94` | Port Gellhorn: door | Gellhorn Ave, Port Gellhorn | -6849.85 3983.95 16.14 | `prop_am_door_comind_05a_r` |  |
| `0xCD59DF9B` | Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6839.58 3992.34 7.14 | `prop_am_door_res_07a_r` |  |
| `0xD79FF427` | Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6838.77 3993.39 7.14 | `prop_am_door_res_07a_l` |  |
| `0xEA04A43D` | Port Gellhorn: door, house | Gellhorn Ave, Port Gellhorn | -6854.24 3987.80 13.13 | `prop_am_door_res_07a_r` |  |
| `0x04CD3E6F` | Port Gellhorn: gate | Gellhorn Ave, Port Gellhorn | -6244.51 4502.43 11.86 | `prop_am_gate_swing_02a` |  |
| `0x93F7B3A1` | Port Gellhorn: gate, fence, wire, post | Gellhorn Ave, Port Gellhorn | -6179.31 4456.27 14.79 | `prop_am_gate_fence_wire_03a_post` |  |
| `0x28E66C6B` | Port Gellhorn: gate, metal trellis | Gellhorn Ave, Port Gellhorn | -6838.82 4000.71 11.63 | `prop_am_gate_metaltrellis_01a_l` |  |
| `0x53010C5D` | Port Gellhorn: gate, metal trellis | Gellhorn Ave, Port Gellhorn | -6844.50 3991.09 7.10 | `prop_am_gate_metaltrellis_01a_r` |  |
| `0xA79F3A17` | Port Gellhorn: gate, motel | Gellhorn Ave, Port Gellhorn | -6850.32 3995.88 7.10 | `prop_am_gate_motel_01a` |  |
| `0x0B5DD47D` | Port Gellhorn: gate, security | Gellhorn Ave, Port Gellhorn | -6843.68 3995.34 13.11 | `prop_am_gate_int_ter2b_security_01a_l` |  |
| `0x5843B10F` | Port Gellhorn: gate, security | Gellhorn Ave, Port Gellhorn | -6861.34 3975.59 16.10 | `prop_am_gate_int_ter2b_security_01a_l` |  |
| `0x704D96F4` | Port Gellhorn: gate, wire fence | Gellhorn Ave, Port Gellhorn | -6230.50 4525.97 12.32 | `prop_am_gate_fencewire_01c` |  |
| `0xE3F63792` | Port Gellhorn: gate, wire fence | Gellhorn Ave, Port Gellhorn | -6238.33 4528.95 12.31 | `prop_am_gate_fencewire_01c` |  |
| `0x2897A534` | Port Gellhorn: netting, gate | Gellhorn Ave, Port Gellhorn | -6322.32 4539.16 9.70 | `prop_am_netting_gate_01a_r` |  |
| `0x7849E7AF` | Port Gellhorn: netting, gate | Gellhorn Ave, Port Gellhorn | -6325.97 4540.85 9.61 | `prop_am_netting_gate_01a_l` |  |
| `0x87988815` | Port Gellhorn: netting, gate | Gellhorn Ave, Port Gellhorn | -6307.83 4541.81 9.95 | `prop_am_netting_gate_01a_l` |  |
| `0xE3465507` | Port Gellhorn: netting, gate | Gellhorn Ave, Port Gellhorn | -6304.09 4540.30 9.95 | `prop_am_netting_gate_01a_r` |  |
| `0x0FA88C26` | Stash House: door, house | Gellhorn Ave, Port Gellhorn | -6363.74 4316.55 12.05 | `prop_am_door_res_16a_r` |  |
| `0x21AF1BFA` | Stash House: door, house | Gellhorn Ave, Port Gellhorn | -6363.76 4329.30 12.05 | `prop_am_door_res_16a_l` |  |
| `0x73BD2929` | Stash House: door, house | Gellhorn Ave, Port Gellhorn | -6356.69 4328.71 12.05 | `prop_am_door_res_16a_l` |  |
| `0xA830C465` | Stash House: door, house | Gellhorn Ave, Port Gellhorn | -6356.50 4322.18 12.05 | `prop_am_door_res_16a_r` |  |
| `0x479F90F4` | Delights Cabaret: door | Glenwood Ave, Port Gellhorn | -6361.63 3589.82 6.69 | `prop_am_door_comind_08a_r` |  |
| `0x67FC1FC4` | Delights Cabaret: door | Glenwood Ave, Port Gellhorn | -6360.90 3557.40 6.69 | `prop_am_door_comind_06a_r` |  |
| `0x72DBE893` | Delights Cabaret: door | Glenwood Ave, Port Gellhorn | -6379.48 3597.61 6.56 | `prop_am_door_comind_05a_r` |  |
| `0xBD6E4820` | Delights Cabaret: door | Glenwood Ave, Port Gellhorn | -6362.68 3594.67 6.69 | `prop_am_door_comind_01a_l` |  |
| `0xD6D92F69` | Delights Cabaret: door | Glenwood Ave, Port Gellhorn | -6361.54 3587.82 6.69 | `prop_am_door_comind_08a_l` |  |
| `0x0AF198EE` | Delights Cabaret: door, house | Glenwood Ave, Port Gellhorn | -6386.29 3583.35 6.69 | `prop_am_door_res_08a_l` |  |
| `0x1903B512` | Delights Cabaret: door, house | Glenwood Ave, Port Gellhorn | -6386.40 3585.35 6.69 | `prop_am_door_res_08a_r` |  |
| `0xE82598CA` | June Import & Export: door | Glenwood Ave, Port Gellhorn | -6499.09 3552.70 4.20 | `prop_am_door_comind_09a_l` |  |
| `0xECC71DCE` | Port Gellhorn: dog, cage door | Glenwood Ave, Port Gellhorn | -6485.58 3566.95 5.00 | `prop_am_animal_dog_cagedoor_01a` |  |
| `0x1076E7C1` | Port Gellhorn: door, commercial | Glenwood Ave, Port Gellhorn | -6537.73 3602.71 3.98 | `prop_am_door_com_15a_r` |  |
| `0x7145A43B` | Port Gellhorn: door, commercial | Glenwood Ave, Port Gellhorn | -6358.75 3694.54 10.83 | `prop_am_door_com_03a_l` |  |
| `0x2A6F6590` | Port Gellhorn: gate, wire fence | Glenwood Ave, Port Gellhorn | -6263.30 3571.02 7.82 | `prop_am_gate_fencewire_01c` |  |
| `0x7287C04E` | Port Gellhorn: gate, wire fence | Glenwood Ave, Port Gellhorn | -6235.54 3652.05 10.39 | `prop_am_gate_fencewire_01a` |  |
| `0x903523AA` | Port Gellhorn: gate, wire fence | Glenwood Ave, Port Gellhorn | -6284.65 3674.32 9.48 | `prop_am_gate_fencewire_01a` |  |
| `0x9D7B8708` | Port Gellhorn: gate, wire fence | Glenwood Ave, Port Gellhorn | -6284.62 3666.22 9.50 | `prop_am_gate_fencewire_01a` |  |
| `0xC076207E` | Port Gellhorn: gate, wire fence | Glenwood Ave, Port Gellhorn | -6264.44 3579.33 7.82 | `prop_am_gate_fencewire_01c` |  |
| `0x311239A8` | Gloriana Key: gate, wire fence | Gloriana Key | 369.14 -1308.05 3.45 | `prop_am_gate_fencewire_01d_r` |  |
| `0xDB218DC4` | Gloriana Key: gate, wire fence | Gloriana Key | 369.47 -1312.03 3.45 | `prop_am_gate_fencewire_01d_l` |  |
| `0x903C32E8` | Waste Water Plant: door | Gloriana Key | 460.26 -1262.67 4.54 | `prop_am_door_comind_01a_l` |  |
| `0x4F0A9B25` | Gloriana Key: chain-link gate | Gloriana Key Rd, Gloriana Key | 716.69 -1883.92 1.80 | `prop_am_gate_fencechainlink_01d` |  |
| `0x7D27258E` | Gloriana Key: chain-link gate | Gloriana Key Rd, Gloriana Key | 836.52 -1849.30 2.67 | `prop_am_gate_fencechainlink_02a` |  |
| `0xC0852C45` | Gloriana Key: chain-link gate | Gloriana Key Rd, Gloriana Key | 845.20 -1840.90 2.69 | `prop_am_gate_fencechainlink_02a` |  |
| `0xE6ACD9CE` | Gloriana Key: chain-link gate | Gloriana Key Rd, Gloriana Key | 713.80 -1872.59 1.42 | `prop_am_gate_fencechainlink_01d` |  |
| `0x113EB407` | Gloriana Key: gate, wire fence | Gloriana Key Rd, Gloriana Key | 619.08 -1907.13 1.73 | `prop_am_gate_fencewire_01c` |  |
| `0x41B703CF` | Gloriana Key: gate, wire fence | Gloriana Key Rd, Gloriana Key | 611.22 -1910.10 1.79 | `prop_am_gate_fencewire_01c` |  |
| `0x1E112163` | Goose Key: chain-link gate | Goose Key | -7169.02 -7132.38 3.18 | `prop_am_gate_fencechainlink_02a_nc` |  |
| `0x42903B85` | Goose Key: chain-link gate | Goose Key | -6962.93 -7039.21 2.78 | `prop_am_gate_fencechainlink_06b_nc` |  |
| `0x641CC5BD` | Goose Key: chain-link gate | Goose Key | -7043.18 -7061.98 3.06 | `prop_am_gate_fencechainlink_06b_nc` |  |
| `0x374ED3AD` | Goose Key: compound gate | Goose Key | -7104.02 -7069.15 3.03 | `prop_am_gate_compound_02b_r_nc` |  |
| `0x866AAA8E` | Goose Key: compound gate | Goose Key | -7239.67 -7068.90 2.84 | `prop_am_gate_compound_02b_l_nc` |  |
| `0xA88917EF` | Goose Key: compound gate | Goose Key | -7168.24 -7083.57 3.05 | `prop_am_gate_compound_02b_l_nc` |  |
| `0xA9F1719B` | Goose Key: compound gate | Goose Key | -7231.00 -7066.15 2.84 | `prop_am_gate_compound_02b_r_nc` |  |
| `0xC48F6DE8` | Goose Key: compound gate | Goose Key | -7112.72 -7071.87 3.04 | `prop_am_gate_compound_02b_l_nc` |  |
| `0xFBF63EC0` | Goose Key: compound gate | Goose Key | -7159.53 -7080.86 3.05 | `prop_am_gate_compound_02b_r_nc` |  |
| `0xA3CFA0F8` | Goose Key: door, hangar | Goose Key | -7153.60 -6942.78 3.00 | `prop_am_door_tr_abi_18_hangar_01a_l` |  |
| `0xBA0D4D63` | Goose Key: door, hangar | Goose Key | -7167.12 -6901.17 3.00 | `prop_am_door_tr_abi_18_hangar_01a_r` |  |
| `0x84326DAC` | Goose Key: gate, wire fence | Goose Key | -6949.53 -7099.75 2.55 | `prop_am_gate_fencewire_01c_nc` |  |
| `0xCBB1C841` | Goose Key: gate, wire fence | Goose Key | -7123.49 -7050.90 2.98 | `prop_am_gate_fencewire_01a` |  |
| `0xE7E280A2` | Goose Key: gate, wire fence | Goose Key | -7121.08 -7058.61 2.98 | `prop_am_gate_fencewire_01a` |  |
| `0x717688A0` | Mile Zero Air Station: door | Goose Key | -7175.44 -6876.19 2.96 | `prop_am_door_comind_10b_l` |  |
| `0x834D2C4D` | Mile Zero Air Station: door | Goose Key | -7180.95 -6858.61 2.96 | `prop_am_door_comind_10b_r` |  |
| `0xE291A294` | Mile Zero Air Station: gate | Goose Key | -7178.19 -6867.40 2.94 | `prop_am_gate_hydraulichanger_01a` |  |
| `0x2D5E0A40` | House, Belville: door, house | Grace Ave, Belville | -1436.66 2999.40 14.23 | `prop_am_door_res_01a_l` |  |
| `0x406F7EE6` | House, Belville: door, house | Grace Ave, Belville | -1439.70 3003.56 14.24 | `prop_am_door_res_02a_r` |  |
| `0x7AD158B1` | House, Belville: door, house | Grace Ave, Belville | -1444.70 2999.71 14.24 | `prop_am_door_res_12b_l` |  |
| `0x8D1A7D4F` | House, Belville: door, house | Grace Ave, Belville | -1447.29 2999.71 14.24 | `prop_am_door_res_12b_r` |  |
| `0xD295CF60` | House, Belville: door, house | Grace Ave, Belville | -1444.75 2988.01 14.23 | `prop_am_door_res_01a_l` |  |
| `0x2BC97C24` | Residential House: door, house | Grace Ave, Belville | -1416.25 3001.85 13.84 | `prop_am_door_res_02a_l` |  |
| `0x539BCBC8` | Residential House: door, house | Grace Ave, Belville | -1411.46 3002.95 13.84 | `prop_am_door_res_02a_r` |  |
| `0x926BB382` | Residential House: door, house | Grace Ave, Belville | -1419.49 2999.41 13.84 | `prop_am_door_res_02a_l` |  |
| `0xAB7F2A05` | Residential House: door, house | Grace Ave, Belville | -1419.79 2989.51 13.84 | `prop_am_door_res_01a_l` |  |
| `0x1BA93E32` | Rococo Rich: door, commercial | Grape St, Ocean Beach | 1762.38 659.69 3.27 | `prop_am_door_com_03f_l` |  |
| `0xAC817085` | Warehouse, Ocean Beach: door | Grape St, Ocean Beach | 1819.68 608.84 2.74 | `prop_am_door_comind_07a_r` |  |
| `0xC0E91A7C` | Warehouse, Ocean Beach: door | Grape St, Ocean Beach | 1821.66 608.58 2.74 | `prop_am_door_comind_07a_l` |  |
| `0xC9CCB252` | Warehouse, Ocean Beach: door | Grape St, Ocean Beach | 1799.75 605.74 2.14 | `prop_am_door_comind_05a_r` |  |
| `0x76810B77` | Waning Sands: gate, wire fence | Great Plain Rd, Waning Sands | -851.39 3971.48 28.03 | `prop_am_gate_fencewire_01a` |  |
| `0xA4BF67F3` | Waning Sands: gate, wire fence | Great Plain Rd, Waning Sands | -843.33 3971.79 27.67 | `prop_am_gate_fencewire_01a` |  |
| `0x54F928D0` | Hamlet: chain-link gate | Grisette Ave, Hamlet | -2808.39 -3531.34 4.86 | `prop_am_gate_fencechainlink_06a` |  |
| `0xD2E5248E` | Hamlet: chain-link gate | Grisette Ave, Hamlet | -2808.10 -3525.27 4.81 | `prop_am_gate_fencechainlink_06a` |  |
| `0x93C03250` | Hamlet: gate, yard | Grisette Ave, Hamlet | -2677.16 -3621.42 7.65 | `prop_am_gate_yard_02a_r_nc` |  |
| `0xE5FB56C5` | Hamlet: gate, yard | Grisette Ave, Hamlet | -2683.65 -3620.74 7.65 | `prop_am_gate_yard_02a_l_nc` |  |
| `0xE26A5AF9` | Mobile home, Hamlet: door | Grisette Ave, Hamlet | -2828.38 -3349.26 4.85 | `prop_am_door_comind_07a_r` |  |
| `0x416B5D9E` | Quick Buck Loans: door, commercial | Grisette Ave, Hamlet | -2550.69 -3639.28 8.31 | `prop_am_door_com_05a_l` |  |
| `0x9A6A1FCE` | Residential House: door, house | Grisette Ave, Hamlet | -2799.40 -3328.46 3.62 | `prop_am_door_res_04a_r` |  |
| `0xAAB5E448` | Catalan Bay: barrier, mechanical | Gulf St, Catalan Bay | 716.80 -442.49 4.13 | `prop_am_barrier_mechanical_02b` |  |
| `0x71B52C2E` | Port VC Terminal: door | Gulf St, Waxman Island | 235.98 -347.63 4.01 | `prop_am_door_nm01_01a_l` |  |
| `0x4C8DB16B` | Gullet Marsh: door, house | Gullet Marsh | -4110.52 -3782.49 1.20 | `prop_am_door_res_17a_r` |  |
| `0xEBE08A7B` | Storage unit, Hamlet: door | Hamlet | -2945.21 -2659.73 8.14 | `prop_am_door_comind_04a_r` |  |
| `0x213AB7D5` | Tequesta: door, commercial | Harbor Sound Dr, Tequesta | -730.19 -1478.90 1.61 | `prop_am_door_com_06d_r` |  |
| `0x3AC0DFD0` | The Borough Condos: door, commercial | Harbor Sound Dr, Tequesta | -861.84 -1538.43 7.46 | `prop_am_door_com_04a_l` |  |
| `0x4539F4C2` | The Borough Condos: door, commercial | Harbor Sound Dr, Tequesta | -863.37 -1539.71 7.46 | `prop_am_door_com_04a_r` |  |
| `0x7A8CC36F` | The Borough Condos: door, commercial | Harbor Sound Dr, Tequesta | -857.40 -1534.71 7.46 | `prop_am_door_com_04a_l` |  |
| `0xA5B519BF` | The Borough Condos: door, commercial | Harbor Sound Dr, Tequesta | -858.93 -1535.99 7.46 | `prop_am_door_com_04a_r` |  |
| `0xC4737C95` | Catalan Bay: gate, wire fence | Harbor St, Catalan Bay | 486.74 -757.62 4.35 | `prop_am_gate_fencewire_01a` |  |
| `0xE20237D6` | Catalan Bay: gate, wire fence | Harbor St, Catalan Bay | 488.78 -749.79 4.36 | `prop_am_gate_fencewire_01a` |  |
| `0x91528378` | Ocean Beach: compound gate | Harborside Ave, Ocean Beach | 1463.31 225.68 2.03 | `prop_am_gate_compound_02b_l` |  |
| `0xE3C4A837` | Ocean Beach: compound gate | Harborside Ave, Ocean Beach | 1466.17 217.03 1.99 | `prop_am_gate_compound_02b_r` |  |
| `0x7568AEA6` | Ocean Beach: door, commercial | Harborside Ave, Ocean Beach | 1428.89 478.72 10.92 | `prop_am_door_com_01a_l` |  |
| `0xFFF543BD` | Ocean Beach: door, commercial | Harborside Ave, Ocean Beach | 1430.86 479.07 10.92 | `prop_am_door_com_01a_r` |  |
| `0xE409BD2C` | The Grain of Truth: door | Harborside Ave, Ocean Beach | 1357.71 561.85 3.51 | `prop_am_door_comind_01a_l` |  |
| `0x06BB2B5B` | House, Belville: door, house | Harmony Dr, Belville | -1457.15 2751.62 10.51 | `prop_am_door_res_02a_r` |  |
| `0x5CF9D45C` | House, Belville: door, house | Harmony Dr, Belville | -1473.16 2750.54 10.51 | `prop_am_door_res_01a_r` |  |
| `0x60809DB1` | Fleeca Bank: door, commercial | Huevo St, Ocean Beach | 1795.61 510.09 2.46 | `prop_am_door_com_09a_l` |  |
| `0x44676EA3` | Port Gellhorn: gate | I-404, Port Gellhorn | -6243.59 4279.21 20.17 | `prop_am_gate_swing_02a` |  |
| `0xC5C9DB7A` | Salton: gate, wire fence | I-404, Salton | -1710.63 324.77 2.40 | `prop_am_gate_fencewire_01a` |  |
| `0x95288C71` | Mobile home, Port Gellhorn: door | Ignatius Rd, Port Gellhorn | -6946.00 3685.63 3.13 | `prop_am_door_comind_04a_r` |  |
| `0x8D470995` | Mobile home, Port Gellhorn: door, house | Ignatius Rd, Port Gellhorn | -6942.16 3680.31 3.13 | `prop_am_door_res_07a_r` |  |
| `0x7B11A131` | Ocean Beach: compound gate | Indigo St, Ocean Beach | 1503.46 340.15 3.68 | `prop_am_gate_compound_02b_r` |  |
| `0xECAD846B` | Ocean Beach: compound gate | Indigo St, Ocean Beach | 1512.56 340.40 3.90 | `prop_am_gate_compound_02b_l` |  |
| `0x27308F68` | Jacob's Tavern: door | Jackson Lane, Millport | -1110.27 6488.18 29.61 | `prop_am_door_comind_01a_r` |  |
| `0x8971A2EC` | Jacob's Tavern: door | Jackson Lane, Millport | -1101.48 6492.86 29.61 | `prop_am_door_comind_01a_r` |  |
| `0xAAA8A066` | Avery Pawn: door | Kindly Way, Port Gellhorn | -6383.86 3842.96 16.66 | `prop_am_door_comind_05a_r` |  |
| `0xA06A363A` | Cash Flow Loans: door | Kindly Way, Port Gellhorn | -6423.08 3913.37 16.71 | `prop_am_door_comind_05a_r` |  |
| `0x5214CA58` | Uncle Jack's Liquor: door | Kindly Way, Port Gellhorn | -6362.99 3859.77 16.66 | `prop_am_door_unclejackliquor_01a_l` |  |
| `0x604AE6C4` | Uncle Jack's Liquor: door | Kindly Way, Port Gellhorn | -6362.99 3861.78 16.66 | `prop_am_door_unclejackliquor_01a_r` |  |
| `0x01AFB17D` | Ocala Court: door | Koko Blvd, Ocean Beach | 1869.47 -111.27 13.78 | `prop_am_door_dn_14_01b_r` |  |
| `0x5DC30240` | Ocean Beach: door, commercial | Koko Blvd, Ocean Beach | 1755.08 -147.01 3.00 | `prop_am_door_com_01a_l` |  |
| `0xC57DD18C` | Ocean Beach: door, commercial | Koko Blvd, Ocean Beach | 1753.08 -147.01 3.00 | `prop_am_door_com_01a_r` |  |
| `0xF48CCF63` | Roof access, Ocean Beach: door | Koko Blvd, Ocean Beach | 1590.79 -171.52 85.97 | `prop_am_door_comind_01a_r` |  |
| `0x3A1E87C3` | Fleeca Bank: door | Laguna Ln, Key Lento | -2704.19 -6144.86 3.88 | `prop_am_door_comind_01a_l` |  |
| `0xB3FD330C` | Fleeca Bank: door, commercial | Laguna Ln, Key Lento | -2695.47 -6148.75 3.88 | `prop_am_door_com_06a_l` |  |
| `0xF99255BD` | Fleeca Bank: door, commercial | Laguna Ln, Key Lento | -2689.91 -6150.50 3.88 | `prop_am_door_com_06a_l` |  |
| `0xFB56D94A` | Fleeca Bank: door, commercial | Laguna Ln, Key Lento | -2688.91 -6148.77 3.88 | `prop_am_door_com_06a_r` |  |
| `0x5CFD2D4D` | Bunker, Lake Leonida: door | Lake Leonida | -2527.59 5450.61 33.50 | `prop_am_door_metalbunker_01a_r` |  |
| `0x3C087506` | Bunker, Lake Leonida: door, bunker | Lake Leonida | -2527.89 5451.40 33.48 | `prop_am_door_surv_bunker_01a_l` |  |
| `0x533CA376` | Bunker, Lake Leonida: door, bunker | Lake Leonida | -2529.01 5456.01 33.48 | `prop_am_door_surv_bunker_01a_r` |  |
| `0xCE0EB45D` | Warehouse, Lake Tallaloko: door | Lake Tallaloko | -1355.15 7127.50 31.18 | `prop_am_door_comind_10b_r` |  |
| `0xF586FD00` | Warehouse, Lake Tallaloko: door | Lake Tallaloko | -1362.53 7107.51 31.18 | `prop_am_door_comind_10b_l` |  |
| `0x6221FC50` | Ambrosia: door | Lakewood Way, Ambrosia | -2699.02 4326.49 22.23 | `prop_am_door_ky35_01a_r` |  |
| `0x63745DC5` | House, Ambrosia: door, house | Lakewood Way, Ambrosia | -2692.73 4294.95 22.25 | `prop_am_door_res_02a_r` |  |
| `0xC5113940` | House, Ambrosia: door, house | Lakewood Way, Ambrosia | -2686.04 4305.44 22.25 | `prop_am_door_res_01a_r` |  |
| `0x08BFAE66` | Food Court: door, commercial | Leith River | -201.57 4019.15 5.62 | `prop_am_door_com_01a_l` |  |
| `0x464D1C2E` | Food Court: door, commercial | Leith River | -186.57 3971.65 5.62 | `prop_am_door_com_01a_r` |  |
| `0x5C7855EE` | Food Court: door, commercial | Leith River | -184.57 4019.15 5.62 | `prop_am_door_com_01a_r` |  |
| `0x76C17D06` | Food Court: door, commercial | Leith River | -201.57 3971.65 5.62 | `prop_am_door_com_01a_r` |  |
| `0x79D88344` | Food Court: door, commercial | Leith River | -184.57 3971.65 5.62 | `prop_am_door_com_01a_l` |  |
| `0x9569C7D0` | Food Court: door, commercial | Leith River | -199.57 4019.15 5.62 | `prop_am_door_com_01a_r` |  |
| `0xA994E2AC` | Food Court: door, commercial | Leith River | -199.57 3971.65 5.62 | `prop_am_door_com_01a_l` |  |
| `0xB079FDF0` | Food Court: door, commercial | Leith River | -186.57 4019.15 5.62 | `prop_am_door_com_01a_l` |  |
| `0x07923D98` | Leith River: door, commercial | Leith River | -203.21 4059.40 5.62 | `prop_am_door_com_04a_l` |  |
| `0x0EA72FD7` | Leith River: door, commercial | Leith River | -155.31 3953.27 5.62 | `prop_am_door_com_01a_r` |  |
| `0x58B9DFEA` | Leith River: door, commercial | Leith River | -201.22 4059.40 5.62 | `prop_am_door_com_04a_r` |  |
| `0x83B0CA59` | Leith River: door, commercial | Leith River | -153.31 3953.27 5.62 | `prop_am_door_com_01a_l` |  |
| `0x877F42AE` | Leith River: door, commercial | Leith River | -180.20 4048.40 5.62 | `prop_am_door_com_01a_l` |  |
| `0x984780E6` | Leith River: door, commercial | Leith River | -180.20 4046.40 5.62 | `prop_am_door_com_01a_r` |  |
| `0x2C1FF28E` | Skala: door, commercial | Leith River | -131.71 3963.33 5.62 | `prop_am_door_com_23a_r` |  |
| `0x8E4366AB` | Skala: door, commercial | Leith River | -133.71 3963.33 5.62 | `prop_am_door_com_23a_l` |  |
| `0x22CEFECF` | Ship, Leonida Bay: cargo ship, door | Leonida Bay | -6463.90 -4309.60 -24.57 | `prefab_am_cargo_ship_door_dyn_01` | `0x4fa898aed0749c07` |
| `0x490A0C8E` | Ship, Leonida Bay: cargo ship, door | Leonida Bay | -6449.35 -4318.97 2.03 | `prefab_am_cargo_ship_door_dyn_01` | `0x6baaaf71cc4257ee` |
| `0xF74EF6E3` | Ship, Leonida Bay: cargo ship, door | Leonida Bay | -6450.30 -4319.05 -27.84 | `prefab_am_cargo_ship_door_dyn_01` | `0x4fa898aed0749c07` |
| `0x0300D7D3` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6506.14 -4393.07 1.49 | `prefab_am_cargo_ship_doors_01` | `0x61656a0d49c00789` |
| `0x049B7523` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6502.00 -4406.43 7.83 | `prefab_am_cargo_ship_doors_01` | `0x67bb7dee82e5eed2` |
| `0x175CB7EB` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6504.94 -4389.16 29.14 | `prefab_am_cargo_ship_doors_01` | `0xd10b56629f63daba` |
| `0x1BFFE0DA` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6496.99 -4400.29 14.16 | `prefab_am_cargo_ship_doors_01_r` | `0x47b27256ce4f7a2a` |
| `0x276060E0` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6496.45 -4400.52 17.42 | `prefab_am_cargo_ship_doors_01_r` | `0xfd190525308c3ef3` |
| `0x33E74090` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6497.52 -4400.06 10.90 | `prefab_am_cargo_ship_doors_01_r` | `0x3c6148a6fc9c230a` |
| `0x3EF91B0E` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6495.39 -4400.99 23.96 | `prefab_am_cargo_ship_doors_01_r` | `0xd10b56629f63daba` |
| `0x579FC162` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6509.09 -4392.90 20.03 | `prefab_am_cargo_ship_doors_01` | `0xfd190525308c3ef3` |
| `0x5F7CAC2F` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6492.77 -4400.60 1.70 | `prefab_am_cargo_ship_doors_01_r` | `0x00f1bad117b60289` |
| `0x61970792` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6502.53 -4406.20 4.57 | `prefab_am_cargo_ship_doors_01` | `0x849d2e8496dedaa7` |
| `0x6A40C1A7` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6500.30 -4407.10 -13.62 | `prefab_am_cargo_ship_doors_01` | `0x8167be6a36c30066` |
| `0x6C23810C` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6509.62 -4392.67 16.77 | `prefab_am_cargo_ship_doors_01` | `0x47b27256ce4f7a2a` |
| `0x7B8B643C` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6501.06 -4407.06 -16.84 | `prefab_am_cargo_ship_doors_01` | `0xb4b5f9f64b0067de` |
| `0x7E72C171` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6515.16 -4398.57 7.17 | `prefab_am_cargo_ship_doors_01` | `0x849d2e8496dedaa7` |
| `0x8DE3F490` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6510.15 -4392.44 13.51 | `prefab_am_cargo_ship_doors_01` | `0x3c6148a6fc9c230a` |
| `0x96DC9AEE` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6495.03 -4400.49 -7.99 | `prefab_am_cargo_ship_doors_01_r` | `0x3895252f6fd73089` |
| `0xA0C09354` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6513.67 -4399.57 -13.82 | `prefab_am_cargo_ship_doors_01_r` | `0xb4b5f9f64b0067de` |
| `0xA54A67AB` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6508.02 -4393.37 26.57 | `prefab_am_cargo_ship_doors_01` | `0xd10b56629f63daba` |
| `0xA735275F` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6508.55 -4393.14 23.29 | `prefab_am_cargo_ship_doors_01` | `0x44eed2f78adb0e54` |
| `0xA8AE3E91` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6495.79 -4400.46 -11.21 | `prefab_am_cargo_ship_doors_01_r` | `0xae44c2631f51436b` |
| `0xAAE7AEC8` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6495.92 -4400.76 20.68 | `prefab_am_cargo_ship_doors_01_r` | `0x44eed2f78adb0e54` |
| `0xB37A5429` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6493.53 -4400.57 -1.53 | `prefab_am_cargo_ship_doors_01_r` | `0x61656a0d49c00789` |
| `0xB6F959DC` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6514.63 -4398.81 10.43 | `prefab_am_cargo_ship_doors_01_r` | `0x67bb7dee82e5eed2` |
| `0xBC4D4A6D` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6508.40 -4392.97 -8.19 | `prefab_am_cargo_ship_doors_01` | `0xae44c2631f51436b` |
| `0xC58B784B` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6494.28 -4400.53 -4.76 | `prefab_am_cargo_ship_doors_01_r` | `0x1b9ada84d00326a5` |
| `0xC9976501` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6512.92 -4399.59 -10.59 | `prefab_am_cargo_ship_doors_01_r` | `0x8167be6a36c30066` |
| `0xD5D37D7D` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6506.90 -4393.03 -1.74 | `prefab_am_cargo_ship_doors_01` | `0x1b9ada84d00326a5` |
| `0xE38B18E8` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6507.65 -4393.00 -4.96 | `prefab_am_cargo_ship_doors_01` | `0x3895252f6fd73089` |
| `0xF1523476` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6505.38 -4393.11 4.72 | `prefab_am_cargo_ship_doors_01` | `0x00f1bad117b60289` |
| `0xF1B5EC9A` | Ship, Leonida Bay: cargo ship, doors | Leonida Bay | -6492.32 -4396.78 26.54 | `prefab_am_cargo_ship_doors_01_r` | `0xd10b56629f63daba` |
| `0xE311EFDC` | House, Leonida State Prison: door, house | Leonida State Prison | -5617.51 1095.04 53.54 | `prop_am_door_res_01a_l` |  |
| `0x3AA936FF` | Port Gellhorn: door, commercial | Lewis St, Port Gellhorn | -6358.93 3696.54 10.83 | `prop_am_door_com_03a_r` |  |
| `0x60EE9127` | Little Hardin Island: door, house | Little Hardin Island | 523.74 6417.98 4.87 | `prop_am_door_res_17a_r` |  |
| `0x24AA0D3A` | Boat House: door | Loggerhead Rd, Bobcat Key | -6002.99 -2447.74 1.29 | `prop_am_door_comind_06a_l` |  |
| `0x3A9BB273` | Boat House: door | Loggerhead Rd, Bobcat Key | -6025.54 -2454.79 1.30 | `prop_am_door_comind_06a_l` |  |
| `0xD60D3980` | Boat House: door, industrial, 16.3 × 5.9 m | Loggerhead Rd, Bobcat Key | -6031.50 -2445.07 1.30 | `prop_am_door_ind_01a_16m3x5m9x7m5` |  |
| `0x92B9EA22` | Bobcat Key: door, hangar | Loggerhead Rd, Bobcat Key | -5889.95 -2463.99 1.71 | `prop_am_door_tr_mari_hangar_02a_l` |  |
| `0xC119682F` | Bobcat Key: door, hangar | Loggerhead Rd, Bobcat Key | -5900.02 -2449.07 1.70 | `prop_am_door_tr_mari_hangar_02a_r` |  |
| `0x4ECEC656` | H J Edwards Airport: door | Loggerhead Rd, Bobcat Key | -5922.46 -2436.30 1.70 | `prop_am_door_ky35_01a_l` |  |
| `0x300408C1` | H J Edwards Airport: door, 1 m | Loggerhead Rd, Bobcat Key | -5910.02 -2441.29 1.73 | `mint_door_36a_1m_xx_b` |  |
| `0x41E2AC7E` | H J Edwards Airport: door, 1 m | Loggerhead Rd, Bobcat Key | -5911.68 -2442.41 1.73 | `mint_door_36a_1m_xx_b` |  |
| `0x22509F20` | H J Edwards Airport: door, hangar | Loggerhead Rd, Bobcat Key | -5924.03 -2376.63 1.60 | `prop_am_door_tr_mari_hangar_01a_r` |  |
| `0x3511C4A2` | H J Edwards Airport: door, hangar | Loggerhead Rd, Bobcat Key | -5913.62 -2392.06 1.60 | `prop_am_door_tr_mari_hangar_01a_l` |  |
| `0x00049788` | Custom garage, Watson Bay: door | Loggerhead Rd, Watson Bay | -5207.62 -2939.15 1.76 | `prop_am_door_comind_10a_l` |  |
| `0x7AE40D31` | Custom garage, Watson Bay: door | Loggerhead Rd, Watson Bay | -5206.00 -2937.98 1.76 | `prop_am_door_comind_10a_r` |  |
| `0x4082EF26` | Toilets, Watson Bay: door, house | Loggerhead Rd, Watson Bay | -5274.96 -2961.58 1.84 | `prop_am_door_res_01a_l` |  |
| `0x3FFE94CB` | Watson Bay: gate, wire fence | Loggerhead Rd, Watson Bay | -5198.82 -2974.08 2.07 | `prop_am_gate_fencewire_01a` |  |
| `0xF2F2E107` | Watson Bay: gate, wire fence | Loggerhead Rd, Watson Bay | -5190.91 -2975.67 2.07 | `prop_am_gate_fencewire_01a` |  |
| `0xE85BB4B6` | Garage, MacAlister Gold Mine: door, construction site | MacAlister Gold Mine | -4548.33 7528.17 2.90 | `prop_am_door_construction_01a_l` |  |
| `0xD902963D` | MacAlister Gold Mine: door, house | MacAlister Gold Mine | -3880.20 7914.24 106.85 | `prop_am_door_res_17a_l` |  |
| `0x14B90670` | Garage, Leith River: door, house | Mamey Cir, Leith River | 96.94 3563.57 2.66 | `prop_am_door_res_03b_r` |  |
| `0xCD7A8BB6` | Garage, Leith River: door, house | Mamey Cir, Leith River | -79.30 3595.00 2.74 | `prop_am_door_res_03b_r` |  |
| `0x344C1220` | House, Leith River: door, house | Mamey Cir, Leith River | -14.07 3507.61 2.68 | `prop_am_door_res_03b_r` |  |
| `0x79B67FE0` | Leith River: gate, garden | Mamey Cir, Leith River | 12.88 3523.70 2.80 | `prop_am_gate_garden_01a` |  |
| `0xACB4D38E` | Leith River: gate, garden | Mamey Cir, Leith River | 13.35 3505.17 2.73 | `prop_am_gate_garden_01a` |  |
| `0xD3BAF0EF` | Cell Tower: door | Manifest Canyon | -5243.54 5573.38 204.18 | `prop_am_door_comind_02a_l` |  |
| `0x6C7CEDF6` | Manifest Canyon: door, peach, house | Manifest Canyon | -5863.75 5226.86 68.48 | `prop_am_door_peach_orc_house_01a_l` |  |
| `0x0184511C` | Ambrosia Liquors: door, house | Maple Ln, Ambrosia | -3215.51 4244.89 27.43 | `prop_am_door_res_07a_l` |  |
| `0x25A83D93` | House, Ambrosia: door, house | Maple Ln, Ambrosia | -3246.91 4084.71 28.99 | `prop_am_door_res_01a_r` |  |
| `0x1F2C6A9D` | Piker Financial Center: door | Mariner's Hwy, Downtown | -509.85 -459.59 3.60 | `prop_am_door_comind_10a_r` |  |
| `0x383DBBD8` | Piker Financial Center: door | Mariner's Hwy, Downtown | -509.50 -457.62 3.60 | `prop_am_door_comind_10a_l` |  |
| `0x74204CA7` | Bayside: gate, wire fence | Mirimar Dr, Bayside | -609.26 1269.08 1.96 | `prop_am_gate_fencewire_01d_l` |  |
| `0xCA2378A8` | Bayside: gate, wire fence | Mirimar Dr, Bayside | -611.76 1265.98 1.96 | `prop_am_gate_fencewire_01d_r` |  |
| `0x701A6D41` | Crosstown: gate, security | Mirimar Dr, Crosstown | -660.19 1258.15 1.75 | `prop_am_gate_security_06a` |  |
| `0x15241126` | Crosstown: gate, wire fence | Mirimar Dr, Crosstown | -651.57 1210.30 2.03 | `prop_am_gate_fencewire_01d_l` |  |
| `0x2243034F` | Crosstown: gate, wire fence | Mirimar Dr, Crosstown | -646.70 1273.04 1.86 | `prop_am_gate_fencewire_01e` |  |
| `0x7003CF8D` | Crosstown: gate, wire fence | Mirimar Dr, Crosstown | -648.63 1207.60 2.03 | `prop_am_gate_fencewire_01d_r` |  |
| `0x420A8F7F` | Dutch Courage: door | Mirimar Dr, Crosstown | -660.85 1205.13 2.01 | `prop_am_door_comind_06a_l` |  |
| `0xCB1D51EB` | Jack of Hearts: door | Mirimar Dr, Crosstown | -672.20 1192.44 2.27 | `prop_am_door_comind_05a_r` |  |
| `0xEDADF725` | Jack of Hearts: door | Mirimar Dr, Crosstown | -667.64 1196.98 2.26 | `prop_am_door_comind_02a_l` |  |
| `0x51F7E5D8` | Jack of Hearts: door, strip club | Mirimar Dr, Crosstown | -675.98 1231.01 1.78 | `prop_am_door_stripclub_01a_l` |  |
| `0xDA2CB4AE` | Jack of Hearts: door, strip club | Mirimar Dr, Crosstown | -677.72 1231.99 1.78 | `prop_am_door_stripclub_01a_r` |  |
| `0xC423FA0B` | Synthetics Lab: door, house | Mirimar Dr, Crosstown | -763.34 1247.20 5.16 | `prop_am_door_res_07a_r` | `nm_18_druglab_intact_int` |
| `0x97CE166D` | Drip Drops: door | Mirimar Dr, La Perle | -997.57 1489.37 3.50 | `prop_am_door_comind_07a_r` |  |
| `0xBFCBE668` | Drip Drops: door | Mirimar Dr, La Perle | -997.74 1487.38 3.50 | `prop_am_door_comind_07a_l` |  |
| `0x80FACD88` | Flat, La Perle: door, house | Mirimar Dr, La Perle | -710.05 1301.99 5.00 | `prop_am_door_res_07a_l` |  |
| `0x86C43C8B` | Flat, La Perle: door, house | Mirimar Dr, La Perle | -983.02 1491.14 6.54 | `prop_am_door_res_07a_l` |  |
| `0xBCDC5B3B` | La Perle: door | Mirimar Dr, La Perle | -719.14 1320.24 11.97 | `prop_am_door_tigercage_01a` |  |
| `0x9B9D62F0` | Dock Coal Co.: door | Moreau | -3502.49 7598.31 72.19 | `prop_am_door_comind_01a_l` |  |
| `0xD2B23FB3` | Mount Hailes Club: door, house | Mount Hailes Club | -1149.80 5334.31 34.34 | `prop_am_door_res_03b_r` |  |
| `0xF8EE35C2` | Mount Hailes Club: door, house | Mount Hailes Club | -1154.66 5345.64 34.34 | `prop_am_door_res_03b_r` |  |
| `0x02B33E7A` | Shed, Mount Kalaga National Park: door, house | Mount Kalaga National Park | -4252.58 6546.22 278.26 | `prop_am_door_res_17a_l` |  |
| `0x2746EC27` | Lombank: door, commercial | NE 14th St, Bayside | -349.11 1613.90 1.94 | `prop_am_door_com_03b_r` |  |
| `0x5E9A3C01` | Lombank: door, commercial | NE 14th St, Bayside | -350.97 1618.01 1.94 | `prop_am_door_com_03b_r` |  |
| `0x8CD39883` | Lombank: door, commercial | NE 14th St, Bayside | -349.77 1616.41 1.94 | `prop_am_door_com_03b_l` |  |
| `0x359D03B2` | Pronto Art: door | NE 14th St, Stockyard | -351.45 1675.68 2.13 | `prop_am_door_comind_gr_05a_r` |  |
| `0x4FEF5411` | Pronto Art: roller door, 3.5 × 4 m | NE 14th St, Stockyard | -346.51 1684.35 2.13 | `prop_am_door_roller_02a_3m5x4mxm5_gr_01` |  |
| `0x7B912B58` | Pronto Art: roller door, 3.5 × 4 m | NE 14th St, Stockyard | -348.78 1680.43 2.13 | `prop_am_door_roller_02a_3m5x4mxm5_gr_02` |  |
| `0x1A2ADCDA` | Stockyard: gate | NE 14th St, Stockyard | -358.95 1693.21 2.08 | `prop_am_gate_nm_05b_struct08_01a` |  |
| `0x07CA3819` | Stockyard: gate, fence | NE 14th St, Stockyard | -371.06 1661.03 1.89 | `prop_am_gate_nm_05b_fence_03_01a` |  |
| `0xC3DED382` | Vice Vinyl: door, commercial | NE 14th St, Stockyard | -401.20 1674.97 2.17 | `prop_am_door_com_03h_l` |  |
| `0xCCC5AD78` | Stock 305: door, commercial | NE 15th St, Stockyard | -341.60 1765.52 2.01 | `prop_am_door_com_06c_l` |  |
| `0x25B192D1` | Stockyard: door, commercial | NE 15th St, Stockyard | -336.21 1727.37 2.07 | `prop_am_door_com_01a_l` |  |
| `0x3F1CC68F` | Stockyard: door, commercial | NE 15th St, Stockyard | -337.94 1728.37 2.07 | `prop_am_door_com_01a_r` |  |
| `0xC1D32C1C` | Stockyard: gate, fence | NE 15th St, Stockyard | -331.29 1705.26 2.06 | `prop_am_gate_nm_05b_fence_02_01a` |  |
| `0x2FF80F68` | Stockyard: gate, security | NE 15th St, Stockyard | -354.32 1737.74 2.13 | `prop_am_gate_security_06a` |  |
| `0xFFCAA876` | Stockyard Speedshop: door | NE 16th St, Stockyard | -246.95 1947.90 2.76 | `prop_am_door_comind_05b_r` |  |
| `0x92D01F62` | Site office, Decor District: door | NE 17th St Ext, Decor District | 52.79 2091.74 2.30 | `prop_am_door_comind_01a_l` |  |
| `0x9E4E365E` | Site office, Decor District: door | NE 17th St Ext, Decor District | 56.39 2096.54 2.31 | `prop_am_door_comind_01a_l` |  |
| `0x7846A309` | Vice Noveltease: door | NE 17th St, Decor District | -200.76 2022.93 2.06 | `prop_am_door_comind_04a_r` |  |
| `0x174BE868` | Decor District: gate, flea market | NE 18th St, Decor District | -342.40 2145.26 2.09 | `prop_am_gate_fleamarket_01a_r` |  |
| `0x59BDD566` | Decor District: gate, flea market | NE 18th St, Decor District | -298.57 2148.96 1.73 | `prop_am_gate_fleamarket_01a_l` |  |
| `0xFF9B2126` | Decor District: gate, flea market | NE 18th St, Decor District | -291.55 2149.57 1.72 | `prop_am_gate_fleamarket_01a_r` |  |
| `0x5C25FA2C` | Brock's Antiques: door | NE 19th St, Decor District | -387.82 2240.59 2.13 | `prop_am_door_comind_06a_r` |  |
| `0x3783FC11` | Decor District: door, commercial | NE 19th St, Decor District | -332.86 2255.67 2.04 | `prop_am_door_com_06a_r` |  |
| `0x8E31D18D` | Decor District: door, commercial | NE 19th St, Decor District | -334.86 2255.49 2.04 | `prop_am_door_com_06a_l` |  |
| `0x38BE0C2A` | Sipster: door | NE 19th St, Decor District | -314.80 2281.72 2.46 | `prop_am_door_comind_01a_l` |  |
| `0x3C4AC8B5` | Galina Opera House: door, commercial | NE 1st Ave, Panos Plaza | -541.67 722.11 20.73 | `prop_am_door_com_06c_r` |  |
| `0xCF86EF2B` | Galina Opera House: door, commercial | NE 1st Ave, Panos Plaza | -541.29 724.28 20.73 | `prop_am_door_com_06c_l` |  |
| `0x46C939D0` | Big House Storage: door | NE 2nd Ave, Crosstown | -622.71 739.89 26.14 | `prop_am_door_comind_01a_l` |  |
| `0x3877F1EC` | Crosstown: chain-link gate | NE 2nd Ave, Crosstown | -635.43 750.10 1.99 | `prop_am_gate_fencechainlink_01d` |  |
| `0xDA596F6F` | Bayside: compound gate | NE 3rd Ave, Bayside | -465.13 1354.75 2.00 | `prop_am_gate_compound_02b_l` |  |
| `0xEBB5120A` | Bayside: compound gate | NE 3rd Ave, Bayside | -458.66 1361.21 2.00 | `prop_am_gate_compound_02b_r` |  |
| `0x0A0CBCAF` | Bayside: gate | NE 3rd Ave, Bayside | -488.68 1384.94 2.01 | `prop_am_gate_swing_02a` |  |
| `0x77E8185C` | Bayside: gate | NE 3rd Ave, Bayside | -489.38 1384.27 2.04 | `prop_am_gate_swing_02a` |  |
| `0xEC12C593` | Synthetics Lab: door, house | NE 3rd Ave, Crosstown | -649.08 1113.11 5.22 | `prop_am_door_res_07a_r` | `nm_21_druglab_intact_int` |
| `0x12A9B0BA` | Vice City Pawn: door | NE 3rd Ave, Crosstown | -679.90 1177.61 2.34 | `prop_am_door_comind_07a_l` |  |
| `0x33C55989` | Vice City Pawn: door | NE 3rd Ave, Crosstown | -671.69 1182.99 2.34 | `prop_am_door_comind_10a_l` |  |
| `0x5E052DEC` | Vice City Pawn: door | NE 3rd Ave, Crosstown | -673.10 1184.41 2.34 | `prop_am_door_comind_10a_r` |  |
| `0x702F6BC8` | Vice City Pawn: door | NE 3rd Ave, Crosstown | -678.49 1176.19 2.34 | `prop_am_door_comind_07a_r` |  |
| `0x9E88BE97` | Xero Gas Station: door | NE 3rd Ave, Crosstown | -689.12 1151.32 2.24 | `prop_am_door_comind_06a_r` |  |
| `0x4C405279` | Lucretia Law Group: door, commercial | NE 3rd St, Downtown | -548.30 188.97 1.56 | `prop_am_door_com_06c_r` |  |
| `0xD844EA50` | Lucretia Law Group: door, commercial | NE 3rd St, Downtown | -550.50 188.97 1.56 | `prop_am_door_com_06c_l` |  |
| `0xABEB4432` | Bayside: gate, wire fence | NE 4th Ave, Bayside | -516.48 1438.27 1.95 | `prop_am_gate_fencewire_01a` |  |
| `0xECB74615` | Bayside: gate, wire fence | NE 4th Ave, Bayside | -510.66 1443.85 2.00 | `prop_am_gate_fencewire_01a` |  |
| `0x2110D4D0` | Jack of Hearts: door | NE 4th Ave, Crosstown | -691.64 1236.16 1.90 | `prop_am_door_comind_08a_r` |  |
| `0x314B0D8F` | Jack of Hearts: door | NE 4th Ave, Crosstown | -690.78 1237.97 1.90 | `prop_am_door_comind_08a_l` |  |
| `0x32383D45` | Jack of Hearts: door | NE 4th Ave, Crosstown | -693.39 1230.28 14.62 | `prop_am_door_comind_01a_l` |  |
| `0x7872DCFB` | Jack of Hearts: door, strip club | NE 4th Ave, Crosstown | -696.53 1192.32 2.62 | `prop_am_door_stripclub_02a_r` |  |
| `0xA82BAD62` | Jack of Hearts: door, strip club | NE 4th Ave, Crosstown | -698.03 1193.02 2.62 | `prop_am_door_stripclub_02a_l` |  |
| `0xAFD1AF16` | Jack of Hearts: door, strip club | NE 4th Ave, Crosstown | -699.89 1193.89 2.62 | `prop_am_door_stripclub_02a_l` |  |
| `0xFED85D72` | Jack of Hearts: door, strip club | NE 4th Ave, Crosstown | -698.39 1193.19 2.62 | `prop_am_door_stripclub_02a_r` |  |
| `0x2D4FD6AD` | Xero Gas Station: door | NE 4th Ave, Crosstown | -699.65 1162.78 2.24 | `prop_am_door_comind_06a_r` |  |
| `0x31662AEF` | Xero Gas Station: door, gas station | NE 4th Ave, Crosstown | -704.54 1151.94 2.23 | `prop_am_door_gasstation_01a_r` |  |
| `0x68B09983` | Xero Gas Station: door, gas station | NE 4th Ave, Crosstown | -705.96 1153.36 2.23 | `prop_am_door_gasstation_01a_l` |  |
| `0x42FC5BBD` | Flat, La Perle: door, house | NE 4th Ave, La Perle | -699.06 1323.18 5.03 | `prop_am_door_res_07a_l` |  |
| `0x15F92366` | Kirkwood Distribution: door | NE 4th Ave, La Perle | -666.42 1339.89 1.61 | `prop_am_door_comind_06a_l` |  |
| `0x774FBB63` | Kirkwood Distribution: door | NE 4th Ave, La Perle | -651.29 1339.79 1.61 | `prop_am_door_comind_06a_l` |  |
| `0x9617EB75` | Kirkwood Distribution: door | NE 4th Ave, La Perle | -687.31 1369.30 2.61 | `prop_am_door_comind_06a_l` |  |
| `0x091B67A5` | Bayside: door, commercial | NE 5th Ave, Bayside | -428.69 1631.12 2.98 | `prop_am_door_com_03a_l` |  |
| `0x5C088D1E` | Bayside: door, commercial | NE 5th Ave, Bayside | -429.70 1629.39 2.98 | `prop_am_door_com_03a_r` |  |
| `0x8AA9F851` | Bayside: door, commercial | NE 5th Ave, Bayside | -431.74 1625.85 2.98 | `prop_am_door_com_03a_r` |  |
| `0xF95155A2` | Bayside: door, commercial | NE 5th Ave, Bayside | -430.74 1627.58 2.98 | `prop_am_door_com_03a_l` |  |
| `0x00FA0186` | Parking Lot: door, commercial | NE 5th Ave, Bayside | -439.42 1619.24 3.04 | `prop_am_door_com_03a_l` |  |
| `0x6DA35AD7` | Parking Lot: door, commercial | NE 5th Ave, Bayside | -440.42 1617.51 3.04 | `prop_am_door_com_03a_r` |  |
| `0x520DFD3A` | Stockyard: gate, security | NE 5th Ave, Stockyard | -379.09 1738.06 2.13 | `prop_am_gate_security_06a` |  |
| `0x3563F143` | Vice Vinyl: door | NE 5th Ave, Stockyard | -381.46 1689.49 6.18 | `prop_am_door_comind_01a_l` |  |
| `0x726D395C` | NINE1NINE: door, Nine1Nine | NE 6th St, Crosstown | -671.38 473.56 2.63 | `prop_am_door_nine1nine_01b_l` |  |
| `0x868DE19D` | NINE1NINE: door, Nine1Nine | NE 6th St, Crosstown | -671.56 475.56 2.63 | `prop_am_door_nine1nine_01b_r` |  |
| `0x653FD733` | Lombank: door, 1.1 m | NE Vice Ct, Downtown | -593.31 -294.13 2.44 | `mint_door_36a_1m1_of_r` |  |
| `0xF7000C4A` | Lombank: door, reinforced | NE Vice Ct, Downtown | -592.06 -287.88 2.44 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x62568239` | House, La Perle: door, house | NW 10th Ave, La Perle | -871.28 1580.87 4.21 | `prop_am_door_res_02a_r` |  |
| `0xE3D40532` | House, La Perle: door, house | NW 10th Ave, La Perle | -862.33 1576.57 4.21 | `prop_am_door_res_02a_l` |  |
| `0x129A252B` | San4San Stash House: door, house | NW 10th Ave, La Perle | -782.51 1716.31 4.85 | `prop_am_door_res_01a_r` |  |
| `0xAC161BCE` | San4San Stash House: door, house | NW 10th Ave, La Perle | -791.91 1714.39 4.85 | `prop_am_door_res_04a_l` |  |
| `0xCBE0ECB6` | San4San Stash House: door, house | NW 10th Ave, La Perle | -786.87 1704.35 4.85 | `prop_am_door_res_04a_l` |  |
| `0x44CECA9D` | Rockridge: gate, wire fence | NW 10th Ave, Rockridge | -1209.51 1085.86 4.56 | `prop_am_gate_fencewire_01a` |  |
| `0x0AFD13D2` | House, La Perle: door, house | NW 11th Pl, La Perle | -1127.25 1355.43 4.46 | `prop_am_door_res_02a_r` |  |
| `0x3C37F647` | House, La Perle: door, house | NW 11th Pl, La Perle | -1118.27 1358.43 4.46 | `prop_am_door_res_02a_l` |  |
| `0x5AB9CCCF` | La Perle: chain-link gate | NW 11th Pl, La Perle | -1081.24 1430.58 3.72 | `prop_am_gate_fencechainlink_06b` |  |
| `0x6958F5E2` | La Perle: door, construction site | NW 11th Pl, La Perle | -1116.37 1469.97 4.26 | `prop_am_door_construction_01a_l` |  |
| `0x64C63C8E` | La Perle: gate, fence, wire | NW 11th Pl, La Perle | -1123.14 1454.45 4.05 | `prop_am_gate_fence_wire_03a_l` |  |
| `0x600E1A35` | La Perle: gate, wire fence | NW 11th Pl, La Perle | -1131.62 1454.56 4.09 | `prop_am_gate_fencewire_01a` |  |
| `0x93AAB624` | La Perle: gate, wire fence | NW 11th Pl, La Perle | -1156.63 1335.19 4.33 | `prop_am_gate_fencewire_01a` |  |
| `0xB8267F1B` | La Perle: gate, wire fence | NW 11th Pl, La Perle | -1156.35 1327.09 4.33 | `prop_am_gate_fencewire_01a` |  |
| `0xDCD793C2` | La Perle: gate, wire fence | NW 11th Pl, La Perle | -1139.69 1454.91 4.09 | `prop_am_gate_fencewire_01a` |  |
| `0x7F9A5C7D` | Synthetics Lab: door, trailer, truck | NW 11th Pl, La Perle | -1180.67 1345.39 4.91 | `prop_am_door_trailer_truck_01a_r` | `sn_14_druglab_intact_int` |
| `0x9C031556` | Synthetics Lab: door, trailer, truck | NW 11th Pl, La Perle | -1185.99 1340.20 4.91 | `prop_am_door_trailer_truck_01a_l` | `sn_14_druglab_intact_int` |
| `0x5033BF67` | La Perle: gate, wire fence | NW 11th St, La Perle | -1176.18 1305.21 4.53 | `prop_am_gate_fencewire_01a` |  |
| `0xD7E04EBA` | La Perle: gate, wire fence | NW 11th St, La Perle | -1168.10 1305.06 4.53 | `prop_am_gate_fencewire_01a` |  |
| `0x00857B7C` | Rockridge: chain-link gate | NW 11th St, Rockridge | -1226.82 1282.33 4.31 | `prop_am_gate_fencechainlink_06a` |  |
| `0x173BD910` | Rockridge: fence, rail, gate | NW 11th St, Rockridge | -1292.68 1222.44 3.28 | `prop_am_fence_rail_gate_03a_nc` |  |
| `0x91F3815C` | Rockridge: fence, rail, gate | NW 11th St, Rockridge | -1292.68 1216.41 3.30 | `prop_am_fence_rail_gate_03a_nc` |  |
| `0x07CBDB5B` | Salton: door | NW 12th Ave, Salton | -1777.56 473.00 3.53 | `prop_am_door_comind_06a_l` |  |
| `0x94705272` | Salton: gate, fence, wire | NW 12th Ave, Salton | -1775.68 449.03 14.02 | `prop_am_gate_fence_wire_02a` | `0x780c9bb8f87f8852` |
| `0xF0EE4A7D` | Salton: gate, fence, wire | NW 12th Ave, Salton | -1778.34 448.79 14.02 | `prop_am_gate_fence_wire_02a` | `0x780c9bb8f87f8852` |
| `0x9F4299DF` | Synthetics Lab: roller door, 3 × 2.7 m | NW 12th Ave, Salton | -1864.38 491.59 2.39 | `prop_am_door_roller_02a_3mx2m7xm5_pl` | `id_16_druglab_intact_int` |
| `0x703D17FF` | House, La Perle: door, house | NW 12th St, La Perle | -867.97 1527.22 3.60 | `prop_am_door_res_02a_r` |  |
| `0x82C7BD14` | House, La Perle: door, house | NW 12th St, La Perle | -863.70 1536.15 3.60 | `prop_am_door_res_02a_r` |  |
| `0xD0395473` | Zak's Liquor: door, house | NW 13th St, La Perle | -748.21 1779.40 3.49 | `prop_am_door_res_07a_l` |  |
| `0x19BFB832` | Delgado & Sons: door | NW 14th Ave, Salton | -1842.91 364.55 2.35 | `prop_am_door_tw4_26_01a_l` |  |
| `0x613BBAAF` | Lowballers Customs: door | NW 15th Ave, Salton | -2257.54 282.34 2.47 | `prop_am_door_comind_02a_r` |  |
| `0x6ACED306` | Lowballers Customs: door, commercial | NW 15th Ave, Salton | -2232.96 295.98 2.48 | `prop_am_door_com_01a_l` |  |
| `0x7AEB72BF` | Lowballers Customs: door, commercial | NW 15th Ave, Salton | -2234.96 295.82 2.48 | `prop_am_door_com_01a_r` |  |
| `0x21755631` | RON Gas Station: door, gas station | NW 15th Ave, Salton | -1977.38 176.49 2.50 | `prop_am_door_gasstation_02a_r` |  |
| `0x7CE58D0C` | RON Gas Station: door, gas station | NW 15th Ave, Salton | -1977.54 178.48 2.50 | `prop_am_door_gasstation_02a_l` |  |
| `0x80E9FA68` | RON Gas Station: door, house | NW 15th Ave, Salton | -1966.66 181.65 2.50 | `prop_am_door_res_07a_r` |  |
| `0x94B7CD29` | Rockridge: chain-link gate | NW 16th St, Rockridge | -1689.24 583.95 2.29 | `prop_am_gate_fencechainlink_01d` |  |
| `0xC674E544` | Xero Gas Station: door, commercial | NW 17th Ave, Salton | -1570.99 -89.64 2.45 | `prop_am_door_com_10a_r` |  |
| `0xC4EDC9E0` | Little Cuba: barrier, train | NW 17th St, Little Cuba | -1534.54 478.26 2.98 | `prop_am_barrier_train_01c` |  |
| `0xDA690F65` | Little Cuba: barrier, train | NW 17th St, Little Cuba | -1527.49 458.56 3.07 | `prop_am_barrier_train_01c` |  |
| `0xE29D4878` | Keep Safe Storage: door | NW 17th St, Salton | -2117.26 343.79 2.57 | `prop_am_door_comind_06a_r` |  |
| `0x3E2EC820` | Salton: door | NW 17th St, Salton | -1769.65 437.00 9.53 | `prop_am_door_comind_06a_r` |  |
| `0x533415C4` | Vice Auto Customs: door | NW 17th St, Salton | -1617.85 400.61 2.35 | `prop_am_door_comind_01a_r` |  |
| `0x9C5E7502` | Vice Auto Customs: door, house | NW 17th St, Salton | -1620.77 410.20 2.35 | `prop_am_door_res_07a_r` |  |
| `0x958AE73A` | Salton: door | NW 18th St, Salton | -1682.97 274.75 3.25 | `prop_am_door_comind_05a_r` |  |
| `0x63CCAEC0` | Salton: roller door, 4 × 4 m | NW 18th St, Salton | -1684.00 276.98 3.25 | `mint_door_roller_08a_4mx4mxm5` |  |
| `0x1837A38C` | The Vault: door | NW 1st Ave, Crosstown | -797.22 486.01 1.98 | `prop_am_door_comind_07a_r` |  |
| `0x1A44A7DA` | The Vault: door | NW 1st Ave, Crosstown | -795.22 486.01 1.98 | `prop_am_door_comind_07a_l` |  |
| `0x05F94CC2` | Richardson Jewelry: door | NW 1st St, Downtown | -712.71 -98.48 2.00 | `prop_am_door_comind_01a_l` |  |
| `0x1E3EA98F` | Euroform Automotive: door, commercial | NW 1st St, Little Cuba | -1164.91 -134.22 0.95 | `prop_am_door_com_03b_r` |  |
| `0xF51DD74E` | Euroform Automotive: door, commercial | NW 1st St, Little Cuba | -1166.90 -134.22 0.95 | `prop_am_door_com_03b_l` |  |
| `0x39B78915` | Xero Gas Station: door, narrow | NW 20th St, Salton | -1558.61 -84.88 2.44 | `prop_am_door_comind_03a_nrrw_r` |  |
| `0x9290BACE` | Xero Gas Station: door, narrow | NW 20th St, Salton | -1557.67 -86.24 2.44 | `prop_am_door_comind_03a_nrrw_l` |  |
| `0x8F491CC2` | Synthetics Lab: door, trailer, truck | NW 22nd Pl, Balsero | -2675.39 546.61 3.03 | `prop_am_door_trailer_truck_01a_l` | `id_12_druglab_intact_int` |
| `0xB9737116` | Synthetics Lab: door, trailer, truck | NW 22nd Pl, Balsero | -2678.92 540.05 3.03 | `prop_am_door_trailer_truck_01a_l` | `id_12_druglab_intact_int` |
| `0x9A353E25` | Hugo's Quick-Mart: door, commercial | NW 2nd Ave, Crosstown | -884.22 890.13 2.53 | `prop_am_door_com_09c_l` |  |
| `0x2A22AD40` | Hugo's Quick-Mart: door, narrow | NW 2nd Ave, Crosstown | -892.75 881.44 2.53 | `prop_am_door_comind_03a_nrrw_r` |  |
| `0x568F0604` | Hugo's Quick-Mart: door, narrow | NW 2nd Ave, Crosstown | -894.18 882.26 2.53 | `prop_am_door_comind_03a_nrrw_l` |  |
| `0x1C7EC5DF` | Rideout Customs: door, commercial | NW 2nd Ave, Crosstown | -864.85 964.32 2.00 | `prop_am_door_com_15a_l` |  |
| `0x8C5D25DA` | Rideout Customs: door, commercial | NW 2nd Ave, Crosstown | -863.44 965.73 2.00 | `prop_am_door_com_15a_r` |  |
| `0xA6F19110` | Little Cuba: door, house | NW 3rd Ave, Little Cuba | -1050.60 -55.52 2.22 | `prop_am_door_res_01a_r` |  |
| `0x2202F333` | Little Cuba: gate, fence, wire | NW 3rd Ave, Little Cuba | -1126.46 378.92 2.17 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x07CB8432` | Storage unit, Little Cuba: door | NW 3rd Ave, Little Cuba | -1131.76 400.57 2.92 | `prop_am_door_comind_08a_l` |  |
| `0x7BDFFA60` | Storage unit, Little Cuba: door | NW 3rd Ave, Little Cuba | -1135.02 380.48 2.74 | `prop_am_door_comind_10a_l` |  |
| `0x81AC062C` | Storage unit, Little Cuba: door | NW 3rd Ave, Little Cuba | -1133.02 380.48 2.74 | `prop_am_door_comind_10a_r` |  |
| `0x9F22E45F` | Storage unit, Little Cuba: door | NW 3rd Ave, Little Cuba | -1128.09 392.01 2.74 | `prop_am_door_comind_02a_r` |  |
| `0xF95177B1` | Storage unit, Little Cuba: door | NW 3rd Ave, Little Cuba | -1133.76 400.57 2.92 | `prop_am_door_comind_08a_r` |  |
| `0x36632799` | Synthetics Lab: door, house | NW 3rd Ave, Little Cuba | -1034.89 92.69 2.73 | `prop_am_door_res_01a_l` | `ss_24_druglab_intact_int` |
| `0x4BC08170` | Downtown: door | NW 3rd St, Downtown | -704.08 146.22 48.02 | `prop_am_door_comind_06a_r` |  |
| `0x860EF60C` | Downtown: door, commercial | NW 3rd St, Downtown | -704.10 150.42 37.00 | `prop_am_door_com_03b_r` |  |
| `0xBDDDE5A5` | Downtown: door, commercial | NW 3rd St, Downtown | -704.10 152.42 37.00 | `prop_am_door_com_03b_l` |  |
| `0xDAFCCD64` | Little Cuba: door | NW 3rd St, Little Cuba | -1153.63 15.47 0.43 | `prop_am_door_comind_05a_l` |  |
| `0x61D88C36` | Little Cuba: door, 1.1 m | NW 3rd St, Little Cuba | -1172.32 17.47 0.26 | `mint_door_07a_1m1_xx_b` |  |
| `0x1280B78E` | Roof access, Little Cuba: door | NW 3rd St, Little Cuba | -880.00 70.62 151.98 | `prop_am_door_comind_10a_r` |  |
| `0x8CB42BF7` | Roof access, Little Cuba: door | NW 3rd St, Little Cuba | -879.98 72.61 151.98 | `prop_am_door_comind_10a_l` |  |
| `0x7EBEC427` | Euroform Automotive: door, commercial | NW 4th Ave, Little Cuba | -1175.14 -112.06 0.95 | `prop_am_door_com_03b_r` |  |
| `0x95D07246` | Euroform Automotive: door, commercial | NW 4th Ave, Little Cuba | -1175.14 -110.07 0.95 | `prop_am_door_com_03b_l` |  |
| `0x8268B86B` | Fast Cash: door | NW 4th Ave, Little Cuba | -1168.82 227.20 1.58 | `prop_am_door_comind_04a_l` |  |
| `0x4DDC4F53` | Fast Cash: door, commercial | NW 4th Ave, Little Cuba | -1193.15 226.50 0.58 | `prop_am_door_com_03b_l` |  |
| `0x680F03BC` | Fast Cash: door, commercial | NW 4th Ave, Little Cuba | -1192.79 224.53 0.58 | `prop_am_door_com_03b_r` |  |
| `0xA8D23D9A` | Flat, Little Cuba: door, house | NW 4th Ave, Little Cuba | -1163.24 -219.61 5.08 | `prop_am_door_res_07a_r` |  |
| `0x12BF4A3C` | Little Cuba: door, commercial | NW 4th Ave, Little Cuba | -1297.59 441.82 5.36 | `prop_am_door_com_03b_r` |  |
| `0x2279E9B1` | Little Cuba: door, commercial | NW 4th Ave, Little Cuba | -1303.72 452.22 5.35 | `prop_am_door_com_03f_l` |  |
| `0x48F9B678` | Little Cuba: door, commercial | NW 4th Ave, Little Cuba | -1299.56 441.47 5.36 | `prop_am_door_com_03b_l` |  |
| `0xD96CFB6A` | Payday Loans Store: door, 1.1 m | NW 4th Ave, Little Cuba | -1288.03 451.99 5.36 | `mint_door_36a_1m1_st_b` |  |
| `prop_am_door_com_03g_l` | Rosita's Cuban Cafe: door, commercial | NW 4th Ave, Little Cuba | -1289.10 401.34 1.26 | `prop_am_door_com_03g_l` |  |
| `0xBF154A87` | Tropik Haze: door, commercial | NW 4th Ave, Little Cuba | -1213.60 83.12 0.11 | `prop_am_door_com_01a_l` |  |
| `0xDB940388` | Tropik Haze: door, commercial | NW 4th Ave, Little Cuba | -1213.60 85.12 0.11 | `prop_am_door_com_01a_r` |  |
| `0x0B8082C0` | C. S. Shipping Co.: door | NW 4th Ave, Rockridge | -1505.88 737.83 3.79 | `prop_am_door_comind_06a_l` |  |
| `0x2D5503FF` | C. S. Shipping Co.: door | NW 4th Ave, Rockridge | -1511.28 725.83 3.19 | `prop_am_door_comind_06a_l` |  |
| `0x593324D8` | C. S. Shipping Co.: door | NW 4th Ave, Rockridge | -1540.66 717.58 3.19 | `prop_am_door_comind_07a_l` |  |
| `0x78BA63E6` | C. S. Shipping Co.: door | NW 4th Ave, Rockridge | -1540.66 719.59 3.19 | `prop_am_door_comind_07a_r` |  |
| `0x8626FE4E` | C. S. Shipping Co.: door | NW 4th Ave, Rockridge | -1505.99 718.78 3.49 | `prop_am_door_comind_07a_l` |  |
| `0xD2A91755` | C. S. Shipping Co.: door | NW 4th Ave, Rockridge | -1505.99 720.78 3.49 | `prop_am_door_comind_07a_r` |  |
| `0x3B447F84` | Peewees: door, Peewees | NW 4th Ave, Rockridge | -1348.74 529.83 1.84 | `prop_am_door_peewees_01a_r` |  |
| `0x65B4545F` | Peewees: door, Peewees | NW 4th Ave, Rockridge | -1349.68 531.60 1.84 | `prop_am_door_peewees_01a_l` |  |
| `0xD438B2A6` | Peewees: door, Peewees | NW 4th Ave, Rockridge | -1340.22 537.97 1.83 | `prop_am_door_peewees_01a_r` |  |
| `0xF9B67DA1` | Peewees: door, Peewees | NW 4th Ave, Rockridge | -1338.45 538.91 1.83 | `prop_am_door_peewees_01a_l` |  |
| `0xDF585B56` | Rockridge: chain-link gate | NW 4th Ave, Rockridge | -1403.88 612.44 2.47 | `prop_am_gate_fencechainlink_02a` |  |
| `0xF4FF2649` | Rockridge: chain-link gate | NW 4th Ave, Rockridge | -1429.45 655.84 2.85 | `prop_am_gate_fencechainlink_02a` |  |
| `0x2CA3F368` | Venture Apts: door, 1.1 m | NW 4th Ave, Rockridge | -1349.97 615.32 26.48 | `mint_door_36a_1m1_st_b` |  |
| `0xCEAFF59C` | Venture Apts: door, 1.1 m | NW 4th Ave, Rockridge | -1349.97 615.32 23.48 | `mint_door_36a_1m1_st_b` |  |
| `0xF47BB9A7` | Venture Apts: door, 1.1 m | NW 4th Ave, Rockridge | -1349.23 614.50 8.48 | `mint_door_36a_1m1_st_b` |  |
| `0xFD3DA3D0` | Venture Apts: door, 1.1 m | NW 4th Ave, Rockridge | -1349.23 614.50 5.48 | `mint_door_36a_1m1_st_b` |  |
| `0x941F298A` | Little Cuba: gate, fence, wire | NW 5th St, Little Cuba | -1122.44 378.92 2.17 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x2B94631E` | Rockridge: door | NW 5th St, Rockridge | -1135.13 758.35 4.35 | `prop_am_door_comind_06a_r` |  |
| `0xB960A90D` | Rockridge: door | NW 5th St, Rockridge | -1071.64 784.72 7.77 | `prop_am_door_comind_05a_l` |  |
| `0x1B035E2C` | W. Thacker Manor: door, house | NW 5th St, Rockridge | -1265.74 836.99 8.89 | `prop_am_door_res_07a_l` |  |
| `0x09C815BE` | Vice City Hospital: door | NW 6th Ave, Rockridge | -1067.07 877.58 17.47 | `prop_am_door_comind_07a_l` |  |
| `0x660FCE4C` | Vice City Hospital: door | NW 6th Ave, Rockridge | -1065.43 878.72 17.47 | `prop_am_door_comind_07a_r` |  |
| `0xE1E2C8C4` | Vice City Hospital: door | NW 6th Ave, Rockridge | -1073.65 888.61 17.47 | `prop_am_door_comind_02a_r` |  |
| `0x710B7813` | Vice City Hospital: door, commercial | NW 6th Ave, Rockridge | -1091.02 926.18 4.95 | `prop_am_door_com_03b_l` |  |
| `0x86992332` | Vice City Hospital: door, commercial | NW 6th Ave, Rockridge | -1089.37 927.31 4.95 | `prop_am_door_com_03b_r` |  |
| `0x655CBADF` | Janjak's Garage: door | NW 7th Ave, Rockridge | -1258.34 1205.33 3.95 | `prop_am_door_comind_01a_r` |  |
| `0xA30FB41B` | Janjak's Garage: door | NW 7th Ave, Rockridge | -1274.81 1205.25 3.95 | `prop_am_door_comind_01a_l` |  |
| `0xF06340C0` | Rockridge: chain-link gate | NW 7th Ave, Rockridge | -1226.90 1276.27 4.31 | `prop_am_gate_fencechainlink_06a` |  |
| `0x8D2FFABE` | The Vault: door | NW 7th St, Crosstown | -753.21 486.84 1.98 | `prop_am_door_comind_07a_r` |  |
| `0xD8C811E9` | The Vault: door | NW 7th St, Crosstown | -753.21 484.84 1.98 | `prop_am_door_comind_07a_l` |  |
| `0x870054F2` | La Perle: gate, wire fence | NW 8th Ave, La Perle | -1157.80 1275.51 4.53 | `prop_am_gate_fencewire_01a` |  |
| `0x92F7A1C9` | La Perle Coin Laundry: door, house | NW 8th Ave, Rockridge | -1178.78 1191.85 3.90 | `prop_am_door_res_07a_r` |  |
| `0x84E97224` | Rockridge: compound gate | NW 8th Ave, Rockridge | -1116.80 1201.43 4.33 | `prop_am_gate_compound_02b_l` |  |
| `0xD6CD1DB3` | Rockridge: gate, fence, wire | NW 8th Ave, Rockridge | -1173.34 1237.33 4.37 | `prop_am_gate_fence_wire_02a` | `0x3da9eb3588cae81b` |
| `0xE6FABE0E` | Rockridge: gate, fence, wire | NW 8th Ave, Rockridge | -1165.98 1231.27 4.35 | `prop_am_gate_fence_wire_02a` | `0x3da9eb3588cae81b` |
| `0x82407E42` | Rockridge: roller door, 3.5 × 4 m | NW 8th Ave, Rockridge | -1177.18 1229.26 4.23 | `prop_am_door_roller_02a_3m5x4mxm5_gr_02` |  |
| `0x4B529080` | White Sand Pawn: door, house | NW 8th Ave, Rockridge | -1179.82 1105.35 4.32 | `prop_am_door_res_07a_l` |  |
| `0xDD778DC4` | Fence, La Perle: door, house | NW 8th Pl, La Perle | -812.60 1420.13 6.06 | `prop_am_door_res_07a_r` |  |
| `0x12A1B6BB` | House, La Perle: door, house | NW 8th Pl, La Perle | -773.56 1479.61 2.94 | `prop_am_door_res_01a_r` |  |
| `0x382E81D4` | House, La Perle: door, house | NW 8th Pl, La Perle | -777.83 1470.68 2.95 | `prop_am_door_res_01a_r` |  |
| `0xA11018EE` | Edin 99 Dollar Store: door | NW 8th Pl, Rockridge | -1186.37 685.66 2.88 | `prop_am_door_comind_02a_l` |  |
| `0x03105913` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1316.17 649.18 8.48 | `mint_door_36a_1m1_st_b` |  |
| `0x3257F29A` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1342.95 624.94 26.48 | `mint_door_26a_1m1_fr_b` |  |
| `0x4F46DA09` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1316.17 649.18 11.48 | `mint_door_36a_1m1_st_b` |  |
| `0x516870AF` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1316.17 649.18 26.48 | `mint_door_36a_1m1_st_b` |  |
| `0x51CD214A` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1301.54 659.26 5.48 | `mint_door_36a_1m1_st_b` |  |
| `0x536098D5` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1301.54 659.26 8.48 | `mint_door_36a_1m1_st_b` |  |
| `0x627026DA` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1301.53 659.26 23.48 | `mint_door_36a_1m1_st_b` |  |
| `0x67667372` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1316.17 649.18 2.48 | `mint_door_36a_1m1_st_b` |  |
| `0x690F49DF` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1301.54 659.26 2.48 | `mint_door_36a_1m1_st_b` |  |
| `0x6A7F6520` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1334.85 632.23 26.48 | `mint_door_26a_1m1_fr_b` |  |
| `0x79AF8380` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1301.53 659.26 26.48 | `mint_door_07a_1m1_xx_b` |  |
| `0xADF51B68` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1316.17 649.18 5.48 | `mint_door_36a_1m1_st_b` |  |
| `0xCE175F6B` | Venture Apts: door, 1.1 m | NW 8th Pl, Rockridge | -1316.17 649.18 23.48 | `mint_door_36a_1m1_st_b` |  |
| `0x7FA0BEC2` | Venture Apts: door, commercial | NW 8th Pl, Rockridge | -1323.68 648.77 2.48 | `prop_am_door_com_04a_r` |  |
| `0xC3633A16` | Venture Apts: door, commercial | NW 8th Pl, Rockridge | -1322.20 650.10 2.48 | `prop_am_door_com_04a_l` |  |
| `0x94143136` | Venture Apts: door, commercial, narrow | NW 8th Pl, Rockridge | -1314.67 640.61 2.48 | `prop_am_door_com_06a_nrrw_r` |  |
| `0xA7B7F348` | Venture Apts: door, commercial, narrow | NW 8th Pl, Rockridge | -1315.90 639.50 2.48 | `prop_am_door_com_06a_nrrw_l` |  |
| `0x1C57EEC3` | Venture Apts: door, house | NW 8th Pl, Rockridge | -1299.96 659.38 26.48 | `prop_am_door_res_07a_l` |  |
| `0x2928B523` | Venture Apts: door, house | NW 8th Pl, Rockridge | -1299.96 659.38 23.48 | `prop_am_door_res_07a_l` |  |
| `0x2E93CB03` | Venture Apts: door, house | NW 8th Pl, Rockridge | -1299.96 659.38 8.48 | `prop_am_door_res_07a_l` |  |
| `0x3C59E68F` | Venture Apts: door, house | NW 8th Pl, Rockridge | -1299.96 659.38 5.48 | `prop_am_door_res_07a_l` |  |
| `0xC4D7D9B5` | Venture Apts: door, house | NW 8th Pl, Rockridge | -1319.51 659.60 2.48 | `prop_am_door_res_07a_l` |  |
| `0x66F63664` | Venture Apts: door, narrow | NW 8th Pl, Rockridge | -1305.15 655.64 30.48 | `prop_am_door_comind_03a_nrrw_r` |  |
| `0x98F81A6B` | Venture Apts: door, narrow | NW 8th Pl, Rockridge | -1306.24 656.87 30.48 | `prop_am_door_comind_03a_nrrw_l` |  |
| `0x5915C24D` | Venture Apts: door, peephole | NW 8th Pl, Rockridge | -1325.11 640.99 26.48 | `prop_am_door_peephole_01a_r` |  |
| `0x3742D79F` | Big House Storage: door | NW 8th St, Crosstown | -621.03 710.71 30.14 | `prop_am_door_comind_01a_l` |  |
| `0x2203CD51` | Big House Storage: door, commercial | NW 8th St, Crosstown | -611.50 739.49 2.08 | `prop_am_door_com_03b_r` |  |
| `0xEC1FE14E` | Big House Storage: door, commercial | NW 8th St, Crosstown | -609.50 739.49 2.08 | `prop_am_door_com_03b_l` |  |
| `0x1484315D` | Crosstown: door | NW 8th St, Crosstown | -652.86 665.49 10.86 | `prop_am_door_comind_05a_l` |  |
| `0x8A4A85A7` | Globe Oil: door | NW 8th St, Crosstown | -770.07 654.30 2.13 | `prop_am_door_comind_05a_r` |  |
| `0x55CCE00F` | Globe Oil: door, commercial | NW 8th St, Crosstown | -762.40 662.30 2.13 | `prop_am_door_com_09c_l` |  |
| `0x700FBB42` | Augie's Accounting: door, commercial | NW 8th St, Rockridge | -1050.87 758.11 3.75 | `prop_am_door_com_03f_r` |  |
| `0x6B4A1E07` | Synthetics Lab: roller door, 3 × 2.7 m | NW 9th Ave, Crosstown | -909.87 912.73 3.50 | `prop_am_door_roller_02a_3mx2m7xm5_pl` | `sn_35_druglab_intact_int` |
| `0x30D3147A` | Flat, La Perle: door, house | NW 9th Ave, La Perle | -837.63 1447.64 2.98 | `prop_am_door_res_07a_r` |  |
| `0x167B2E04` | Vice City Hospital: door | NW 9th Ave, Rockridge | -1033.41 912.65 17.47 | `prop_am_door_comind_07a_l` |  |
| `0x735CE7C6` | Vice City Hospital: door | NW 9th Ave, Rockridge | -1032.49 914.42 17.47 | `prop_am_door_comind_07a_r` |  |
| `0x3D08C7B5` | Crosstown: chain-link gate | NW 9th St, Crosstown | -913.54 861.28 2.64 | `prop_am_gate_fencechainlink_01e` |  |
| `0x7EC46FE8` | Crosstown: chain-link gate | NW 9th St, Crosstown | -807.95 866.80 2.03 | `prop_am_gate_fencechainlink_02a_nc` |  |
| `0xE5659870` | Crosstown: chain-link gate | NW 9th St, Crosstown | -910.16 861.18 2.65 | `prop_am_gate_fencechainlink_01e` |  |
| `0x38A96B60` | Crosstown: gate, wire fence | NW 9th St, Crosstown | -931.22 836.96 2.12 | `prop_am_gate_fencewire_01d_l` |  |
| `0x83F581FB` | Crosstown: gate, wire fence | NW 9th St, Crosstown | -927.20 836.97 2.11 | `prop_am_gate_fencewire_01d_r` |  |
| `0x53842663` | Rewind Video: door | NW 9th St, Rockridge | -1413.28 832.96 2.73 | `prop_am_door_comind_06a_r` |  |
| `0xA6D2A3C8` | Rewind Video: door | NW 9th St, Rockridge | -1403.92 830.68 2.73 | `prop_am_door_comind_06a_r` |  |
| `0xD40BFE3A` | Rewind Video: door | NW 9th St, Rockridge | -1382.11 832.13 2.73 | `prop_am_door_comind_06a_r` |  |
| `0x933BE072` | Rockridge: chain-link gate | NW 9th St, Rockridge | -1648.57 863.36 2.71 | `prop_am_gate_fencechainlink_01d` |  |
| `0xD8FBA8C8` | Rockridge: door, house | NW 9th St, Rockridge | -1188.45 830.81 4.92 | `prop_am_door_res_01a_r` |  |
| `0xE85FA8FC` | Synthetics Lab: door, house | NW 9th St, Rockridge | -1087.10 796.74 3.78 | `prop_am_door_res_01a_l` | `sn_39_druglab_intact_int` |
| `0x2E6DB51A` | Garage, Nehrling River: door, barn | Nehrling River | -5115.82 478.81 13.24 | `prop_am_door_barn_02a_r` |  |
| `0x9DA79388` | Garage, Nehrling River: door, barn | Nehrling River | -5114.65 482.10 13.25 | `prop_am_door_barn_02a_l` |  |
| `0xB779BA26` | Garage, Nehrling River: door, house | Nehrling River | -5109.66 481.43 13.19 | `prop_am_door_res_16a_r` |  |
| `0xA6180845` | House, Nehrling River: door, house | Nehrling River | -5161.65 459.41 15.22 | `prop_am_door_res_01a_l` |  |
| `0x000A4A90` | Rialto Islands: door, commercial | Neptune Cir, Rialto Islands | 562.30 1420.89 2.20 | `prop_am_door_com_17b_l` |  |
| `0x3F6DDF0E` | Rialto Islands: door, commercial | Neptune Cir, Rialto Islands | 562.82 1418.95 2.20 | `prop_am_door_com_17b_r` |  |
| `0x0501CABE` | Mansion, Vespucci Island: door, 1.1 m | Neptune Cir, Vespucci Island | 497.16 1209.14 5.90 | `mint_door_41a_1m1_fo_b` |  |
| `0x939B73E6` | Mansion, Vespucci Island: door, commercial | Neptune Cir, Vespucci Island | 496.28 1213.27 1.90 | `prop_am_door_com_17b_l` |  |
| `0x0955A054` | Vespucci Island: gate, house | Neptune Cir, Vespucci Island | 510.50 1219.53 1.32 | `prop_am_gate_res_42d` |  |
| `0x6E1EE17B` | Vespucci Island: gate, house | Neptune Cir, Vespucci Island | 508.37 1225.91 1.39 | `prop_am_gate_res_42c` |  |
| `0x43CC817D` | Capri: door | North Cunningham Dr, Capri | -6990.59 215.21 18.03 | `prop_am_door_ky35_01a_r` |  |
| `0x71B6DD51` | Capri: door, house | North Cunningham Dr, Capri | -6988.60 208.05 14.03 | `prop_am_door_res_02a_l` |  |
| `0x31F8EB6D` | Gibson Brothers Bank: door | North Cunningham Dr, Capri | -6932.26 288.01 13.34 | `prop_am_door_comind_06a_r` |  |
| `0xCEDBA530` | Gibson Brothers Bank: door | North Cunningham Dr, Capri | -6941.73 295.91 16.81 | `prop_am_door_comind_06a_r` |  |
| `0x403387E2` | Gibson Brothers Bank: door, commercial, narrow | North Cunningham Dr, Capri | -6930.99 280.90 13.35 | `prop_am_door_com_07a_nrrw_l` |  |
| `0x4EAB24D1` | Gibson Brothers Bank: door, commercial, narrow | North Cunningham Dr, Capri | -6933.71 271.51 13.35 | `prop_am_door_com_07a_nrrw_r` |  |
| `0x68E65947` | Gibson Brothers Bank: door, commercial, narrow | North Cunningham Dr, Capri | -6935.28 271.00 13.35 | `prop_am_door_com_07a_nrrw_l` |  |
| `0xADEEE357` | Gibson Brothers Bank: door, commercial, narrow | North Cunningham Dr, Capri | -6931.19 282.53 13.35 | `prop_am_door_com_07a_nrrw_r` |  |
| `0x7AC2FD00` | Gibson Brothers Bank: door, reinforced | North Cunningham Dr, Capri | -6940.07 279.99 13.35 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x050C1194` | Gibson Brothers Bank: door, reinforced, narrow | North Cunningham Dr, Capri | -6941.69 293.66 12.45 | `prop_am_door_reinforced_nrrw_01a_r` |  |
| `0x17B9B6EF` | Gibson Brothers Bank: door, reinforced, narrow | North Cunningham Dr, Capri | -6941.88 295.29 12.45 | `prop_am_door_reinforced_nrrw_01a_l` |  |
| `0x48990392` | Crosstown: gate, wire fence | North Vice Ave, Crosstown | -767.58 869.59 2.70 | `prop_am_gate_fencewire_01c_nc` |  |
| `0x2C935AD5` | Dolos Exotic Rental: door | North Vice Ave, Crosstown | -800.12 880.70 2.15 | `prop_am_door_comind_06a_r` |  |
| `0x81E964B0` | Dolos Exotic Rental: door | North Vice Ave, Crosstown | -786.07 877.35 2.15 | `prop_am_door_comind_06a_r` |  |
| `0x21223860` | House, Little Cuba: door, house | Northbrook Dr, Little Cuba | -1251.99 -84.62 2.64 | `prop_am_door_res_07a_r` |  |
| `0x30CF57BA` | House, Little Cuba: door, house | Northbrook Dr, Little Cuba | -1247.35 -75.90 2.64 | `prop_am_door_res_07a_r` |  |
| `0xBA8AEB33` | House, Little Cuba: door, house | Northbrook Dr, Little Cuba | -1256.72 -80.85 2.64 | `prop_am_door_res_07a_l` |  |
| `0x38B815F5` | Little Cuba: door | Northbrook Dr, Little Cuba | -1339.51 438.42 1.24 | `prop_am_door_comind_05a_r` |  |
| `0x6878389D` | Warehouse, Little Cuba: door | Northbrook Dr, Little Cuba | -1430.74 175.57 2.16 | `prop_am_door_comind_06a_r` |  |
| `0xDFC5B4B5` | Warehouse, Little Cuba: door | Northbrook Dr, Little Cuba | -1412.11 187.63 1.56 | `prop_am_door_comind_06a_r` |  |
| `0x966AFE56` | Parlor Apts: door, 1.1 m | Northbrook Dr, Rockridge | -1327.99 721.22 3.74 | `mint_door_07a_1m1_xx_b` |  |
| `0xA564182C` | Parlor Apts: door, 1.1 m | Northbrook Dr, Rockridge | -1331.77 698.32 3.74 | `mint_door_07a_1m1_xx_b` |  |
| `0xCE5CC7CC` | Parlor Apts: door, 1.1 m | Northbrook Dr, Rockridge | -1321.97 737.29 3.74 | `mint_door_07b_1m1_xx_b` |  |
| `0xFD27F870` | Parlor Apts: door, 1.1 m | Northbrook Dr, Rockridge | -1332.58 709.04 3.74 | `mint_door_26a_1m1_fr_b` |  |
| `0x3DE2F400` | Parlor Apts: door, commercial | Northbrook Dr, Rockridge | -1330.96 730.43 3.74 | `prop_am_door_com_04a_l` |  |
| `0xB8BD156D` | Parlor Apts: door, commercial | Northbrook Dr, Rockridge | -1331.48 728.50 3.74 | `prop_am_door_com_04a_r` |  |
| `0x2490439D` | Parlor Apts: door, commercial, narrow | Northbrook Dr, Rockridge | -1319.89 724.95 3.74 | `prop_am_door_com_06a_nrrw_l` |  |
| `0xCA79916D` | Parlor Apts: door, commercial, narrow | Northbrook Dr, Rockridge | -1319.47 726.54 3.74 | `prop_am_door_com_06a_nrrw_r` |  |
| `0xA78A5775` | Parlor Apts: door, house | Northbrook Dr, Rockridge | -1338.73 683.73 3.74 | `prop_am_door_res_07a_r` |  |
| `0x56506BC0` | Salon Belle: door, commercial | Northbrook Dr, Rockridge | -1305.94 814.51 5.54 | `prop_am_door_com_03f_r` |  |
| `0x42A9CDBA` | ShoreFront: door | Northbrook Dr, Rockridge | -1361.45 814.43 3.66 | `prop_am_door_comind_05a_l` |  |
| `0x1D62807E` | Apartment building, Washington Island: door | Northside Ave, Washington Island | 1496.48 2654.07 130.06 | `prop_am_door_ss09_01a_r` |  |
| `0x08F49FD8` | Doigt d'Or: door, 1.1 m | Ocean Beach | 2033.45 1135.55 26.76 | `mint_door_41a_1m1_xx_b` |  |
| `0x37487C7F` | Doigt d'Or: door, 1.1 m | Ocean Beach | 2033.45 1140.05 26.76 | `mint_door_41a_1m1_xx_b` |  |
| `0x6136F3D4` | Raul's Houseboat: door | Ocean Beach | 1304.85 -43.59 1.31 | `prop_am_door_dn_14_01b_dmgd_l` | `raulshouseboat_02_int` |
| `0x169BBA36` | Elm Row Treatment: door, house | Ocean Sound Rd, Catalan Key | -354.81 -2645.57 2.76 | `prop_am_door_res_13a_l` |  |
| `0x9C514583` | Elm Row Treatment: door, house | Ocean Sound Rd, Catalan Key | -353.51 -2644.55 2.76 | `prop_am_door_res_13a_r` |  |
| `0x08E9AE21` | 247: door | Ocean Sound Rd, Shoeless Keys | -1980.68 -5346.28 5.23 | `prop_am_door_comind_02a_l` |  |
| `0x6C178493` | Shoeless Keys: gate, house | Ocean Sound Rd, Shoeless Keys | -1929.08 -5344.81 4.37 | `prop_am_gate_res_24a_r` |  |
| `0xC7A7BBB2` | Shoeless Keys: gate, house | Ocean Sound Rd, Shoeless Keys | -1926.99 -5341.35 4.37 | `prop_am_gate_res_24a_l` |  |
| `0x2643A847` | Palmer Fisheries: door | Ockola Way, Watson Bay | -5390.33 -3106.96 7.01 | `prop_am_door_comind_10b_l` |  |
| `0xA8E8CC2F` | Palmer Fisheries: door | Ockola Way, Watson Bay | -5387.13 -3118.07 2.91 | `prop_am_door_comind_10b_l` |  |
| `0xA9606365` | Palmer Fisheries: door | Ockola Way, Watson Bay | -5399.15 -3118.31 3.13 | `prop_am_door_comind_10b_l` |  |
| `0xAE7C54CE` | Warehouse, Watson Bay: door | Ockola Way, Watson Bay | -5368.09 -3128.71 3.19 | `prop_am_door_comind_02a_l` |  |
| `0xCE2F3B00` | Warehouse, Watson Bay: door | Ockola Way, Watson Bay | -5358.56 -3121.49 3.18 | `prop_am_door_comind_02a_r` |  |
| `0x0987D71F` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4572.84 -3666.78 10.67 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int8` |
| `0x1025659E` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4588.36 -3660.26 17.28 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int6` |
| `0x1B49FAA3` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4572.84 -3666.79 7.36 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int10` |
| `0x2A5F1555` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4700.68 -3727.54 19.81 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_small_int1` |
| `0x2CC29EE8` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4588.36 -3660.26 20.60 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int3` |
| `0x4A1E589F` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4588.36 -3660.26 13.97 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int7` |
| `0x5BEC7D3B` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4588.37 -3660.26 23.91 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int2` |
| `0x6F1A2236` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4578.74 -3671.74 13.97 | `prefab_am_cargo_ship_doors_01_r` | `sea_city_01_cship_med_int7` |
| `0x8121C7A5` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4588.36 -3660.26 27.24 | `prefab_am_cargo_ship_doors_01` | `sea_city_01_cship_med_int1` |
| `0x9D497E94` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4578.74 -3671.73 17.28 | `prefab_am_cargo_ship_doors_01_r` | `sea_city_01_cship_med_int6` |
| `0xC0384471` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4578.73 -3671.74 23.91 | `prefab_am_cargo_ship_doors_01_r` | `sea_city_01_cship_med_int2` |
| `0xD28E691D` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4578.74 -3671.74 20.60 | `prefab_am_cargo_ship_doors_01_r` | `sea_city_01_cship_med_int3` |
| `0xE6C811F4` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4578.74 -3671.74 27.24 | `prefab_am_cargo_ship_doors_01_r` | `sea_city_01_cship_med_int1` |
| `0xFBDA3C18` | Ship, Off Dalton Island: cargo ship, doors | Off Dalton Island | 4582.47 -3655.31 10.67 | `prefab_am_cargo_ship_doors_01_r` | `sea_city_01_cship_med_int8` |
| `0x159C4763` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2641.26 -4734.82 1.82 | `prop_am_door_com_01a_l` | `tr_sby_01_billionaire_pickup_default` |
| `prop_am_door_com_01a_l` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2645.56 -4723.61 1.81 | `prop_am_door_com_01a_l` | `tr_sby_01_billionaire_pickup_default` |
| `0x72980065` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2653.20 -4733.96 1.82 | `prop_am_door_com_01a_r` | `tr_sby_01_billionaire_pickup_default` |
| `0x88753BDB` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2667.06 -4725.92 1.82 | `prop_am_door_com_01a_r` | `tr_sby_01_billionaire_pickup_default` |
| `0x8A26B2B6` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2651.65 -4722.59 1.81 | `prop_am_door_com_01a_l` | `tr_sby_01_billionaire_pickup_default` |
| `0x945653A5` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2667.17 -4723.92 1.82 | `prop_am_door_com_01a_l` | `tr_sby_01_billionaire_pickup_default` |
| `0xA2A2616D` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2640.66 -4732.91 1.82 | `prop_am_door_com_01a_r` | `tr_sby_01_billionaire_pickup_default` |
| `0xA5398E37` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2660.91 -4731.42 1.81 | `prop_am_door_com_01a_r` | `tr_sby_01_billionaire_pickup_default` |
| `0xC5F7A727` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2655.10 -4733.36 1.82 | `prop_am_door_com_01a_l` | `tr_sby_01_billionaire_pickup_default` |
| `0xE12560BA` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2653.65 -4722.68 1.81 | `prop_am_door_com_01a_r` | `tr_sby_01_billionaire_pickup_default` |
| `0xE86384DA` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2662.79 -4730.74 1.81 | `prop_am_door_com_01a_l` | `tr_sby_01_billionaire_pickup_default` |
| `prop_am_door_com_01a_r` | Grassrivers Center: door, commercial | Old Fort Rd, Shoeless Keys | -2647.47 -4723.00 1.81 | `prop_am_door_com_01a_r` | `tr_sby_01_billionaire_pickup_default` |
| `0x72BF6949` | Visitor centre, Shoeless Keys: door, exhibition | Old Fort Rd, Shoeless Keys | -2686.75 -4792.00 1.78 | `prop_am_door_exhibition_centre_01a_l` |  |
| `0xB23C35D8` | Visitor centre, Shoeless Keys: door, exhibition | Old Fort Rd, Shoeless Keys | -2693.10 -4792.27 1.78 | `prop_am_door_exhibition_centre_01a_l` |  |
| `0xBD9D7F04` | Visitor centre, Shoeless Keys: door, exhibition | Old Fort Rd, Shoeless Keys | -2688.74 -4792.09 1.78 | `prop_am_door_exhibition_centre_01a_r` |  |
| `0xC027D1AF` | Visitor centre, Shoeless Keys: door, exhibition | Old Fort Rd, Shoeless Keys | -2695.10 -4792.36 1.78 | `prop_am_door_exhibition_centre_01a_r` |  |
| `0x0A2EF385` | Doigt d'Or: door, 1 m | Oldby Island | 1981.47 1178.12 4.71 | `mint_door_40a_1m_xx_b` |  |
| `0x279F2E65` | Doigt d'Or: door, 1 m | Oldby Island | 1981.47 1180.12 4.71 | `mint_door_40a_1m_xx_b` |  |
| `0x37811A57` | Nightclub, Oldby Island: door | Oldby Island | 1979.15 1189.49 4.12 | `prop_am_door_comind_01a_r` |  |
| `0x6B333F90` | Nightclub, Oldby Island: door | Oldby Island | 2015.51 1198.19 4.72 | `prop_am_door_comind_07a_l` |  |
| `0xD59E5687` | Nightclub, Oldby Island: door | Oldby Island | 2013.51 1198.19 4.72 | `prop_am_door_comind_07a_r` |  |
| `0x232B82A8` | Oldby Island: gate, house | Oldby Island | 2088.20 1585.67 4.75 | `prop_am_gate_res_31b_r` |  |
| `0x66ED76DC` | RON Gas Station: door, narrow | Oleander Blvd, Oldby Island | 1658.01 1733.97 3.22 | `prop_am_door_comind_03a_nrrw_r` |  |
| `0x57341912` | Balsero: barrier, bridge | Omega Pkwy, Balsero | -1858.28 1005.35 13.15 | `prop_am_barrier_bridge_01a_l` |  |
| `0x68216290` | Balsero: barrier, bridge | Omega Pkwy, Balsero | -1931.05 1017.62 13.18 | `prop_am_barrier_bridge_01a_l` |  |
| `0x7D605051` | Balsero: barrier, bridge | Omega Pkwy, Balsero | -1918.53 989.23 13.14 | `prop_am_barrier_bridge_01a_r` |  |
| `0xC33D265B` | Balsero: barrier, bridge | Omega Pkwy, Balsero | -1859.37 1037.11 13.15 | `prop_am_barrier_bridge_01a_r` |  |
| `0x63BA218F` | Balsero: compound gate | Omega Pkwy, Balsero | -1913.39 966.58 4.61 | `prop_am_gate_compound_02b_r` |  |
| `0xA4A4C5EB` | Balsero: compound gate | Omega Pkwy, Balsero | -1907.63 973.63 4.61 | `prop_am_gate_compound_02b_l` |  |
| `0x37DDE311` | Leonida Auto World: door | Omega Pkwy, Balsero | -2622.71 833.31 2.54 | `prop_am_door_comind_07a_l` |  |
| `0x67214193` | Leonida Auto World: door | Omega Pkwy, Balsero | -2623.85 834.95 2.54 | `prop_am_door_comind_07a_r` |  |
| `0x9818EB0D` | Leonida Auto World: door | Omega Pkwy, Balsero | -2635.83 852.03 2.54 | `prop_am_door_nm01_01a_l` |  |
| `0xF82B62BD` | Leonida Auto World: door | Omega Pkwy, Balsero | -2628.65 841.80 2.54 | `prop_am_door_nm01_01a_l` |  |
| `0x26090CC5` | Bargain World: door, commercial | Orchard Ave, Gellhorn | -6355.34 2776.28 11.36 | `prop_am_door_com_03b_l` |  |
| `0xB054A15E` | Bargain World: door, commercial | Orchard Ave, Gellhorn | -6356.75 2777.69 11.36 | `prop_am_door_com_03b_r` |  |
| `0xDDDE7C2C` | Garage, Gellhorn: door, house | Orchard Ave, Gellhorn | -6417.26 2715.08 8.43 | `prop_am_door_res_16a_r` |  |
| `0x5D25251D` | Gellhorn: door, house | Orchard Ave, Gellhorn | -6507.61 2952.29 4.81 | `prop_am_door_res_07a_r` |  |
| `0xFB2EF14C` | Gellhorn: door, house | Orchard Ave, Gellhorn | -6493.54 2859.76 5.13 | `prop_am_door_res_02a_l` |  |
| `0x58F39041` | Mobile home, Gellhorn: door, house | Orchard Ave, Gellhorn | -6401.48 2742.31 10.12 | `prop_am_door_res_04a_l` |  |
| `0xCF64E1CA` | Port Gellhorn: gate, yard | Orchard Ave, Port Gellhorn | -6505.93 3045.90 3.85 | `prop_am_gate_yard_03b_l` |  |
| `0x24AE93C1` | Garage, Peacock Estates: door, house | Palladia Ln, Peacock Estates | -1099.75 -2782.47 2.02 | `prop_am_door_res_01a_l` |  |
| `0x49D4DADE` | Peacock Estates: door, house | Palladia Ln, Peacock Estates | -1173.54 -2669.57 2.56 | `prop_am_door_res_13a_r` |  |
| `0xD76D760D` | Peacock Estates: door, house | Palladia Ln, Peacock Estates | -1172.48 -2670.84 2.56 | `prop_am_door_res_13a_l` |  |
| `0x0102F9FF` | Peacock Estates: gate, house | Palladia Ln, Peacock Estates | -1120.49 -2790.39 2.01 | `prop_am_gate_res_55a_l` |  |
| `0x326E5CD1` | Peacock Estates: gate, house | Palladia Ln, Peacock Estates | -1122.74 -2795.42 2.01 | `prop_am_gate_res_55a_r` |  |
| `0x37CF1BBF` | Boone Speedway: gate, yard | Palmetto Ave, Boone Speedway | -2927.57 -3399.28 6.22 | `prop_am_gate_yard_03b_l` |  |
| `0x40926852` | Leonida Truck Stop: door | Palmetto Ave, Boone Speedway | -3288.57 -2952.98 8.54 | `prop_am_door_comind_01a_l` |  |
| `0xA9791B16` | Leonida Truck Stop: door, commercial | Palmetto Ave, Boone Speedway | -3275.67 -2943.98 7.94 | `prop_am_door_com_03e_l` |  |
| `0x9BE51345` | Hamlet Police Dept.: door, commercial | Palmetto Ave, Hamlet | -2663.79 -3534.31 13.74 | `prop_am_door_com_03b_l` |  |
| `0xC179DE66` | Hamlet Police Dept.: door, commercial | Palmetto Ave, Hamlet | -2663.56 -3532.32 13.74 | `prop_am_door_com_03b_r` |  |
| `0xE1E67580` | Hamlet Police Dept.: door, commercial | Palmetto Ave, Hamlet | -2653.15 -3535.64 13.74 | `prop_am_door_com_03b_l` |  |
| `0x72A8A697` | Hamlet Police Dept.: door, house | Palmetto Ave, Hamlet | -2620.73 -3529.47 8.60 | `prop_am_door_res_12a_l` |  |
| `0xC65B18B6` | Hamlet Police Dept.: door, house | Palmetto Ave, Hamlet | -2645.75 -3520.09 9.42 | `prop_am_door_res_13a_r` |  |
| `0xE2C4D189` | Hamlet Police Dept.: door, house | Palmetto Ave, Hamlet | -2644.11 -3520.27 9.42 | `prop_am_door_res_13a_l` |  |
| `0x9A8A4D08` | Hamlet Police Dept.: door, metal bars | Palmetto Ave, Hamlet | -2674.41 -3518.53 9.42 | `prop_am_door_metalbars_01a_l` |  |
| `0x72EEBDD8` | Hamlet: gate, security | Palmetto Ave, Hamlet | -2645.39 -3518.35 9.45 | `prop_am_gate_security_06a` |  |
| `0x1FD5F908` | Sequoia Theater: door | Palmetto Ave, Hamlet | -2631.14 -3472.63 9.11 | `prop_am_door_comind_02a_r` |  |
| `0x57928613` | Warehouse, Hamlet: door | Palmetto Ave, Hamlet | -2486.83 -3416.15 8.86 | `prop_am_door_comind_10a_r` |  |
| `0xAC07586C` | Warehouse, Hamlet: door | Palmetto Ave, Hamlet | -2488.82 -3415.98 8.87 | `prop_am_door_comind_10a_l` |  |
| `0x907C4669` | Euroform Automotive: door | Papaya Ln, Little Cuba | -1151.14 -93.91 0.95 | `prop_am_door_comind_06a_l` |  |
| `0x10FEB33B` | Eris: door | Paradiso Cir, Panos Plaza | -220.97 394.98 6.25 | `prop_am_door_comind_10a_r` |  |
| `0x80E092C9` | Eris: door | Paradiso Cir, Panos Plaza | -222.50 396.27 6.25 | `prop_am_door_comind_10a_l` |  |
| `0x07B4DEE3` | Panos Plaza: door | Paradiso Cir, Panos Plaza | -190.35 401.28 6.61 | `prop_am_door_slidingd_01a_l` |  |
| `0xB20CB394` | Panos Plaza: door | Paradiso Cir, Panos Plaza | -190.35 401.28 6.61 | `prop_am_door_slidingd_01a_r` |  |
| `prop_am_door_comind_01a_l` | Panos Plaza: door | Paradiso Cir, Panos Plaza | -221.08 459.47 10.08 | `prop_am_door_comind_01a_l` |  |
| `0x464A3C91` | Utility room, Panos Plaza: door | Paradiso Cir, Panos Plaza | -197.64 457.26 10.11 | `prop_am_door_comind_07a_l` |  |
| `0x69080210` | Utility room, Panos Plaza: door | Paradiso Cir, Panos Plaza | -197.91 459.24 10.11 | `prop_am_door_comind_07a_r` |  |
| `0x7853B9A5` | Gambit Bay: chain-link gate | Peach Palm Dr, Gambit Bay | -2300.89 -5543.48 1.99 | `prop_am_gate_fencechainlink_07a` |  |
| `0x01A426C2` | Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2295.20 -5526.58 2.13 | `prop_am_door_res_04a_l` |  |
| `0xB143B29E` | Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2293.00 -5517.51 2.13 | `prop_am_door_res_04a_l` |  |
| `0xD492178E` | Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2222.22 -5466.28 3.61 | `prop_am_door_res_01a_l` |  |
| `0xECF47D63` | Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2293.00 -5526.58 2.13 | `prop_am_door_res_04a_r` |  |
| `0x9FF5F781` | House, Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2237.49 -5382.13 5.85 | `prop_am_door_res_03b_r` |  |
| `0x1C96ABBD` | Jason's House: door | Peach Palm Dr, Gambit Bay | -2350.58 -5536.57 6.01 | `prop_am_door_ky35_01a_l` | `ky_35_playerhouse_interior` |
| `0xD30762C0` | Jason's House: door, house | Peach Palm Dr, Gambit Bay | -2349.41 -5524.15 1.91 | `prop_am_door_res_01a_l` |  |
| `0xB465D92B` | Mobile home, Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2350.57 -5562.91 3.46 | `prop_am_door_res_04a_l` |  |
| `0xD4BA6618` | Mobile home, Gambit Bay: door, house | Peach Palm Dr, Gambit Bay | -2348.60 -5569.77 3.46 | `prop_am_door_res_04a_l` |  |
| `0x0126BF99` | Residential House: door, house | Peach Palm Dr, Gambit Bay | -2209.84 -5456.19 2.65 | `prop_am_door_res_01a_l` |  |
| `0x8394DCA6` | Residential House: door, house | Peach Palm Dr, Gambit Bay | -2214.65 -5453.42 2.65 | `prop_am_door_res_01a_l` |  |
| `0x02960A8C` | The Rusty Anchor: door, house | Peach Palm Dr, Gambit Bay | -2265.36 -5267.07 2.96 | `prop_am_door_res_12c_r` |  |
| `0x2DD3A8A6` | The Rusty Anchor: door, house | Peach Palm Dr, Gambit Bay | -2246.55 -5273.18 2.96 | `prop_am_door_res_01a_r` |  |
| `0x96B33421` | The Rusty Anchor: door, house | Peach Palm Dr, Gambit Bay | -2264.80 -5265.51 2.96 | `prop_am_door_res_12c_l` |  |
| `0x74797999` | Raul's Houseboat: door | Peacock Bay | -793.57 -1994.66 1.30 | `prop_am_door_dn_14_01b_l` | `raulshouseboat_01_int` |
| `0xAC86663F` | Raul's Houseboat: door | Peacock Bay | -781.36 -1973.40 1.30 | `prop_am_door_dn_14_01b_r` | `raulshouseboat_01_int` |
| `0x16C720C8` | Pelican Valley: chain-link gate | Pelican Valley | -3973.28 -4082.98 1.51 | `prop_am_gate_fencechainlink_04a` |  |
| `0x6B8034B7` | Pelican Valley: door | Pelican Valley | -3999.83 -4131.07 1.13 | `prop_am_door_comind_05a_r` |  |
| `0x04437BBD` | Pelican Valley: gate, fence, wire | Pelican Valley | -3968.53 -4121.78 1.60 | `prop_am_gate_fence_wire_03a_r` |  |
| `0xB363919B` | Research Facility: door, house | Pelican Valley | -3969.12 -4092.07 1.62 | `prop_am_door_res_17a_r` |  |
| `0xFDF17098` | Research Facility: door, house | Pelican Valley | -3953.72 -4093.49 2.42 | `prop_am_door_res_17a_l` |  |
| `0x467A4D25` | St. Vitus Medical: door | Penmarch Isle | 1033.59 2134.37 39.07 | `prop_am_door_comind_10b_l` |  |
| `0xD5626AF7` | St. Vitus Medical: door | Penmarch Isle | 1035.77 2134.66 39.07 | `prop_am_door_comind_10b_r` |  |
| `0x0ED551E5` | St. Vitus Medical: door, commercial, narrow | Penmarch Isle | 1043.02 2083.41 2.03 | `prop_am_door_com_06a_nrrw_r` |  |
| `0x8582BF42` | St. Vitus Medical: door, commercial, narrow | Penmarch Isle | 1043.09 2081.76 2.03 | `prop_am_door_com_06a_nrrw_l` |  |
| `0x8D04EB4B` | Hamlet Police Dept.: door | Penny Bun St, Hamlet | -2678.64 -3540.24 8.22 | `prop_am_door_comind_04a_l` |  |
| `0x19AB0903` | Hamlet Police Dept.: door, commercial | Penny Bun St, Hamlet | -2663.05 -3539.34 9.42 | `prop_am_door_com_03b_l` |  |
| `0x56A2DEFB` | Hamlet Police Dept.: door, commercial | Penny Bun St, Hamlet | -2653.37 -3537.62 13.74 | `prop_am_door_com_03b_r` |  |
| `0xAB7A0737` | Hamlet Police Dept.: door, commercial | Penny Bun St, Hamlet | -2661.06 -3539.56 9.42 | `prop_am_door_com_03b_r` |  |
| `0x39868AFA` | Hamlet Storage: door | Penny Bun St, Hamlet | -2497.23 -3613.37 6.85 | `prop_am_door_comind_02a_l` |  |
| `0x60E8E9A0` | Hamlet Storage: door | Penny Bun St, Hamlet | -2506.36 -3601.33 6.85 | `prop_am_door_comind_02a_l` |  |
| `0x6A6C6104` | Hamlet Storage: door | Penny Bun St, Hamlet | -2508.80 -3603.20 6.85 | `prop_am_door_comind_07a_l` |  |
| `0xC44D1227` | Hamlet Storage: door | Penny Bun St, Hamlet | -2513.20 -3621.38 6.85 | `prop_am_door_comind_02a_r` |  |
| `0xED74670E` | Hamlet Storage: door | Penny Bun St, Hamlet | -2508.89 -3605.20 6.85 | `prop_am_door_comind_07a_r` |  |
| `0x5F74E977` | Hamlet: chain-link gate | Penny Bun St, Hamlet | -2653.11 -3585.81 7.66 | `prop_am_gate_fencechainlink_06a` |  |
| `0xDD4FE52F` | Hamlet: chain-link gate | Penny Bun St, Hamlet | -2647.08 -3586.58 7.68 | `prop_am_gate_fencechainlink_06a` |  |
| `0x7E30628B` | Wyman's Auto Salvage: door | Pigeon Plum Rd, Nehrling River | -5965.33 -183.94 2.08 | `prop_am_door_comind_06a_r` |  |
| `0x1199967A` | Wyman's Auto Salvage: garage door, Wyman | Pigeon Plum Rd, Nehrling River | -5989.32 -172.30 2.04 | `prop_am_door_garage_wyman_01a_l` |  |
| `0x15C9C36A` | Wyman's Auto Salvage: garage door, Wyman | Pigeon Plum Rd, Nehrling River | -5969.44 -185.18 2.03 | `prop_am_door_garage_wyman_01a_r` |  |
| `0x7F61ABFF` | Wyman's Auto Salvage: garage door, Wyman | Pigeon Plum Rd, Nehrling River | -5986.35 -174.22 2.03 | `prop_am_door_garage_wyman_01a_r` |  |
| `0x90E22084` | Wyman's Auto Salvage: garage door, Wyman | Pigeon Plum Rd, Nehrling River | -5980.72 -177.85 2.04 | `prop_am_door_garage_wyman_01a_r` |  |
| `0xF261EBA3` | Wyman's Auto Salvage: garage door, Wyman | Pigeon Plum Rd, Nehrling River | -5972.39 -183.27 2.04 | `prop_am_door_garage_wyman_01a_l` |  |
| `0xFFE60AA7` | Wyman's Auto Salvage: garage door, Wyman | Pigeon Plum Rd, Nehrling River | -5983.66 -175.95 2.04 | `prop_am_door_garage_wyman_01a_l` |  |
| `0xC45BE319` | Ambrosia: door, house | Pine St, Ambrosia | -3078.91 4131.96 24.24 | `prop_am_door_res_01a_r` |  |
| `0x0F73927A` | Garage, Ambrosia: garage door, 3.5 × 3 m | Pine St, Ambrosia | -3084.23 4142.42 27.17 | `prop_am_door_gar_03a_3m5x3mx4m5_break` | `0x157f9f8754fbed88` |
| `0x2D1E90DB` | Recovery Center: door | Pitchpole Rd, Gellhorn Raceway | -7534.91 2020.73 1.78 | `prop_am_door_comind_01a_l` |  |
| `0xEBEFADAD` | Recovery Center: door | Pitchpole Rd, Gellhorn Raceway | -7541.81 2010.76 1.77 | `prop_am_door_comind_10b_r` |  |
| `0xF1F09A80` | Recovery Center: door | Pitchpole Rd, Gellhorn Raceway | -7545.32 2029.16 1.78 | `prop_am_door_comind_01a_r` |  |
| `0xA5CAA5B0` | Brooks Boatworks: door | Port Gellhorn | -6572.44 4344.22 2.10 | `prop_am_door_comind_05a_l` |  |
| `0x81DB3EEA` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6227.45 3652.08 10.38 | `prop_am_gate_fencewire_01a` |  |
| `0x7F651861` | Site office, Port Gellhorn: door | Port Gellhorn | -6520.54 4328.54 5.73 | `prop_am_door_comind_01a_r` |  |
| `0xB7A36843` | Site office, Port Gellhorn: door | Port Gellhorn | -6525.45 4323.76 5.73 | `prop_am_door_comind_01a_r` |  |
| `0x3D110B8F` | Wasteland Off-Road: door | Port Gellhorn | -6308.85 4236.09 22.79 | `prop_am_door_comind_06a_r` |  |
| `0x0AEE271F` | Breakwater Yard: door | Powderhouse Rd, Watson Bay | -5253.07 -3018.19 2.27 | `prop_am_door_comind_04a_r` |  |
| `0x20E5F5C4` | Breakwater Yard: door | Powderhouse Rd, Watson Bay | -5272.98 -3014.88 2.27 | `prop_am_door_comind_06a_r` |  |
| `0xD6B1E15D` | Breakwater Yard: door | Powderhouse Rd, Watson Bay | -5242.56 -3031.30 2.27 | `prop_am_door_comind_06a_r` |  |
| `0xF23B9870` | Breakwater Yard: door | Powderhouse Rd, Watson Bay | -5276.50 -3004.28 2.27 | `prop_am_door_comind_04a_r` |  |
| `0x0EBCEFAF` | Site office, Watson Bay: door | Powerstation Rd, Watson Bay | -4450.10 -3748.05 9.27 | `prop_am_door_comind_04a_l` |  |
| `0x37AC14F7` | Site office, Watson Bay: door | Powerstation Rd, Watson Bay | -4448.31 -3742.33 9.27 | `prop_am_door_comind_04a_l` |  |
| `0x370D4ECF` | Watson Bay: chain-link gate | Powerstation Rd, Watson Bay | -4485.69 -3717.83 2.43 | `prop_am_gate_fencechainlink_06a` |  |
| `0xC162E37C` | Watson Bay: chain-link gate | Powerstation Rd, Watson Bay | -4479.62 -3718.08 2.42 | `prop_am_gate_fencechainlink_06a` |  |
| `0x1238D566` | Capri: door, commercial | Ravella Dr, Capri | -6846.87 -129.86 5.65 | `prop_am_door_com_06d_r` |  |
| `0x837EB7F4` | Capri: door, commercial | Ravella Dr, Capri | -6847.57 -131.74 5.65 | `prop_am_door_com_06d_l` |  |
| `0xD01AE482` | One Stop Liquor: door | Reef St, Key Lento | -3105.03 -6508.28 3.45 | `prop_am_door_comind_02a_r` |  |
| `0x0BC1BE34` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2584.01 4245.53 22.21 | `prop_am_door_res_01a_l` |  |
| `0x0D515FA7` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2640.44 4350.49 22.24 | `prop_am_door_res_01a_r` |  |
| `0x2588537C` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2633.76 4361.01 22.24 | `prop_am_door_res_01a_r` |  |
| `0x2FEE688C` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2628.50 4354.34 22.23 | `prop_am_door_res_03b_r` |  |
| `0x3BB57FD6` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2630.74 4358.59 22.24 | `prop_am_door_res_03b_r` |  |
| `0x40A9925F` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2571.50 4248.33 22.21 | `prop_am_door_res_02a_r` |  |
| `0x525B35C2` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2575.19 4249.99 22.22 | `prop_am_door_res_01a_r` |  |
| `0xAE966E37` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2569.18 4244.06 22.21 | `prop_am_door_res_02a_l` |  |
| `0xB3A0A735` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2587.15 4091.64 22.22 | `prop_am_door_res_01a_r` |  |
| `0xBB953C30` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2580.88 4102.41 22.22 | `prop_am_door_res_01a_r` |  |
| `0xC5A9CB47` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2591.22 4093.39 22.22 | `prop_am_door_res_01a_l` |  |
| `0xD76B6ECA` | House, Ambrosia: door, house | Reservoir St, Ambrosia | -2593.62 4097.55 22.22 | `prop_am_door_res_02a_r` |  |
| `0x212E4199` | Heathcliff Heights: door, narrow | Rialto Cswy, Catalan Island | 291.21 1123.52 60.99 | `prop_am_door_comind_03c_nrrw_r` |  |
| `0x479C8673` | Heathcliff Heights: door, narrow | Rialto Cswy, Catalan Island | 319.27 1129.33 60.99 | `prop_am_door_comind_03c_nrrw_r` |  |
| `0x72F45D22` | Heathcliff Heights: door, narrow | Rialto Cswy, Catalan Island | 318.84 1130.92 60.99 | `prop_am_door_comind_03c_nrrw_l` |  |
| `0xE719B80B` | Heathcliff Heights: door, narrow | Rialto Cswy, Catalan Island | 291.64 1121.93 60.99 | `prop_am_door_comind_03c_nrrw_l` |  |
| `0xF272AF67` | Rideout Customs: door, house | Rialto Cswy, Crosstown | -876.44 987.40 2.00 | `prop_am_door_res_07a_l` |  |
| `0x6A4D0F93` | H. S. Legal Services: door | Rialto Cswy, Rockridge | -1485.95 891.82 26.71 | `prop_am_door_comind_06a_l` |  |
| `0x5F75DE44` | H. S. Legal Services: door, commercial | Rialto Cswy, Rockridge | -1488.52 897.62 2.71 | `prop_am_door_com_18a_l` |  |
| `0xC1344906` | H. S. Legal Services: door, commercial | Rialto Cswy, Rockridge | -1486.40 897.61 2.71 | `prop_am_door_com_18a_l` |  |
| `0xD4BF2719` | H. S. Legal Services: door, commercial | Rialto Cswy, Rockridge | -1488.40 897.61 2.71 | `prop_am_door_com_18a_r` |  |
| `0xDEE17F16` | H. S. Legal Services: door, commercial | Rialto Cswy, Rockridge | -1490.52 897.62 2.71 | `prop_am_door_com_18a_r` |  |
| `0x0730DB10` | Hospital, Rockridge: door | Rialto Cswy, Rockridge | -1038.91 919.57 5.47 | `prop_am_door_sn34_hsp_01a_r` |  |
| `0x09079B51` | Hospital, Rockridge: door | Rialto Cswy, Rockridge | -1043.58 969.04 20.57 | `prop_am_door_comind_07a_l` |  |
| `0x290058AA` | Hospital, Rockridge: door | Rialto Cswy, Rockridge | -1075.78 964.34 20.57 | `prop_am_door_comind_07a_r` |  |
| `0x4FA5EBED` | Hospital, Rockridge: door | Rialto Cswy, Rockridge | -1040.86 920.58 5.47 | `prop_am_door_sn34_hsp_01a_l` |  |
| `0x7B59FFF4` | Hospital, Rockridge: door | Rialto Cswy, Rockridge | -1045.52 968.59 20.57 | `prop_am_door_comind_07a_r` |  |
| `0xA60B52C2` | Hospital, Rockridge: door | Rialto Cswy, Rockridge | -1077.73 963.89 20.57 | `prop_am_door_comind_07a_l` |  |
| `0x19DB8059` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1050.18 967.51 5.48 | `mint_door_40b_1m1_st_b` |  |
| `0x29640AB9` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1078.62 960.89 11.57 | `mint_door_40a_1m1_st_b` |  |
| `0x628211A5` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1048.04 968.00 5.48 | `mint_door_40a_1m1_st_b` |  |
| `0x87214636` | Hospital, Rockridge: door, 1.1 m | Rialto Cswy, Rockridge | -1079.12 963.03 11.57 | `mint_door_40a_1m1_st_b` |  |
| `0x2F3C6402` | Hospital, Rockridge: door, narrow | Rialto Cswy, Rockridge | -1070.87 965.32 20.57 | `prop_am_door_comind_03a_nrrw_r` |  |
| `0x899518B6` | Hospital, Rockridge: door, narrow | Rialto Cswy, Rockridge | -1072.48 964.94 20.57 | `prop_am_door_comind_03a_nrrw_l` |  |
| `0x4A990C36` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1043.30 951.67 6.04 | `mint_door_40a_1m1_ba_l` |  |
| `0x58C3A88B` | Vice City Hospital: door, 1.1 m | Rialto Cswy, Rockridge | -1043.81 949.53 6.04 | `mint_door_40a_1m1_ba_r` |  |
| `0x9284D6B3` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1065.23 941.65 6.00 | `prop_am_door_com_03b_l` |  |
| `0x9DD9ED5D` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1063.29 941.16 6.00 | `prop_am_door_com_03b_r` |  |
| `0xA793A04B` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1078.90 940.67 4.95 | `prop_am_door_com_03b_r` |  |
| `0xD2158651` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1079.72 938.85 4.95 | `prop_am_door_com_03b_l` |  |
| `0xDBD2314E` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1053.41 943.85 6.03 | `prop_am_door_com_06c_l` |  |
| `0xEE18D5DB` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1053.90 941.70 6.03 | `prop_am_door_com_06c_r` |  |
| `0xF3A35FF8` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1052.40 948.19 6.03 | `prop_am_door_com_06c_l` |  |
| `0xFBD4705A` | Vice City Hospital: door, commercial | Rialto Cswy, Rockridge | -1052.90 946.04 6.03 | `prop_am_door_com_06c_r` |  |
| `0x9F3A4254` | Vice City Hospital: door, narrow | Rialto Cswy, Rockridge | -1043.98 920.56 17.47 | `prop_am_door_comind_03a_nrrw_l` |  |
| `0xCCF09DC0` | Vice City Hospital: door, narrow | Rialto Cswy, Rockridge | -1044.77 919.11 17.47 | `prop_am_door_comind_03a_nrrw_r` |  |
| `0xC1837DE5` | Mansion, Vespucci Island: door, 1.1 m | Rialto Cswy, Vespucci Island | 482.61 1208.87 9.92 | `mint_door_41a_1m1_fo_b` |  |
| `0x58720CED` | Mansion, Vespucci Island: door, commercial | Rialto Cswy, Vespucci Island | 485.84 1206.46 1.90 | `prop_am_door_com_01a_l` |  |
| `0x89065EBC` | Mansion, Vespucci Island: door, commercial | Rialto Cswy, Vespucci Island | 495.76 1215.20 1.90 | `prop_am_door_com_17b_r` |  |
| `0xA311A233` | Mansion, Vespucci Island: door, commercial | Rialto Cswy, Vespucci Island | 485.32 1208.39 1.90 | `prop_am_door_com_01a_r` |  |
| `0x74DAFAE5` | Vespucci Island: door, 1.1 m | Rialto Cswy, Vespucci Island | 491.83 1214.76 9.90 | `mint_door_41a_1m1_fo_b` |  |
| `0x3B260F64` | Vice Beach: barrier, bridge | Rialto Cswy, Vice Beach | 1274.13 1476.15 7.90 | `prop_am_barrier_bridge_01a_r` |  |
| `0x6B349265` | Vice Beach: barrier, bridge | Rialto Cswy, Vice Beach | 1211.38 1437.94 7.97 | `prop_am_barrier_bridge_01a_r` |  |
| `0x56DD67F7` | Presidential Bunker: door, bunker | Richard Barebone State Park | 131.87 5293.62 2.01 | `prop_am_door_bunker_01a_r` |  |
| `0x2EE219DA` | Safe Hands Storage: door | Riverbend Rd, Three Toe Lake | -4402.18 -242.94 12.09 | `prop_am_door_comind_07a_l` |  |
| `0x85214657` | Safe Hands Storage: door | Riverbend Rd, Three Toe Lake | -4403.46 -244.47 12.09 | `prop_am_door_comind_07a_r` |  |
| `0x5CEE6ABA` | Garage, Grayson: door, house | Rockledge Rd, Grayson | -5072.37 7069.02 30.66 | `prop_am_door_res_16a_l` |  |
| `0x57E01D47` | Mobile home, Grayson: door, house | Rockledge Rd, Grayson | -5086.89 7072.33 31.54 | `prop_am_door_res_04a_l` |  |
| `0x962C8B87` | Mobile home, Grayson: door, house | Rockledge Rd, Grayson | -5087.30 7068.24 31.53 | `prop_am_door_res_04a_l` |  |
| `0x1C6A5318` | Grayson Motel: door | Rockledge Rd, MacAlister Gold Mine | -4248.60 7354.61 46.78 | `prop_am_door_comind_11a_r` |  |
| `0x2EB9F7B7` | Grayson Motel: door | Rockledge Rd, MacAlister Gold Mine | -4248.53 7356.26 46.78 | `prop_am_door_comind_11a_l` |  |
| `0x1EAA839A` | Grayson Motel: door, commercial | Rockledge Rd, MacAlister Gold Mine | -4237.53 7356.07 49.58 | `prop_am_door_com_06c_l` |  |
| `0x9D170E4E` | Grayson Motel: door, house | Rockledge Rd, MacAlister Gold Mine | -4237.55 7346.36 49.58 | `prop_am_door_res_03b_r` |  |
| `0x93F3C31C` | Moreau: gate, yard | Rockledge Rd, Moreau | -3463.81 7786.25 85.31 | `prop_am_gate_yard_03a_l` |  |
| `0xB960836D` | Moreau: gate, yard, post | Rockledge Rd, Moreau | -3463.81 7786.25 85.31 | `prop_am_gate_yard_03a_post` |  |
| `0xAE812A48` | Lombank: door | SE 1st St, Downtown | -620.57 -300.68 2.44 | `prop_am_door_comind_01a_r` |  |
| `0x5BAC1545` | Lombank: door, 1.1 m | SE 1st St, Downtown | -601.97 -302.19 2.44 | `mint_door_36a_1m1_of_l` |  |
| `0xA8C6DB15` | Megamundo: door | SE 1st St, Downtown | -477.14 -304.72 3.02 | `prop_am_door_slidingc_01a_r` |  |
| `0xAD402331` | Megamundo: door | SE 1st St, Downtown | -477.14 -304.72 3.02 | `prop_am_door_slidingc_01a_r` |  |
| `0xCE3B0341` | Megamundo: door | SE 1st St, Downtown | -477.14 -304.72 3.02 | `prop_am_door_slidingc_01a_l` |  |
| `0xED66E454` | Megamundo: door | SE 1st St, Downtown | -477.14 -304.72 3.02 | `prop_am_door_slidingc_01a_l` |  |
| `0x7BE7AD01` | Megamundo: door, commercial | SE 1st St, Downtown | -483.61 -284.43 3.00 | `prop_am_door_com_06c_r` |  |
| `0x9F472E88` | Megamundo: door, commercial | SE 1st St, Downtown | -474.32 -304.22 3.00 | `prop_am_door_com_06c_l` |  |
| `0xE03DF177` | Megamundo: door, commercial | SE 1st St, Downtown | -479.96 -305.21 3.00 | `prop_am_door_com_06c_r` |  |
| `0x286B3FE5` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -477.09 -297.43 84.46 | `mint_door_15a_1m1_xx_b` |  |
| `0x35F8DB00` | Offices, Downtown: door, 1.1 m | SE 1st St, Downtown | -477.09 -297.43 80.50 | `mint_door_15a_1m1_xx_b` |  |
| `0x65C941B8` | B. E. Warehouse: door | SR-120, Balsero | -2604.92 1393.71 7.57 | `prop_am_door_comind_04a_l` |  |
| `0x1A2F86EC` | La Perle: gate, wire fence | SR-120, La Perle | -1405.56 1557.02 2.78 | `prop_am_gate_fencewire_01a` |  |
| `0xE273D9C9` | La Perle: gate, wire fence | SR-120, La Perle | -1398.78 1561.48 2.79 | `prop_am_gate_fencewire_01a` |  |
| `0x0066BF79` | Rockridge: gate, wire fence | SR-120, Rockridge | -1682.77 1262.60 2.49 | `prop_am_gate_fencewire_01a` |  |
| `0x02C8D756` | Rockridge: gate, wire fence | SR-120, Rockridge | -1528.31 1437.71 2.56 | `prop_am_gate_fencewire_01a` |  |
| `0x2E640BA5` | Rockridge: gate, wire fence | SR-120, Rockridge | -1687.64 1269.05 2.43 | `prop_am_gate_fencewire_01a` |  |
| `0x709C9BCA` | Rockridge: gate, wire fence | SR-120, Rockridge | -1534.32 1432.27 2.51 | `prop_am_gate_fencewire_01a` |  |
| `0x73997CCD` | Rockridge: gate, wire fence | SR-120, Rockridge | -1725.97 1396.97 4.11 | `prop_am_gate_fencewire_01a` |  |
| `0xC9D0118C` | Rockridge: gate, wire fence | SR-120, Rockridge | -1671.48 1248.31 2.30 | `prop_am_gate_fencewire_01a` |  |
| `0xCB5C6F49` | Rockridge: gate, wire fence | SR-120, Rockridge | -1747.49 1218.23 2.67 | `prop_am_gate_fencewire_01c` |  |
| `0x2C117F8B` | Water Control Plant: door | SR-120, Rockridge | -1643.89 1411.87 2.87 | `prop_am_door_comind_07a_r` |  |
| `0x5B5853AD` | Water Control Plant: door | SR-120, Rockridge | -1636.47 1417.06 2.86 | `prop_am_door_comind_05a_l` |  |
| `0xD414EADA` | Water Control Plant: door | SR-120, Rockridge | -1642.25 1413.01 2.87 | `prop_am_door_comind_07a_l` |  |
| `0xCAD27E76` | Balsero: door, commercial | SR-25, Balsero | -2642.76 827.82 2.54 | `prop_am_door_com_03b_l` |  |
| `0xCEC29BDF` | Balsero: door, commercial | SR-25, Balsero | -2640.15 824.10 2.54 | `prop_am_door_com_03b_r` |  |
| `0x677737C5` | Leonida Auto World: door, commercial | SR-25, Balsero | -2641.61 826.18 2.54 | `prop_am_door_com_03b_r` |  |
| `0xEF3FDCD9` | Leonida Auto World: door, commercial | SR-25, Balsero | -2641.30 825.74 2.54 | `prop_am_door_com_03b_l` |  |
| `0xD5BA6B83` | Salton: chain-link gate | SR-25, Salton | -2030.68 314.36 2.33 | `prop_am_gate_fencechainlink_02a` |  |
| `0x323503B3` | Vice Print: door | SR-25, Salton | -2023.45 327.64 2.52 | `prop_am_door_comind_04a_r` |  |
| `0x5D3C987F` | Ambrosia: gate | SR-27, Ambrosia | -2017.33 3926.41 24.44 | `prop_am_gate_finalchap_01a_r` |  |
| `0xEC2D55BB` | Ambrosia: gate | SR-27, Ambrosia | -2020.36 3921.38 24.48 | `prop_am_gate_finalchap_01a_l` |  |
| `0x0DCF3643` | The Thirsty Wolf: door | SR-27, Ambrosia | -2030.12 3906.57 24.48 | `prop_am_door_comind_01a_r` |  |
| `0x78DD6D41` | The Thirsty Wolf: door | SR-27, Ambrosia | -2023.82 3917.72 24.48 | `prop_am_door_comind_01a_l` |  |
| `0x8AD1E2E6` | The Thirsty Wolf: door | SR-27, Ambrosia | -2033.06 3898.13 24.38 | `prop_am_door_comind_10b_r` |  |
| `0x0DCF92D5` | The Thirsty Wolf: door, commercial | SR-27, Ambrosia | -2022.45 3900.63 25.08 | `prop_am_door_com_25a_r` |  |
| `0xB437EF27` | Wash House: door | SR-27, Ambrosia | -2048.22 3789.50 24.89 | `prop_am_door_nm01_01a_l` |  |
| `0x163A44A1` | One Eyed Willie's: door, house | SR-27, Lake Leonida | -1849.84 5650.24 27.03 | `prop_am_door_res_willie_01a_l` |  |
| `0xBD444AE4` | Mount Hailes Club: barrier, train | SR-27, Mount Hailes Club | -1685.89 5621.31 28.04 | `prop_am_barrier_train_01a` |  |
| `0xB90A74C1` | Frogswater: gate, farm | SR-32, Frogswater | -4599.32 3308.25 37.99 | `prop_am_gate_farm_01c` |  |
| `0xC6FE8FB8` | Port Gellhorn: gate | SR-32, Port Gellhorn | -6023.21 4451.17 14.75 | `prop_am_gate_tw10_01a` |  |
| `0x21569286` | 3rd Eye Psychic: door | SR-45, Grayson | -5616.58 6791.16 14.83 | `prop_am_door_comind_04a_r` |  |
| `0x0362F53D` | 3rd Eye Psychic: door, house | SR-45, Grayson | -5615.02 6782.75 14.83 | `prop_am_door_res_01a_l` |  |
| `0xC1F577FF` | Benson Rentals: door, shop | SR-45, Grayson | -5703.04 6786.94 6.21 | `prop_am_door_nb_nrb_01_shop_04_r` |  |
| `0xC8609D5B` | Garage, Grayson: garage door, frame, 3.5 × 3 m | SR-45, Grayson | -5638.10 6763.63 16.28 | `prop_am_door_gar_03a_3m5x3mx4m5_frame` | `0x96fcd27485deaf07` |
| `0x0CEC38C9` | Globe Oil + Hucks: door, commercial | SR-45, Grayson | -5759.52 6616.46 13.83 | `prop_am_door_com_02d_l` |  |
| `0x196CF412` | Grayson: door, house | SR-45, Grayson | -5657.25 6754.22 18.18 | `prop_am_door_res_01a_r` |  |
| `0xB686F2ED` | Community Center: door | SW 12th St, Southside | -1695.10 -1965.69 4.12 | `prop_am_door_tw4_26_01a_l` |  |
| `0x4A8BE31F` | Community Center: door, house | SW 12th St, Southside | -1686.12 -1967.35 4.12 | `prop_am_door_res_07a_r` |  |
| `0xBA451803` | Fleeca Bank: door, reinforced | SW 13th Ave, Salton | -1726.22 -494.93 3.71 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0xB36E3D94` | Southside: gate, yard | SW 13th St, Southside | -1754.73 -1829.90 3.70 | `prop_am_gate_yard_03b_r` |  |
| `0xD110F8D9` | Southside: gate, yard | SW 13th St, Southside | -1763.79 -1823.35 3.69 | `prop_am_gate_yard_03b_r` |  |
| `0x54AD075C` | Shady Grove Mall: door | SW 1st Ave, Downtown | -770.77 -277.14 2.12 | `prop_am_door_comind_01a_l` |  |
| `0xE91B2AFA` | Shady Grove Mall: door, 1.1 m | SW 1st Ave, Downtown | -786.51 -278.32 2.12 | `mint_door_36a_1m1_ba_l` |  |
| `0x186A0A95` | Roof access, Peacock Bay: door, commercial | SW 3rd Ave, Peacock Bay | -1139.22 -2047.97 88.78 | `prop_am_door_com_06c_l` |  |
| `0x1B7D887B` | House, Southside: door, house | SW 3rd Ave, Southside | -1876.15 -2065.86 4.83 | `prop_am_door_res_04a_l` |  |
| `0x49A9AECF` | House, Southside: door, house | SW 3rd Ave, Southside | -1868.11 -2073.71 4.83 | `prop_am_door_res_04a_l` |  |
| `0xCB6F9C55` | House, Southside: door, house | SW 3rd Ave, Southside | -1874.25 -2073.62 4.83 | `prop_am_door_res_01a_r` |  |
| `0xDC539889` | House, Southside: door, house | SW 3rd Ave, Southside | -1867.88 -2060.98 4.83 | `prop_am_door_res_04a_r` |  |
| `0x1B80AD00` | Southside Trap House: door, house | SW 3rd Ave, Southside | -1712.53 -2154.18 4.66 | `prop_am_door_res_05a_l` |  |
| `0x402EF65C` | Southside Trap House: door, house | SW 3rd Ave, Southside | -1718.23 -2152.17 4.66 | `prop_am_door_res_01a_r` |  |
| `0x6ABF06C0` | Southside Trap House: door, house | SW 3rd Ave, Southside | -1719.75 -2161.94 4.66 | `prop_am_door_res_01a_r` |  |
| `0x6C63554F` | Apartment building, Tequesta: door | SW 3rd St, Tequesta | -872.38 -807.95 105.40 | `prop_am_door_comind_05a_r` |  |
| `0x5803EC0A` | Neo Paloma Apts: door, commercial | SW 3rd St, Tequesta | -857.63 -814.60 3.33 | `prop_am_door_com_06c_l` |  |
| `0x36F46049` | Synthetics Lab: door, house | SW 4th Ave, Tequesta | -1105.45 -971.30 5.13 | `prop_am_door_res_07a_l` | `ds_08_druglab_intact_int` |
| `0x2CD8E574` | Tequesta: door | SW 4th Ave, Tequesta | -1085.27 -943.14 2.32 | `prop_am_door_dn_14_01a_l` |  |
| `0xC7629A91` | Tequesta: door | SW 4th Ave, Tequesta | -1084.45 -940.88 2.32 | `prop_am_door_dn_14_01a_r` |  |
| `0xCFEF0CEB` | Velvet Palm Motel: door, house | SW 4th Ave, Tequesta | -1132.37 -970.15 4.31 | `prop_am_door_res_07a_r` |  |
| `0xE02EC5DC` | Fleeca Bank: door, Fleeca | SW 4th St, Oldby Island | 1503.11 1812.16 4.92 | `prop_am_door_fleeca_01a_r` |  |
| `0x5ACC866C` | Sound4Sound: door | SW 4th St, Stockyard | -405.78 1909.25 2.44 | `prop_am_door_comind_01a_r` |  |
| `0x7FA8511B` | Sound4Sound: door, 1.1 m | SW 4th St, Stockyard | -389.66 1920.34 2.44 | `mint_door_36a_1m1_st_b` |  |
| `0x0AA8D0F0` | Stockyard: door | SW 4th St, Stockyard | -405.79 1916.38 2.44 | `prop_am_door_sn02_stu_1_01a_l` |  |
| `0x23638265` | Stockyard: door | SW 4th St, Stockyard | -405.78 1914.38 2.44 | `prop_am_door_sn02_stu_1_01a_r` |  |
| `0xF86A7D60` | Xero Gas Station: door | SW 4th St, Stockyard | -615.15 1925.87 2.15 | `prop_am_door_comind_06a_r` |  |
| `0x8D8AAED6` | Fleeca Bank: door | SW 4th St, Tequesta | -929.08 -1076.73 1.64 | `prop_am_door_comind_01a_l` |  |
| `0xD2F668FE` | Transport Security: door | SW 4th St, VCIA | -1862.38 -983.41 15.68 | `prop_am_door_comind_01a_r` |  |
| `0xE2C6ABF6` | Transport Security: door | SW 4th St, VCIA | -1866.62 -983.13 3.80 | `prop_am_door_comind_01a_r` |  |
| `0x790FF9DE` | Transport Security: door, commercial | SW 4th St, VCIA | -1864.40 -984.80 3.80 | `prop_am_door_com_01a_l` |  |
| `0x7974FA2C` | Transport Security: door, commercial | SW 4th St, VCIA | -1864.40 -986.80 3.80 | `prop_am_door_com_01a_r` |  |
| `0x9C0C5342` | Transport Security: door, commercial | SW 4th St, VCIA | -1859.74 -981.48 3.80 | `prop_am_door_com_01a_r` |  |
| `0xEC59F3D8` | Transport Security: door, commercial | SW 4th St, VCIA | -1857.74 -981.48 3.80 | `prop_am_door_com_01a_l` |  |
| `0xFFD06A88` | VCIA: chain-link gate | SW 4th St, VCIA | -1877.99 -995.33 3.63 | `prop_am_gate_fencechainlink_04a` |  |
| `0xEEFD7A4C` | Fleeca Bank: door | SW 5th Ave, Peacock Bay | -1287.60 -1697.00 2.98 | `prop_am_door_comind_06a_r` |  |
| `0x3840DC9F` | Fleeca Bank: door, reinforced | SW 5th Ave, Peacock Bay | -1277.98 -1685.00 2.98 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0xB2EC2850` | Fleeca Bank: door, reinforced | SW 5th Ave, Peacock Bay | -1283.33 -1690.11 2.98 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0xF44DE1A8` | Grand Majestic: door | SW 5th Ave, Tequesta | -1046.10 -1332.66 3.18 | `prop_am_door_comind_01a_l` |  |
| `0xA089BECB` | Grand Majestic: door, 1 m | SW 5th Ave, Tequesta | -1050.31 -1285.63 40.48 | `mint_door_36a_1m_fo_b` |  |
| `0xEAC8D348` | Grand Majestic: door, 1 m | SW 5th Ave, Tequesta | -1052.19 -1284.94 40.48 | `mint_door_36a_1m_fo_b` |  |
| `0xEDA1003F` | Grand Majestic: door, commercial | SW 5th Ave, Tequesta | -1076.68 -1303.71 2.77 | `prop_am_door_com_23b_r` |  |
| `0xF23F5876` | Grand Majestic: door, commercial | SW 5th Ave, Tequesta | -1076.72 -1303.82 2.77 | `prop_am_door_com_23b_l` |  |
| `0xAD34407F` | Tequesta: door | SW 5th Ave, Tequesta | -1147.49 -1294.01 2.82 | `prop_am_door_comind_10a_l` |  |
| `0xD66E92F3` | Tequesta: door | SW 5th Ave, Tequesta | -1146.81 -1292.13 2.82 | `prop_am_door_comind_10a_r` |  |
| `0xA404ECFC` | Tequesta: door, commercial | SW 5th Ave, Tequesta | -1076.00 -1301.83 2.77 | `prop_am_door_com_23b_l` |  |
| `0xBD10EE1A` | Tequesta: door, commercial | SW 5th Ave, Tequesta | -1077.41 -1305.70 2.77 | `prop_am_door_com_23b_r` |  |
| `0xD5D437F7` | Frank's Waffles: door | SW 5th St, Tequesta | -1211.51 -1207.47 2.01 | `prop_am_door_comind_06a_r` |  |
| `0x0108BDA2` | Frank's Waffles: door, fast food | SW 5th St, Tequesta | -1211.94 -1227.57 2.02 | `prop_am_door_fastfood_02a_l` |  |
| `0x192DF787` | Frank's Waffles: door, fast food | SW 5th St, Tequesta | -1201.19 -1219.02 2.00 | `prop_am_door_fastfood_02a_r` |  |
| `0x8AF35179` | Frank's Waffles: door, fast food | SW 5th St, Tequesta | -1210.13 -1226.72 2.02 | `prop_am_door_fastfood_02a_r` |  |
| `0xFAE23AF0` | Frank's Waffles: door, fast food | SW 5th St, Tequesta | -1200.34 -1220.83 2.00 | `prop_am_door_fastfood_02a_l` |  |
| `0x9ED54245` | S. P. Construction: door | SW 6th Ave, Tequesta | -1274.46 -581.71 2.56 | `prop_am_door_comind_01a_r` |  |
| `0x27231C90` | Tequesta: chain-link gate | SW 6th Ave, Tequesta | -1279.67 -608.50 2.22 | `prop_am_gate_fencechainlink_06a` |  |
| `0xB493B77F` | Tequesta: chain-link gate | SW 6th Ave, Tequesta | -1282.26 -602.98 2.22 | `prop_am_gate_fencechainlink_06a` |  |
| `0x4F9FECA1` | Tequesta: gate, wire fence | SW 6th Ave, Tequesta | -1294.89 -569.22 2.16 | `prop_am_gate_fencewire_01c` |  |
| `0xB9D7411E` | Tequesta: gate, wire fence | SW 6th Ave, Tequesta | -1298.39 -561.58 2.24 | `prop_am_gate_fencewire_01c` |  |
| `0x5E985081` | Residential House: door, house | SW 7th Ave, Tequesta | -1347.50 -736.48 2.74 | `prop_am_door_res_01a_r` |  |
| `0x63C29435` | Residential House: door, house | SW 7th Ave, Tequesta | -1354.90 -729.93 2.74 | `prop_am_door_res_01a_r` |  |
| `0xCA84C3F6` | Residential House: door, house | SW 7th Ave, Tequesta | -1352.29 -740.20 2.74 | `prop_am_door_res_01a_l` |  |
| `0x141CAC09` | Slator Towing Inc: door | SW 7th Ave, Tequesta | -1442.77 -1353.41 3.01 | `prop_am_door_comind_06a_l` |  |
| `0xCEC6F6D7` | Slator Towing Inc: door | SW 7th Ave, Tequesta | -1437.91 -1347.24 3.01 | `prop_am_door_comind_06a_l` |  |
| `0xDD930A10` | Slator Towing Inc: door | SW 7th Ave, Tequesta | -1440.42 -1336.56 3.25 | `prop_am_door_comind_02a_l` |  |
| `0xDBBB64F0` | Synthetics Lab: door, metal bars | SW 7th Ave, Tequesta | -1454.24 -1305.82 5.48 | `prop_am_door_metalbars_01a_l` | `ss_50_druglab_intact_int` |
| `0x5A7EAE3E` | Lombank: door | SW 9th Ave, Peacock Bay | -1332.60 -1788.84 3.01 | `prop_am_door_comind_06a_r` |  |
| `0x0A25FA58` | House, Southside: door, house | SW 9th Ave, Southside | -1877.41 -1917.92 4.60 | `prop_am_door_res_01a_l` |  |
| `0x1B69CD66` | House, Southside: door, house | SW 9th Ave, Southside | -1871.61 -1925.09 4.60 | `prop_am_door_res_01a_l` |  |
| `0xE7A7EA4D` | House, Southside: door, house | SW 9th Ave, Southside | -1873.82 -1914.47 4.59 | `prop_am_door_res_01a_l` |  |
| `0x34B2A5AD` | RON Gas Station: door | SW 9th Ave, Southside | -1719.56 -1778.52 5.76 | `prop_am_door_comind_02a_r` |  |
| `0x5E73F92F` | RON Gas Station: door | SW 9th Ave, Southside | -1722.96 -1763.33 5.76 | `prop_am_door_comind_02a_r` |  |
| `0x6039021E` | Southside: chain-link gate | SW 9th Ave, Southside | -1864.20 -1930.80 4.37 | `prop_am_gate_fencechainlink_07a` |  |
| `0x55F9C7CE` | Southside: gate, wire fence | SW 9th Ave, Southside | -2013.79 -1905.60 3.48 | `prop_am_gate_fencewire_01a` |  |
| `0xC60DA7F4` | Southside: gate, wire fence | SW 9th Ave, Southside | -2005.88 -1904.41 3.36 | `prop_am_gate_fencewire_01a` |  |
| `0x535E4E14` | Garage, Starfish Island: door, house | Sabal Cir, Starfish Island | 971.67 541.69 2.79 | `prop_am_door_res_01a_l` |  |
| `0xAA60F810` | Garage, Starfish Island: door, house | Sabal Cir, Starfish Island | 593.36 468.43 2.06 | `prop_am_door_res_01a_l` |  |
| `0x260B878B` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 601.00 393.25 7.78 | `prop_am_door_com_06d_l` |  |
| `0x4CC1BBB9` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 593.77 376.96 3.77 | `prop_am_door_com_17b_l` | `vi_08_clubgetevidence_unblocked` |
| `0x618089A0` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 592.80 378.71 7.78 | `prop_am_door_com_06d_r` | `vi_08_clubgetevidence_unblocked` |
| `0x79DD3A55` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 593.77 376.96 7.78 | `prop_am_door_com_06d_l` | `vi_08_clubgetevidence_unblocked` |
| `0x96EF9D67` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 562.00 381.86 7.77 | `prop_am_door_com_06d_l` |  |
| `0x9F41E0B4` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 592.80 378.71 3.77 | `prop_am_door_com_17b_r` | `vi_08_clubgetevidence_unblocked` |
| `0xBA98B0A7` | Mansion, Starfish Island: door, commercial | Sabal Cir, Starfish Island | 600.03 395.00 7.78 | `prop_am_door_com_06d_r` |  |
| `0xFC13E7AE` | Starfish Island: door, commercial | Sabal Cir, Starfish Island | 562.97 380.11 7.77 | `prop_am_door_com_06d_r` |  |
| `0x0BEE8DCF` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 642.76 388.93 4.52 | `prop_am_gate_res_04c_r` |  |
| `0x22759503` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 635.43 424.52 4.17 | `prop_am_gate_res_04d_l` |  |
| `0x2DC6517E` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 646.52 385.61 4.53 | `prop_am_gate_res_04c_l` |  |
| `0x7A91798A` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 763.92 520.69 4.21 | `prop_am_gate_res_39a` |  |
| `0xB05E7462` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 625.39 401.50 4.24 | `prop_am_gate_res_31c_r` |  |
| `0xC20ABD7E` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 874.67 508.32 4.36 | `prop_am_gate_res_04d_l` |  |
| `0xD2C15EEB` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 870.92 505.79 4.36 | `prop_am_gate_res_04d_r` |  |
| `0xD6B7B1D9` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 768.47 523.79 4.21 | `prop_am_gate_res_39a` |  |
| `0xEE1D6FEB` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 621.44 399.31 4.24 | `prop_am_gate_res_31c_l` |  |
| `0xF70D2786` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 908.78 544.71 4.30 | `prop_am_gate_res_04a_r` |  |
| `0xF7993F47` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 636.68 428.87 4.17 | `prop_am_gate_res_04d_r` |  |
| `0xF0861A78` | Starfish Island: gate, house, hinge | Sabal Cir, Starfish Island | 910.47 547.82 4.30 | `prop_am_gate_res_04a_hinge` |  |
| `0xB08D4CA7` | Starfish Island: sliding door | Sabal Cir, Starfish Island | 574.31 377.90 3.79 | `prop_am_door_sliding_vi_08_r` | `vi_08_clubgetevidence_unblocked` |
| `0xE4953522` | Starfish Island: sliding door | Sabal Cir, Starfish Island | 576.54 379.13 3.79 | `prop_am_door_sliding_vi_08_l` | `vi_08_clubgetevidence_unblocked` |
| `0xE445F08A` | La Perle: gate, wire fence | Saltbank Rd, La Perle | -1079.99 1588.00 3.68 | `prop_am_gate_fencewire_01a` |  |
| `0xFDE287BB` | Superior Auto Parts: door | Samba Pl, Rockridge | -1132.40 731.30 3.76 | `prop_am_door_comind_04a_r` |  |
| `0xF154E8F6` | Café or deli, Rockridge: door, commercial | Santiago Ave, Rockridge | -1378.42 799.85 3.71 | `prop_am_door_com_03f_r` |  |
| `0x1651EA59` | Flat, Rockridge: door, house | Santiago Ave, Rockridge | -1420.86 798.77 6.06 | `prop_am_door_res_01a_r` |  |
| `0xE5F4F734` | Rico's Convenience Store: door, commercial | Santiago Ave, Rockridge | -1287.55 804.91 5.53 | `prop_am_door_com_10a_r` |  |
| `0x81104790` | Synthetics Lab: door, house | Santiago Ave, Rockridge | -1432.25 803.65 6.06 | `prop_am_door_res_01a_r` | `sn_36_druglab_intact_int` |
| `0x2BFBEE0B` | Killtelligence: door | Sassafrass Rd, Dawson Dam | -2785.47 7375.23 69.22 | `prop_am_door_collehunt_01a_l` |  |
| `0xCC37DD2C` | Killtelligence: reinforced shop door | Sassafrass Rd, Dawson Dam | -2790.60 7375.94 69.22 | `prop_am_door_shop_secure_01a_l` |  |
| `0xDE960813` | Keyline Painters: door | Scuttlebutt Dr, Gambit Bay | -2242.23 -5638.90 3.53 | `prop_am_door_comind_05a_r` |  |
| `0x0BB56205` | Keyline Painters: door, commercial | Scuttlebutt Dr, Gambit Bay | -2244.20 -5639.79 3.53 | `prop_am_door_com_06a_l` |  |
| `0xE1830DA1` | Keyline Painters: door, commercial | Scuttlebutt Dr, Gambit Bay | -2246.02 -5640.60 3.53 | `prop_am_door_com_06a_r` |  |
| `0x80637D08` | House, Watson Bay: door | Seagrape Ln, Watson Bay | -4765.33 -3131.88 6.00 | `prop_am_door_ky35_01a_l` |  |
| `0x56F17B9F` | Ocean Beach: door, commercial | Seaview Blvd, Ocean Beach | 1880.48 164.28 1.94 | `prop_am_door_com_06c_l` |  |
| `0x8E04DEC4` | Sixth & Harper: door, commercial | Seaview Blvd, Ocean Beach | 1600.89 201.65 1.85 | `prop_am_door_com_01a_r` |  |
| `0x9BE07A7B` | Sixth & Harper: door, commercial | Seaview Blvd, Ocean Beach | 1602.07 203.25 1.85 | `prop_am_door_com_01a_r` |  |
| `0x006EEEEF` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -212.55 728.84 7.78 | `prop_am_door_com_17a_l` |  |
| `0x09910137` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -218.83 730.52 7.78 | `prop_am_door_com_17a_r` |  |
| `0x39F24715` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -216.66 729.94 7.78 | `prop_am_door_com_17a_r` |  |
| `0x442D766F` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -264.37 697.75 7.78 | `prop_am_door_com_17a_r` |  |
| `0x4834E39A` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -214.73 729.42 7.78 | `prop_am_door_com_17a_l` |  |
| `0x5DA50E7E` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -209.65 700.56 7.78 | `prop_am_door_com_17a_r` |  |
| `0x60A72F66` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -260.52 712.12 7.78 | `prop_am_door_com_17a_r` |  |
| `0x6BC0AAB5` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -210.16 698.62 7.78 | `prop_am_door_com_17a_l` |  |
| `0x6E6DCAF3` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -263.85 699.68 7.78 | `prop_am_door_com_17a_l` |  |
| `0x8B8376C6` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -214.01 684.26 7.78 | `prop_am_door_com_17a_l` |  |
| `0x9ED99D72` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -213.50 686.19 7.78 | `prop_am_door_com_17a_r` |  |
| `0xD6341A7A` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -214.49 729.36 7.78 | `prop_am_door_com_17a_r` |  |
| `0xE3C23596` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -216.90 730.00 7.78 | `prop_am_door_com_17a_l` |  |
| `0xFAE563E0` | Panos Plaza: door, commercial | Seaview Cir, Panos Plaza | -260.00 714.05 7.78 | `prop_am_door_com_17a_l` |  |
| `0x2F570550` | Calique: door | Shore Ct, Ocean Beach | 1933.06 834.92 3.55 | `prop_am_door_comind_01a_l` |  |
| `0x47EB3931` | Flat, Ocean Beach: door, house | Shore Ct, Ocean Beach | 1816.64 35.46 2.02 | `prop_am_door_res_01a_r` |  |
| `0x14A338B3` | Ocean Beach: door | Shore Ct, Ocean Beach | 1853.58 188.80 1.96 | `prop_am_door_comind_01a_l` |  |
| `0x40398FEF` | Ocean Beach: door | Shore Ct, Ocean Beach | 1853.23 186.63 1.96 | `prop_am_door_comind_01a_r` |  |
| `0x53B03D25` | Ocean Beach: door | Shore Ct, Ocean Beach | 1945.86 720.06 19.20 | `prop_am_door_comind_01a_l` |  |
| `0x8FD9BD1D` | Ocean Beach: door | Shore Ct, Ocean Beach | 1853.34 177.32 2.14 | `prop_am_door_comind_05a_r` |  |
| `0x46FFEC8E` | Ocean Beach: door, commercial | Shore Ct, Ocean Beach | 1950.00 728.99 2.07 | `prop_am_door_com_01a_l` |  |
| `0x9A1C12C5` | Ocean Beach: door, commercial | Shore Ct, Ocean Beach | 1963.55 726.16 4.22 | `prop_am_door_com_01a_l` |  |
| `0xACE0384D` | Ocean Beach: door, commercial | Shore Ct, Ocean Beach | 1960.37 711.47 4.22 | `prop_am_door_com_01a_r` |  |
| `0xC1DF1989` | Ocean Beach: door, commercial | Shore Ct, Ocean Beach | 1951.95 728.55 2.07 | `prop_am_door_com_01a_r` |  |
| `0xE80BAE9B` | Ocean Beach: door, commercial | Shore Ct, Ocean Beach | 1951.16 715.18 5.48 | `prop_am_door_com_01a_l` |  |
| `0x7AD30B72` | Ocean Beach: door, house | Shore Ct, Ocean Beach | 1941.40 725.65 2.44 | `prop_am_door_res_01a_l` |  |
| `0x88CA2760` | Ocean Beach: door, house | Shore Ct, Ocean Beach | 1941.39 725.57 5.66 | `prop_am_door_res_01a_l` |  |
| `0x9E85D2D7` | Ocean Beach: door, house | Shore Ct, Ocean Beach | 1941.40 725.57 9.62 | `prop_am_door_res_01a_l` |  |
| `0xAC57EE7B` | Ocean Beach: door, house | Shore Ct, Ocean Beach | 1941.41 725.64 13.59 | `prop_am_door_res_01a_l` |  |
| `0x5716BDDC` | Ocean Beach: gate | Shore Ct, Ocean Beach | 1836.05 23.49 2.08 | `prop_am_gate_dn_06_01a_l` |  |
| `0xC11111D3` | Ocean Beach: gate | Shore Ct, Ocean Beach | 1834.96 18.57 2.03 | `prop_am_gate_dn_06_01a_l` |  |
| `0xAE48066D` | Ocean Beach: gate, security | Shore Ct, Ocean Beach | 1880.97 375.86 2.48 | `prop_am_gate_security_06a` |  |
| `0xD8BE90E7` | Sunlite Motel: door, house | Shore Ct, Ocean Beach | 1914.16 415.66 6.17 | `prop_am_door_res_07a_l` |  |
| `0xC1CA19CF` | Ocean Bay Apts: door | Shore Dr, Ocean Beach | 2042.64 981.62 54.79 | `prop_am_door_comind_01a_l` |  |
| `0x0D3AF8F9` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 1966.87 716.68 4.22 | `prop_am_door_com_01a_r` |  |
| `0x2AFFB45A` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 2059.07 949.30 3.19 | `prop_am_door_com_06a_l` |  |
| `0x658060C5` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 1964.78 724.62 15.92 | `prop_am_door_com_01a_l` |  |
| `0x8C4A7722` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 1965.51 725.73 4.22 | `prop_am_door_com_01a_r` |  |
| `0x93CA85D6` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 2061.08 949.29 3.19 | `prop_am_door_com_06a_r` |  |
| `0xA20E59E4` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 1964.35 722.67 15.92 | `prop_am_door_com_01a_r` |  |
| `0xBE88DB9E` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 1962.32 711.03 4.22 | `prop_am_door_com_01a_l` |  |
| `0xDB84958D` | Ocean Beach: door, commercial | Shore Dr, Ocean Beach | 1967.30 718.63 4.22 | `prop_am_door_com_01a_l` |  |
| `0x75621C33` | Y Hotel: door, commercial | Shorebeach Rd, Oldby Island | 1892.93 1601.37 4.54 | `prop_am_door_com_18a_l` |  |
| `0x7D110656` | Y Hotel: door, commercial | Shorebeach Rd, Oldby Island | 1892.25 1599.49 4.54 | `prop_am_door_com_18a_r` |  |
| `0x91A02D0A` | Y Hotel: door, commercial, narrow | Shorebeach Rd, Oldby Island | 1908.35 1582.85 24.78 | `prop_am_door_com_06a_nrrw_l` |  |
| `0x9FD9C97D` | Y Hotel: door, commercial, narrow | Shorebeach Rd, Oldby Island | 1908.35 1584.50 24.78 | `prop_am_door_com_06a_nrrw_r` |  |
| `0x9FF984FE` | Hoopla Construction: door | Shorebeach Rd, Washington Beach | 1934.03 1710.00 4.63 | `prop_am_door_comind_01a_l` |  |
| `0xB21BA942` | Hoopla Construction: door | Shorebeach Rd, Washington Beach | 1933.51 1715.99 4.63 | `prop_am_door_comind_01a_l` |  |
| `0x0A8CD7F9` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1566.19 208.56 1.83 | `prop_am_door_com_01a_r` |  |
| `0x49A15615` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1606.98 252.18 13.39 | `prop_am_door_com_03b_r` |  |
| `0x678891E3` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1565.75 210.85 1.83 | `prop_am_door_com_01a_r` |  |
| `0x77D6327E` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1565.38 212.81 1.83 | `prop_am_door_com_01a_l` |  |
| `0x8548CD63` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1565.82 210.53 1.83 | `prop_am_door_com_01a_l` |  |
| `0xA0598384` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1606.98 252.18 8.20 | `prop_am_door_com_03b_r` |  |
| `0xCBE65A9D` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1608.91 251.66 13.39 | `prop_am_door_com_03b_l` |  |
| `0xDE28FF22` | Sixth & Harper: door, commercial | Shorefront Ave, Ocean Beach | 1608.91 251.66 8.20 | `prop_am_door_com_03b_l` |  |
| `0x4F2C0749` | Ayoka Jewelers: door, commercial | Shorefront Ave, Oldby Island | 1659.16 1343.88 2.05 | `prop_am_door_com_01a_r` |  |
| `0x79A3DC38` | Ayoka Jewelers: door, commercial | Shorefront Ave, Oldby Island | 1657.18 1343.64 2.05 | `prop_am_door_com_01a_l` |  |
| `0x76696097` | Andrews Antiques: door | South Cunningham Dr, Capri | -6847.30 175.98 18.15 | `prop_am_door_tw4_26_01a_l` |  |
| `0x00DD5885` | Capri: door, house | South Cunningham Dr, Capri | -6821.67 163.63 11.13 | `prop_am_door_res_01a_r` |  |
| `0x183D0850` | Capri: door, house | South Cunningham Dr, Capri | -6813.32 132.73 11.10 | `prop_am_door_res_01a_r` |  |
| `0x2A93ACFD` | Capri: door, house | South Cunningham Dr, Capri | -6825.53 154.80 14.37 | `prop_am_door_res_01a_r` |  |
| `0x2B2CAE2B` | Capri: door, house | South Cunningham Dr, Capri | -6817.73 134.66 11.10 | `prop_am_door_res_01a_r` |  |
| `0x3D76D2BF` | Capri: door, house | South Cunningham Dr, Capri | -6817.73 134.65 14.34 | `prop_am_door_res_01a_r` |  |
| `0x4F0075D2` | Capri: door, house | South Cunningham Dr, Capri | -6813.31 132.72 14.34 | `prop_am_door_res_01a_r` |  |
| `0x8700E5D6` | Capri: door, house | South Cunningham Dr, Capri | -6821.67 163.63 14.37 | `prop_am_door_res_01a_r` |  |
| `0x97220510` | Capri: door, house | South Cunningham Dr, Capri | -6825.53 154.80 11.13 | `prop_am_door_res_01a_r` |  |
| `0xA7C3A653` | Capri: door, house | South Cunningham Dr, Capri | -6823.60 159.22 11.13 | `prop_am_door_res_01a_r` |  |
| `0x8605EBF9` | Sweetbay Inn: door, house | South Cunningham Dr, Capri | -6823.64 159.25 14.37 | `prop_am_door_res_01a_r` |  |
| `0xC77C9CB7` | Sweetbay Inn: door, house | South Cunningham Dr, Capri | -6822.12 136.63 11.10 | `prop_am_door_res_01a_r` |  |
| `0xF4F9C1CA` | Sweetbay Inn: door, house | South Cunningham Dr, Capri | -6822.14 136.57 14.34 | `prop_am_door_res_01a_r` |  |
| `0x1CA683D8` | Peacock Bay: door, house | South Vice Ave, Peacock Bay | -1062.71 -1725.19 3.03 | `prop_am_door_res_12a_r` |  |
| `0x1970C85F` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -943.91 -1252.94 3.96 | `prop_am_door_snb_01a_l` | `ds_13_bank_atrium_intact` |
| `0x3A828CA2` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -967.26 -1215.90 8.68 | `prop_am_door_snb_01a_l` |  |
| `0x4860285D` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -969.14 -1215.21 8.68 | `prop_am_door_snb_01a_r` |  |
| `0x6A018DF5` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -979.38 -1243.03 44.60 | `prop_am_door_comind_09a_l` |  |
| `0x8D4616CE` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -951.00 -1256.32 3.96 | `prop_am_door_dn_14_01b_l` |  |
| `0xB79B6B78` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -943.17 -1238.01 3.96 | `prop_am_door_dn_14_01b_l` |  |
| `0xCC15AD6E` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -940.96 -1244.81 3.96 | `prop_am_door_snb_01a_r` | `ds_13_bank_atrium_intact` |
| `0xE7711B07` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -942.47 -1248.97 3.96 | `prop_am_door_snb_01a_r` | `ds_13_bank_atrium_intact` |
| `0xF9E2BFEA` | Sinfrontera Bank: door | South Vice Ave, Tequesta | -942.39 -1248.77 3.96 | `prop_am_door_snb_01a_l` | `ds_13_bank_atrium_intact` |
| `0x36388912` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -980.18 -1243.27 4.68 | `mint_door_36a_1m_ba_r` |  |
| `0xB7F18C8A` | Sinfrontera Bank: door, 1 m | South Vice Ave, Tequesta | -980.86 -1245.15 4.68 | `mint_door_36a_1m_ba_l` |  |
| `0x23675D73` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -975.76 -1253.38 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0x23AEA7C2` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -980.25 -1240.85 12.68 | `mint_door_30a_1m1_fo_b` |  |
| `0x279BC71D` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -979.20 -1253.00 4.68 | `mint_door_30a_1m1_ba_r` |  |
| `0x3181F9A8` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -975.88 -1256.55 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0x6EB7D554` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -963.71 -1258.66 4.68 | `mint_door_30a_1m1_ba_r` |  |
| `0x7EE4146F` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -963.43 -1222.50 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0x9E0752B5` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -980.25 -1240.85 8.68 | `mint_door_30a_1m1_fo_b` |  |
| `0xD98EC9BF` | Sinfrontera Bank: door, 1.1 m | South Vice Ave, Tequesta | -966.56 -1223.40 8.68 | `mint_door_30a_1m1_ba_l` |  |
| `0x70D15DE5` | Sinfrontera Bank: door, bank | South Vice Ave, Tequesta | -948.27 -1254.54 8.57 | `prop_am_door_ds13_bank_01a` |  |
| `0x9AFFB241` | Sinfrontera Bank: door, bank | South Vice Ave, Tequesta | -943.26 -1240.79 8.57 | `prop_am_door_ds13_bank_01a` |  |
| `0x9726C5ED` | Sinfrontera Bank: door, commercial | South Vice Ave, Tequesta | -984.52 -1257.46 8.68 | `prop_am_door_com_06d_l` |  |
| `0xA4EB6176` | Sinfrontera Bank: door, commercial | South Vice Ave, Tequesta | -982.64 -1258.15 8.68 | `prop_am_door_com_06d_r` |  |
| `0x8029F838` | Sinfrontera Bank: door, reinforced | South Vice Ave, Tequesta | -969.24 -1256.32 4.68 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x012697CB` | Tequesta: door | South Vice Ave, Tequesta | -943.23 -1251.06 3.96 | `prop_am_door_snb_01a_r` | `ds_13_bank_atrium_intact` |
| `0x054BD6BC` | Tequesta: door | South Vice Ave, Tequesta | -941.71 -1246.89 3.96 | `prop_am_door_snb_01a_r` | `ds_13_bank_atrium_intact` |
| `0x9C7E8523` | Tequesta: door | South Vice Ave, Tequesta | -943.16 -1250.85 3.96 | `prop_am_door_snb_01a_l` | `ds_13_bank_atrium_intact` |
| `0xB5C680D0` | Tequesta: door | South Vice Ave, Tequesta | -941.64 -1246.69 3.96 | `prop_am_door_snb_01a_l` | `ds_13_bank_atrium_intact` |
| `0x95C17EB2` | Southside: gate, wire fence | Southside | -2146.58 -1857.74 4.00 | `prop_am_gate_fencewire_01a` |  |
| `0xAF6DC7CA` | Southwind: gate, wire fence | Southwind | -6694.74 -6341.63 2.56 | `prop_am_gate_fencewire_01c_nc` |  |
| `0x7149C122` | ShoreFront: door | Spoonbill Ln, Watson Bay | -5060.51 -3286.94 2.24 | `prop_am_door_comind_02a_r` |  |
| `0xC239A82A` | Mobile home, Ambrosia: door, house | Spruce Ln, Ambrosia | -3163.43 4042.76 25.99 | `prop_am_door_res_04a_l` |  |
| `0x9E7F9781` | Mobile home, Ambrosia: door, trailer, truck | Spruce Ln, Ambrosia | -3168.53 4044.89 25.99 | `prop_am_door_trailer_truck_01a_r` |  |
| `0x8966FB58` | Dalton Island: gate | Starling Port Ln, Dalton Island | 1827.81 -960.08 2.29 | `prop_am_gate_swing_02a` |  |
| `0xE2192D3F` | Offices, Pelican River: door | Stillwater Path, Pelican River | -3986.06 -3516.05 1.66 | `prop_am_door_comind_01a_r` |  |
| `0x7F31371E` | Brian's Marina: door | Sunbelt Hwy, Key Lento | -2551.35 -5882.73 2.65 | `prop_am_door_comind_06a_r` |  |
| `0x541D28B4` | Brian's Marina: door, house | Sunbelt Hwy, Key Lento | -2555.99 -5831.90 2.29 | `prop_am_door_res_04a_r` |  |
| `0x4574A580` | Coastal Auto Care: door | Sunbelt Hwy, Key Lento | -3092.75 -6608.90 2.38 | `prop_am_door_comind_04a_r` |  |
| `0xBDEB33DF` | Coastal Auto Care: door, commercial | Sunbelt Hwy, Key Lento | -3104.34 -6614.42 2.40 | `prop_am_door_com_03e_r` |  |
| `0xF9BD5455` | Key Lento Canoes & Kayaks: door | Sunbelt Hwy, Key Lento | -2311.18 -5718.44 3.01 | `prop_am_door_comind_02a_l` |  |
| `0x29CF3AAF` | Key Lento Mini-Mart: door | Sunbelt Hwy, Key Lento | -2812.23 -6305.41 3.42 | `prop_am_door_comind_07a_r` |  |
| `0x8B4897BD` | Key Lento Mini-Mart: door | Sunbelt Hwy, Key Lento | -2806.11 -6287.77 3.42 | `prop_am_door_comind_04a_r` |  |
| `0x8EF184F6` | Key Lento Mini-Mart: door | Sunbelt Hwy, Key Lento | -2813.64 -6304.00 3.42 | `prop_am_door_comind_07a_l` |  |
| `0xF2045AC9` | Key Lento: cage door, animal, small | Sunbelt Hwy, Key Lento | -2460.20 -5982.18 3.50 | `prop_am_animal_cagedoor_small` |  |
| `0x34A0F4BF` | Key Lento: chain-link gate | Sunbelt Hwy, Key Lento | -2462.17 -5973.50 3.14 | `prop_am_gate_fencechainlink_06a` | `ky_42_criminalexoticanimals_active` |
| `0x697708FF` | Key Lento: gate, wire fence | Sunbelt Hwy, Key Lento | -2633.45 -6068.87 2.96 | `prop_am_gate_fencewire_01a` |  |
| `0x8783C518` | Key Lento: gate, wire fence | Sunbelt Hwy, Key Lento | -2629.30 -6061.89 2.95 | `prop_am_gate_fencewire_01a` |  |
| `0x90AE21C6` | Psychic Fortune Teller: door | Sunbelt Hwy, Key Lento | -2951.05 -6525.17 3.44 | `prop_am_door_comind_02a_l` |  |
| `0x83BBFCDD` | Psychic Fortune Teller: door, commercial | Sunbelt Hwy, Key Lento | -2955.24 -6512.95 3.44 | `prop_am_door_com_09a_l` |  |
| `0x395A67E3` | Three Sheets Liquor: door | Sunbelt Hwy, Key Lento | -2463.59 -5975.50 3.39 | `prop_am_door_comind_02a_r` |  |
| `0xE826FDEC` | Three Sheets Liquor: door, commercial | Sunbelt Hwy, Key Lento | -2478.77 -5967.60 3.39 | `prop_am_door_com_03e_l` |  |
| `0x4129EF76` | Shoeless Keys: door, fast food | Sunbelt Hwy, Shoeless Keys | -2004.87 -5333.96 5.21 | `prop_am_door_fastfood_01a_r` |  |
| `0xAAA24265` | Shoeless Keys: door, fast food | Sunbelt Hwy, Shoeless Keys | -2005.01 -5331.97 5.21 | `prop_am_door_fastfood_01a_l` |  |
| `0xD981E249` | Southwind: gate, wire fence | Sunbelt Hwy, Southwind | -6318.39 -6607.25 1.81 | `prop_am_gate_fencewire_01c` |  |
| `0xEBCA86DA` | Southwind: gate, wire fence | Sunbelt Hwy, Southwind | -6326.62 -6605.51 1.77 | `prop_am_gate_fencewire_01c` |  |
| `0x2BDCD9A2` | Key Lento: door, house | Sunset Dr, Key Lento | -2748.34 -6202.31 2.98 | `prop_am_door_res_03a_l` |  |
| `0xB6546E93` | Key Lento: door, house | Sunset Dr, Key Lento | -2747.05 -6200.78 2.98 | `prop_am_door_res_03a_r` |  |
| `0x6FDF71B4` | Key Lento: wooden gate, house | Sunset Dr, Key Lento | -2821.75 -6298.04 3.37 | `prop_am_gate_fencewood_res_01a` |  |
| `0x20C15CF4` | Mobile home, Key Lento: door, trailer, truck | Sunset Dr, Key Lento | -2684.30 -6050.01 3.09 | `prop_am_door_trailer_truck_01a_r` |  |
| `0x9C2DAEF3` | Moonstone Boutique: door | Sunset Dr, Key Lento | -2948.28 -6366.56 2.07 | `prop_am_door_comind_02a_l` |  |
| `0xCE7E2CCE` | Moonstone Boutique: door | Sunset Dr, Key Lento | -2957.04 -6366.54 2.07 | `prop_am_door_comind_01a_r` |  |
| `0x4955D3FB` | Moonstone Boutique: door, house | Sunset Dr, Key Lento | -2950.79 -6375.01 2.07 | `prop_am_door_res_03a_l` |  |
| `0x9B517825` | Moonstone Boutique: door, house | Sunset Dr, Key Lento | -2949.26 -6373.72 2.07 | `prop_am_door_res_03a_r` |  |
| `0x5736EEF2` | Trawls Deep: door | Sunset Dr, Key Lento | -3254.13 -6552.06 1.93 | `prop_am_door_comind_05a_r` |  |
| `0xAA889B8A` | House, Key Lento: door, house | Surfside Dr, Key Lento | -2860.01 -6497.00 2.56 | `prop_am_door_res_01a_r` |  |
| `0xB35AA543` | House, Key Lento: door, house | Surfside Dr, Key Lento | -2271.30 -5917.73 5.66 | `prop_am_door_res_06a_l` |  |
| `0xB93E38F5` | House, Key Lento: door, house | Surfside Dr, Key Lento | -2851.48 -6502.05 2.56 | `prop_am_door_res_01a_r` |  |
| `0xF573B0A3` | House, Key Lento: door, house | Surfside Dr, Key Lento | -2776.53 -6498.33 6.63 | `prop_am_door_res_01a_l` |  |
| `0x77CCBF6F` | Key Lento: cage door, animal, small | Surfside Dr, Key Lento | -2454.78 -5980.47 3.38 | `prop_am_animal_cagedoor_small` |  |
| `0xE2961504` | Key Lento: cage door, animal, small | Surfside Dr, Key Lento | -2458.38 -5989.72 3.57 | `prop_am_animal_cagedoor_small` |  |
| `0xF4F039B8` | Key Lento: cage door, animal, small | Surfside Dr, Key Lento | -2457.22 -5990.33 3.53 | `prop_am_animal_cagedoor_small` |  |
| `0x7F7E3771` | Key Lento: chain-link gate | Surfside Dr, Key Lento | -2425.81 -5996.12 2.57 | `prop_am_gate_fencechainlink_06a_nc` |  |
| `0xB1E2B879` | Key Lento: chain-link gate | Surfside Dr, Key Lento | -2422.93 -5990.76 2.41 | `prop_am_gate_fencechainlink_06a_nc` |  |
| `0x68AE5D75` | Key Lento: door, commercial | Surfside Dr, Key Lento | -2174.17 -5765.88 3.85 | `prop_am_door_com_01a_l` |  |
| `0xBDD487C4` | Key Lento: door, commercial | Surfside Dr, Key Lento | -2173.48 -5767.76 3.85 | `prop_am_door_com_01a_r` |  |
| `0xB16E4046` | Key Lento: door, house | Surfside Dr, Key Lento | -2969.03 -6651.26 6.33 | `prop_am_door_res_03a_l` |  |
| `0xE82FB906` | Key Lento: gate, fence, wire | Surfside Dr, Key Lento | -2454.31 -5990.24 3.37 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x3CBE2860` | Key Lento: gate, wire fence | Surfside Dr, Key Lento | -3064.14 -6645.22 2.05 | `prop_am_gate_fencewire_01a` |  |
| `0x4A9A341B` | Key Lento: gate, wire fence | Surfside Dr, Key Lento | -3070.54 -6650.19 2.01 | `prop_am_gate_fencewire_01a` |  |
| `0x0755B0E4` | Key Lento: wooden gate, house | Surfside Dr, Key Lento | -2752.62 -6398.56 3.91 | `prop_am_gate_fencewood_res_02a` |  |
| `0x884132BD` | Key Lento: wooden gate, house | Surfside Dr, Key Lento | -2754.90 -6400.83 3.91 | `prop_am_gate_fencewood_res_02a` |  |
| `0x05BF4997` | Grassrivers: chain-link gate | Sweetbay Rd, Grassrivers | -4930.90 -2508.28 1.78 | `prop_am_gate_fencechainlink_06a` |  |
| `0x35244001` | Grassrivers: chain-link gate | Sweetbay Rd, Grassrivers | -4927.86 -2502.97 1.73 | `prop_am_gate_fencechainlink_06a` |  |
| `0x3EFE8D7B` | Grassrivers: chain-link gate | Sweetbay Rd, Grassrivers | -4916.39 -2498.64 1.74 | `prop_am_gate_fencechainlink_06a` |  |
| `0x51550277` | Grassrivers: chain-link gate | Sweetbay Rd, Grassrivers | -4941.48 -2526.32 1.68 | `prop_am_gate_fencechainlink_06a` |  |
| `0xBB2DA335` | Grassrivers: chain-link gate | Sweetbay Rd, Grassrivers | -4922.47 -2499.07 1.74 | `prop_am_gate_fencechainlink_06a` |  |
| `0x15C07515` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4946.57 -2559.09 1.94 | `prop_am_door_comind_07a_l` |  |
| `0x26ED9773` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4945.57 -2557.36 1.94 | `prop_am_door_comind_07a_r` |  |
| `0x4CE7557C` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4967.58 -2558.32 6.86 | `prop_am_door_comind_02a_r` |  |
| `0x7CC2A22A` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4942.23 -2551.58 1.94 | `prop_am_door_comind_07a_r` |  |
| `0x991B07D2` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4980.99 -2557.28 6.66 | `prop_am_door_comind_02a_l` |  |
| `0xA89D79DF` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4943.23 -2553.32 1.94 | `prop_am_door_comind_07a_l` |  |
| `0xAACF9CDB` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4946.77 -2541.35 1.94 | `prop_am_door_comind_gr_04a_r` |  |
| `0xB3F7DDA1` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4970.89 -2562.22 1.94 | `prop_am_door_comind_07a_r` |  |
| `0xE3FD3DAB` | M. Station Radar Base: door | Sweetbay Rd, Grassrivers | -4969.89 -2560.49 1.94 | `prop_am_door_comind_07a_l` |  |
| `0xF9A99BE7` | Watson Bay: gate, fence, wire | Sweetbay Rd, Watson Bay | -5158.22 -3169.68 2.44 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x89A2CB33` | Watson Bay: gate, wire fence | Sweetbay Rd, Watson Bay | -5154.23 -3174.57 2.47 | `prop_am_gate_fencewire_01c` |  |
| `0x257052F1` | Ambrosia: barrier, train | Sycamore Ave, Ambrosia | -3039.22 4382.56 22.84 | `prop_am_barrier_train_01a` |  |
| `0x9909965E` | Ambrosia: barrier, train | Sycamore Ave, Ambrosia | -3049.52 4362.49 23.24 | `prop_am_barrier_train_01b` |  |
| `0x1598B1EB` | Ambrosia: door, commercial, narrow | Sycamore Ave, Ambrosia | -2917.40 4486.96 22.48 | `prop_am_door_com_07a_nrrw_l` |  |
| `0x406D0797` | Ambrosia: door, commercial, narrow | Sycamore Ave, Ambrosia | -2916.83 4488.51 22.48 | `prop_am_door_com_07a_nrrw_r` |  |
| `0x574D15D3` | Mobile home, Lake Tallaloko: door | Tallaloko Lake Rd, Lake Tallaloko | -1419.05 7149.46 31.91 | `prop_am_door_comind_10a_l` |  |
| `0xEB56DED5` | Mobile home, Lake Tallaloko: door | Tallaloko Lake Rd, Lake Tallaloko | -1424.99 7149.46 31.91 | `prop_am_door_comind_10a_r` |  |
| `0xD5D8AFCF` | Mobile home, Port Gellhorn: door, house | Tanglewood Ln, Port Gellhorn | -6431.21 3692.17 8.97 | `prop_am_door_res_04a_r` |  |
| `0x77508266` | Mobile home, Port Gellhorn: door, trailer, truck | Tanglewood Ln, Port Gellhorn | -6437.42 3691.26 8.98 | `prop_am_door_trailer_truck_01a_l` |  |
| `0x09C9531E` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10314.65 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0x13EC3491` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10027.47 -2820.91 33.38 | `prop_am_door_comind_07a_l` | `tl_main` |
| `0x1FB27EF0` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10313.05 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0x2D451A15` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10311.45 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0x77445F05` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -9943.76 -2800.18 10.20 | `prop_am_door_comind_07a_l` | `tl_main` |
| `0xB6E7AD5C` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10309.85 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0xC59E4AC9` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10308.26 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0xDA6C7465` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10306.64 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0xDC89352F` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -9944.44 -2823.45 5.62 | `prop_am_door_metalbunker_01a_r` | `tl_main` |
| `0xFBFFB78B` | Tenebrae Lux, video game: door | Tenebrae Lux, video game | -10316.25 -2816.07 10.05 | `prop_am_door_comind_01a_r` | `tl_void` |
| `0x4D033A4E` | Tenebrae Lux, video game: door, house | Tenebrae Lux, video game | -9981.99 -2865.96 5.25 | `prop_am_door_res_17a_r` | `tl_main` |
| `0x627A653C` | Tenebrae Lux, video game: door, house | Tenebrae Lux, video game | -9990.51 -2861.05 5.24 | `prop_am_door_res_17a_r` | `tl_main` |
| `0x802B0174` | Tenebrae Lux, video game: door, house | Tenebrae Lux, video game | -10044.26 -2765.71 29.05 | `prop_am_door_res_17a_l` | `tl_main` |
| `0x06271B86` | Tenebrae Lux, video game: door, peach, house | Tenebrae Lux, video game | -9816.83 -2860.30 6.29 | `prop_am_door_peach_orc_house_01a_l` | `tl_main_zuchcabin` |
| `0x873F597C` | Tenebrae Lux, video game: door, peach, house | Tenebrae Lux, video game | -10133.85 -2876.61 0.97 | `prop_am_door_peach_orc_house_01a_l` | `tl_main` |
| `0xF7777E23` | Tenebrae Lux, video game: door, peach, house | Tenebrae Lux, video game | -9824.38 -2854.90 6.30 | `prop_am_door_peach_orc_house_01a_l` | `tl_main_zuchcabin` |
| `0xBED06814` | Crosstown: compound gate | Thicket Ln, Crosstown | -823.19 1139.54 2.09 | `prop_am_gate_compound_02b_l` |  |
| `0x1AF7093D` | Fence, Crosstown: door, house | Thicket Ln, Crosstown | -828.58 1088.41 2.10 | `prop_am_door_res_01a_r` |  |
| `0x2D30ADB0` | Fence, Crosstown: door, house | Thicket Ln, Crosstown | -837.34 1092.66 2.10 | `prop_am_door_res_02a_l` |  |
| `0x88B9BD58` | Lombank: door, commercial | Thompson Ave, Ocean Beach | 1650.72 33.04 2.15 | `prop_am_door_com_18a_r` |  |
| `0xA417742B` | Lombank: door, commercial | Thompson Ave, Ocean Beach | 1650.90 31.05 2.15 | `prop_am_door_com_18a_l` |  |
| `0x200F2E97` | Ocean Beach: door, Fleeca | Thompson Ave, Ocean Beach | 1684.79 49.32 2.36 | `prop_am_door_fleeca_01a_l` |  |
| `0x9E97A0AC` | Ocean Beach: door, Fleeca | Thompson Ave, Ocean Beach | 1682.05 56.77 2.36 | `prop_am_door_fleeca_01a_r` |  |
| `0xA9D8C22C` | Ocean Beach: door, Fleeca | Thompson Ave, Ocean Beach | 1686.79 49.32 2.36 | `prop_am_door_fleeca_01a_r` |  |
| `0xD1D5872B` | Ocean Beach: door, Fleeca | Thompson Ave, Ocean Beach | 1681.81 58.75 2.36 | `prop_am_door_fleeca_01a_l` |  |
| `0x505F6314` | Lombank: door | Thompson Ave, Oldby Island | 1763.95 1298.41 2.85 | `prop_am_door_comind_01a_r` |  |
| `0xB6013635` | ShoreFront: door, 1.1 m | Thompson Ave, Vice Beach | 1773.81 1161.99 3.09 | `mint_door_36a_1m1_ba_l` |  |
| `0xC0CEBA99` | ShoreFront: door, reinforced | Thompson Ave, Vice Beach | 1777.41 1161.99 3.09 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0xACA643EB` | Lombank: door | Thompson Ct, Ocean Beach | 1607.87 47.88 2.16 | `prop_am_door_comind_07a_l` |  |
| `0xC2516F41` | Lombank: door | Thompson Ct, Ocean Beach | 1608.04 45.89 2.16 | `prop_am_door_comind_07a_r` |  |
| `0xA3BB4B8C` | Lombank: door, reinforced | Thompson Ct, Ocean Beach | 1631.10 33.60 2.16 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0xF8FEA617` | Lombank: door, reinforced | Thompson Ct, Ocean Beach | 1626.75 24.79 2.16 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x4C112F92` | Custom garage, Lake Tallaloko: door | Tidewater Dr, Lake Tallaloko | -1186.81 7615.44 2.96 | `prop_am_door_comind_07a_r` |  |
| `0xE04C5802` | Custom garage, Lake Tallaloko: door | Tidewater Dr, Lake Tallaloko | -1188.62 7616.28 2.96 | `prop_am_door_comind_07a_l` |  |
| `0x0E90F190` | Time Jackers: Rewind, video game: door, single | Time Jackers: Rewind, video game | 1316.00 -6347.26 159.90 | `td_door_single_r` | `td_main` |
| `0x1CA98DC1` | Time Jackers: Rewind, video game: door, single | Time Jackers: Rewind, video game | 1314.02 -6347.43 159.90 | `td_door_single_l` | `td_main` |
| `0x8C0E34C3` | Time Jackers: Rewind, video game: door, single | Time Jackers: Rewind, video game | 1361.73 -6215.18 144.17 | `td_door_single_r` | `td_main` |
| `0xFCF41689` | Time Jackers: Rewind, video game: door, single | Time Jackers: Rewind, video game | 1361.22 -6217.10 144.17 | `td_door_single_l` | `td_main` |
| `0x15FAC5B0` | IAA Black Site: door | Tola Bay | -5705.82 -1639.02 4.35 | `prop_am_door_secrethatch_01a_r` |  |
| `0x8B012FB7` | IAA Black Site: door | Tola Bay | -5710.34 -1634.33 4.35 | `prop_am_door_secrethatch_01a_l` |  |
| `0xE3D0FFD5` | Garage, Tortoise Lake: door | Tortoise Lake | -6660.00 820.45 2.21 | `prop_am_door_ky35_01a_r` |  |
| `0x1A50AC18` | Tortoise Lake: door, house | Tortoise Lake | -6639.07 812.49 3.02 | `prop_am_door_res_13a_l` |  |
| `0xA693449F` | Tortoise Lake: door, house | Tortoise Lake | -6640.72 812.40 3.02 | `prop_am_door_res_13a_r` |  |
| `0xCE308742` | Tortoise Lake: door, house | Tortoise Lake | -6640.17 804.04 3.01 | `prop_am_door_res_01a_l` |  |
| `0x1D870D10` | Rockridge: gate, wire fence | US-10, Rockridge | -1730.74 1403.48 4.11 | `prop_am_gate_fencewire_01a` |  |
| `0x10D2AEAD` | RON Gas Station: door, gas station | US-10, Stockyard | -73.65 1935.51 2.31 | `prop_am_door_gasstation_02a_r` |  |
| `0xBAD482B6` | RON Gas Station: door, gas station | US-10, Stockyard | -73.82 1937.50 2.31 | `prop_am_door_gasstation_01a_l` |  |
| `0x8D56F9E6` | Gray Storage: door | US-183, Emerald River | -4725.10 1846.13 10.59 | `prop_am_door_comind_02a_l` |  |
| `0x75462A29` | Gray Storage: door, commercial | US-183, Emerald River | -4712.85 1817.37 8.59 | `prop_am_door_com_03f_l` |  |
| `0x80E7D794` | Alpha Gas Station: door | US-183, Frogswater | -5272.79 3591.24 64.17 | `prop_am_door_comind_04a_r` |  |
| `0x386289F7` | Alpha Gas Station: shopfront, door | US-183, Frogswater | -5282.26 3580.60 64.18 | `prop_am_shopfront_01b_door_l` |  |
| `0xC2019D3F` | Alpha Gas Station: shopfront, door | US-183, Frogswater | -5280.29 3580.24 64.18 | `prop_am_shopfront_01b_door_r` |  |
| `0xFBA702E0` | Alpha Gas Station: shopfront, door | US-183, Frogswater | -5271.02 3581.90 64.15 | `prop_am_shopfront_01b_door_l` |  |
| `0x53F3959B` | Frogswater: door, house | US-183, Frogswater | -5018.62 3116.44 47.33 | `prop_am_door_res_01a_l` |  |
| `0x1A80FC0B` | Starlet Motel: door | US-183, Frogswater | -5366.71 3489.98 65.80 | `prop_am_door_lo_int101_01a_r` |  |
| `0x2E985693` | Starlet Motel: door | US-183, Frogswater | -5359.70 3497.53 65.80 | `prop_am_door_lo_int101_01a_r` |  |
| `0x74C3C4DD` | Starlet Motel: door | US-183, Frogswater | -5364.43 3494.91 65.80 | `prop_am_door_lo_int101_01a_r` |  |
| `0x78752059` | Starlet Motel: door | US-183, Frogswater | -5357.31 3473.01 65.80 | `prop_am_door_lo_int101_01a_l` |  |
| `0xE516113A` | Starlet Motel: door | US-183, Frogswater | -5350.17 3502.81 65.80 | `prop_am_door_lo_int101_01a_r` |  |
| `0xEC07F22D` | Starlet Motel: door, Vicki | US-183, Frogswater | -5362.56 3482.48 65.80 | `prop_am_door_lo_int101_vicki_01b_l` |  |
| `0x8E683E02` | Starlet Motel: door, commercial | US-183, Frogswater | -5339.51 3508.84 65.81 | `prop_am_door_com_03f_l` |  |
| `0x572F63CB` | Warehouse, Frogswater: door | US-183, Frogswater | -5447.62 3588.65 67.01 | `prop_am_door_comind_07a_l` |  |
| `0xA9E0892C` | Warehouse, Frogswater: door | US-183, Frogswater | -5445.66 3588.21 67.01 | `prop_am_door_comind_07a_r` |  |
| `0xDEEEF571` | Warehouse, Frogswater: door | US-183, Frogswater | -5446.73 3603.39 67.07 | `prop_am_door_comind_09a_l` |  |
| `0x808E1974` | Warehouse, Frogswater: roller door, 4 × 4 m | US-183, Frogswater | -5448.89 3593.64 67.00 | `prop_am_door_roller_08a_4mx4mxm5_gr` |  |
| `0xFDE30A9F` | Garage, Leonida State Prison: door, house | US-183, Leonida State Prison | -4976.01 2105.03 25.48 | `prop_am_door_res_17a_l` |  |
| `0x38B74FC2` | House, Leonida State Prison: door, house | US-183, Leonida State Prison | -5612.68 1083.57 53.54 | `prop_am_door_res_01a_l` |  |
| `0x2235E8CB` | Ambrosia: gate | US-35, Ambrosia | -2840.07 4595.16 22.82 | `prop_am_gate_swing_02a` |  |
| `0x4CA91C40` | Ambrosia: gate | US-35, Ambrosia | -2867.05 4544.63 23.00 | `prop_am_gate_swing_02a` |  |
| `0x0D640E3F` | Big Day Motel: door, house | US-35, Ambrosia | -2806.85 4514.14 22.89 | `prop_am_door_res_07a_r` |  |
| `0xB213D476` | ShoreFront: door, reinforced | US-35, Ambrosia | -2769.32 4385.98 22.28 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x0652753E` | 247 Gas Station: door | US-628, Millport | -1434.83 6374.01 40.24 | `prop_am_door_comind_06a_r` |  |
| `0x3BE9514B` | Belville: gate | US-70, Belville | -1655.96 3077.18 20.96 | `prop_am_gate_nb_lel02_01a_r` |  |
| `0x69C32D02` | Belville: gate | US-70, Belville | -1658.02 3071.52 20.96 | `prop_am_gate_nb_lel02_01a_l` |  |
| `0x87E13629` | House, Frogswater: door, house | US-70, Frogswater | -5121.88 4263.16 15.22 | `prop_am_door_res_01a_l` |  |
| `0xFF55F857` | House, Frogswater: door, house | US-70, Frogswater | -5113.59 4264.70 15.22 | `prop_am_door_res_01a_l` |  |
| `0x24742034` | Leith River: gate, security | US-70, Leith River | -8.93 4275.86 3.44 | `prop_am_gate_int_ter2b_security_01a_l` |  |
| `0x7D6F237E` | Leith River: gate, security | US-70, Leith River | -44.34 4272.45 3.43 | `prop_am_gate_int_ter2b_security_01a_l` |  |
| `0xDB4A5F2B` | Leith River: gate, security | US-70, Leith River | -42.11 4273.08 3.44 | `prop_am_gate_int_ter2b_security_01a_r` |  |
| `0x9550141B` | Stockyard: barrier, bridge | US-7A, Stockyard | -707.65 2198.60 9.55 | `prop_am_barrier_bridge_01a_r` |  |
| `0xDC9AC0CA` | Stockyard: barrier, bridge | US-7A, Stockyard | -640.21 2213.39 9.41 | `prop_am_barrier_bridge_01a_r` |  |
| `0x19545A22` | Brooks Boatworks: door | US-9, Port Gellhorn | -6571.66 4281.88 2.19 | `prop_am_door_comind_07a_r` |  |
| `0x1B039020` | Brooks Boatworks: door | US-9, Port Gellhorn | -6570.27 4317.54 2.11 | `prop_am_door_comind_07a_r` |  |
| `0x2B9AFEAF` | Brooks Boatworks: door | US-9, Port Gellhorn | -6572.89 4283.46 2.19 | `prop_am_door_comind_07a_l` |  |
| `0x2E16A8FE` | Brooks Boatworks: door | US-9, Port Gellhorn | -6567.24 4289.65 2.19 | `prop_am_door_comind_01a_l` |  |
| `0xE255DC79` | Brooks Boatworks: door | US-9, Port Gellhorn | -6567.23 4289.65 6.18 | `prop_am_door_comind_09a_l` |  |
| `0xF38DC135` | Brooks Boatworks: door | US-9, Port Gellhorn | -6571.74 4318.89 2.11 | `prop_am_door_comind_07a_l` |  |
| `0x6D6F8C0C` | Brooks Boatworks: door, commercial | US-9, Port Gellhorn | -6560.67 4276.84 2.19 | `prop_am_door_com_02a_r` |  |
| `0x7F322F91` | Brooks Boatworks: door, commercial | US-9, Port Gellhorn | -6562.24 4275.61 2.19 | `prop_am_door_com_02a_l` |  |
| `0xB72F8D87` | Brooks Boatworks: door, house | US-9, Port Gellhorn | -6574.48 4287.22 6.21 | `prop_am_door_res_07a_l` |  |
| `0x47A4A289` | Kingpin Bowling: door | US-9, Port Gellhorn | -6411.13 3232.76 4.53 | `prop_am_door_comind_02a_l` |  |
| `0x67B1B2E5` | Port Gellhorn: barrier, train | US-9, Port Gellhorn | -6601.49 3648.38 4.87 | `prop_am_barrier_train_01c` |  |
| `0xBD29CDDE` | Port Gellhorn: barrier, train | US-9, Port Gellhorn | -6608.03 3628.05 4.50 | `prop_am_barrier_train_01c` |  |
| `0xFAF83CC4` | Port Gellhorn: door, commercial | US-9, Port Gellhorn | -6539.55 3603.56 3.98 | `prop_am_door_com_15a_l` |  |
| `0x9750F268` | Big Pine: compound gate | Union Rd, Big Pine | -5280.09 -1288.67 36.54 | `prop_am_gate_compound_02b_l_nc` |  |
| `0xFEFBC1B0` | Big Pine: compound gate | Union Rd, Big Pine | -5267.81 -1289.96 36.53 | `prop_am_gate_compound_02b_r_nc` |  |
| `0x2A62032A` | Fleeca Bank: door | VCIA Circular, Salton | -1717.49 -506.34 3.71 | `prop_am_door_comind_01a_r` |  |
| `0xA15FA727` | Fleeca Bank: door | VCIA Circular, Salton | -1738.51 -510.39 3.71 | `prop_am_door_comind_01a_l` |  |
| `0x6B6EF1F8` | Fleeca Bank: door, reinforced | VCIA Circular, Salton | -1729.14 -495.87 3.71 | `prop_am_ld_door_reinforced_01a_l` |  |
| `0x697762E7` | Salton: door | VCIA Circular, Salton | -1868.34 -507.94 2.74 | `prop_am_door_comind_01a_l` |  |
| `0x283D5735` | Station or terminal, VCIA: door | VCIA Circular, VCIA | -2348.81 -823.05 4.25 | `prop_am_door_comind_07a_r` |  |
| `0xB5D9726B` | Station or terminal, VCIA: door | VCIA Circular, VCIA | -2348.81 -821.05 4.25 | `prop_am_door_comind_07a_l` |  |
| `0x908522E5` | Station or terminal, VCIA: roller door, 6 × 4 m | VCIA Circular, VCIA | -2348.84 -832.43 4.04 | `prop_am_door_roller_02a_6mx4mxm5` |  |
| `0xBDBDF583` | Pet Pep Veterinary: door | Vela Rota Dr, Capri | -6830.33 -6.40 8.48 | `prop_am_door_comind_06a_l` |  |
| `0x2BA682FA` | Uncle Jack's Liquor: door | Velo Fino Dr, Bayside | -380.57 1285.76 2.12 | `prop_am_door_comind_01a_r` |  |
| `0x39DBD874` | Ajax Gym: door | Vickery Dr, Oldby Island | 1452.01 1735.81 20.09 | `prop_am_door_comind_04a_r` |  |
| `0x89182358` | Ajax Gym: door | Vickery Dr, Oldby Island | 1445.87 1734.60 4.70 | `prop_am_door_comind_07a_r` |  |
| `0x9C830ABA` | Ajax Gym: door | Vickery Dr, Oldby Island | 1450.77 1732.11 4.70 | `prop_am_door_comind_04a_r` |  |
| `0xB98F0445` | Ajax Gym: door | Vickery Dr, Oldby Island | 1443.87 1734.61 4.70 | `prop_am_door_comind_07a_l` |  |
| `0x8AAA9AD5` | Fleeca Bank: door | Vickery Dr, Oldby Island | 1513.47 1843.91 4.92 | `prop_am_door_comind_01a_r` |  |
| `0x0F5D63FD` | Fleeca Bank: door, Fleeca | Vickery Dr, Oldby Island | 1501.82 1813.69 4.92 | `prop_am_door_fleeca_01a_l` |  |
| `0x906DA65B` | Fleeca Bank: door, Fleeca | Vickery Dr, Oldby Island | 1502.87 1841.54 4.92 | `prop_am_door_fleeca_01a_r` |  |
| `0xE3930C69` | Fleeca Bank: door, Fleeca | Vickery Dr, Oldby Island | 1504.86 1841.36 4.92 | `prop_am_door_fleeca_01a_l` |  |
| `0x0FAA6064` | Ajax Gym: door | Vineyard Dr, Oldby Island | 1411.76 1735.61 20.70 | `prop_am_door_comind_04a_r` |  |
| `0x9AD1C6CB` | Ajax Gym: door | Vineyard Dr, Oldby Island | 1415.22 1733.41 5.10 | `prop_am_door_comind_04a_r` |  |
| `0x29CEEE1A` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1422.96 1751.84 12.70 | `prop_am_door_com_06a_r` |  |
| `0xA1F8670A` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1411.66 1766.02 6.30 | `prop_am_door_com_06a_l` |  |
| `0xBA079DD0` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1404.96 1766.03 6.30 | `prop_am_door_com_06a_r` |  |
| `0xDE140F70` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1407.31 1764.78 6.30 | `prop_am_door_com_06a_r` |  |
| `0xF152BDF2` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1409.31 1764.78 6.30 | `prop_am_door_com_06a_l` |  |
| `0xF15A7D16` | Ajax Gym: door, commercial | Vineyard Dr, Oldby Island | 1424.96 1751.84 12.70 | `prop_am_door_com_06a_l` |  |
| `0x18560E8F` | Caliber Jewelry: door, commercial | Vineyard Dr, Washington Island | 1537.55 2086.96 5.36 | `prop_am_door_com_03b_r` |  |
| `0x7ED15B84` | Caliber Jewelry: door, commercial | Vineyard Dr, Washington Island | 1539.22 2088.05 5.36 | `prop_am_door_com_03b_l` |  |
| `0x33208A1D` | Fleeca Bank: door | Viola St, Ocean Beach | 1729.58 58.01 2.36 | `prop_am_door_comind_01a_l` |  |
| `0x45D22F80` | Fleeca Bank: door, reinforced | Viola St, Ocean Beach | 1709.43 66.69 2.36 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x0F1A6339` | House, Tortoise Lake: door, house | Viola St, Tortoise Lake | -6640.81 75.83 8.48 | `prop_am_door_res_01a_l` |  |
| `0x95066853` | House, Tortoise Lake: door, house | Viola St, Tortoise Lake | -6629.09 78.10 8.48 | `prop_am_door_res_03b_r` |  |
| `0xA73F0CC4` | House, Tortoise Lake: door, house | Viola St, Tortoise Lake | -6628.46 74.28 8.48 | `prop_am_door_res_02a_r` |  |
| `0xB1692118` | House, Tortoise Lake: door, house | Viola St, Tortoise Lake | -6629.65 69.63 8.48 | `prop_am_door_res_02a_l` |  |
| `0x32026CB3` | Waning Sands: door | Waning Sands | -766.26 4376.51 19.15 | `prop_am_door_comind_10a_l` |  |
| `0x9FFBE7DD` | National Coast Guard: door | Waxman Island | 1110.90 -38.14 4.03 | `prop_am_door_comind_10a_r` |  |
| `0xCAB3BD48` | National Coast Guard: door | Waxman Island | 1111.80 -39.93 4.03 | `prop_am_door_comind_10a_l` |  |
| `0x020F899A` | National Coast Guard: door, commercial | Waxman Island | 1088.65 -48.70 4.04 | `prop_am_door_com_02a_l` |  |
| `0xCC331DDE` | National Coast Guard: door, commercial | Waxman Island | 1089.57 -50.47 4.04 | `prop_am_door_com_02a_r` |  |
| `0x0D7B22E2` | Waxman Island: chain-link gate | Waxman Island | 947.82 -304.19 4.01 | `prop_am_gate_fencechainlink_06b` |  |
| `0x1D7E826C` | Waxman Island: chain-link gate | Waxman Island | 855.58 -263.77 3.94 | `prop_am_gate_fencechainlink_06a` |  |
| `0x435A4E33` | Waxman Island: chain-link gate | Waxman Island | 857.82 -258.10 3.94 | `prop_am_gate_fencechainlink_06a` |  |
| `0x7C7500D0` | Waxman Island: chain-link gate | Waxman Island | 955.61 -295.09 4.01 | `prop_am_gate_fencechainlink_06b` |  |
| `0xA70BAC57` | Waxman Island: chain-link gate | Waxman Island | 968.47 -306.30 4.06 | `prop_am_gate_fencechainlink_01d` |  |
| `0xB27042EC` | Waxman Island: chain-link gate | Waxman Island | 961.14 -315.40 4.08 | `prop_am_gate_fencechainlink_01d` |  |
| `0xD565BE8C` | Hair By Clair: door | West Mariana Ave, Capri | -6956.25 173.12 12.66 | `prop_am_door_comind_01a_l` |  |
| `0x9D157713` | Downtown: door | West Royale St, Downtown | -709.19 -176.20 2.47 | `prop_am_door_dn_20_01a_r` |  |
| `0xE9F1E7EC` | Downtown: door | West Royale St, Downtown | -711.19 -176.20 2.46 | `prop_am_door_dn_20_01a_l` |  |
| `0x4C016465` | Driscoll Tower: door | West Royale St, Downtown | -713.43 -144.28 44.32 | `prop_am_door_comind_02a_l` |  |
| `0x5FE6AD2B` | Fleeca Bank: door | West Royale St, Downtown | -726.13 -135.41 2.00 | `prop_am_door_comind_05a_r` |  |
| `0x6198FA36` | Fleeca Bank: door, 1.1 m | West Royale St, Downtown | -721.13 -159.11 2.00 | `mint_door_36a_1m1_of_r` |  |
| `0xD195320C` | Fleeca Bank: door, reinforced | West Royale St, Downtown | -730.69 -153.96 2.00 | `prop_am_ld_door_reinforced_01a_r` |  |
| `0x45379F49` | Little Cuba: barrier, train | West Royale St, Little Cuba | -1437.73 -375.63 2.97 | `prop_am_barrier_train_01c` |  |
| `0x08B6EC00` | Little Cuba: barrier, train | Westbrook Dr, Little Cuba | -1542.64 453.00 2.76 | `prop_am_barrier_train_01c` |  |
| `0xBC9C53CC` | Little Cuba: barrier, train | Westbrook Dr, Little Cuba | -1545.93 477.66 2.76 | `prop_am_barrier_train_01c` |  |
| `0x717E4CE1` | Little Cuba: chain-link gate | Westbrook Dr, Little Cuba | -1394.45 -213.82 2.76 | `prop_am_gate_fencechainlink_06a` |  |
| `0x9B6520B6` | Little Cuba: chain-link gate | Westbrook Dr, Little Cuba | -1394.84 -207.75 2.64 | `prop_am_gate_fencechainlink_06a` |  |
| `prop_am_gate_fencewire_01d_l` | Little Cuba: gate, fence, wire | Westbrook Dr, Little Cuba | -1547.37 259.78 2.47 | `prop_am_gate_fence_wire_03a_r` |  |
| `prop_am_gate_fencewire_01d_r` | Little Cuba: gate, fence, wire | Westbrook Dr, Little Cuba | -1547.45 255.75 2.47 | `prop_am_gate_fence_wire_03a_r` |  |
| `0x3A89AD87` | Little Cuba: gate, wire fence | Westbrook Dr, Little Cuba | -1270.51 -379.92 2.36 | `prop_am_gate_fencewire_01c` |  |
| `0x35345C15` | Strip club, Little Cuba: door | Westbrook Dr, Little Cuba | -1511.14 234.14 2.33 | `prop_am_door_comind_01a_r` |  |
| `0x8A408630` | Strip club, Little Cuba: door | Westbrook Dr, Little Cuba | -1511.14 212.04 2.33 | `prop_am_door_comind_01a_l` |  |
| `0xE4A056C9` | Strip club, Little Cuba: door | Westbrook Dr, Little Cuba | -1531.64 243.87 2.73 | `prop_am_door_comind_04a_l` |  |
| `0x71499B38` | Vice-Dale Water Dept.: door | Westbrook Dr, Little Cuba | -1224.74 -412.57 2.34 | `prop_am_door_comind_07a_l` |  |
| `0xBB91AFC7` | Vice-Dale Water Dept.: door | Westbrook Dr, Little Cuba | -1222.92 -411.73 2.34 | `prop_am_door_comind_07a_r` |  |
| `0xF366156E` | Vice-Dale Water Dept.: door | Westbrook Dr, Little Cuba | -1223.74 -404.55 2.34 | `prop_am_door_comind_05a_r` |  |
| `0x54118948` | Rockridge: gate, wire fence | Westbrook Dr, Rockridge | -1545.85 530.01 2.69 | `prop_am_gate_fencewire_01c_nc` |  |
| `0x8BF552F7` | Saber Shipping: door | Westbrook Dr, Rockridge | -1557.11 592.18 10.94 | `prop_am_door_comind_02a_l` |  |
| `0xB45502CE` | Saber Shipping: door | Westbrook Dr, Rockridge | -1546.46 596.08 3.40 | `prop_am_door_comind_04a_l` |  |
| `0xD05AEC14` | Saber Shipping: door | Westbrook Dr, Rockridge | -1533.92 605.40 3.40 | `prop_am_door_comind_04a_l` |  |
| `0xFDAFC6B1` | Saber Shipping: door | Westbrook Dr, Rockridge | -1536.76 614.20 3.40 | `prop_am_door_comind_04a_l` |  |
| `0xCB9DC9CE` | Saber Shipping: door, commercial | Westbrook Dr, Rockridge | -1560.46 592.00 3.27 | `prop_am_door_com_03f_l` |  |
| `0xB2E8D47E` | Kingfishers Shack: door, house | Wetman Bay | -4509.80 -4430.92 3.15 | `prop_am_door_res_16a_r` |  |
| `0xFF1687AD` | Kingfishers Shack: door, house | Wetman Bay | -4481.12 -4435.99 1.43 | `prop_am_door_res_16a_l` |  |
| `0xEEAD90E2` | Shed, Wetman Bay: door, house | Wetman Bay | -4163.59 -4377.48 0.94 | `prop_am_door_res_07a_r` |  |

## Garage doors and shutters

| Door | What it is | Near | Place | Model | Layer |
|---|---|---|---|---|---|
| `0x0049C051` | Hog Stars: roller door, 3.5 × 3 m | Acacia St, Ambrosia | -2774.43 4063.64 22.66 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x098CDF73` | Paint shop, Ambrosia: roller door, 5 × 4 m | Acacia St, Ambrosia | -2704.05 4012.31 23.18 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0xBBB20E88` | National Coast Guard: roller door, 3 × 3.5 m | Admiral Cswy, Waxman Island | 1097.16 -15.64 4.04 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0xC989AA37` | National Coast Guard: roller door, 3 × 3.5 m | Admiral Cswy, Waxman Island | 1093.10 -5.23 4.04 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x0F5535CD` | National Coast Guard: roller door, 4.5 × 4 m | Admiral Cswy, Waxman Island | 1077.24 -20.26 4.03 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xD573C76C` | Storeroom, Waxman Island: roller door, 3.5 × 3 m | Admiral Cswy, Waxman Island | 437.78 204.81 1.54 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xAF249432` | A. C. Refinery: roller door, 4.5 × 4 m | Ambrosia | -2965.16 3386.04 14.74 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xBD6330AF` | A. C. Refinery: roller door, 4.5 × 4 m | Ambrosia | -2971.14 3386.57 14.74 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xCCDFA901` | Garage, Ambrosia: garage door, 3 × 2.7 m | Ambrosia | -3185.06 3754.55 23.85 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x55805FD0` | Paint shop, Ocean Beach: roller door, 5 × 3.5 m | Atlantic Ct, Ocean Beach | 1826.55 917.05 2.96 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xC32B58AA` | Storage unit, Ocean Beach: roller door, 2 × 2.7 m | Atlantic Ct, Ocean Beach | 1814.97 1049.28 3.11 | `prop_am_door_roller_02a_2mx2m7xm5` |  |
| `0xAB3B27F5` | Storage unit, Ocean Beach: roller door, 5 × 3.5 m | Atlantic Ct, Ocean Beach | 1825.35 1020.57 2.86 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xEC8FA71F` | Garage, Port Gellhorn: garage door, 3 × 2.7 m | Bastion St, Port Gellhorn | -6851.57 3774.67 2.55 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xA103751A` | Garage, Watson Bay: garage door, 3 × 2.7 m | Baypoint Rd, Watson Bay | -4561.14 -2939.54 1.66 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xB71C9878` | Garage, Watson Bay: garage door, 3 × 2.7 m | Baypoint Rd, Watson Bay | -4584.73 -2936.66 1.46 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xB958FE21` | Sunrise Motel: roller door, 3 × 2.7 m | Bayside Dr, Tequesta | -947.48 -930.56 2.10 | `prop_am_door_roller_02a_3mx2m7xm5` |  |
| `0xD0EC7326` | Xero Gas Station: roller door, 3.5 × 3 m | Bayside Dr, Tequesta | -1098.48 -890.74 1.72 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xE5E89E59` | Sky Garage: roller door, 4.5 × 3 m | Bayside Dr, Tequesta Retreat | -3.11 -959.26 163.34 | `prop_am_door_roller_4m5x3mxm5` | `bk_04_int_sky_a` |
| `0x5561B74A` | Tequesta Retreat: roller door, 6 × 3 m | Bayside Dr, Tequesta Retreat | 5.23 -982.04 4.32 | `prop_am_door_roller_01a_6mx3mxm5` |  |
| `0x5F07620A` | Tequesta Retreat: roller door, 6 × 3 m | Bayside Dr, Tequesta Retreat | 0.33 -1003.28 4.32 | `prop_am_door_roller_01a_6mx3mxm5` |  |
| `0xD4B41D21` | House, Capri: garage door, 3 × 2.7 m | Bayview Ave, Capri | -6750.67 36.73 9.84 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x6EE97461` | Paper Boys: roller door, 3.5 × 3 m | Belville | -1039.23 2966.69 12.07 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x325EB6D7` | Paper Boys: roller door, 3.5 × 3.5 m | Belville | -996.18 2966.52 11.07 | `prop_am_door_roller_03a_3m5x3m5xm5` |  |
| `0xD14D74B6` | Paper Boys: roller door, 3.5 × 3.5 m | Belville | -992.03 2967.11 11.07 | `prop_am_door_roller_03a_3m5x3m5xm5` |  |
| `0x8BAE6D8F` | Irons Building Supply: roller door, 4.5 × 4 m | Birch St, Ambrosia | -3014.75 3959.61 21.19 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x45BBF42C` | Warehouse, Bluegrass: roller door, 4.5 × 4 m | Bluegrass | -3527.89 -2004.52 2.93 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x76B48726` | Paint shop, Washington Island: roller door, 5 × 3.5 m | Bonita Ct, Washington Island | 1483.66 2146.64 4.43 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0xF778BA79` | Paint shop, Waxman Island: roller door, 5 × 3.5 m | Bowsprit St, Waxman Island | 129.94 290.56 1.98 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x66B643D4` | Goliath Global: roller door, 3.5 × 4 m | Breakwater Quarry | -3758.20 -992.82 2.88 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0x3E3D5BFC` | Garage, Vice Beach: garage door, 3 × 2.7 m | Cabega St, Vice Beach | 1557.02 1193.08 3.47 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x7E5F2E6A` | Storage unit, La Perle: roller door, 5 × 3.5 m | Caledonia Blvd, La Perle | -670.75 1385.52 2.10 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x45DC1DAC` | Gambit Bay: roller door, 2 × 2.7 m | Calypso Ave, Gambit Bay | -2257.61 -5554.22 2.64 | `prop_am_door_roller_02a_2mx2m7xm5` |  |
| `0x07C222E2` | J. F. Seaplane Base: roller door, 3 × 3.5 m | Caravel Ct, Lake Leonida | -1516.57 4475.68 20.87 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0xFFCBE71F` | House, Tortoise Lake: garage door, 3 × 2.7 m | Cassia St, Tortoise Lake | -6542.63 12.88 7.22 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x2FA4F16F` | Warehouse, Catalan Bay: roller door, 3.5 × 3 m | Catalan Bay | 1283.41 -575.85 4.26 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xBFDFF156` | Waste Water Plant: door | Catalan Bay | 487.10 -1255.44 -2.02 | `prop_am_door_flushingchamber_01a` |  |
| `0x9D002AEB` | Paint shop, Leith River: roller door, 5 × 4 m | Catalan Blvd, Leith River | 312.51 3756.86 1.52 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0x9A3C7BB7` | Garage, Catalan Key: garage door, 6 × 2.6 m | Catalan Key | -449.28 -2741.63 2.93 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0x85E72093` | Storage unit, Port Gellhorn: roller door, 3 × 4 m | Cavalry St, Port Gellhorn | -6419.60 3320.14 3.87 | `prop_am_door_roller_02a_3mx4mxm5` |  |
| `0x3B567B61` | Watkins Auto Parts: roller door, 4.5 × 4 m | Cavalry St, Port Gellhorn | -6443.20 3284.46 3.57 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x4CE6D808` | Store n' Bolt: roller door, 3.5 × 3.5 m | Cedar St, Ambrosia | -2919.59 4216.07 22.62 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xF3381B06` | Store n' Bolt: roller door, 3.5 × 3.5 m | Cedar St, Ambrosia | -2932.76 4209.32 22.62 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0x30275234` | Farmfix: roller door, 5 × 4 m | Chastity Ave, Belville | -1183.40 3735.92 34.45 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x5CDE2DDB` | Farmfix: roller door, 5 × 4 m | Chastity Ave, Belville | -1202.55 3735.92 34.45 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0xC507FF8D` | Farmfix: roller door, 5 × 4 m | Chastity Ave, Belville | -1189.86 3735.92 34.45 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x63C1C307` | Garage, Hamlet: garage door, 3 × 2.7 m | Cicada Ave, Hamlet | -2814.89 -3331.16 3.43 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x79F4EC7C` | Leonida Carrier Ltd: roller door, 3.5 × 4 m | Criollo Way, Balsero | -2316.55 671.27 2.34 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0xA77E18EE` | Leonida Carrier Ltd: roller door, 3.5 × 4 m | Criollo Way, Balsero | -2335.88 692.97 3.33 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0x200801F1` | Brock's Antiques: roller door, 3 × 2.7 m | Crockett Ter, Decor District | -375.54 2248.91 2.13 | `prop_am_door_roller_02a_3mx2m7xm5` |  |
| `0x12CD4D77` | Victor's Autocare: roller door, 5 × 3.5 m | Del Rio Blvd, Crosstown | -1012.98 1175.83 4.18 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x57818221` | Lockup: roller door, 3.5 × 3 m | Del Rio Blvd, La Perle | -985.40 1345.08 3.64 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x319B8C52` | Palmis Liquor: roller door, 2 × 2.7 m | Del Rio Blvd, La Perle | -1066.68 1258.61 4.18 | `prop_am_door_roller_01a_2mx2m7xm5` |  |
| `0xA29C1DFC` | Ship Shapes: roller door, 3 × 3.5 m | Del Rio Blvd, La Perle | -1055.43 1613.09 3.59 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0xDA78923B` | Storage unit, La Perle: door, industrial, 5 × 3.5 m | Del Rio Blvd, La Perle | -978.28 1382.24 3.51 | `prop_am_door_ind_01a_5mx3m5x4m` |  |
| `0xD6B0C538` | Vetiver Minimarket: roller door, 3.5 × 3.5 m | Del Rio Blvd, La Perle | -993.32 1541.79 3.56 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0x06BEF44F` | Ziggy's Auto Shop: roller door, 3.5 × 3 m | Del Rio Blvd, La Perle | -1010.47 1255.70 3.78 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xCF51C498` | Synthetics Lab: roller door, 3 × 2.7 m | Del Rio Blvd, Rockridge | -1060.60 1138.83 4.53 | `prop_am_door_roller_02a_3mx2m7xm5` | `0x5d38d6f91eec9aa8` |
| `0xFD0D93B5` | Synthetics Lab: roller door, 3 × 2.7 m | Del Rio Blvd, Rockridge | -1060.62 1138.82 4.53 | `prop_am_door_roller_02a_3mx2m7xm5` | `sn_22_druglab_intact_int` |
| `0x5CB700AD` | Garage, Leaf Links: garage door, 7 × 3 m | Delamore Dr, Leaf Links | 361.55 2697.43 2.99 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x27C6BE60` | Paper Boys: roller door, 3 × 3.5 m | Discovery St, Belville | -1023.95 2922.63 11.07 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x4D449F6B` | Paper Boys: roller door, 3 × 3.5 m | Discovery St, Belville | -1015.33 2923.84 11.07 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x829C9DD8` | Paper Boys: roller door, 3 × 3.5 m | Discovery St, Belville | -994.85 2957.02 11.07 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x8EED9D1B` | Paper Boys: roller door, 3 × 3.5 m | Discovery St, Belville | -1010.87 2924.47 11.07 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0xD6C8292A` | Paper Boys: roller door, 3.5 × 3 m | Discovery St, Belville | -1032.42 2939.82 11.07 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xC5760E82` | 247 Gas Station: roller door, 3.5 × 3 m | Discovery St, Emerald Springs | -3385.53 2818.60 11.66 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x2C869114` | A. C. Warehouse: roller door, 3 × 3.5 m | Dogwood St, Ambrosia | -2893.30 3722.29 17.12 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x622CFC60` | A. C. Warehouse: roller door, 4.5 × 4 m | Dogwood St, Ambrosia | -2900.39 3711.15 17.08 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x3C28D083` | House, Gambit Bay: garage door, 3 × 2.7 m | Dolphin Dr, Gambit Bay | -1932.89 -5449.92 2.31 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x5F1269E9` | Garage, Shoeless Keys: garage door, 3 × 2.7 m | Dolphin Dr, Shoeless Keys | -1868.25 -5337.22 2.50 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x5385C8B8` | Leonida Customs: roller door, 4 × 4 m | Draper Island | -7666.89 4673.98 5.05 | `prop_am_door_roller_08a_4mx4mxm5` |  |
| `0xBDCC1ECF` | Leonida Customs: roller door, 4 × 4 m | Draper Island | -7661.10 4674.02 5.05 | `prop_am_door_roller_08a_4mx4mxm5` |  |
| `0xB45A66DE` | Krystal Inc Electronics: roller door, 5 × 3.5 m | El Joven Blvd, Southside | -1698.49 -1832.74 5.06 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x49F306EC` | Apollo Aggregates: roller door, 5 × 4 m | Emory Ave, Peacock Estates | -1839.36 -2891.70 3.94 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0xFE3DEF7F` | Apollo Aggregates: roller door, 5 × 4 m | Emory Ave, Peacock Estates | -1826.69 -2889.71 3.94 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x366E7525` | Peacock Estates: garage door, 3 × 2.7 m | Emory Ave, Peacock Estates | -1506.53 -2506.21 2.93 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xC4AB11A0` | Peacock Estates: garage door, 3 × 2.7 m | Emory Ave, Peacock Estates | -1503.04 -2507.84 2.92 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xDA003C4A` | Peacock Estates: garage door, 3 × 2.7 m | Emory Ave, Peacock Estates | -1498.78 -2489.92 2.95 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xE83AD8BF` | Peacock Estates: garage door, 3 × 2.7 m | Emory Ave, Peacock Estates | -1495.28 -2491.55 2.95 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x4CE32E2F` | Garage, Vinewood Beach: garage door, 7 × 3 m | Flamingo Pkwy, Vinewood Beach | 637.43 3790.70 4.43 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x6B4E9DB6` | Garage, Vinewood Beach: garage door, 7 × 3 m | Flamingo Pkwy, Vinewood Beach | 602.67 3766.70 2.97 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x8AEA06AF` | Garage, Vinewood Beach: garage door, 7 × 3 m | Flamingo Pkwy, Vinewood Beach | 613.10 3776.81 2.97 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0xA1859251` | Garage, Vinewood Beach: garage door, 7 × 3 m | Flamingo Pkwy, Vinewood Beach | 609.78 3755.23 2.97 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0xE0D06B4B` | Garage, Vinewood Beach: garage door, 7 × 3 m | Flamingo Pkwy, Vinewood Beach | 647.06 3775.17 4.43 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x837389E0` | Garage, Waning Sands: garage door, 6 × 2.6 m | Flamingo Pkwy, Waning Sands | 182.20 4872.32 3.72 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0xF9713E45` | House, Tortoise Lake: garage door, 3 × 2.7 m | Fortuna St, Tortoise Lake | -6642.45 81.55 8.48 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x1B11953A` | Freedom City, arcade game Street Trash 3: roller door, 4.5 × 3 m | Freedom City, arcade game Street Trash 3 | 2068.96 -6592.66 150.09 | `prop_am_door_roller_4m5x3mxm5` | `survivor_city` |
| `0x2C727315` | Walker Farm: roller door, 5 × 4 m | Frogswater | -4721.18 4162.97 41.71 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0xA5B7A821` | Garage, Peacock Estates: garage door, 6 × 3 m | Gable Dr, Peacock Estates | -1053.87 -2677.40 2.06 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0xB7F24C9E` | Garage, Peacock Estates: garage door, 6 × 3 m | Gable Dr, Peacock Estates | -1047.44 -2675.68 2.06 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0x7B173D6D` | Garage, Peacock Estates: garage door, 7 × 3 m | Gable Dr, Peacock Estates | -1069.57 -2655.52 2.78 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x483C0974` | Garage, Gambit Bay: garage door, 3 × 2.7 m | Gale St, Gambit Bay | -2000.90 -5533.43 2.66 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x70606D8E` | Whisler Motorsport: door, industrial, 4.5 × 5 m | Gellhorn | -6446.50 2598.12 16.67 | `prop_am_door_ind_01a_4m5x5mx5m5` |  |
| `0xDBC67CBA` | Whisler Motorsport: door, industrial, 4.5 × 5 m | Gellhorn | -6422.97 2604.42 16.67 | `prop_am_door_ind_01a_4m5x5mx5m5` |  |
| `0xAF3E8BAD` | Garage, Port Gellhorn: door, industrial, 3.5 × 3 m | Gellhorn Ave, Port Gellhorn | -6422.69 4353.48 10.25 | `prop_am_door_ind_01a_3m5x3mx3m` |  |
| `0xC7F21B71` | Garage, Port Gellhorn: door, industrial, 3.5 × 3 m | Gellhorn Ave, Port Gellhorn | -6292.46 4497.88 10.23 | `prop_am_door_ind_01a_3m5x3mx3m` |  |
| `0xF74580D5` | Garage, Port Gellhorn: garage door, 3 × 2.7 m | Gellhorn Ave, Port Gellhorn | -6345.23 4374.11 11.09 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xB60049C1` | June Import & Export: door, industrial, 5 × 3.5 m | Glenwood Ave, Port Gellhorn | -6487.98 3561.95 4.28 | `prop_am_door_ind_01a_5mx3m5x4m` |  |
| `0x086292A7` | House, Belville: garage door, 6 × 2.6 m | Grace Ave, Belville | -1435.24 2988.12 14.23 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0xDC525816` | Warehouse, Ocean Beach: roller door, 3.5 × 4 m | Grape St, Ocean Beach | 1800.18 609.02 2.13 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0x83D43C66` | Port VC Terminal: roller door, 4.5 × 4 m | Gulf St, Waxman Island | 381.30 -386.60 4.01 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x94C75CEC` | Port VC Terminal: roller door, 4.5 × 4 m | Gulf St, Waxman Island | 233.33 -346.90 4.01 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xEE7C104C` | Port VC Terminal: roller door, 4.5 × 4 m | Gulf St, Waxman Island | 239.71 -348.61 4.01 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xF691A17B` | Port VC Terminal: roller door, 4.5 × 4 m | Gulf St, Waxman Island | 387.67 -388.31 4.01 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xC417CC46` | Storage unit, Hamlet: roller door, 3 × 3 m | Hamlet | -2948.56 -2659.72 8.14 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xA1D4095E` | The Grain of Truth: roller door, 3.5 × 3 m | Harborside Ave, Ocean Beach | 1353.30 561.28 3.50 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xC5D61460` | Ocean Beach: roller door, 5 × 4 m | Huevo St, Ocean Beach | 1770.73 450.48 2.35 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0xEFD80F8E` | Hyde Island: roller door, 3.5 × 4 m | Hyde Island | -2792.87 8820.22 -0.65 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0xA15D4593` | Paint shop, Millport: roller door, 5 × 3.5 m | Jackson Lane, Millport | -1086.21 6522.32 27.76 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x8304D1B5` | Uncle Jack's Liquor: roller door, 3.5 × 3.5 m | Kindly Way, Port Gellhorn | -6404.40 3864.97 16.66 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0x9896FCD9` | Uncle Jack's Liquor: roller door, 3.5 × 3.5 m | Kindly Way, Port Gellhorn | -6404.40 3860.78 16.66 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xA3ACB6D6` | Garage, Watson Bay: garage door, 3 × 2.7 m | Kingston Rd, Watson Bay | -4712.88 -3002.84 2.43 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x956156C9` | Custom garage, Lake Tallaloko: roller door, 10 × 6.5 m | Lake Tallaloko | -1170.52 7636.87 2.97 | `prop_am_door_roller_02a_10mx6m5xm5` |  |
| `0xAA4829D9` | Garage, Ambrosia: garage door, 6 × 2.6 m | Lakewood Way, Ambrosia | -2693.38 4323.20 22.23 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0xC7433333` | Boat House: roller door, 5 × 4 m | Loggerhead Rd, Bobcat Key | -6005.96 -2434.14 1.30 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x0B96D776` | H J Edwards Airport: roller door, 3 × 3 m | Loggerhead Rd, Bobcat Key | -5908.63 -2436.88 1.66 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0x02F67031` | H J Edwards Airport: roller door, 5 × 4 m | Loggerhead Rd, Bobcat Key | -5939.72 -2415.10 1.61 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x2FDD53BE` | Custom garage, Watson Bay: roller door, 10 × 6.5 m | Loggerhead Rd, Watson Bay | -5216.74 -2913.30 1.80 | `prop_am_door_roller_02a_10mx6m5xm5` |  |
| `0x89519D56` | Garage, MacAlister Gold Mine: garage door, 3.5 × 3 m | MacAlister Gold Mine | -4541.80 7527.61 2.91 | `prop_am_door_gar_03a_3m5x3mx4m5` |  |
| `0x2F0D9F10` | Garage, Leith River: garage door, 3 × 2.7 m | Mamey Cir, Leith River | -72.83 3596.96 2.74 | `prop_am_door_gar_03b_3mx2m7x4m5` |  |
| `0x391ECDE9` | Garage, Leith River: garage door, 3 × 2.7 m | Mamey Cir, Leith River | 102.46 3567.46 2.66 | `prop_am_door_gar_03b_3mx2m7x4m5` |  |
| `0x7D0A95D9` | House, Leith River: garage door, 3 × 2.7 m | Mamey Cir, Leith River | -22.52 3511.60 2.68 | `prop_am_door_gar_03b_3mx2m7x4m5` |  |
| `0xA87D9A4B` | Ambrosia Liquors: roller door, 3.5 × 3 m | Maple Ln, Ambrosia | -3224.86 4242.76 27.43 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xB882BE8C` | Paint shop, Boone Speedway: roller door, 5 × 3.5 m | Mayhaw St, Boone Speedway | -2962.21 -3442.17 8.02 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xEBEBC51C` | Factory, Millport: roller door, 4 × 4 m | Millport | -777.36 6481.31 4.89 | `prop_am_door_roller_08a_4mx4mxm5` |  |
| `0x8CEBC58D` | Dock Coal Co.: roller door, 4.5 × 4 m | Moreau | -3499.27 7598.89 72.18 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x17384A46` | Paint shop, Stockyard: roller door, 5 × 4 m | NE 14th St, Stockyard | -443.68 1744.90 2.06 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0x6C372692` | Storage unit, Stockyard: roller door, 5 × 3.5 m | NE 15th St, Stockyard | -345.41 1706.22 2.05 | `prop_am_door_roller_02a_5mx3m5xm5_kmk` |  |
| `0xC657DAD6` | Storage unit, Stockyard: roller door, 5 × 3.5 m | NE 15th St, Stockyard | -341.75 1712.53 2.05 | `prop_am_door_roller_02a_5mx3m5xm5_msg` |  |
| `0xDCBD6503` | Stockyard Speedshop: roller door, 4.5 × 4 m | NE 16th St, Stockyard | -252.37 1947.89 2.76 | `prop_am_door_roller_02a_4m5x4mxm5_cbl` |  |
| `0x45AC5898` | Vice Noveltease: roller door, 4 × 4 m | NE 17th St, Decor District | -200.74 2036.89 2.06 | `prop_am_door_roller_08a_4mx4mxm5` |  |
| `0xF4BDAB5D` | Brock's Antiques: roller door, 3 × 3.5 m | NE 19th St, Decor District | -398.30 2257.76 2.13 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x11426466` | Brock's Antiques: roller door, 3.5 × 3.5 m | NE 19th St, Decor District | -391.35 2240.29 2.13 | `prop_am_door_roller_03a_3m5x3m5xm5` |  |
| `0x7731F558` | Pizza Pete: roller door, 3.5 × 3.5 m | NE 1st Ave, Crosstown | -596.38 654.40 1.86 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xE16349B5` | Pizza Pete: roller door, 3.5 × 3.5 m | NE 1st Ave, Crosstown | -592.18 654.41 1.86 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xEDBA4939` | Downtown: roller door, 4.5 × 4 m | NE 1st St, Downtown | -598.75 -97.37 1.89 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x0EB560FE` | Big House Storage: roller door, 3.5 × 3 m | NE 2nd Ave, Crosstown | -619.49 739.80 2.08 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xE4DE8D45` | Big House Storage: roller door, 3.5 × 3 m | NE 2nd Ave, Crosstown | -615.29 739.80 2.08 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xE3A1CF0E` | Xero Gas Station: roller door, 3.5 × 3 m | NE 3rd Ave, Crosstown | -698.20 1145.63 2.24 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x0AECE34E` | Kirkwood Distribution: roller door, 3 × 2.7 m | NE 4th Ave, La Perle | -656.20 1349.33 1.61 | `prop_am_door_roller_02a_3mx2m7xm5` |  |
| `0xFCE04735` | Kirkwood Distribution: roller door, 4.5 × 4 m | NE 4th Ave, La Perle | -653.63 1337.00 1.59 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xCDCA71AB` | Vice Vinyl: garage door, 4.5 × 4 m | NE 5th Ave, Stockyard | -391.09 1693.00 2.18 | `prop_am_door_gar_05c_4m5x4mx4m7` |  |
| `0xCDBD9F0D` | Warehouse, Rockridge: roller door, 3.5 × 3 m | NW 11th St, Rockridge | -1302.70 1251.05 3.18 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x22DB1179` | Salton: roller door, 3 × 3.5 m | NW 12th Ave, Salton | -1779.08 459.39 3.52 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x082F6974` | Salton: roller door, 3.5 × 3 m | NW 12th Ave, Salton | -1778.04 478.42 2.53 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xB59536EB` | Salton: roller door, 3.5 × 3.5 m | NW 12th Ave, Salton | -1759.19 455.68 3.53 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xC12D8395` | Storage unit, Salton: roller door, 5 × 3.5 m | NW 12th Ave, Salton | -1820.48 442.52 2.51 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xD2447B1F` | Paint shop, Salton: roller door, 5 × 3.5 m | NW 14th Ave, Salton | -1828.32 358.28 2.36 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0xC2299DD2` | Lowballers Customs: roller door, 4.5 × 4 m | NW 15th Ave, Salton | -2248.05 296.02 2.47 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x9C2B459C` | Cooper Shipping: roller door, 3.5 × 3 m | NW 15th St, Balsero | -1970.56 754.31 2.16 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xA5D0EC6E` | Synthetics Lab: roller door, 3 × 2.7 m | NW 15th St, Balsero | -1980.20 838.40 2.17 | `prop_am_door_roller_02a_3mx2m7xm5` | `id_09c_druglab_intact_int` |
| `0xA6048816` | Vice Auto Customs: door, industrial, 5 × 3.5 m | NW 17th St, Salton | -1610.66 385.49 2.35 | `prop_am_door_ind_01a_5mx3m5x4m` |  |
| `0x61102113` | Euroform Automotive: roller door, 4.5 × 4 m | NW 1st St, Little Cuba | -1152.45 -134.59 0.94 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xB53AB338` | Euroform Automotive: roller door, 4.5 × 4 m | NW 1st St, Little Cuba | -1147.14 -134.59 0.94 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xF5F9785C` | Euroform Automotive: roller door, 4.5 × 4 m | NW 1st St, Little Cuba | -1157.79 -134.59 0.94 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xC555F85B` | Balsero: roller door, 4 × 4 m | NW 27th St, Balsero | -2355.64 768.18 2.51 | `prop_am_door_roller_08a_4mx4mxm5` |  |
| `0xBA5473FF` | Rideout Customs: roller door, 5 × 3.5 m | NW 2nd Ave, Crosstown | -873.98 963.57 2.01 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x2C146E57` | Storage unit, Crosstown: roller door, 3.5 × 3.5 m | NW 2nd Ave, Crosstown | -916.54 877.55 3.51 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `mint_door_shutter_ss10_pay1b_01a` | Payday Loans Store: door, shutter | NW 4th Ave, Little Cuba | -1295.18 447.95 6.41 | `mint_door_shutter_ss10_pay1b_01a` |  |
| `0x0AFB929A` | Payday Loans Store: roller door, 3.5 × 3 m | NW 4th Ave, Little Cuba | -1297.86 453.91 1.36 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x4FBFAA9E` | Spire Theatre: roller door, 3.5 × 3 m | NW 4th Ave, Little Cuba | -1237.56 80.28 0.11 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x28DAF934` | Tropik Haze: roller door, 3.5 × 3.5 m | NW 4th Ave, Little Cuba | -1230.70 88.07 0.12 | `prop_am_door_roller_04a_3m5x3m5xm5` |  |
| `0xB857582A` | C. S. Shipping Co.: roller door, 4.5 × 4 m | NW 4th Ave, Rockridge | -1511.28 731.19 3.19 | `prop_am_door_roller_02b_4m5x4mxm5` |  |
| `0x31F1B2DB` | Rockridge: roller door, 4.5 × 4 m | NW 5th St, Rockridge | -1138.40 758.44 4.35 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xCB5D2D44` | Janjak's Garage: roller door, 4.5 × 4 m | NW 7th Ave, Rockridge | -1271.30 1209.40 3.41 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xEA002669` | La Perle Coin Laundry: roller door, 3.5 × 3 m | NW 8th Ave, Rockridge | -1183.67 1189.54 3.90 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xA9C6C081` | Paint shop, Rockridge: roller door, 5 × 3.5 m | NW 8th Ave, Rockridge | -1134.40 1209.14 4.34 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x10811AC5` | Rockridge: roller door, 3.5 × 4 m | NW 8th Ave, Rockridge | -1181.75 1229.26 4.23 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0xCA0E8978` | Rockridge: roller door, 5 × 3.5 m | NW 8th Ave, Rockridge | -1157.77 1241.09 4.25 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xF69A05EA` | Edin 99 Dollar Store: roller door, 3.5 × 3 m | NW 8th Pl, Rockridge | -1189.34 683.20 2.88 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xF2FDE8E4` | Crosstown: roller door, 5 × 3.5 m | NW 8th St, Crosstown | -814.60 775.36 2.51 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x0F7DB52A` | Storage unit, Crosstown: roller door, 3.5 × 3.5 m | NW 9th Ave, Crosstown | -911.10 907.97 3.51 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xBA510AD2` | Storage unit, Crosstown: roller door, 3.5 × 3.5 m | NW 9th Ave, Crosstown | -914.69 884.96 3.51 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xC4B50C53` | Crosstown: roller door, 5 × 3.5 m | NW 9th St, Crosstown | -814.61 797.46 2.51 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x5BF076DF` | Rewind Video: roller door, 3.5 × 3 m | NW 9th St, Rockridge | -1386.46 831.17 2.74 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x1835BDF5` | Dolos Exotic Rental: roller door, 4.5 × 4 m | North Vice Ave, Crosstown | -800.13 886.65 2.15 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x2C7EE687` | Dolos Exotic Rental: roller door, 4.5 × 4 m | North Vice Ave, Crosstown | -792.50 877.35 2.14 | `prop_am_door_roller_03a_4m5x4mxm5` |  |
| `0xC2F73634` | Synthetics Lab: roller door, 3 × 2.7 m | North Vice Ave, Crosstown | -734.17 946.32 2.18 | `prop_am_door_roller_02a_3mx2m7xm5` | `nm_25_druglab_intact_int` |
| `0xD11D459E` | Storage unit, Downtown: roller door, 5 × 3.5 m | North Vice Ave, Downtown | -717.70 -135.26 2.01 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x5CD01E33` | Warehouse, Little Cuba: roller door, 3 × 3.5 m | Northbrook Dr, Little Cuba | -1411.25 183.26 1.56 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x7010BA03` | Marbles: roller door, 3.5 × 3 m | Ocean Sound Rd, Shoeless Keys | -1984.80 -5328.57 5.21 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x7976D12D` | Palmer Fisheries: roller door, 3 × 2.7 m | Ockola Way, Watson Bay | -5378.84 -3107.53 2.41 | `prop_am_door_roller_02a_3mx2m7xm5` |  |
| `0xFC777299` | Warehouse, Watson Bay: roller door, 3 × 3.5 m | Ockola Way, Watson Bay | -5354.35 -3126.87 3.18 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x001BAE4C` | Warehouse, Watson Bay: roller door, 3 × 4 m | Ockola Way, Watson Bay | -5364.01 -3134.21 3.18 | `prop_am_door_roller_02a_3mx4mxm5` |  |
| `0xF50427D9` | Warehouse, Watson Bay: roller door, 3.5 × 3.5 m | Ockola Way, Watson Bay | -5351.74 -3135.40 3.18 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xD5ED047E` | Leonida Auto World: roller door, 3.5 × 3 m | Omega Pkwy, Balsero | -2626.87 839.24 2.54 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xBA8F5004` | Leonida Auto World: roller door, 3.5 × 4 m | Omega Pkwy, Balsero | -2638.24 855.44 2.54 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0x294ACB59` | Xero Gas Station: roller door, 3.5 × 3 m | Omega Pkwy, Buckskin Swamp | -3565.03 844.97 2.66 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x215F7FEA` | Dirt Merchants: roller door, 3.5 × 3.5 m | Orchard Ave, Gellhorn | -6406.48 2787.72 9.17 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0x2C6D018A` | Garage, Gellhorn: garage door, 3 × 2.7 m | Orchard Ave, Gellhorn | -6416.85 2722.35 8.43 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xA29490CB` | Warehouse, Port Gellhorn: roller door, 3.5 × 3 m | Orchard Ave, Port Gellhorn | -6482.03 3104.10 3.03 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x57CBC51B` | Garage, Peacock Estates: garage door, 6 × 3 m | Palladia Ln, Peacock Estates | -1106.74 -2774.95 2.02 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0x70CF772E` | Garage, Peacock Estates: garage door, 6 × 3 m | Palladia Ln, Peacock Estates | -1102.59 -2780.16 2.02 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0x83AD91DB` | McClane Ventilation: roller door, 5 × 3.5 m | Palmetto Ave, Hamlet | -2349.42 -3426.38 8.16 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x8249BFF2` | Sequoia Theater: roller door, 3 × 3.5 m | Palmetto Ave, Hamlet | -2633.63 -3470.05 9.11 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x995F6A8D` | Warehouse, Hamlet: roller door, 4 × 4 m | Palmetto Ave, Hamlet | -2490.78 -3411.21 8.86 | `prop_am_door_roller_08a_4mx4mxm5` |  |
| `0x724E5F22` | Euroform Automotive: roller door, 4.5 × 4 m | Papaya Ln, Little Cuba | -1157.79 -93.91 0.95 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x4D03405B` | Garage, Gambit Bay: garage door, 3 × 2.7 m | Peach Palm Dr, Gambit Bay | -2239.38 -5388.64 2.09 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xB9B8055D` | Storage unit, Key Lento: roller door, 5 × 3.5 m | Peach Palm Dr, Key Lento | -2326.68 -5702.20 2.84 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xCD611784` | Pelican Valley: roller door, 3.5 × 4 m | Pelican Valley | -4002.47 -4134.91 -0.78 | `prop_am_door_roller_02a_3m5x4mxm5` |  |
| `0x00CDB819` | St. Vitus ICU: roller door, 5 × 3.5 m | Penmarch Isle | 942.45 2180.76 1.60 | `prop_am_door_roller_07a_5mx3m5xm5` |  |
| `0x077DEDAB` | St. Vitus ICU: roller door, 5 × 3.5 m | Penmarch Isle | 946.94 2166.82 1.57 | `prop_am_door_roller_07a_5mx3m5xm5` |  |
| `0x12EC2E81` | Hamlet Police Dept.: roller door, 5 × 4 m | Penny Bun St, Hamlet | -2675.15 -3543.19 8.22 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x5F1779C3` | Storage unit, Belville: roller door, 5 × 3.5 m | Persistence Rd, Belville | -1709.17 2633.72 12.84 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x751BBE1B` | Wyman's Auto Salvage: roller door, Wyman, 3 × 3.5 m | Pigeon Plum Rd, Nehrling River | -5970.63 -177.08 2.08 | `prop_am_door_roller_02a_3mx3m5xm5_wyman` |  |
| `0x2ABB187C` | Recovery Center: roller door, 3 × 3.5 m | Pitchpole Rd, Gellhorn Raceway | -7552.69 2019.67 1.79 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x57D8F2EB` | Recovery Center: roller door, 3 × 3.5 m | Pitchpole Rd, Gellhorn Raceway | -7549.66 2017.22 1.79 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0xF9FE69DA` | Custom garage, Wild Hog Point: roller door, 10 × 6.5 m | Pitchpole Rd, Wild Hog Point | -6635.80 3013.77 3.17 | `prop_am_door_roller_02a_10mx6m5xm5` |  |
| `0x8AC52CBD` | Brooks Boatworks: roller door, 7 × 8.5 m | Port Gellhorn | -6568.45 4348.73 -1.14 | `prop_am_door_roller_10a_7mx8m5xm5` |  |
| `0x334DB8B3` | Brooks Boatworks: roller door, 7.5 × 5.5 m | Port Gellhorn | -6543.31 4326.94 2.11 | `prop_am_door_roller_09a_7m5x5m5xm5` |  |
| `0x5C59CF1D` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6246.67 4371.79 19.09 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x8BF5A490` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6254.34 4350.73 19.09 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xF1429524` | Wasteland Off-Road: roller door, 4.5 × 4 m | Port Gellhorn | -6305.35 4225.75 22.79 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xEFB106B3` | The Grain of Truth: roller door, 3.5 × 3 m | Portside Ln, Ocean Beach | 1345.20 505.62 3.32 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x4D3B75D3` | Breakwater Yard: roller door, 3 × 3.5 m | Powderhouse Rd, Watson Bay | -5248.22 -3036.59 2.27 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x5B2E4D31` | Breakwater Yard: roller door, 3 × 3.5 m | Powderhouse Rd, Watson Bay | -5274.24 -3021.87 2.28 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x267D2857` | Breakwater Yard: roller door, 3 × 4 m | Powderhouse Rd, Watson Bay | -5257.98 -3030.50 2.28 | `prop_am_door_roller_02a_3mx4mxm5` |  |
| `0xEFF840D0` | Lisandra's Clothing: roller door, 3.5 × 3 m | Pusley Ln, Hamlet | -2625.79 -3355.03 8.19 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x8EA9E984` | Sequoia Theater: roller door, 3.5 × 3 m | Pusley Ln, Hamlet | -2634.08 -3451.34 9.11 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xD274F8F0` | Paint shop, Southwind: roller door, 5 × 3.5 m | Queen Palm Ave, Southwind | -6427.63 -6280.69 1.64 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x4CCBA728` | House, Ambrosia: garage door, 3 × 2.7 m | Reservoir St, Ambrosia | -2645.99 4354.63 22.23 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x8A99EF23` | House, Ambrosia: garage door, 3 × 2.7 m | Reservoir St, Ambrosia | -2575.18 4098.48 22.22 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xA87DC5FD` | House, Ambrosia: garage door, 6 × 2.6 m | Reservoir St, Ambrosia | -2583.49 4232.41 22.18 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0x8BFCDF38` | Garage, Casanova Island: garage door, 6 × 2.6 m | Rialto Cswy, Casanova Island | 763.25 1379.46 2.45 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0x8EDACD40` | Synthetics Lab: roller door, 3 × 2.7 m | Rialto Cswy, Crosstown | -606.33 1053.68 2.34 | `prop_am_door_roller_02a_3mx2m7xm5` | `nm_20_druglab_intact_int` |
| `0x172ED7D4` | Synthetics Lab: roller door, 3 × 2.7 m | Rialto Cswy, Rockridge | -1247.94 991.05 5.12 | `prop_am_door_roller_02a_3mx2m7xm5` | `sn_28_druglab_intact_int` |
| `0x29C5254F` | Safe Hands Storage: roller door, 3 × 3.5 m | Riverbend Rd, Three Toe Lake | -4389.95 -249.42 12.09 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x1EDF8F84` | Safe Hands Storage: roller door, 4.5 × 4 m | Riverbend Rd, Three Toe Lake | -4398.44 -259.52 12.09 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x454FE5DC` | Garage, Grayson: garage door, 3.5 × 3 m | Rockledge Rd, Grayson | -5071.19 7062.58 30.65 | `prop_am_door_gar_03a_3m5x3mx4m5` |  |
| `0x285AD81A` | Lombank: roller door, 3.5 × 3.5 m | SE 1st St, Downtown | -620.56 -289.94 2.45 | `prop_am_door_roller_03a_3m5x3m5xm5` |  |
| `0xB86E4299` | B. E. Warehouse: roller door, 3.5 × 3 m | SR-120, Balsero | -2593.22 1382.01 8.57 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x36FD361D` | Water Control Plant: roller door, 3.5 × 3 m | SR-120, Rockridge | -1624.81 1418.27 2.86 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x2E1CD136` | Synthetics Lab: roller door, 3 × 2.7 m | SR-25, Salton | -1678.83 -11.11 2.35 | `prop_am_door_roller_02a_3mx2m7xm5` | `ss_06_druglab_intact_int` |
| `0xC49CA7FF` | Vice Print: roller door, 3.5 × 3.5 m | SR-25, Salton | -2023.04 322.81 2.51 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xC6267DE8` | Vice Print: roller door, 5 × 3.5 m | SR-25, Salton | -2017.84 315.19 2.52 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x932F6AC6` | Ambrosia: roller door, 3 × 3 m | SR-27, Ambrosia | -2328.21 3805.88 24.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xCBF25C4B` | Ambrosia: roller door, 3 × 3 m | SR-27, Ambrosia | -2308.64 3810.82 24.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0x172A457C` | One Eyed Willie's: roller door, 5 × 4 m | SR-27, Lake Leonida | -1850.49 5654.31 27.02 | `prop_am_door_roller_02a_5mx4mxm5_willie` |  |
| `0xCB1C7400` | Ledford Motorcycles: door, industrial, 3.5 × 3 m | SR-45, Grayson | -5518.33 6948.77 4.03 | `prop_am_door_ind_01a_3m5x3mx3m` |  |
| `0xCE61C4FC` | Paint shop, Grayson: roller door, 5 × 3.5 m | SR-45, Grayson | -5746.24 6639.21 13.63 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xB5DD06DA` | Two Wheel Fury Motorsports: roller door, 3.5 × 3.5 m | SW 10th St, Southside | -2062.66 -2107.60 3.95 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0xB5CCC7D5` | Krystal Inc Electronics: roller door, 2 × 2.7 m | SW 13th St, Southside | -1728.59 -1816.44 5.04 | `prop_am_door_roller_02a_2mx2m7xm5` |  |
| `0x7B813F2E` | Krystal Inc Electronics: roller door, 5 × 4 m | SW 13th St, Southside | -1733.78 -1805.24 5.03 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x2F1C0D44` | Sound4Sound: roller door, 10 × 4 m | SW 4th St, Stockyard | -401.63 1926.33 2.45 | `prop_am_door_roller_02a_10mx4mxm5` |  |
| `0x8889B03B` | Sound4Sound: roller door, 4.5 × 4 m | SW 4th St, Stockyard | -380.03 1929.33 2.43 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xE24A9571` | Sound4Sound: roller door, 4.5 × 4 m | SW 4th St, Stockyard | -416.26 1923.33 2.44 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x80872E13` | Sound4Sound: roller door, 5 × 4 m | SW 4th St, Stockyard | -391.13 1923.33 2.44 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0xCB149050` | Synthetics Lab: roller door, 3 × 2.7 m | SW 4th St, Stockyard | -421.48 2110.62 2.14 | `prop_am_door_roller_02a_3mx2m7xm5` | `sn_01_druglab_intact_int` |
| `0xD706D6C2` | Storage unit, Little Cuba: roller door, 5 × 3.5 m | SW 6th Ave, Little Cuba | -1364.90 -378.12 2.65 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x0C85B8A7` | S. P. Construction: roller door, 3.5 × 3 m | SW 6th Ave, Tequesta | -1278.04 -573.70 2.56 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xDB2755E3` | S. P. Construction: roller door, 3.5 × 3 m | SW 6th Ave, Tequesta | -1276.27 -577.51 2.56 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x599916A6` | Southside Storage: roller door, 3.5 × 3 m | SW 6th St, Tequesta | -1401.25 -1293.83 1.97 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x834EFBA6` | Southside Storage: roller door, 5 × 3.5 m | SW 6th St, Tequesta | -1410.85 -1281.46 2.09 | `prop_am_door_roller_07a_5mx3m5xm5` |  |
| `0xC3A98FC1` | Grime Fighters: roller door, 3 × 2.7 m | SW 7th Ave, Tequesta | -1383.14 -1090.35 2.45 | `prop_am_door_roller_02a_3mx2m7xm5` |  |
| `0x20AEF645` | Storage unit, Tequesta: roller door, 3.5 × 3 m | SW 7th Ave, Tequesta | -1344.71 -893.96 2.46 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x4A02C8EC` | Storage unit, Tequesta: roller door, 3.5 × 3 m | SW 7th Ave, Tequesta | -1336.05 -897.10 2.46 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x583CE560` | Storage unit, Tequesta: roller door, 3.5 × 3 m | SW 7th Ave, Tequesta | -1340.38 -895.53 2.46 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xA5DC809E` | Storage unit, Tequesta: roller door, 3.5 × 3 m | SW 7th Ave, Tequesta | -1331.59 -898.73 2.46 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x7529924C` | Slator Towing Inc: roller door, 3 × 3.5 m | SW 8th Ave, Tequesta | -1430.25 -1349.73 3.01 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x876436C1` | Slator Towing Inc: roller door, 3 × 3.5 m | SW 8th Ave, Tequesta | -1433.91 -1348.40 3.01 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x1375DBD3` | Storage unit, Tequesta: roller door, 3.5 × 3 m | SW 8th Ave, Tequesta | -1322.93 -901.88 2.46 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xD79B641B` | Storage unit, Tequesta: roller door, 3.5 × 3 m | SW 8th Ave, Tequesta | -1327.26 -900.31 2.46 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x7C1AF7CF` | Krystal Inc Electronics: roller door, 5 × 4 m | SW 9th Ave, Southside | -1727.26 -1796.27 5.03 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x1193429B` | Garage, Starfish Island: garage door, 6 × 3 m | Sabal Cir, Starfish Island | 597.41 468.11 2.05 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0x3A49D5B8` | Garage, Starfish Island: garage door, 6 × 3 m | Sabal Cir, Starfish Island | 814.03 428.27 2.97 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0x3CFF197A` | Garage, Starfish Island: garage door, 6 × 3 m | Sabal Cir, Starfish Island | 603.05 464.58 2.05 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0xB075F3EA` | Garage, Starfish Island: garage door, 6 × 3 m | Sabal Cir, Starfish Island | 810.35 433.83 2.97 | `prop_am_door_gar_03a_6mx3mx4m5` |  |
| `0x676CA511` | Garage, Starfish Island: garage door, 7 × 3 m | Sabal Cir, Starfish Island | 615.11 394.75 3.77 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x6F76A620` | Garage, Starfish Island: garage door, 7 × 3 m | Sabal Cir, Starfish Island | 753.54 567.27 3.24 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x75DF41F6` | Garage, Starfish Island: garage door, 7 × 3 m | Sabal Cir, Starfish Island | 605.13 389.20 3.77 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x9C1170A3` | Garage, Starfish Island: garage door, 7 × 3 m | Sabal Cir, Starfish Island | 607.26 374.47 3.77 | `prop_am_door_gar_03a_7mx3mx3m6` |  |
| `0x8ACDC7C5` | Garage, Moreau River: garage door, 3 × 2.7 m | Sassafrass Rd, Moreau River | -2637.89 7538.45 61.93 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0xAE913C3D` | Storage unit, Pelican River: roller door, 5 × 3.5 m | Seabell Ave, Pelican River | -3988.67 -3005.86 3.90 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x8F99DB0E` | Paint shop, Watson Bay: roller door, 5 × 4 m | Seabell Ave, Watson Bay | -4980.22 -3442.51 1.95 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0x1CE3DC75` | Garage, Watson Bay: garage door, 3 × 2.7 m | Seagrape Ln, Watson Bay | -4761.68 -3138.11 2.24 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x6277A93B` | Panos Plaza: roller door, 8.35 × 4 m | Seaview Cir, Panos Plaza | -265.26 699.30 1.85 | `prop_am_door_roller_02a_8m35x4mxm5` |  |
| `0xCABFFCDF` | Storage unit, Ocean Beach: roller door, 5 × 3.5 m | Shore Ct, Ocean Beach | 1951.12 862.21 3.22 | `prop_am_door_roller_07a_5mx3m5xm5` |  |
| `0x28A12B9E` | Hoopla Construction: roller door, 8.35 × 4 m | Shorebeach Rd, Washington Beach | 1950.76 1745.27 -2.34 | `prop_am_door_roller_02a_8m35x4mxm5` |  |
| `0x8CA79F9C` | Paint shop, Downtown: roller door, 5 × 3.5 m | South Vice Ave, Downtown | -631.99 -253.56 1.98 | `prop_am_door_roller_07a_5mx3m5xm5_pns` |  |
| `0x088048C3` | Sinfrontera Bank: roller door, 5 × 4 m | South Vice Ave, Tequesta | -959.28 -1215.24 -2.06 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0xD4AA850B` | Garage, Starfish Island: garage door, 6 × 2.6 m | Starfish Island | 957.41 646.82 2.00 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0x2298C491` | Coastal Auto Care: roller door, 4.5 × 4 m | Sunbelt Hwy, Key Lento | -3089.27 -6606.38 2.38 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xF3BD6ED6` | Key Lento Canoes & Kayaks: roller door, 2 × 2.7 m | Sunbelt Hwy, Key Lento | -2314.96 -5729.86 3.01 | `prop_am_door_roller_02a_2mx2m7xm5` |  |
| `0xC4F3FECC` | New Wave Customs: roller door, 4.5 × 4 m | Sunbelt Hwy, Key Lento | -2099.42 -5687.00 4.13 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0xD1B395AC` | Garage, Key Lento: garage door, 3 × 2.7 m | Surfside Dr, Key Lento | -2769.41 -6497.09 2.90 | `prop_am_door_gar_03a_3mx2m7x4m5` |  |
| `0x76AB0793` | Paint shop, Key Lento: roller door, 5 × 4 m | Surfside Dr, Key Lento | -2485.17 -6041.39 4.00 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0x0EA041C6` | Storage unit, Crosstown: roller door, 3.5 × 3 m | Thicket Ln, Crosstown | -844.30 1121.13 2.09 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xA80BD5E8` | Storage unit, Crosstown: roller door, 3.5 × 3 m | Thicket Ln, Crosstown | -840.59 1129.93 2.10 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x7D324F16` | Lockup: roller door, 3.5 × 3 m | Thompson Ave, Ocean Beach | 1766.02 430.23 2.39 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xF43AE48D` | Lombank: roller door, 3.5 × 3.5 m | Thompson Ct, Ocean Beach | 1608.21 33.66 2.16 | `prop_am_door_roller_03a_3m5x3m5xm5` |  |
| `0x69BC3431` | Ocean Beach Liquor: roller door, 3.5 × 3 m | Thompson Ct, Ocean Beach | 1652.46 398.39 2.35 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0xAD3E0FC4` | Storage unit, Ocean Beach: roller door, 5 × 3.5 m | Thompson Ct, Ocean Beach | 1654.62 439.67 2.03 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xBB01AB4B` | Storage unit, Ocean Beach: roller door, 5 × 3.5 m | Thompson Ct, Ocean Beach | 1656.17 446.81 2.04 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xC21C43AC` | Paint shop, Three Toe Lake: roller door, 5 × 4 m | Three Toe Lake | -4204.18 -261.99 11.03 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0xBE77A4EA` | Garage, Tortoise Lake: garage door, 3.5 × 3 m | Tortoise Lake | -6656.96 826.25 2.21 | `prop_am_door_gar_03a_3m5x3mx4m5` |  |
| `0xD9345B8F` | In House: roller door, 3.5 × 3 m | US-10, Stockyard | -231.60 2025.47 1.95 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x91AFCC5F` | RON Gas Station: roller door, 3 × 2.7 m | US-10, Stockyard | -61.05 1935.97 2.91 | `prop_am_door_roller_02a_3mx2m7xm5` |  |
| `0xBB57F1EE` | Gray Storage: roller door, 3.5 × 3 m | US-183, Emerald River | -4713.70 1871.07 10.59 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x0BC6E2DF` | Gray Storage: roller door, 5 × 4 m | US-183, Emerald River | -4725.10 1859.82 10.59 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0x8BD162F6` | Gray Storage: roller door, 5 × 4 m | US-183, Emerald River | -4725.09 1853.82 10.59 | `prop_am_door_roller_02a_5mx4mxm5` |  |
| `0xA1423E5F` | Garage, Leonida State Prison: door, industrial, 3.5 × 3 m | US-183, Leonida State Prison | -5588.91 1086.59 53.75 | `prop_am_door_ind_01a_3m5x3mx3m` |  |
| `0x060A61D3` | Ambrosia: roller door, 5 × 3.5 m | US-35, Ambrosia | -2755.01 4345.47 22.22 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x552EAB6E` | Storage unit, Ambrosia: roller door, 5 × 3.5 m | US-35, Ambrosia | -2681.19 4032.75 23.48 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x9B6EFB40` | Paint shop, Peacock Bay: roller door, 5 × 4 m | US-35, Peacock Bay | -1572.05 -1631.70 2.60 | `prop_am_door_roller_02a_5mx4mxm5_pns` |  |
| `0x23B8A3CB` | Storage unit, Tequesta: roller door, 5 × 3.5 m | US-35, Tequesta | -1406.88 -698.35 2.19 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0xC5E05611` | Garage, Millport: garage door, 6 × 2.6 m | US-628, Millport | -1700.15 5923.54 51.01 | `prop_am_door_gar_03a_6mx2m6x4m5` |  |
| `0xA2CC36B3` | Paint shop, Nehrling River: roller door, 5 × 3.5 m | US-82, Nehrling River | -6303.41 -666.48 6.61 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x75151053` | Buck's Pawn Shop: roller door, 3.5 × 3 m | US-9, Port Gellhorn | -6445.12 3062.18 4.80 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x07E5E627` | Paint shop, Port Gellhorn: roller door, 5 × 3.5 m | US-9, Port Gellhorn | -6581.83 3905.55 6.62 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0x84EAD138` | Paint shop, Port Gellhorn: roller door, 5 × 3.5 m | US-9, Port Gellhorn | -6455.87 3256.47 3.67 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |  |
| `0xD8044A69` | Storage unit, Port Gellhorn: roller door, 5 × 3.5 m | US-9, Port Gellhorn | -6626.49 3654.78 4.27 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x468C8ED2` | Storeroom, VCIA: roller door, 3.5 × 3 m | VCIA | -2139.22 -1028.44 4.05 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x1E4B6D7A` | VCIA Central Terminal: roller door, 5 × 3.5 m | VCIA Circular, VCIA | -2350.24 -713.52 4.04 | `prop_am_door_roller_07a_5mx3m5xm5` |  |
| `0xA331C6DC` | VCIA Central Terminal: roller door, 5 × 3.5 m | VCIA Circular, VCIA | -2350.24 -721.92 4.04 | `prop_am_door_roller_07a_5mx3m5xm5` |  |
| `0xF2FB8BC3` | Storage unit, Capri: roller door, 5 × 3.5 m | Vela Rota Dr, Capri | -6836.07 16.70 8.13 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x4437B8E2` | Storage unit, Washington Island: roller door, 5 × 3.5 m | Vineyard Dr, Washington Island | 1510.73 2053.27 4.59 | `prop_am_door_roller_02a_5mx3m5xm5` |  |
| `0x2FFBC16F` | V. C. Boat Storage: roller door, 3 × 3.5 m | Westbrook Dr, Little Cuba | -1355.70 -182.72 2.29 | `prop_am_door_roller_02a_3mx3m5xm5` |  |
| `0x00DA5910` | V. C. Boat Storage: roller door, 3.5 × 3 m | Westbrook Dr, Little Cuba | -1344.88 -178.81 2.29 | `prop_am_door_roller_02a_3m5x3mxm5` |  |
| `0x4679A72D` | V. C. Boat Storage: roller door, 4.5 × 4 m | Westbrook Dr, Little Cuba | -1357.41 -194.91 2.29 | `prop_am_door_roller_02a_4m5x4mxm5` |  |
| `0x8F42272B` | Vice-Dale Water Dept.: roller door, 3.5 × 3.5 m | Westbrook Dr, Little Cuba | -1230.51 -396.39 2.34 | `prop_am_door_roller_02a_3m5x3m5xm5` |  |
| `0x99C218A8` | Saber Shipping: roller door, 3 × 3 m | Westbrook Dr, Rockridge | -1536.80 604.01 3.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xA8043AB9` | Saber Shipping: roller door, 3 × 3 m | Westbrook Dr, Rockridge | -1543.92 612.17 3.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xAB79BC17` | Saber Shipping: roller door, 3 × 3 m | Westbrook Dr, Rockridge | -1540.96 601.61 3.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xB657D1D3` | Saber Shipping: roller door, 3 × 3 m | Westbrook Dr, Rockridge | -1545.20 599.16 3.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xD1080CC4` | Saber Shipping: roller door, 3 × 3 m | Westbrook Dr, Rockridge | -1548.08 609.77 3.40 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xEDB5C61F` | Saber Shipping: roller door, 3 × 3 m | Westbrook Dr, Rockridge | -1539.77 614.56 3.41 | `prop_am_door_roller_02a_3mx3mxm5` |  |
| `0xA5BF7F53` | Warehouse, Tequesta: roller door, 3.5 × 3 m | Westbrook Dr, Tequesta | -1166.20 -660.77 2.34 | `prop_am_door_roller_02a_3m5x3mxm5` |  |

## Sliding doors and gates

| Door | What it is | Near | Place | Model | Layer |
|---|---|---|---|---|---|
| `0x133F22D6` | Ambrosia: gate | Acacia St, Ambrosia | -2764.21 4072.45 22.69 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x493FB80C` | Ambrosia: gate | Acacia St, Ambrosia | -2783.91 4083.48 22.69 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0xD9F1098B` | Washington Beach: gate, house | Atlantic Ave, Washington Beach | 1809.83 1774.02 3.57 | `prop_am_gate_res_27a` |  |
| `0xA8FE4EC1` | Oldby Island: door, house, sliding | Barlow St, Oldby Island | 2014.07 1597.48 24.78 | `prop_am_door_res_sliding_03a_r` |  |
| `0xAEECE1A7` | Oldby Island: door, house, sliding | Barlow St, Oldby Island | 2000.37 1598.41 24.82 | `prop_am_door_res_sliding_03a_r` |  |
| `0xEE069A98` | Oldby Island: door, house, sliding | Barlow St, Oldby Island | 2002.37 1597.48 24.82 | `prop_am_door_res_sliding_03a_l` |  |
| `0xA84E477D` | Oldby Island: sliding door | Barlow St, Oldby Island | 1926.02 1573.45 72.06 | `prop_am_door_sliding_10a` |  |
| `0x4C5A9851` | Y Hotel: door, hotel | Barlow St, Oldby Island | 1998.30 1589.04 24.78 | `prop_am_door_nb15b_hot_01a` |  |
| `0xFE3827AC` | Y Hotel: door, house, sliding | Barlow St, Oldby Island | 2014.07 1591.90 24.78 | `prop_am_door_res_sliding_03a_l` |  |
| `0x7EAD0362` | First Pointe: sliding door | Barlow St, Vice Beach | 1359.21 1378.60 11.31 | `mint_door_sliding_01a` |  |
| `0xCFA48325` | First Pointe: sliding door | Barlow St, Vice Beach | 1356.60 1378.51 11.31 | `mint_door_sliding_01a` |  |
| `0xF71EDC22` | First Pointe: sliding door | Barlow St, Vice Beach | 1356.15 1379.92 11.31 | `mint_door_sliding_01a` |  |
| `0x0C5E921F` | Watson Bay: fence, rail, gate | Baypoint Rd, Watson Bay | -4555.04 -2961.63 2.97 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0x38DBA603` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -1.22 -948.45 193.54 | `mint_bk04_penthouse_sliding_door_02` | `bk_04_int_pent_a` |
| `0x78DCF018` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 3.90 -955.54 193.55 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_pent_a` |
| `0x81B837A7` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 0.70 -948.69 193.54 | `mint_bk04_penthouse_sliding_door_02` | `bk_04_int_pent_a` |
| `0x81E35627` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 2.16 -946.63 183.33 | `mint_bk04_penthouse_sliding_door_02` | `bk_04_int_pent_a` |
| `0x9EE03992` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -16.96 -955.48 183.35 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_pent_a` |
| `0xA19FC85F` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -7.79 -963.35 193.55 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_pent_a` |
| `0xEBC7A9F6` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 4.09 -946.87 183.33 | `mint_bk04_penthouse_sliding_door_02` | `bk_04_int_pent_a` |
| `0xED755947` | Pegassi Residences: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 4.21 -953.06 193.55 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_pent_a` |
| `0x040B80D9` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 1.13 -960.31 163.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0x1FCB356D` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -1.95 -958.51 167.36 | `prop_am_bk04_penthouse_sliding_door_01` | `bk_04_fin_int_skyg_shell` |
| `0x225ABD77` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -16.99 -955.45 163.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0x51041ACD` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 6.58 -959.67 167.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0x78466E91` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | 0.04 -942.31 167.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0x94A49F22` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -4.43 -958.20 167.36 | `prop_am_bk04_penthouse_sliding_door_01` | `bk_04_fin_int_skyg_shell` |
| `0xC3327F28` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -16.99 -955.45 167.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0xCC2E9664` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -2.44 -942.01 167.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0xDEF980E7` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -4.43 -958.20 167.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0xF7583154` | Sky Garage: penthouse, sliding, door | Bayside Dr, Tequesta Retreat | -1.95 -958.51 167.36 | `mint_bk04_penthouse_sliding_door_01` | `bk_04_int_sky_a` |
| `0x8C845251` | Big Pine: gate | Big Pine | -5416.84 -1064.89 37.55 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x2239343E` | Ambrosia: gate | Birch St, Ambrosia | -3026.28 3931.25 20.78 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x98A0A744` | Ambrosia: gate | Birch St, Ambrosia | -3026.97 3984.31 21.15 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x0347A31B` | Panos Plaza: heavy gate | Bowsprit St, Panos Plaza | 120.06 375.60 1.88 | `prop_am_gate_heavy_tw10_01a` |  |
| `0xBDE81855` | Waxman Island: heavy gate | Bowsprit St, Waxman Island | 132.62 335.76 2.23 | `prop_am_gate_heavy_tw10_01a` |  |
| `0x1881AB01` | Breakwater Quarry: gate, prison | Breakwater Quarry | -3746.52 -1001.45 2.72 | `prop_am_gate_prison_01a` |  |
| `0x0636C98A` | Catalan Bay: chain-link gate | Catalan Bay | 655.75 -829.27 4.07 | `prop_am_gate_fencechainlink_01a` |  |
| `0xBE6839EE` | Catalan Bay: chain-link gate | Catalan Bay | 644.21 -825.95 4.09 | `prop_am_gate_fencechainlink_01a` |  |
| `0x91E6D683` | VC Heights Apts: door, house, sliding | Catalan Blvd, Bayside | -467.78 1244.61 7.11 | `prop_am_door_res_sliding_02a_r` |  |
| `0x179E0C5A` | VC Heights Apts: sliding door | Catalan Blvd, Bayside | -473.60 1232.07 7.09 | `mint_door_sliding_01a` |  |
| `0xC87D0583` | VC Heights Apts: sliding door | Catalan Blvd, Bayside | -475.15 1233.13 7.09 | `mint_door_sliding_01a` |  |
| `0xECD93B7D` | Hamlet: gate | Cicada Ave, Hamlet | -2515.07 -3408.03 8.72 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x2B97913A` | Stockyard: fence, rail, gate | Coral Ave, Stockyard | -379.50 1911.35 2.54 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0x70835843` | Balsero: gate, security | Criollo Way, Balsero | -2354.46 679.53 2.34 | `prop_am_gate_security_04a` |  |
| `0x6583CB05` | Leaf Links: gate, house | Delamore Dr, Leaf Links | 708.55 2276.46 3.85 | `prop_am_gate_res_48c` |  |
| `0x61BD1466` | House, Shoeless Keys: door, Jason | Dolphin Dr, Shoeless Keys | -1867.85 -5347.00 6.77 | `prop_am_door_jason_slidingrear_01a` | `ex_keylento_party_after` |
| `0x86285D34` | House, Shoeless Keys: door, Jason | Dolphin Dr, Shoeless Keys | -1864.07 -5345.15 6.77 | `prop_am_door_jason_slidingrear_01a` | `ex_keylento_party_after` |
| `0x093DF5A9` | Frogswater: gate | Frogswater | -4720.29 4124.57 43.77 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x3827539F` | Frogswater: gate | Frogswater | -4751.78 4139.45 42.68 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0xB93C50C3` | Frogswater: gate | Frogswater | -4696.33 4181.16 39.67 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0xF3E4C617` | Frogswater: gate | Frogswater | -4719.05 4184.73 40.15 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x2D2CB124` | Peacock Estates: fence, rail, gate | Gable Dr, Peacock Estates | -1072.34 -2689.74 2.21 | `prop_am_fence_rail_gate_02a` |  |
| `0xA84938F6` | Hamlet: gate | Galerina St, Hamlet | -2502.21 -3331.52 9.06 | `prop_am_gate_mopautoparts_01a` |  |
| `0x1D2A984B` | Port Gellhorn: heavy gate | Gellhorn Ave, Port Gellhorn | -6518.01 4267.21 5.92 | `prop_am_gate_heavy_tw10_01a` |  |
| `0xF52E5005` | Port Gellhorn: gate | Glenwood Ave, Port Gellhorn | -6486.88 3578.27 4.76 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0xB1581259` | Port Gellhorn: heavy gate | Glenwood Ave, Port Gellhorn | -6516.78 3570.19 4.33 | `prop_am_gate_heavy_tw10_01a` |  |
| `0x31CF99E3` | Waning Sands: gate | Great Plain Rd, Waning Sands | -883.00 3972.68 28.33 | `prop_am_gate_tw2_20_01a` |  |
| `0x08E867AE` | Gloriana Key: gate | Harbor Key Loop, Gloriana Key | 549.89 -1442.96 3.30 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0x09CAF78C` | Gloriana Key: gate | Harbor Key Loop, Gloriana Key | 550.54 -1457.04 3.30 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0x18BFFD35` | Gloriana Key: gate | Harbor Key Loop, Gloriana Key | 836.23 -1336.02 3.33 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0x70F19009` | Gloriana Key: gate | Harbor Key Loop, Gloriana Key | 848.19 -1335.01 3.33 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0xBA1E98C1` | Gloriana Key: gate | Harbor Key Loop, Gloriana Key | 822.56 -1356.11 3.62 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0xAA327B10` | Mobile home, Port Gellhorn: door, Jason | Ignatius Rd, Port Gellhorn | -6952.04 3683.87 3.12 | `prop_am_door_jason_slidingrear_01a` |  |
| `0xB10724DF` | Ocean Beach: door, commercial, sliding | Indigo St, Ocean Beach | 1626.93 321.99 2.26 | `prop_am_door_com_sliding_01a_r` |  |
| `0xE6961000` | Ocean Beach: door, commercial, sliding | Indigo St, Ocean Beach | 1629.43 321.32 2.26 | `prop_am_door_com_sliding_01a_l` |  |
| `0xE9426B43` | Stockyard: gate, sliding | NE 5th Ave, Stockyard | -398.75 1713.21 1.97 | `prop_am_gate_nm_05b_sliding_01a` |  |
| `0x55FD12AA` | La Perle: compound gate | NW 11th St, La Perle | -1001.98 1283.51 3.72 | `prop_am_gate_compound_02a` |  |
| `0x7037C346` | Salton: gate, fence, rail | NW 12th Ave, Salton | -1806.48 476.52 2.26 | `prop_am_gate_fence_rail_01a` |  |
| `0x1BB8652B` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.48 89.15 2.00 | `prop_am_door_com_sliding_01a_r` |  |
| `0x563493A4` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.48 93.54 2.00 | `prop_am_door_com_sliding_01a_l` |  |
| `0x62D430C2` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.49 87.48 10.98 | `prop_am_door_com_sliding_01a_l` |  |
| `0x63DD239B` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -860.44 67.29 2.00 | `prop_am_door_com_sliding_01a_r` |  |
| `0x89704099` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.48 86.55 2.00 | `prop_am_door_com_sliding_01a_l` |  |
| `0x9272AC7F` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.49 97.22 10.98 | `prop_am_door_com_sliding_01a_r` |  |
| `0xB96EDA17` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.48 96.14 2.00 | `prop_am_door_com_sliding_01a_r` |  |
| `0xBC6DC3E9` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -851.23 67.29 2.00 | `prop_am_door_com_sliding_01a_r` |  |
| `0xC1FC0B95` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.49 94.62 10.98 | `prop_am_door_com_sliding_01a_l` |  |
| `0xEE87B8F2` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -863.03 67.29 2.00 | `prop_am_door_com_sliding_01a_l` |  |
| `0xF1F8AEFE` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -853.83 67.29 2.00 | `prop_am_door_com_sliding_01a_l` |  |
| `0xF56C55F8` | Downtown: door, commercial, sliding | NW 1st Ave, Downtown | -843.49 90.08 10.98 | `prop_am_door_com_sliding_01a_r` |  |
| `0xFF81AFEC` | Euroform Automotive: sliding door, mod shop | NW 1st St, Little Cuba | -1163.81 -129.18 0.93 | `prop_am_door_sliding_modshop_01a_l` |  |
| `0x24B13A4F` | Mobile home, Balsero: door, Jason | NW 22nd Pl, Balsero | -2671.32 586.89 3.02 | `prop_am_door_jason_slidingrear_01a` |  |
| `0x2E7D24ED` | Little Cuba: gate | NW 3rd Ave, Little Cuba | -1135.83 368.51 1.95 | `prop_am_gate_dn_06_01b` |  |
| `0x0BE97BB5` | Little Cuba: door, commercial, sliding | NW 3rd St, Little Cuba | -913.41 85.56 2.00 | `prop_am_door_com_sliding_01a_l` |  |
| `0x11CF5C2F` | Little Cuba: door, commercial, sliding | NW 3rd St, Little Cuba | -913.36 91.85 2.00 | `prop_am_door_com_sliding_01a_r` |  |
| `0x73E64B69` | Little Cuba: door, commercial, sliding | NW 3rd St, Little Cuba | -913.41 82.96 2.00 | `prop_am_door_com_sliding_01a_r` |  |
| `0xEB4F0F2F` | Little Cuba: door, commercial, sliding | NW 3rd St, Little Cuba | -913.36 94.45 2.00 | `prop_am_door_com_sliding_01a_l` |  |
| `0x7B0ED6D1` | Euroform Automotive: sliding door, mod shop | NW 4th Ave, Little Cuba | -1163.81 -125.01 0.93 | `prop_am_door_sliding_modshop_01a_r` |  |
| `0xF8CB1C26` | Rockridge: fence, rail, gate | NW 7th Ave, Rockridge | -1250.19 1213.30 4.12 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0x27F2EB4A` | Rockridge: gate | NW 8th Ave, Rockridge | -1158.89 1209.57 4.04 | `prop_am_gate_tw2_20_01a` |  |
| `0xE59FECFB` | Big House Storage: door, house, sliding | NW 8th St, Crosstown | -612.87 737.74 2.08 | `prop_am_door_res_sliding_01a_l` |  |
| `0xBBD862F3` | Crosstown: gate, security | NW 8th St, Crosstown | -774.94 715.34 1.78 | `prop_am_gate_security_04a` |  |
| `0x25994AC3` | La Perle: gate, house | NW 9th Ave, La Perle | -858.22 1450.01 2.64 | `prop_am_gate_res_51a` |  |
| `0x432285B5` | La Perle: gate, house | NW 9th Ave, La Perle | -852.83 1454.52 2.64 | `prop_am_gate_res_51a` |  |
| `0xB22C7FF6` | La Perle: gate, house | NW 9th Ave, La Perle | -874.30 1436.06 2.63 | `prop_am_gate_res_51a` |  |
| `0xB5F2877E` | La Perle: gate, house | NW 9th Ave, La Perle | -869.05 1440.71 2.64 | `prop_am_gate_res_51a` |  |
| `0xC9B07EA7` | Crosstown: gate, security | NW 9th St, Crosstown | -814.03 824.13 2.27 | `prop_am_gate_security_04a` |  |
| `0xDA136853` | Rockridge: fence, rail, gate | NW 9th St, Rockridge | -1430.21 834.77 2.04 | `prop_am_fence_rail_gate_02a` |  |
| `0xB155C9E3` | Rockridge: gate, military | NW 9th St, Rockridge | -1539.08 818.71 2.76 | `prop_am_gate_military_01a` |  |
| `0x753A6B7E` | Vespucci Island: gate, house | Neptune Cir, Vespucci Island | 621.22 1124.38 1.35 | `prop_am_gate_res_42a` |  |
| `0xAF26498F` | Crosstown: gate, security | North Vice Ave, Crosstown | -744.20 715.82 2.06 | `prop_am_gate_security_04a` |  |
| `0xB6877963` | House, Downtown: door, house, sliding | North Vice Ave, Downtown | -685.61 -123.24 98.70 | `prop_am_door_res_sliding_02a_l` | `dn_20_int_hse_14` |
| `0xB85C3677` | House, Downtown: door, house, sliding | North Vice Ave, Downtown | -685.61 -125.24 98.70 | `prop_am_door_res_sliding_02a_r` | `dn_20_int_hse_14` |
| `0x1263683B` | Little Cuba: heavy gate | Northbrook Dr, Little Cuba | -1378.66 183.66 1.45 | `prop_am_gate_heavy_tw10_01a` |  |
| `0x2F7BCFCA` | Doigt d'Or: door, house, sliding | Ocean Beach | 2043.49 1139.33 26.82 | `prop_am_door_res_sliding_02a_r` |  |
| `0x0B6C2817` | Raul's Houseboat: door, bathroom | Ocean Beach | 1304.78 -48.11 1.29 | `prop_am_door_int_hsb_bathroom_01a` | `raulshouseboat_02_int` |
| `0x27F7797B` | Raul's Houseboat: door, bathroom | Ocean Beach | 1307.27 -54.68 1.29 | `prop_am_door_int_hsb_bathroom_01a` | `raulshouseboat_02_int` |
| `0xA8AFF243` | Raul's Houseboat: door, bathroom | Ocean Beach | 1306.36 -46.25 1.29 | `prop_am_door_int_hsb_bathroom_01a` | `raulshouseboat_02_int` |
| `0xB7ED2A81` | Raul's Houseboat: door, bathroom | Ocean Beach | 1308.49 -51.96 1.29 | `prop_am_door_int_hsb_bathroom_01a` | `raulshouseboat_02_int` |
| `0x055F1191` | Watson Bay: gate | Ockola Way, Watson Bay | -5432.88 -3089.31 2.01 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x62F34D4E` | Balsero: gate | Omega Pkwy, Balsero | -2643.18 882.51 2.51 | `prop_am_gate_tw2_20_01a` |  |
| `0x3980EBEC` | Hamlet Police Dept.: door, prison, sliding | Palmetto Ave, Hamlet | -2684.87 -3524.40 9.45 | `prop_am_door_prison_sliding_02b` |  |
| `0xBB146F15` | Hamlet Police Dept.: door, prison, sliding | Palmetto Ave, Hamlet | -2685.19 -3527.23 9.45 | `prop_am_door_prison_sliding_02b` |  |
| `0xC5B9045E` | Hamlet Police Dept.: door, prison, sliding | Palmetto Ave, Hamlet | -2684.55 -3521.55 9.45 | `prop_am_door_prison_sliding_02b` |  |
| `0xD3FBA0E3` | Hamlet Police Dept.: door, prison, sliding | Palmetto Ave, Hamlet | -2684.22 -3518.68 9.45 | `prop_am_door_prison_sliding_02b` |  |
| `prop_am_door_jason_slidingrear_01a` | Jason's House: door, Jason | Peach Palm Dr, Gambit Bay | -2352.06 -5524.48 5.99 | `prop_am_door_jason_slidingrear_01a` | `ky_35_playerhouse_interior` |
| `0x7BB655DC` | Penmarch Isle: door, commercial, sliding | Penmarch Isle | 1025.02 2078.59 2.03 | `prop_am_door_com_sliding_01a_l` |  |
| `0xC965F136` | Penmarch Isle: door, commercial, sliding | Penmarch Isle | 1027.59 2079.00 2.03 | `prop_am_door_com_sliding_01a_r` |  |
| `0xF8547B77` | Hamlet: gate | Penny Bun St, Hamlet | -2668.72 -3587.67 7.42 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x3BE5B016` | Casanova Island: gate, house | Rialto Cswy, Casanova Island | 765.29 1363.54 1.09 | `prop_am_gate_res_21a` |  |
| `0xC7BF8AA1` | Lake Leonida: gate, security, electrified | SR-27, Lake Leonida | -2453.03 5427.91 33.60 | `prop_am_gate_security_electrified_01a` |  |
| `0x2260D6A0` | Stockyard: fence, rail, gate | SW 4th St, Stockyard | -421.47 1902.05 2.35 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0xEC4F3956` | Stockyard: fence, rail, gate | SW 4th St, Stockyard | -434.14 1916.73 2.46 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0xAE8176AA` | Tequesta: fence, rail, gate | SW 7th Ave, Tequesta | -1454.20 -1344.12 2.43 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0xEAFE1460` | Tequesta: fence, rail, gate | SW 8th Ave, Tequesta | -1413.47 -1348.90 2.16 | `prop_am_fence_rail_gate_02a_nc` |  |
| `0x6768DCFC` | Starfish Island: door, house, sliding | Sabal Cir, Starfish Island | 588.42 389.76 7.79 | `prop_am_door_res_sliding_01a_l` |  |
| `0xE4875717` | Starfish Island: door, house, sliding | Sabal Cir, Starfish Island | 587.16 392.03 7.79 | `prop_am_door_res_sliding_01a_l` |  |
| `0x0146F96B` | Starfish Island: gate, house | Sabal Cir, Starfish Island | 633.74 397.42 4.52 | `prop_am_gate_res_31a` |  |
| `0xDDB65378` | Mobile home, Ambrosia: door, Jason | Spruce Ln, Ambrosia | -3158.37 4047.70 26.00 | `prop_am_door_jason_slidingrear_01a` |  |
| `0x18792EC5` | Key Lento: gate, house | Sunbelt Hwy, Key Lento | -2466.54 -5829.95 3.70 | `prop_am_gate_res_42a` |  |
| `0x65EE2BA9` | Grassrivers: gate | Sweetbay Rd, Grassrivers | -4956.04 -2608.99 1.58 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0xC231DCA9` | Grassrivers: gate | Sweetbay Rd, Grassrivers | -4924.53 -2550.93 1.75 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0xBC7DE8D6` | Lake Tallaloko: gate | Tallaloko Lake Rd, Lake Tallaloko | -1448.86 7183.14 32.73 | `prop_am_gate_tw2_pi_01a_nc` |  |
| `0x14CE67C3` | Tequesta: gate | Tequesta | -1793.64 -1004.60 3.52 | `prop_am_gate_lrgchainlink_01a` |  |
| `0x30C3B5DE` | Ocean Beach: fence, rail, gate | Thompson Ct, Ocean Beach | 1627.04 564.23 2.04 | `prop_am_fence_rail_gate_02a` |  |
| `0x3834C880` | Ocean Beach: fence, rail, gate | Thompson Ct, Ocean Beach | 1662.23 569.35 2.18 | `prop_am_fence_rail_gate_02a` |  |
| `0x03898191` | Flamingo Island: chain-link gate | Tidal Ave, Flamingo Island | 1116.32 3129.76 3.73 | `prop_am_gate_fencechainlink_01a` |  |
| `0x880537C6` | Time Jackers: Rewind, video game: house door, double | Time Jackers: Rewind, video game | 1170.34 -6357.57 164.41 | `a_td_resdoor_double_l` | `td_main` |
| `0xBD0A8B24` | Time Jackers: Rewind, video game: house door, double | Time Jackers: Rewind, video game | 1159.56 -6359.47 164.41 | `a_td_resdoor_double_l` | `td_main` |
| `0xC0B06F29` | Time Jackers: Rewind, video game: house door, double | Time Jackers: Rewind, video game | 1351.13 -6346.93 159.90 | `a_td_resdoor_double_l` | `td_main` |
| `0x5DBC3AEA` | Emerald Springs: fence, rail, gate | US-70, Emerald Springs | -3050.11 3049.29 5.71 | `prop_am_fence_rail_gate_02a` |  |
| `0x8BF99764` | Emerald Springs: fence, rail, gate | US-70, Emerald Springs | -3062.92 3053.24 5.70 | `prop_am_fence_rail_gate_02a` |  |
| `0x242A9E9D` | Leith River: chain-link gate | US-70, Leith River | -59.05 4271.05 3.26 | `prop_am_gate_fencechainlink_01a` |  |
| `0x004543A9` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2791.21 -2922.54 11.35 | `prop_am_door_prison_sliding_01b` |  |
| `0x77D3B2B8` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2754.03 -2920.22 11.35 | `prop_am_door_prison_sliding_01a` |  |
| `0x7838B068` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2754.06 -2922.54 11.35 | `prop_am_door_prison_sliding_01b` |  |
| `0x8A0BD41E` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2759.50 -2922.54 11.35 | `prop_am_door_prison_sliding_01a` |  |
| `0x9C4C788F` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2766.76 -2922.54 11.35 | `prop_am_door_prison_sliding_01a` |  |
| `0xA25187C3` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2778.86 -2917.13 11.35 | `prop_am_door_prison_sliding_02b` |  |
| `0xAE1A1C2A` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2760.66 -2920.22 11.35 | `prop_am_door_prison_sliding_01a` |  |
| `0xAF14D0CD` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2778.86 -2910.74 11.35 | `prop_am_door_prison_sliding_02b` |  |
| `0xC5DE4EDC` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2769.97 -2921.40 11.35 | `prop_am_door_prison_sliding_02b` |  |
| `0xD408EB31` | Dept. Of Corrections: door, prison, sliding | US-82, Hamlet | -2780.75 -2921.35 11.35 | `prop_am_door_prison_sliding_02b` |  |
| `0x5479B786` | Hamlet: gate, prison | US-82, Hamlet | -2694.23 -2944.27 10.97 | `prop_am_gate_prison_01a` |  |
| `0x6D46EC99` | Hamlet: gate, prison | US-82, Hamlet | -2694.24 -2950.43 10.97 | `prop_am_gate_prison_01a` |  |
| `0x7BA4B682` | Hamlet: gate, prison | US-82, Hamlet | -2708.25 -2928.59 11.08 | `prop_am_gate_prison_03a` |  |
| `0xEB9E5277` | Hamlet: gate, prison | US-82, Hamlet | -2708.28 -2950.67 11.09 | `prop_am_gate_prison_03a` |  |
| `0xE7736D14` | Port Gellhorn: heavy gate | US-9, Port Gellhorn | -6582.31 4241.45 2.05 | `prop_am_gate_heavy_tw10_01a` |  |
| `0x03075C90` | VCIA: door, commercial, sliding | VCIA | -2702.93 -72.98 3.40 | `prop_am_door_com_sliding_01a_r` |  |
| `0x041C5EBE` | VCIA: door, commercial, sliding | VCIA | -2700.98 -71.26 3.40 | `prop_am_door_com_sliding_01a_l` |  |
| `0x61119581` | VCIA: door, commercial, sliding | VCIA | -2690.89 -84.28 3.40 | `prop_am_door_com_sliding_01a_r` |  |
| `0x64BC1CBA` | VCIA: door, commercial, sliding | VCIA | -2692.83 -86.02 3.40 | `prop_am_door_com_sliding_01a_l` |  |
| `0xC46D719B` | VCIA: fence, rail, gate | VCIA | -2713.09 -84.41 3.29 | `prop_am_fence_rail_gate_02a` |  |
| `0x1709566D` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2376.01 -771.06 9.98 | `mint_door_46a_1m_xx_l` |  |
| `0xF2B08DBC` | VCIA Central Terminal: door, 1 m | VCIA Circular, VCIA | -2376.01 -773.06 9.98 | `mint_door_46a_1m_xx_r` |  |
| `0x31964996` | VCIA Central Terminal: vault door | VCIA Circular, VCIA | -2364.43 -770.30 -2.77 | `mint_door_vault_03b_r` |  |
| `0x5FF82655` | VCIA Central Terminal: vault door | VCIA Circular, VCIA | -2364.43 -773.91 -2.77 | `mint_door_vault_03b_l` |  |
| `0x9E3D79A5` | VCIA Central Terminal: vault door | VCIA Circular, VCIA | -2390.93 -773.91 -2.77 | `mint_door_vault_03b_l` |  |
| `0xCC5055C6` | VCIA Central Terminal: vault door | VCIA Circular, VCIA | -2390.93 -770.30 -2.77 | `mint_door_vault_03b_r` |  |
| `0x1AE40EFA` | VCIA: gate | VCIA Circular, VCIA | -1885.63 -995.33 3.51 | `prop_am_gate_lrgchainlink_01a` |  |
| `0x582B187D` | Rockridge: gate | Westbrook Dr, Rockridge | -1542.62 644.29 2.62 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0xBB4748D2` | Rockridge: gate | Westbrook Dr, Rockridge | -1568.04 605.76 2.71 | `prop_am_gate_tw2_20_01a_nc` |  |
| `0xFBF1F170` | Rockridge: heavy gate | Westbrook Dr, Rockridge | -1514.49 541.08 2.53 | `prop_am_gate_heavy_tw10_01a` |  |
| `0x0082FA46` | Ambrosia: gate, security | Willow Ave, Ambrosia | -2892.56 4297.23 22.63 | `prop_am_gate_security_04a` |  |

## Barriers

| Door | What it is | Near | Place | Model | Layer |
|---|---|---|---|---|---|
| `0x5567A373` | Abismo Key: barrier, mechanical | Aerostat Rd, Abismo Key | -4354.67 -7142.47 2.25 | `prop_am_barrier_mechanical_03b` |  |
| `0xAAE9B7D8` | Abismo Key: barrier, mechanical | Aerostat Rd, Abismo Key | -4358.81 -7150.94 2.27 | `prop_am_barrier_mechanical_03c` |  |
| `0xDD206854` | Bluegrass: barrier, mechanical | Alligator Pear Ln, Bluegrass | -2294.27 -1766.37 6.10 | `prop_am_barrier_mechanical_04a` |  |
| `0x79915810` | Waxman Island: barrier, mechanical | Basin Dr, Waxman Island | 186.82 -305.94 3.85 | `prop_am_barrier_mechanical_04a` |  |
| `0x318D5EA3` | Draper Island: barrier, mechanical | Draper Island | -7641.79 4765.20 5.09 | `prop_am_barrier_mechanical_03a` |  |
| `0x8AB490F0` | Draper Island: barrier, mechanical | Draper Island | -7599.16 4713.44 5.14 | `prop_am_barrier_mechanical_03a` |  |
| `0xA1FABF7C` | Draper Island: barrier, mechanical | Draper Island | -7599.17 4721.99 5.08 | `prop_am_barrier_mechanical_03a` |  |
| `0xC43B83FD` | Draper Island: barrier, mechanical | Draper Island | -7641.40 4753.01 5.06 | `prop_am_barrier_mechanical_03a` |  |
| `0xF5F96778` | Draper Island: barrier, mechanical | Draper Island | -7599.17 4730.34 4.99 | `prop_am_barrier_mechanical_03a` |  |
| `0x440C2119` | Peacock Estates: barrier, mechanical | Emory Ave, Peacock Estates | -1785.34 -2786.55 3.82 | `prop_am_barrier_mechanical_04a` |  |
| `0xF14582CD` | Peacock Estates: barrier, mechanical | Emory Ave, Peacock Estates | -1781.65 -2802.10 4.10 | `prop_am_barrier_mechanical_04a` |  |
| `0x2FA58F90` | Peacock Estates: barrier, mechanical | Gable Dr, Peacock Estates | -1241.41 -2306.92 2.68 | `prop_am_barrier_mechanical_03a` |  |
| `0xEB511445` | Peacock Estates: barrier, mechanical | Gable Dr, Peacock Estates | -1238.97 -2302.97 2.62 | `prop_am_barrier_mechanical_03a` |  |
| `0x4AEFA510` | Ocean Beach: barrier, mechanical | Huevo St, Ocean Beach | 1347.77 432.69 2.57 | `prop_am_barrier_mechanical_03a` |  |
| `0x6FCEAE8A` | Ocean Beach: barrier, mechanical | Huevo St, Ocean Beach | 1457.96 446.12 3.12 | `prop_am_barrier_mechanical_01b` |  |
| `0x598508E8` | Lake Tallaloko: barrier, mechanical | Lake Tallaloko | -845.65 7158.09 4.20 | `prop_am_barrier_mechanical_03a` |  |
| `0x8B4FEC7D` | Lake Tallaloko: barrier, mechanical | Lake Tallaloko | -843.57 7163.82 4.19 | `prop_am_barrier_mechanical_03a` |  |
| `0x60DF6512` | Bobcat Key: barrier, mechanical | Loggerhead Rd, Bobcat Key | -5948.69 -2430.82 1.74 | `prop_am_barrier_mechanical_03c` |  |
| `0xADF766D2` | Catalan Bay: barrier, mechanical | Mariner's Hwy, Catalan Bay | 815.67 -668.54 4.40 | `prop_am_barrier_mechanical_03a` |  |
| `0x2C0AE96F` | Balsero: barrier, mechanical | Omega Pkwy, Balsero | -2658.55 859.72 2.43 | `prop_am_barrier_mechanical_03a` |  |
| `0xFB0EEC75` | Watson Bay: barrier, mechanical | Powerstation Rd, Watson Bay | -4494.98 -3580.11 1.13 | `prop_am_barrier_mechanical_04a` |  |
| `0x9B6AACD0` | Catalan Island: barrier, mechanical | Regent Ct, Catalan Island | 64.67 1183.04 1.81 | `prop_am_barrier_mechanical_03a` |  |
| `0xEDDCE12E` | Catalan Island: barrier, mechanical | Regent Ct, Catalan Island | 67.95 1185.35 1.88 | `prop_am_barrier_mechanical_03a` |  |
| `0x35F5DD5A` | La Perle: barrier, mechanical | SR-120, La Perle | -1515.59 1489.15 2.70 | `prop_am_barrier_mechanical_04a` |  |
| `0x86050A39` | Rockridge: barrier, mechanical | SR-120, Rockridge | -1605.03 1415.80 2.61 | `prop_am_barrier_mechanical_03c` |  |
| `0xA55CD59A` | Rockridge: barrier, mechanical | SR-120, Rockridge | -1681.79 1360.76 2.40 | `prop_am_barrier_mechanical_04a` |  |
| `0xB6F579A5` | Rockridge: barrier, mechanical | SR-120, Rockridge | -1754.07 1316.28 3.08 | `prop_am_barrier_mechanical_04a` |  |
| `0x51D334FF` | Balsero: barrier, mechanical | SR-25, Balsero | -2618.65 799.68 2.39 | `prop_am_barrier_mechanical_03a` |  |
| `0x2D3ECCE3` | Tequesta: barrier, mechanical | SW 4th St, Tequesta | -1749.04 -952.73 2.09 | `prop_am_barrier_mechanical_03a` |  |
| `0x8E9D90AE` | Tequesta: barrier, mechanical | SW 4th St, Tequesta | -1754.66 -950.50 2.12 | `prop_am_barrier_mechanical_03a` |  |
| `0x457F660E` | Starfish Island: barrier, mechanical | Sabal Cir, Starfish Island | 658.35 357.24 3.93 | `prop_am_barrier_mechanical_03a` |  |
| `0xFDE18262` | Starfish Island: barrier, mechanical | Sabal Cir, Starfish Island | 659.43 363.56 3.99 | `prop_am_barrier_mechanical_03a` |  |
| `0xA4466A6C` | Salton: barrier, mechanical | Sallow Springs Dr, Salton | -2391.13 -123.54 3.76 | `prop_am_barrier_mechanical_03a` |  |
| `0x8D7691BF` | VCIA: barrier, mechanical | Sallow Springs Dr, VCIA | -2403.86 -125.06 3.76 | `prop_am_barrier_mechanical_03a` |  |
| `0x2EAAA64F` | Breakwater Quarry: barrier, mechanical | Seabell Ave, Breakwater Quarry | -3422.73 -1245.60 7.38 | `prop_am_barrier_mechanical_01b` |  |
| `0xCB78F7B3` | Breakwater Quarry: barrier, mechanical | Seabell Ave, Breakwater Quarry | -3433.93 -1248.16 7.42 | `prop_am_barrier_mechanical_03b` |  |
| `0x095F5ED2` | Hamlet: barrier, mechanical | Sunbelt Hwy, Hamlet | -2500.51 -3963.72 3.90 | `prop_am_barrier_mechanical_03a` |  |
| `0x65BBB2D6` | Hamlet: barrier, mechanical | Sunbelt Hwy, Hamlet | -2492.96 -3964.05 3.89 | `prop_am_barrier_mechanical_03a` |  |
| `0xCB54C6C8` | Millport: barrier, mechanical | Tallaloko Lake Rd, Millport | -910.21 6826.65 4.07 | `prop_am_barrier_mechanical_03a` |  |
| `0xDD71EB02` | Millport: barrier, mechanical | Tallaloko Lake Rd, Millport | -934.62 6840.92 4.03 | `prop_am_barrier_mechanical_03a` |  |
| `0xEC8D4C02` | Ocean Beach: barrier, mechanical | Thompson Ave, Ocean Beach | 1662.66 266.25 2.75 | `prop_am_barrier_mechanical_01b` |  |
| `0x0A38A183` | Time Jackers: Rewind, video game: door, double | Time Jackers: Rewind, video game | 1179.20 -6088.70 156.10 | `a_td_dcdoor_double_l` | `td_main` |
| `0xA9375F82` | Time Jackers: Rewind, video game: door, double | Time Jackers: Rewind, video game | 1183.39 -6088.70 156.10 | `a_td_dcdoor_double_r` | `td_main` |
| `0xA29AFA11` | Time Jackers: Rewind, video game: house door, double | Time Jackers: Rewind, video game | 1351.56 -6342.03 159.90 | `a_td_resdoor_double_r` | `td_main` |
| `0xCCD34161` | Time Jackers: Rewind, video game: house door, double | Time Jackers: Rewind, video game | 1160.42 -6364.31 164.41 | `a_td_resdoor_double_r` | `td_main` |
| `0xEAD3E6B2` | Time Jackers: Rewind, video game: house door, double | Time Jackers: Rewind, video game | 1171.20 -6362.41 164.41 | `a_td_resdoor_double_r` | `td_main` |
| `0x2EBBC3CB` | Emerald River: barrier, mechanical | US-183, Emerald River | -4756.50 1914.02 10.60 | `prop_am_barrier_mechanical_04a` |  |
| `0x59099866` | Emerald River: barrier, mechanical | US-183, Emerald River | -4762.61 1825.85 9.66 | `prop_am_barrier_mechanical_03a` |  |
| `0x6C6D3F2D` | Emerald River: barrier, mechanical | US-183, Emerald River | -4762.27 1835.59 9.64 | `prop_am_barrier_mechanical_03a` |  |
| `0x7595517D` | Emerald River: barrier, mechanical | US-183, Emerald River | -4761.18 1769.19 8.34 | `prop_am_barrier_mechanical_03a` |  |
| `0x87CFF5F2` | Emerald River: barrier, mechanical | US-183, Emerald River | -4760.65 1778.93 8.35 | `prop_am_barrier_mechanical_03a` |  |
| `0x1088B806` | Ambrosia: barrier, mechanical | US-35, Ambrosia | -2657.46 3663.91 18.29 | `prop_am_barrier_mechanical_04a` |  |
| `0x3AA825F1` | Ambrosia: barrier, mechanical | US-35, Ambrosia | -2847.29 4622.83 23.04 | `prop_am_barrier_mechanical_03a` |  |
| `0x8D2F3151` | Ambrosia: barrier, mechanical | US-35, Ambrosia | -2658.87 3652.88 18.39 | `prop_am_barrier_mechanical_03a` |  |
| `0x222E7BC5` | Salton: barrier, mechanical | VCIA Circular, Salton | -1937.66 -533.04 2.38 | `prop_am_barrier_mechanical_03a` |  |
| `0x5D910B22` | Salton: barrier, mechanical | VCIA Circular, Salton | -1897.98 -550.80 2.15 | `prop_am_barrier_mechanical_03b` |  |
| `0xA5A59B46` | Salton: barrier, mechanical | VCIA Circular, Salton | -1902.40 -552.09 2.15 | `prop_am_barrier_mechanical_03a` |  |

## Place unknown

| Door | What it is | Near | Place | Model | Layer |
|---|---|---|---|---|---|
| `0x00813A89` | Door |  |  |  |  |
| `0x0197736E` | Door |  |  |  |  |
| `0x03EDFD62` | Door |  |  |  |  |
| `0x0431FDDE` | Door |  |  |  |  |
| `0x05030FAC` | Door |  |  |  |  |
| `0x06DDD723` | Door |  |  |  |  |
| `0x0725CF89` | Door |  |  |  |  |
| `0x074CC741` | Door |  |  |  |  |
| `0x0755DF20` | Door |  |  |  |  |
| `0x0798F45F` | Door |  |  |  |  |
| `0x0821CD37` | Door |  |  |  |  |
| `0x08DD6B23` | Door |  |  |  |  |
| `0x0952F820` | Door |  |  |  |  |
| `0x0A39136B` | Door |  |  |  |  |
| `0x0AFB85C4` | Door |  |  |  |  |
| `0x0B5187B9` | Door |  |  |  |  |
| `0x0B6E2833` | Door |  |  |  |  |
| `0x0BD2CC2A` | Door |  |  |  |  |
| `0x0D324898` | Door |  |  |  |  |
| `0x0D53720D` | Door |  |  |  |  |
| `0x0DC36E75` | Door |  |  |  |  |
| `0x0E010D00` | Door |  |  |  |  |
| `0x0F13A10F` | Door |  |  |  |  |
| `0x0FDFC608` | Door |  |  |  |  |
| `0x12359EAF` | Door |  |  |  |  |
| `0x140BC644` | Door |  |  |  |  |
| `0x158E9469` | Door |  |  |  |  |
| `0x17ED12AC` | Door |  |  |  |  |
| `0x18649D12` | Door |  |  |  |  |
| `0x199E7F00` | Door |  |  |  |  |
| `0x1A94054E` | Door |  |  |  |  |
| `0x1AE98891` | Door |  |  |  |  |
| `0x1AEF07B9` | Door |  |  |  |  |
| `0x1C6EB7D6` | Door |  |  |  |  |
| `0x1CD9F5C5` | Door |  |  |  |  |
| `0x1E8680E6` | Door |  |  |  |  |
| `0x1F179957` | Door |  |  |  |  |
| `0x1FE0037E` | Door |  |  |  |  |
| `0x217AEDEA` | Door |  |  |  |  |
| `0x21AE59AC` | Door |  |  |  |  |
| `0x225662D9` | Door |  |  |  |  |
| `0x22F8E52C` | Door |  |  |  |  |
| `0x23496953` | Door |  |  |  |  |
| `0x23BE2AA5` | Door |  |  |  |  |
| `0x23DD3106` | Door |  |  |  |  |
| `0x244D1912` | Door |  |  |  |  |
| `0x246E730B` | Door |  |  |  |  |
| `0x24999821` | Door |  |  |  |  |
| `0x24A6A68D` | Door |  |  |  |  |
| `0x2646D7B2` | Door |  |  |  |  |
| `0x269744B2` | Door |  |  |  |  |
| `0x277A1D2A` | Door |  |  |  |  |
| `0x27EA71A5` | Door |  |  |  |  |
| `0x29CA3A45` | Door |  |  |  |  |
| `0x2A4C5F66` | Door |  |  |  |  |
| `0x2ACBD28A` | Door |  |  |  |  |
| `0x2B1DC2FA` | Door |  |  |  |  |
| `0x2C29EF96` | Door |  |  |  |  |
| `0x2C4CF4FF` | Door |  |  |  |  |
| `0x2C8E619E` | Door |  |  |  |  |
| `0x2CFD904C` | Door |  |  |  |  |
| `0x2D4EC911` | Door |  |  |  |  |
| `0x2D6A2776` | Door |  |  |  |  |
| `0x2D9141D3` | Door |  |  |  |  |
| `0x2E2EC63D` | Door |  |  |  |  |
| `0x2E9A973D` | Door |  |  |  |  |
| `0x303BB1F9` | Door |  |  |  |  |
| `0x30FA8C11` | Door |  |  |  |  |
| `0x31586B49` | Door |  |  |  |  |
| `0x31DAC820` | Door |  |  |  |  |
| `0x321DBDCF` | Door |  |  |  |  |
| `0x326C87A2` | Door |  |  |  |  |
| `0x3326B344` | Door |  |  |  |  |
| `0x33D78757` | Door |  |  |  |  |
| `0x34027329` | Door |  |  |  |  |
| `0x356EDAFB` | Door |  |  |  |  |
| `0x35FF8484` | Door |  |  |  |  |
| `0x36AD8F33` | Door |  |  |  |  |
| `0x37452810` | Door |  |  |  |  |
| `0x37485CA5` | Door |  |  |  |  |
| `0x38740665` | Door |  |  |  |  |
| `0x397A0D14` | Door |  |  |  |  |
| `0x39B649D0` | Door |  |  |  |  |
| `0x39BDB4B8` | Door |  |  |  |  |
| `0x3A47437C` | Door |  |  |  |  |
| `0x3AF26F29` | Door |  |  |  |  |
| `0x3B1B5B59` | Door |  |  |  |  |
| `0x3C65A208` | Door |  |  |  |  |
| `0x3C8D7C25` | Door |  |  |  |  |
| `0x3DAF7A47` | Door |  |  |  |  |
| `0x3DE8D72E` | Door |  |  |  |  |
| `0x3F677A57` | Door |  |  |  |  |
| `0x3F681681` | Door |  |  |  |  |
| `0x3FB01E9A` | Door |  |  |  |  |
| `0x3FC1FB0C` | Door |  |  |  |  |
| `0x3FF86644` | Door |  |  |  |  |
| `0x40120F22` | Door |  |  |  |  |
| `0x4049203A` | Door |  |  |  |  |
| `0x41FD557C` | Door |  |  |  |  |
| `0x424EF0E6` | Door |  |  |  |  |
| `0x42EA0AE8` | Door |  |  |  |  |
| `0x4304C15B` | Door |  |  |  |  |
| `0x43666D7D` | Door |  |  |  |  |
| `0x43ECEA3C` | Door |  |  |  |  |
| `0x45D16433` | Door |  |  |  |  |
| `0x463298C5` | Door |  |  |  |  |
| `0x474FD087` | Door |  |  |  |  |
| `0x479E0C5F` | Door |  |  |  |  |
| `0x483A3CB2` | Door |  |  |  |  |
| `0x4849AEEA` | Door |  |  |  |  |
| `0x48722F31` | Door |  |  |  |  |
| `0x49B2C32F` | Door |  |  |  |  |
| `0x4BAD1FDB` | Door |  |  |  |  |
| `0x4BB8E9BA` | Door |  |  |  |  |
| `0x4C4141BF` | Door |  |  |  |  |
| `0x4C49E781` | Door |  |  |  |  |
| `0x4CDF522B` | Door |  |  |  |  |
| `0x4F062076` | Door |  |  |  |  |
| `0x4F3E90C5` | Door |  |  |  |  |
| `0x4FB51E52` | Door |  |  |  |  |
| `0x4FC6D76C` | Door |  |  |  |  |
| `0x4FDDB154` | Door |  |  |  |  |
| `0x50B76D31` | Door |  |  |  |  |
| `0x514D7DC2` | Door |  |  |  |  |
| `0x51C1D851` | Door |  |  |  |  |
| `0x527578EB` | Door |  |  |  |  |
| `0x52DF404D` | Door |  |  |  |  |
| `0x53C2E10B` | Door |  |  |  |  |
| `0x5419DE71` | Door |  |  |  |  |
| `0x54544EB2` | Door |  |  |  |  |
| `0x5476B881` | Door |  |  |  |  |
| `0x547F9FEC` | Door |  |  |  |  |
| `0x55C7EA6D` | Door |  |  |  |  |
| `0x57486ED9` | Door |  |  |  |  |
| `0x57B53C1A` | Door |  |  |  |  |
| `0x5A18B72F` | Door |  |  |  |  |
| `0x5A209A76` | Door |  |  |  |  |
| `0x5A77D5E4` | Door |  |  |  |  |
| `0x5A9261EA` | Door |  |  |  |  |
| `0x5BDC6782` | Door |  |  |  |  |
| `0x5C309325` | Door |  |  |  |  |
| `0x5CAEEAB6` | Door |  |  |  |  |
| `0x5CB87808` | Door |  |  |  |  |
| `0x5DEA8BFC` | Door |  |  |  |  |
| `0x5F6F3A8F` | Door |  |  |  |  |
| `0x600AE525` | Door |  |  |  |  |
| `0x6087824B` | Door |  |  |  |  |
| `0x6115E2AB` | Door |  |  |  |  |
| `0x6137F73D` | Door |  |  |  |  |
| `0x615AD03E` | Door |  |  |  |  |
| `0x62B640E6` | Door |  |  |  |  |
| `0x64060248` | Door |  |  |  |  |
| `0x64298254` | Door |  |  |  |  |
| `0x64C6F9D7` | Door |  |  |  |  |
| `0x64C98E9A` | Door |  |  |  |  |
| `0x65161591` | Door |  |  |  |  |
| `0x65F4CA66` | Door |  |  |  |  |
| `0x66C2FFE3` | Door |  |  |  |  |
| `0x67F5562B` | Door |  |  |  |  |
| `0x68DFF233` | Door |  |  |  |  |
| `0x6935F4E7` | Door |  |  |  |  |
| `0x6A1C8906` | Door |  |  |  |  |
| `0x6AF09CAA` | Door |  |  |  |  |
| `0x6B679383` | Door |  |  |  |  |
| `0x6C17C47B` | Door |  |  |  |  |
| `0x6C42553B` | Door |  |  |  |  |
| `0x6CABF5E6` | Door |  |  |  |  |
| `0x6DBE817F` | Door |  |  |  |  |
| `0x6DDE7605` | Door |  |  |  |  |
| `0x6E2EA326` | Door |  |  |  |  |
| `0x6E602625` | Door |  |  |  |  |
| `0x6F2CDC02` | Door |  |  |  |  |
| `0x6F6F9195` | Door |  |  |  |  |
| `0x7040C368` | Door |  |  |  |  |
| `0x7156BE01` | Door |  |  |  |  |
| `0x71D9E58F` | Door |  |  |  |  |
| `0x71DD9FB8` | Door |  |  |  |  |
| `0x7277E776` | Door |  |  |  |  |
| `0x7429BBCB` | Door |  |  |  |  |
| `0x74387DED` | Door |  |  |  |  |
| `0x74DA8A17` | Door |  |  |  |  |
| `0x75740E96` | Door |  |  |  |  |
| `0x768C4EDD` | Door |  |  |  |  |
| `0x77F07C40` | Door |  |  |  |  |
| `0x783281B0` | Door |  |  |  |  |
| `0x7A5839F8` | Door |  |  |  |  |
| `0x7B85E5E8` | Door |  |  |  |  |
| `0x7BEACCFF` | Door |  |  |  |  |
| `0x7CDA4C04` | Door |  |  |  |  |
| `0x7D661115` | Door |  |  |  |  |
| `0x7DCCD422` | Door |  |  |  |  |
| `0x7DE98B83` | Door |  |  |  |  |
| `0x7E341965` | Door |  |  |  |  |
| `0x7E93357E` | Door |  |  |  |  |
| `0x7EECA77F` | Door |  |  |  |  |
| `0x7EF7949F` | Door |  |  |  |  |
| `0x7F9708FF` | Door |  |  |  |  |
| `0x7FC7816A` | Door |  |  |  |  |
| `0x7FF479CC` | Door |  |  |  |  |
| `0x807547B3` | Door |  |  |  |  |
| `0x808A3964` | Door |  |  |  |  |
| `0x81A7F961` | Door |  |  |  |  |
| `0x81F8E36B` | Door |  |  |  |  |
| `0x825139BE` | Door |  |  |  |  |
| `0x8497377B` | Door |  |  |  |  |
| `0x84B1B7A1` | Door |  |  |  |  |
| `0x84D3BF88` | Door |  |  |  |  |
| `0x850392A2` | Door |  |  |  |  |
| `0x868AF60C` | Door |  |  |  |  |
| `0x876AA061` | Door |  |  |  |  |
| `0x87C9CF7F` | Door |  |  |  |  |
| `0x88267BF7` | Door |  |  |  |  |
| `0x882A88D9` | Door |  |  |  |  |
| `0x8B8E273D` | Door |  |  |  |  |
| `0x8D402451` | Door |  |  |  |  |
| `0x8DA1CB3E` | Door |  |  |  |  |
| `0x8EB534AB` | Door |  |  |  |  |
| `0x8F9FB588` | Door |  |  |  |  |
| `0x8FAE81BC` | Door |  |  |  |  |
| `0x9099A8F5` | Door |  |  |  |  |
| `0x90A86A9F` | Door |  |  |  |  |
| `0x90D8DA01` | Door |  |  |  |  |
| `0x914C1451` | Door |  |  |  |  |
| `0x916D81C4` | Door |  |  |  |  |
| `0x9195FCAF` | Door |  |  |  |  |
| `0x92169292` | Door |  |  |  |  |
| `0x92575E33` | Door |  |  |  |  |
| `0x92EA65BA` | Door |  |  |  |  |
| `0x9395A9C1` | Door |  |  |  |  |
| `0x93CF0139` | Door |  |  |  |  |
| `0x9540D817` | Door |  |  |  |  |
| `0x9777E672` | Door |  |  |  |  |
| `0x97975845` | Door |  |  |  |  |
| `0x97D71BF9` | Door |  |  |  |  |
| `0x98468589` | Door |  |  |  |  |
| `0x9A9A0C98` | Door |  |  |  |  |
| `0x9B222F77` | Door |  |  |  |  |
| `0x9B424607` | Door |  |  |  |  |
| `0x9D2C25D6` | Door |  |  |  |  |
| `0x9D51F349` | Door |  |  |  |  |
| `0x9F6D5B82` | Door |  |  |  |  |
| `0xA166D995` | Door |  |  |  |  |
| `0xA24F9AEF` | Door |  |  |  |  |
| `0xA2E84D92` | Door |  |  |  |  |
| `0xA3A51205` | Door |  |  |  |  |
| `0xA3E99394` | Door |  |  |  |  |
| `0xA4DD1D05` | Door |  |  |  |  |
| `0xA5393E2B` | Door |  |  |  |  |
| `0xA59A8DC0` | Door |  |  |  |  |
| `0xA5F91C61` | Door |  |  |  |  |
| `0xA6161F50` | Door |  |  |  |  |
| `0xA675A686` | Door |  |  |  |  |
| `0xA69A3BA9` | Door |  |  |  |  |
| `0xA71E5E1E` | Door |  |  |  |  |
| `0xA8CCB387` | Door |  |  |  |  |
| `0xAA45B1DB` | Door |  |  |  |  |
| `0xAA51A031` | Door |  |  |  |  |
| `0xAA8E25ED` | Door |  |  |  |  |
| `0xAB25ADCE` | Door |  |  |  |  |
| `0xAB3C1E37` | Door |  |  |  |  |
| `0xAB6CCF12` | Door |  |  |  |  |
| `0xABF80585` | Door |  |  |  |  |
| `0xAC0BBECA` | Door |  |  |  |  |
| `0xAC51940E` | Door |  |  |  |  |
| `0xAC64EA52` | Door |  |  |  |  |
| `0xAC849C0A` | Door |  |  |  |  |
| `0xACF1B033` | Door |  |  |  |  |
| `0xAD6EF763` | Door |  |  |  |  |
| `0xAD990C23` | Door |  |  |  |  |
| `0xB1676235` | Door |  |  |  |  |
| `0xB1B03F2C` | Door |  |  |  |  |
| `0xB28A7F80` | Door |  |  |  |  |
| `0xB412E208` | Door |  |  |  |  |
| `0xB45CBBDD` | Door |  |  |  |  |
| `0xB51A7C32` | Door |  |  |  |  |
| `0xB5610635` | Door |  |  |  |  |
| `0xB730716D` | Door |  |  |  |  |
| `0xB744FD27` | Door |  |  |  |  |
| `0xB7CEDE12` | Door |  |  |  |  |
| `0xB7D19F2B` | Door |  |  |  |  |
| `0xB84BC168` | Door |  |  |  |  |
| `0xB9186301` | Door |  |  |  |  |
| `0xB9BD19C4` | Door |  |  |  |  |
| `0xBA63A94D` | Door |  |  |  |  |
| `0xBAF76652` | Door |  |  |  |  |
| `0xBB100050` | Door |  |  |  |  |
| `0xBB284974` | Door |  |  |  |  |
| `0xBD0F6464` | Door |  |  |  |  |
| `0xBD19916C` | Door |  |  |  |  |
| `0xBD48ABFD` | Door |  |  |  |  |
| `0xBDA9F38C` | Door |  |  |  |  |
| `0xBDAF2E97` | Door |  |  |  |  |
| `0xBFC6ED9A` | Door |  |  |  |  |
| `0xBFF8EE63` | Door |  |  |  |  |
| `0xC0FCF8CB` | Door |  |  |  |  |
| `0xC1C8D5B0` | Door |  |  |  |  |
| `0xC295F19B` | Door |  |  |  |  |
| `0xC3522058` | Door |  |  |  |  |
| `0xC462261D` | Door |  |  |  |  |
| `0xC5054F12` | Door |  |  |  |  |
| `0xC5A27C32` | Door |  |  |  |  |
| `0xC5AFA8F6` | Door |  |  |  |  |
| `0xC5FA50FA` | Door |  |  |  |  |
| `0xC7602BA4` | Door |  |  |  |  |
| `0xC79A1F00` | Door |  |  |  |  |
| `0xC7C75B4F` | Door |  |  |  |  |
| `0xC8E264E8` | Door |  |  |  |  |
| `0xC9330BAC` | Door |  |  |  |  |
| `0xC9999E02` | Door |  |  |  |  |
| `0xCA7720DC` | Door |  |  |  |  |
| `0xCA85429F` | Door |  |  |  |  |
| `0xCAD1264E` | Door |  |  |  |  |
| `0xCB465D64` | Door |  |  |  |  |
| `0xCCD0FFDD` | Door |  |  |  |  |
| `0xCCF1E1A2` | Door |  |  |  |  |
| `0xCD9F700E` | Door |  |  |  |  |
| `0xD0F30898` | Door |  |  |  |  |
| `0xD30678EF` | Door |  |  |  |  |
| `0xD3DD18A7` | Door |  |  |  |  |
| `0xD40860D6` | Door |  |  |  |  |
| `0xD47F40E8` | Door |  |  |  |  |
| `0xD4F9230C` | Door |  |  |  |  |
| `0xD6E43893` | Door |  |  |  |  |
| `0xD7360CE9` | Door |  |  |  |  |
| `0xD7E355D3` | Door |  |  |  |  |
| `0xD8239CCE` | Door |  |  |  |  |
| `0xD955FE6C` | Door |  |  |  |  |
| `0xD96EAE63` | Door |  |  |  |  |
| `0xD98BF9EF` | Door |  |  |  |  |
| `0xD9BEE112` | Door |  |  |  |  |
| `0xD9E598F9` | Door |  |  |  |  |
| `0xDA56BAF0` | Door |  |  |  |  |
| `0xDA5CEBDF` | Door |  |  |  |  |
| `0xDB4EB227` | Door |  |  |  |  |
| `0xDBC905E1` | Door |  |  |  |  |
| `0xDE0C4B5B` | Door |  |  |  |  |
| `0xDFA488B1` | Door |  |  |  |  |
| `0xE02B6306` | Door |  |  |  |  |
| `0xE0E1A562` | Door |  |  |  |  |
| `0xE1793ABC` | Door |  |  |  |  |
| `0xE1D868B2` | Door |  |  |  |  |
| `0xE321834D` | Door |  |  |  |  |
| `0xE40151D6` | Door |  |  |  |  |
| `0xE464654D` | Door |  |  |  |  |
| `0xE7C218E1` | Door |  |  |  |  |
| `0xE80C6CBF` | Door |  |  |  |  |
| `0xE878E0A0` | Door |  |  |  |  |
| `0xE87F18C3` | Door |  |  |  |  |
| `0xE8D32FC8` | Door |  |  |  |  |
| `0xE91F4538` | Door |  |  |  |  |
| `0xE92CB0BD` | Door |  |  |  |  |
| `0xE95CCC21` | Door |  |  |  |  |
| `0xEBDA847C` | Door |  |  |  |  |
| `0xEC7577CB` | Door |  |  |  |  |
| `0xECE12586` | Door |  |  |  |  |
| `0xED23485C` | Door |  |  |  |  |
| `0xED771700` | Door |  |  |  |  |
| `0xEFC8F0B3` | Door |  |  |  |  |
| `0xF04396C2` | Door |  |  |  |  |
| `0xF0AD3CB8` | Door |  |  |  |  |
| `0xF15403B7` | Door |  |  |  |  |
| `0xF1D16D76` | Door |  |  |  |  |
| `0xF1FA6140` | Door |  |  |  |  |
| `0xF26D3FB5` | Door |  |  |  |  |
| `0xF288DE9E` | Door |  |  |  |  |
| `0xF29BCE80` | Door |  |  |  |  |
| `0xF483F56A` | Door |  |  |  |  |
| `0xF4B30FAF` | Door |  |  |  |  |
| `0xF4EF2B1C` | Door |  |  |  |  |
| `0xF6641081` | Door |  |  |  |  |
| `0xF698D219` | Door |  |  |  |  |
| `0xF6D493DE` | Door |  |  |  |  |
| `0xF705B078` | Door |  |  |  |  |
| `0xF8200690` | Door |  |  |  |  |
| `0xF8665035` | Door |  |  |  |  |
| `0xF8E76363` | Door |  |  |  |  |
| `0xF924E35C` | Door |  |  |  |  |
| `0xF979CC5C` | Door |  |  |  |  |
| `0xFB4ACC02` | Door |  |  |  |  |
| `0xFC809399` | Door |  |  |  |  |
| `0xFDD448CF` | Door |  |  |  |  |
| `0xFE3C22C1` | Door |  |  |  |  |
| `0xFF668B7A` | Door |  |  |  |  |
