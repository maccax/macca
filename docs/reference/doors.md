# Doors

The 3,570 doors of the map. [GetDoorIdFromHash](natives/OBJECT/GetDoorIdFromHash.md) takes the first column and gives the door its number, which the other functions of doors take. A door answers only when the player is close enough
for the game to have loaded it: [DoorSystemGetIsPhysicsLoaded](natives/OBJECT/DoorSystemGetIsPhysicsLoaded.md) says so. Ask only for the doors near the player, never for the whole list: the game keeps a place for each one until it closes, and has a fixed number of them.

```lua
-- client: is the door of the vault closed?
local door = GetDoorIdFromHash(0x0001776E)
if DoorSystemGetIsPhysicsLoaded(door) then print(IsDoorClosed(door)) end
```

## Inside a building

| Door | What it is | Near | Place | Model |
|---|---|---|---|---|
| `0x83EC3FFE` | Ambrosia Liquors: door, 1.1 m | Ambrosia | -3223.4 4245.6 27.4 | `mint_door_36a_1m1_ba_l` |
| `0x9789BAAA` | Ambrosia Liquors: door, 1.1 m | Ambrosia | -3220.8 4249.8 27.4 | `mint_door_36a_1m1_ba_r` |
| `0x625BAFF0` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2971.1 4644.9 28.8 | `mint_door_18a_1m1_xx_b` |
| `0x7D5D23ED` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2981.8 4646.6 28.8 | `mint_door_36a_1m1_of_l` |
| `0x826CF012` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2974.1 4645.8 28.8 | `mint_door_18a_1m1_xx_b` |
| `0xED2B5B68` | Ambrosia Raceway Park: door, 1.1 m | Ambrosia | -2978.2 4647.0 28.8 | `mint_door_43a_1m1_xx_b` |
| `0xB2A84BD7` | Big Day Motel: door, 1.1 m | Ambrosia | -2806.8 4508.8 22.9 | `mint_door_36a_1m1_xx_b` |
| `0xF9A6244A` | Cane Grocery: door, 1.1 m | Ambrosia | -2790.1 4374.8 22.3 | `mint_door_36a_1m1_ba_l` |
| `0x40500CA2` | Hog Stars: door, 1.1 m | Ambrosia | -2782.8 4054.0 22.7 | `mint_door_36a_1m1_xx_b` |
| `0x305FEB5E` | House: door, 1.1 m | Ambrosia | -2694.4 4304.6 22.3 | `mint_door_26a_1m1_xx_b` |
| `0x47A4E283` | House: door, 1.1 m | Ambrosia | -2581.6 4093.4 22.2 | `mint_door_26a_1m1_xx_b` |
| `0x4BBE9353` | House: door, 1.1 m | Ambrosia | -2577.6 4251.2 22.2 | `mint_door_39a_1m1_xx_b` |
| `0x834E076D` | House: door, 1.1 m | Ambrosia | -2589.2 4101.2 22.2 | `mint_door_26a_1m1_xx_b` |
| `0x842EA60C` | House: door, 1.1 m | Ambrosia | -2632.1 4351.4 22.2 | `mint_door_26a_1m1_xx_b` |
| `0xB5B6B5A6` | House: door, 1.1 m | Ambrosia | -2639.4 4359.4 22.2 | `mint_door_26a_1m1_xx_b` |
| `0xEC056AC8` | House: door, 1.1 m | Ambrosia | -2578.4 4241.4 22.2 | `mint_door_39a_1m1_xx_b` |
| `0xCA0FD928` | ShoreFront: door, reinforced | Ambrosia | -2768.1 4381.9 22.3 | `prop_am_ld_door_reinforced_01a_r` |
| `0xE4CE98A3` | The Thirsty Wolf: door, 1.1 m | Ambrosia | -2026.6 3911.6 25.1 | `mint_door_26a_1m1_to_l` |
| `0x50FC3E3D` | The Thirsty Wolf: door, peephole | Ambrosia | -2019.8 3912.1 25.1 | `prop_am_door_peephole_01a_l` |
| `0xA77D76A2` | Xero Gas + 247: door, 1.1 m | Atlantic Island | 938.2 2916.1 5.6 | `mint_door_36a_1m1_ba_l` |
| `0xFC5F196F` | Xero Gas + 247: door, 1.1 m | Atlantic Island | 946.8 2908.0 5.6 | `mint_door_36a_1m1_of_l` |
| `0x7AB4CB67` | B. E. Warehouse: door, 1.1 m | Balsero | -2607.1 1390.9 7.6 | `mint_door_40a_1m1_xx_b` |
| `0x337733EC` | Black Eagle: door, 1.1 m | Balsero | -2583.0 1366.5 7.6 | `mint_door_36a_1m1_ba_r` |
| `0x0A55BC02` | Leonida Auto World: door, 1.1 m | Balsero | -2632.0 827.3 2.5 | `mint_door_18a_1m1_xx_b` |
| `0x0BEB3258` | Leonida Auto World: door, 1.1 m | Balsero | -2633.8 828.7 2.5 | `mint_door_40a_1m1_xx_b` |
| `0x26B1E61F` | Leonida Auto World: door, 1.1 m | Balsero | -2643.5 839.7 2.5 | `mint_door_30a_1m1_of_l` |
| `0x5729584B` | Leonida Auto World: door, 1.1 m | Balsero | -2644.5 844.9 2.5 | `mint_door_30a_1m1_st_b` |
| `0x78D6C264` | Leonida Carrier Ltd: roller door, 3 × 2.7 m | Balsero | -2322.1 691.9 3.3 | `prop_am_door_roller_02a_3mx2m7xm5_pl` |
| `0x3801FA7D` | RON Gas Station: door, 1.1 m | Balsero | -2761.3 910.2 3.2 | `mint_door_36a_1m1_ba_l` |
| `0x57D49C5C` | Lombank: door, 1.1 m | Bayside | -364.9 1616.3 1.9 | `mint_door_36a_1m1_ba_l` |
| `0x8C4891C4` | Lombank: door, 1.1 m | Bayside | -360.7 1609.2 1.9 | `mint_door_36a_1m1_of_l` |
| `0x1F5FB882` | Lombank: door, reinforced | Bayside | -364.3 1618.5 1.9 | `prop_am_ld_door_reinforced_01a_r` |
| `0xBC8435E1` | Lombank: vault door, 1.1 m | Bayside | -367.7 1614.4 1.9 | `mint_door_vault_01b_1m1_l` |
| `0x676F2E8A` | Uncle Jack's Liquor: door, 1.1 m | Bayside | -398.1 1270.5 2.1 | `mint_door_40a_1m1_sr_r` |
| `0xEAE2C158` | Uncle Jack's Liquor: door, 1.1 m | Bayside | -400.7 1267.1 2.1 | `mint_door_30a_1m1_ba_l` |
| `0x44F37EDB` | VC Heights Apts: door, 1.1 m | Bayside | -481.8 1223.9 7.1 | `mint_door_26a_1m1_fr_b` |
| `0x92764246` | VC Heights Apts: door, 1.1 m | Bayside | -475.3 1231.0 7.1 | `mint_door_26a_1m1_fr_b` |
| `0xC5DB809D` | VC Heights Apts: door, 1.1 m | Bayside | -479.9 1225.3 7.1 | `mint_door_26a_1m1_fr_b` |
| `0x05EA9D26` | Cecilia's Mansion: door, 0.825 m | Belville | -1422.2 3376.9 36.7 | `mint_door_20b_m825_xx_b` |
| `0x33017FD5` | Cecilia's Mansion: door, 0.825 m | Belville | -1421.7 3375.4 36.7 | `mint_door_20b_m825_xx_b` |
| `0x557A37DD` | Cecilia's Mansion: door, 0.825 m | Belville | -1424.0 3374.1 32.7 | `mint_door_20a_m825_xx_b` |
| `0xF7947A8B` | Cecilia's Mansion: door, 0.825 m | Belville | -1425.5 3373.6 32.7 | `mint_door_20a_m825_xx_b` |
| `0x69743B6C` | Cellerica Center: door, 1 m | Belville | -1290.8 2684.1 9.9 | `mint_door_36a_1m_fo_b` |
| `0xDEC6589E` | Cellerica Center: door, 1 m | Belville | -1288.9 2684.1 9.9 | `mint_door_36a_1m_fo_b` |
| `0xBF1976B0` | Cellerica Center: door, 1.1 m | Belville | -1297.9 2693.5 9.9 | `mint_door_36a_1m1_of_r` |
| `0x01E3514E` | Druthers State Bank: door, 1.1 m | Belville | -1403.0 2800.7 13.9 | `mint_door_20a_1m1_xx_b` |
| `0x748A42D1` | Druthers State Bank: door, 1.1 m | Belville | -1383.4 2790.2 9.8 | `mint_door_26a_1m1_ba_r` |
| `0x7B280E20` | Druthers State Bank: door, 1.1 m | Belville | -1389.8 2785.2 9.8 | `mint_door_26a_1m1_ba_l` |
| `0xFC9327EA` | Druthers State Bank: door, 1.1 m | Belville | -1406.1 2790.8 9.8 | `mint_door_26a_1m1_ba_r` |
| `0x2302B628` | Druthers State Bank: vault door, 1.1 m | Belville | -1398.3 2783.7 9.8 | `mint_door_vault_01b_1m1_r` |
| `0x642BC463` | House: door, 1.1 m | Belville | -1436.5 2997.0 14.2 | `mint_door_26a_1m1_xx_b` |
| `0x766C2F6D` | House: door, house | Belville | -1440.5 2999.7 14.2 | `prop_am_door_res_12b_r` |
| `0xD741F117` | House: door, house | Belville | -1443.1 2999.7 14.2 | `prop_am_door_res_12b_l` |
| `0x0802C939` | Paper Boys: door, 1.1 m | Belville | -998.5 2957.1 11.1 | `mint_door_36a_1m1_of_r` |
| `0x257A69E5` | Paper Boys: door, 1.1 m | Belville | -1040.9 2936.1 11.1 | `mint_door_36a_1m1_ba_r` |
| `0x975E8E61` | Paper Boys: door, 1.1 m | Belville | -1039.8 2942.4 17.1 | `mint_door_36a_1m1_of_l` |
| `0xD16BC047` | Paper Boys: door, 1.1 m | Belville | -987.8 2941.3 11.1 | `mint_door_36a_1m1_sr_l` |
| `0xF4E07F06` | Peewees: door, 1.1 m | Belville | -1381.8 2886.7 10.1 | `mint_door_36a_1m1_to_l` |
| `0x1821E0AE` | Factory: door, 1.1 m | Big Pine | -5421.8 -1097.8 51.2 | `mint_door_36a_1m1_ut_b` |
| `0x300408C1` | H J Edwards Airport: door, 1 m | Bobcat Key | -5910.0 -2441.3 1.7 | `mint_door_36a_1m_xx_b` |
| `0x4175ABA8` | H J Edwards Airport: door, 1 m | Bobcat Key | -5902.2 -2448.2 1.7 | `mint_door_36a_1m_xx_b` |
| `0x41E2AC7E` | H J Edwards Airport: door, 1 m | Bobcat Key | -5911.7 -2442.4 1.7 | `mint_door_36a_1m_xx_b` |
| `0xA5A6740C` | H J Edwards Airport: door, 1 m | Bobcat Key | -5903.9 -2449.4 1.7 | `mint_door_36a_1m_xx_b` |
| `0x5E466545` | H J Edwards Airport: door, 1.1 m | Bobcat Key | -5918.1 -2437.9 1.7 | `mint_door_44a_1m1_xx_b` |
| `0xEEDBFEC5` | H J Edwards Airport: door, 1.1 m | Bobcat Key | -5934.2 -2405.0 1.7 | `mint_door_48a_1m1_xx_b` |
| `0x347A3A22` | Leonida Truck Stop: door, 1.1 m | Boone Speedway | -3283.5 -2943.8 7.9 | `mint_door_36a_1m1_ba_r` |
| `0x57377F9C` | Leonida Truck Stop: door, 1.1 m | Boone Speedway | -3283.2 -2966.2 7.9 | `mint_door_36a_1m1_ba_l` |
| `0xB1F9CA2B` | Gibson Brothers Bank: door, 1.1 m | Capri | -6938.8 275.1 13.3 | `mint_door_37a_1m1_of_l` |
| `0xC0AEE795` | Gibson Brothers Bank: door, 1.1 m | Capri | -6935.5 295.6 13.3 | `mint_door_39a_1m1_st_b` |
| `0x4E678300` | Gibson Brothers Bank: door, reinforced | Capri | -6937.6 287.5 13.3 | `prop_am_ld_door_reinforced_01a_l` |
| `0xC08B963C` | Gibson Brothers Bank: vault door, 1.1 m | Capri | -6940.2 288.8 13.4 | `mint_door_vault_01b_1m1_l` |
| `0x2DA5C500` | Hair By Clair: door, 1.1 m | Capri | -6949.6 165.4 13.3 | `mint_door_36a_1m1_xx_b` |
| `0x6FFD2136` | Hair By Clair: door, 1.1 m | Capri | -6947.7 168.5 13.3 | `mint_door_31a_1m1_ba_r` |
| `0x374FD6E6` | House: door, 1.1 m | Capri | -6743.2 24.6 9.8 | `mint_door_26a_1m1_xx_b` |
| `0x65C483F1` | House: door, 1.1 m | Capri | -6742.6 35.4 9.8 | `mint_door_26a_1m1_xx_b` |
| `0xBDE1620D` | LTD Gas Station: door, 1.1 m | Capri | -6841.5 547.2 1.7 | `mint_door_36a_1m1_ba_l` |
| `0xDAD44B0F` | LTD Gas Station: door, 1.1 m | Capri | -6845.8 534.0 1.7 | `mint_door_36a_1m1_ba_l` |
| `0x99215B4A` | Sweetbay Inn: door, 1.1 m | Capri | -6821.7 134.2 11.1 | `mint_door_39a_1m1_xx_b` |
| `0xED5EC4D1` | Sweetbay Inn: door, 1.1 m | Capri | -6792.0 143.8 14.3 | `mint_door_39a_1m1_xx_b` |
| `0x094653CA` | Waste Water Plant: door, 1 m | Catalan Bay | 476.8 -1256.4 -3.3 | `mint_door_36a_1m_ut_l` |
| `0x23D508E7` | Waste Water Plant: door, 1 m | Catalan Bay | 477.0 -1258.4 -3.3 | `mint_door_36a_1m_ut_r` |
| `0x2473E889` | Elm Row Treatment: door, 1 m | Catalan Key | -377.5 -2643.5 2.4 | `mint_door_39a_1m_xx_b` |
| `0x3070FF9F` | Elm Row Treatment: door, 1 m | Catalan Key | -376.3 -2645.1 2.4 | `mint_door_39a_1m_xx_b` |
| `0x16CF64DB` | Elm Row Treatment: door, 1.1 m | Catalan Key | -361.1 -2637.2 6.4 | `mint_door_39a_1m1_xx_b` |
| `0x693FDCCB` | Elm Row Treatment: door, 1.1 m | Catalan Key | -358.2 -2639.1 2.4 | `mint_door_47a_1m1_xx_b` |
| `0x6E630964` | Elm Row Treatment: door, 1.1 m | Catalan Key | -363.0 -2641.7 2.4 | `mint_door_47a_1m1_xx_b` |
| `0xEFB8AEC8` | Elm Row Treatment: door, 1.1 m | Catalan Key | -369.8 -2644.0 6.4 | `mint_door_39a_1m1_xx_b` |
| `0xFA4DC3F2` | Elm Row Treatment: door, 1.1 m | Catalan Key | -367.5 -2642.2 6.4 | `mint_door_39a_1m1_xx_b` |
| `0x1A7E06B7` | Big House Storage: door, 1.1 m | Crosstown | -614.0 730.9 2.1 | `mint_door_36a_1m1_ba_r` |
| `0x8ED53686` | Big House Storage: door, 1.1 m | Crosstown | -619.5 710.8 26.1 | `mint_door_40a_1m1_st_b` |
| `0x5F69C91C` | Big House Storage: roller door, 2 × 2.7 m | Crosstown | -629.5 718.9 26.1 | `prop_am_door_roller_02b_2mx2m7xm5` |
| `0x3F55FB04` | Dutch Courage: door, 1.1 m | Crosstown | -658.5 1211.7 2.0 | `mint_door_36a_1m1_ba_l` |
| `0x4D1C1690` | Dutch Courage: door, 1.1 m | Crosstown | -660.8 1209.0 2.0 | `mint_door_36a_1m1_sr_l` |
| `0x2E23589F` | Dutch Courage: door, shop | Crosstown | -665.1 1222.6 2.0 | `prop_am_door_shop_secure_01a_l` |
| `0xDCA01C6A` | Globe Oil: door, 1.1 m | Crosstown | -763.5 653.9 2.1 | `mint_door_36a_1m1_ba_l` |
| `0xE5540FB7` | Hugo's Quick-Mart: door, 1.1 m | Crosstown | -891.3 886.8 2.5 | `mint_door_36a_1m1_ba_r` |
| `0x03D9FC24` | Jack of Hearts: door, 1.1 m | Crosstown | -681.9 1202.9 5.6 | `mint_door_40a_1m1_xx_b` |
| `0x0A2A75AA` | Jack of Hearts: door, 1.1 m | Crosstown | -679.6 1203.4 2.3 | `mint_door_40a_1m1_to_r` |
| `0x10797FAD` | Jack of Hearts: door, 1.1 m | Crosstown | -691.7 1197.7 5.6 | `mint_door_36a_1m1_xx_b` |
| `0x222C3F69` | Jack of Hearts: door, 1.1 m | Crosstown | -679.0 1197.0 2.3 | `mint_door_40a_1m1_xx_b` |
| `0x274DB4AB` | Jack of Hearts: door, 1.1 m | Crosstown | -676.6 1205.3 2.3 | `mint_door_40a_1m1_ba_l` |
| `0x36414D39` | Jack of Hearts: door, 1.1 m | Crosstown | -689.4 1229.5 2.6 | `mint_door_40a_1m1_st_b` |
| `0x38A65458` | Jack of Hearts: door, 1.1 m | Crosstown | -697.9 1200.1 2.6 | `mint_door_40a_1m1_ba_l` |
| `0x56E17317` | Jack of Hearts: door, 1.1 m | Crosstown | -679.6 1210.1 5.8 | `mint_door_40a_1m1_xx_b` |
| `0x6F62BD4A` | Jack of Hearts: door, 1.1 m | Crosstown | -689.5 1205.7 5.6 | `mint_door_36a_1m1_fo_b` |
| `0x72A58D7B` | Jack of Hearts: door, 1.1 m | Crosstown | -693.2 1230.6 5.6 | `mint_door_40a_1m1_st_b` |
| `0x809287D9` | Jack of Hearts: door, 1.1 m | Crosstown | -682.8 1208.7 5.6 | `mint_door_36a_1m1_of_r` |
| `0x85F5B2F2` | Jack of Hearts: door, 1.1 m | Crosstown | -689.4 1229.5 5.6 | `mint_door_40a_1m1_st_b` |
| `0x889B2840` | Jack of Hearts: door, 1.1 m | Crosstown | -698.1 1212.9 5.6 | `mint_door_40a_1m1_sr_r` |
| `0x91520160` | Jack of Hearts: door, 1.1 m | Crosstown | -693.9 1208.5 5.6 | `mint_door_40a_1m1_sr_l` |
| `0xA7102CDC` | Jack of Hearts: door, 1.1 m | Crosstown | -695.6 1217.5 5.6 | `mint_door_40a_1m1_xx_b` |
| `0xABB72096` | Jack of Hearts: door, 1.1 m | Crosstown | -689.4 1229.5 9.0 | `mint_door_40a_1m1_st_b` |
| `0xBF44C089` | Jack of Hearts: door, 1.1 m | Crosstown | -693.4 1217.5 5.6 | `mint_door_40a_1m1_xx_b` |
| `0xC45CA559` | Jack of Hearts: door, 1.1 m | Crosstown | -679.6 1210.1 2.6 | `mint_door_40a_1m1_xx_b` |
| `0xC6685608` | Jack of Hearts: door, 1.1 m | Crosstown | -691.3 1225.6 5.6 | `mint_door_40a_1m1_xx_b` |
| `0xC9AB284A` | Jack of Hearts: door, 1.1 m | Crosstown | -675.5 1205.0 5.6 | `mint_door_40a_1m1_xx_b` |
| `0xCBEE7698` | Jack of Hearts: door, 1.1 m | Crosstown | -689.3 1202.9 5.6 | `mint_door_36a_1m1_fo_b` |
| `0xCF4231C9` | Jack of Hearts: door, 1.1 m | Crosstown | -680.7 1213.5 2.8 | `mint_door_48a_1m1_xx_b` |
| `0xD12D892A` | Jack of Hearts: door, 1.1 m | Crosstown | -669.1 1197.2 2.3 | `mint_door_40a_1m1_st_b` |
| `0xD2EA2387` | Jack of Hearts: door, 1.1 m | Crosstown | -683.7 1228.2 2.6 | `mint_door_40a_1m1_ba_l` |
| `0xD9B1121D` | Jack of Hearts: door, 1.1 m | Crosstown | -691.1 1200.2 5.6 | `mint_door_40a_1m1_xx_b` |
| `0xDE3C3EC5` | Jack of Hearts: door, 1.1 m | Crosstown | -679.0 1200.1 2.3 | `mint_door_40a_1m1_to_l` |
| `0xE91DA14F` | Jack of Hearts: door, 1.1 m | Crosstown | -694.2 1192.1 3.0 | `mint_door_40a_1m1_st_b` |
| `0xECBDD72E` | Jack of Hearts: door, 1.1 m | Crosstown | -674.8 1227.4 1.8 | `mint_door_40a_1m1_ba_l` |
| `0xF7CC3BF5` | Jack of Hearts: door, 1.1 m | Crosstown | -681.4 1206.9 2.6 | `mint_door_40a_1m1_ba_l` |
| `0xF89F82EA` | Jack of Hearts: door, 1.1 m | Crosstown | -685.8 1235.6 1.9 | `mint_door_40a_1m1_ba_r` |
| `0x0CF51BCC` | NINE1NINE: toilet stall, door | Crosstown | -673.1 467.1 6.9 | `mint_toilet_stall_door_01a` |
| `0x7EE6FFAE` | NINE1NINE: toilet stall, door | Crosstown | -672.9 465.7 6.9 | `mint_toilet_stall_door_01a` |
| `0x09327391` | The Vault: door, 1 m | Crosstown | -760.3 483.3 3.4 | `mint_door_40a_1m_xx_b` |
| `0x1DCF9CB6` | The Vault: door, 1 m | Crosstown | -781.8 482.3 12.1 | `mint_door_31b_1m_fo_b` |
| `0x6ECD785F` | The Vault: door, 1 m | Crosstown | -780.3 468.7 3.4 | `mint_door_40a_1m_xx_b` |
| `0x861F4C9E` | The Vault: door, 1 m | Crosstown | -784.7 475.0 3.4 | `mint_door_40a_1m_xx_b` |
| `0x88A7AC1B` | The Vault: door, 1 m | Crosstown | -780.3 466.7 3.4 | `mint_door_40a_1m_xx_b` |
| `0x9E961E5A` | The Vault: door, 1 m | Crosstown | -758.3 483.3 3.4 | `mint_door_40a_1m_xx_b` |
| `0xAB98178F` | The Vault: door, 1 m | Crosstown | -784.7 473.0 3.4 | `mint_door_40a_1m_xx_b` |
| `0xC314E73E` | The Vault: door, 1 m | Crosstown | -783.8 482.3 12.1 | `mint_door_31b_1m_fo_b` |
| `0x0DC119CB` | The Vault: door, 1.1 m | Crosstown | -781.3 478.3 3.4 | `mint_door_40a_1m1_xx_b` |
| `0x399DDCFC` | The Vault: door, 1.1 m | Crosstown | -764.0 488.6 11.5 | `mint_door_36a_1m1_xx_b` |
| `0x44555CEA` | The Vault: door, 1.1 m | Crosstown | -753.7 477.9 11.5 | `mint_door_40a_1m1_to_l` |
| `0x68B5A5BA` | The Vault: door, 1.1 m | Crosstown | -753.7 460.5 11.5 | `mint_door_40a_1m1_to_r` |
| `0xC4C5A209` | The Vault: door, 1.1 m | Crosstown | -756.5 485.7 11.5 | `mint_door_36a_1m1_xx_b` |
| `0xEA4CDBC8` | The Vault: door, 1.1 m | Crosstown | -756.5 481.1 11.5 | `mint_door_40a_1m1_xx_b` |
| `0xF7C05243` | The Vault: door, 1.1 m | Crosstown | -792.1 466.3 3.4 | `mint_door_40a_1m1_xx_b` |
| `0x1B35C327` | The Vault: toilet stall, door | Crosstown | -755.7 474.1 11.9 | `mint_toilet_stall_door_dn02b_clb_1_01a` |
| `0x2B28630C` | The Vault: toilet stall, door | Crosstown | -755.7 472.7 11.9 | `mint_toilet_stall_door_dn02b_clb_1_01a` |
| `0x50F42EA3` | The Vault: toilet stall, door | Crosstown | -755.7 475.6 11.9 | `mint_toilet_stall_door_dn02b_clb_1_01a` |
| `0xFD7E87B9` | The Vault: toilet stall, door | Crosstown | -755.7 471.3 11.9 | `mint_toilet_stall_door_dn02b_clb_1_01a` |
| `0x465A0A7D` | Vice City Pawn: door, 1.1 m | Crosstown | -672.0 1181.5 2.3 | `mint_door_36a_1m1_ba_r` |
| `0x547D26C3` | Vice City Pawn: door, 1.1 m | Crosstown | -675.3 1183.3 2.3 | `mint_door_36a_1m1_to_l` |
| `0x6A97D2F8` | Vice City Pawn: door, 1.1 m | Crosstown | -679.6 1179.1 2.3 | `mint_door_36a_1m1_of_l` |
| `0x79F971BB` | Vice City Pawn: door, 1.1 m | Crosstown | -677.0 1176.5 2.3 | `mint_door_36a_1m1_sr_l` |
| `0x3DDB4898` | Vice City Pawn: door, shop | Crosstown | -667.9 1177.8 2.3 | `prop_am_door_shop_secure_01a_l` |
| `0x57782C2C` | XYZ Market: door, 1.1 m | Crosstown | -786.0 983.9 2.1 | `mint_door_36a_1m1_ba_l` |
| `0xC25E81FB` | XYZ Market: door, 1.1 m | Crosstown | -786.7 982.7 2.1 | `mint_door_36a_1m1_of_l` |
| `0x47028B41` | XYZ Market: door, shop | Crosstown | -785.0 988.6 2.1 | `prop_am_door_shop_secure_01a_l` |
| `0x51585B25` | Xero Gas Station: door, 1.1 m | Crosstown | -705.2 1161.5 2.2 | `mint_door_36a_1m1_ba_l` |
| `0x07A97975` | Ship: door, ship | Dalton Island | 4585.0 -3661.7 13.9 | `mint_door_ship_01a` |
| `0xD5E215E7` | Ship: door, ship | Dalton Island | 4579.6 -3668.2 13.9 | `mint_door_ship_01a` |
| `0xCEEA6B9E` | Redshaw's Store: door, 1.1 m | Dawson Dam | -3163.4 6966.1 138.8 | `mint_door_36a_1m1_ba_l` |
| `0x1D7C4ED5` | Sipster: door, 1.1 m | Decor District | -334.0 2302.1 2.1 | `mint_door_28a_1m1_ut_b` |
| `0xBD606DDC` | Sipster: door, 1.1 m | Decor District | -332.1 2298.0 2.1 | `mint_door_36a_1m1_of_l` |
| `0x39A39B99` | Fleeca Bank: door, 1.1 m | Downtown | -727.6 -142.3 2.0 | `mint_door_36a_1m1_fo_b` |
| `0x6198FA36` | Fleeca Bank: door, 1.1 m | Downtown | -721.1 -159.1 2.0 | `mint_door_36a_1m1_of_r` |
| `0xA0548FEA` | Fleeca Bank: door, 1.1 m | Downtown | -726.5 -154.0 2.0 | `mint_door_36a_1m1_of_r` |
| `0xABD923F1` | Fleeca Bank: door, 1.1 m | Downtown | -722.8 -142.3 2.0 | `mint_door_36a_1m1_of_l` |
| `0xB7D84C1B` | Fleeca Bank: door, 1.1 m | Downtown | -722.0 -147.1 2.0 | `mint_door_36a_1m1_to_r` |
| `0xBEAD9A30` | Fleeca Bank: door, reinforced | Downtown | -724.1 -154.9 2.0 | `prop_am_ld_door_reinforced_01a_l` |
| `0x5262E8A6` | Fleeca Bank: vault door, 1.1 m | Downtown | -725.7 -157.6 2.0 | `mint_door_vault_01b_1m1_l` |
| `0xD040B242` | House: door, 1.1 m | Downtown | -694.8 -122.6 98.7 | `mint_door_26a_1m1_fr_b` |
| `mint_door_36a_1m1_of_l` | ICEGEM: door, 1.1 m | Downtown | -617.1 -154.7 2.5 | `mint_door_36a_1m1_of_l` |
| `0x111602BD` | Lombank: door, 1.1 m | Downtown | -607.4 -301.6 2.4 | `mint_door_36a_1m1_fo_b` |
| `0x170CD511` | Lombank: door, 1.1 m | Downtown | -604.7 -287.9 2.4 | `mint_door_36a_1m1_of_r` |
| `0x1CC884EC` | Lombank: door, 1.1 m | Downtown | -595.4 -290.3 2.4 | `mint_door_18a_1m1_xx_b` |
| `0x37FABB50` | Lombank: door, 1.1 m | Downtown | -601.4 -290.2 2.4 | `mint_door_18a_1m1_xx_b` |
| `0x45D5C7F1` | Lombank: door, 1.1 m | Downtown | -608.9 -292.0 2.4 | `mint_door_40c_1m1_st_b` |
| `0x4E07F6A5` | Lombank: door, 1.1 m | Downtown | -615.8 -298.9 2.4 | `mint_door_36a_1m1_to_r` |
| `0x5BAC1545` | Lombank: door, 1.1 m | Downtown | -602.0 -302.2 2.4 | `mint_door_36a_1m1_of_l` |
| `0x65247997` | Lombank: door, 1.1 m | Downtown | -609.8 -294.4 2.4 | `mint_door_36a_1m1_of_l` |
| `0x653FD733` | Lombank: door, 1.1 m | Downtown | -593.3 -294.1 2.4 | `mint_door_36a_1m1_of_r` |
| `0xCFAA799C` | Lombank: door, 1.1 m | Downtown | -613.9 -298.9 2.4 | `mint_door_36a_1m1_of_l` |
| `0xF7000C4A` | Lombank: door, reinforced | Downtown | -592.1 -287.9 2.4 | `prop_am_ld_door_reinforced_01a_r` |
| `0xE564DAB9` | Lombank: vault door, 1.1 m | Downtown | -606.1 -292.4 2.4 | `mint_door_vault_01b_1m1_l` |
| `0x0B8D95AE` | Lucretia Law Group: door, 1 × 2.8 m | Downtown | -546.6 197.8 1.6 | `mint_door_49a_1mx2m8_b` |
| `0x6846CF1F` | Lucretia Law Group: door, 1 × 2.8 m | Downtown | -548.5 198.3 1.6 | `mint_door_49a_1mx2m8_b` |
| `0xAA7EB0BF` | Lucretia Law Group: door, 1 × 2.8 m | Downtown | -544.3 202.4 1.6 | `mint_door_49a_1mx2m8_b` |
| `0xE75188CC` | Lucretia Law Group: door, 1 × 2.8 m | Downtown | -543.8 204.3 1.6 | `mint_door_49a_1mx2m8_b` |
| `0xCFC556E6` | Lucretia Law Group: door, 1.1 m | Downtown | -543.5 194.4 6.2 | `mint_door_37a_1m1_fo_b` |
| `0xF71EBC34` | Lucretia Law Group: door, 1.1 m | Downtown | -534.2 199.8 6.2 | `mint_door_37a_1m1_fo_b` |
| `0xFE7C6411` | Lucretia Law Group: door, 1.1 m | Downtown | -537.7 197.4 10.4 | `mint_door_37a_1m1_fo_b` |
| `0x736FD5B9` | Megamundo: door, 1.1 m | Downtown | -470.3 -295.5 3.0 | `mint_door_41a_1m1_ba_l` |
| `0x1751D56E` | Megamundo: gate | Downtown | -463.0 -292.1 3.1 | `prop_am_gate_dn28_off_1_01a` |
| `0x470C7946` | Megamundo: gate | Downtown | -473.4 -294.1 3.1 | `prop_am_gate_dn28_off_1_01a` |
| `0x65877200` | Megamundo: gate | Downtown | -463.2 -291.2 3.1 | `prop_am_gate_dn28_off_1_01a` |
| `0x91997A3D` | Megamundo: gate | Downtown | -462.8 -293.2 3.1 | `prop_am_gate_dn28_off_1_01a` |
| `0xAABBAC8D` | Megamundo: gate | Downtown | -463.0 -292.2 3.1 | `prop_am_gate_dn28_off_1_01a` |
| `0xDC3C23AB` | Megamundo: gate | Downtown | -473.2 -295.0 3.1 | `prop_am_gate_dn28_off_1_01a` |
| `0x06B30C1B` | Offices: door, 0.825 m | Downtown | -478.1 -302.7 84.5 | `mint_door_15a_m825_xx_r` |
| `0x73ADD450` | Offices: door, 0.825 m | Downtown | -480.8 -287.4 84.5 | `mint_door_15a_m825_xx_l` |
| `0x968399FF` | Offices: door, 0.825 m | Downtown | -479.9 -286.1 84.5 | `mint_door_15a_m825_xx_r` |
| `0x06FBEA45` | Offices: door, 1.1 m | Downtown | -470.6 -281.9 84.5 | `mint_door_50a_1m1` |
| `0x07BF8BA0` | Offices: door, 1.1 m | Downtown | -472.5 -310.8 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x0D962F1B` | Offices: door, 1.1 m | Downtown | -477.1 -297.4 88.4 | `mint_door_15a_1m1_xx_b` |
| `0x197E2F1D` | Offices: door, 1.1 m | Downtown | -473.7 -304.3 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x1A1A4194` | Offices: door, 1.1 m | Downtown | -479.3 -299.4 80.5 | `mint_door_15a_1m1_xx_b` |
| `0x1E7D6462` | Offices: door, 1.1 m | Downtown | -486.0 -290.6 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x2160ADA1` | Offices: door, 1.1 m | Downtown | -484.4 -289.9 80.5 | `mint_door_15a_1m1_xx_b` |
| `0x286B3FE5` | Offices: door, 1.1 m | Downtown | -477.1 -297.4 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x35F8DB00` | Offices: door, 1.1 m | Downtown | -477.1 -297.4 80.5 | `mint_door_15a_1m1_xx_b` |
| `0x4520065B` | Offices: door, 1.1 m | Downtown | -475.1 -298.9 88.4 | `mint_door_36a_1m1_ut_b` |
| `0x55DFB8FD` | Offices: door, 1.1 m | Downtown | -466.7 -303.1 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x5C36914B` | Offices: door, 1.1 m | Downtown | -486.5 -287.5 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x67F955C7` | Offices: door, 1.1 m | Downtown | -478.3 -277.9 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x68D1AAA9` | Offices: door, 1.1 m | Downtown | -477.2 -284.4 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x813BAC45` | Offices: door, 1.1 m | Downtown | -467.9 -283.7 96.3 | `mint_door_15a_1m1_xx_b` |
| `0x89606460` | Offices: door, 1.1 m | Downtown | -463.7 -309.2 88.4 | `mint_door_15a_1m1_xx_b` |
| `0x8BC63B62` | Offices: door, 1.1 m | Downtown | -477.1 -297.4 96.3 | `mint_door_15a_1m1_xx_b` |
| `0x93A58838` | Offices: door, 1.1 m | Downtown | -471.4 -276.7 84.5 | `mint_door_15a_1m1_xx_b` |
| `0x9766ACCC` | Offices: door, 1.1 m | Downtown | -481.3 -301.4 80.5 | `mint_door_15a_1m1_xx_b` |
| `0xA270BA75` | Offices: door, 1.1 m | Downtown | -484.0 -301.5 84.5 | `mint_door_15a_1m1_xx_b` |
| `0xA862DBD6` | Offices: door, 1.1 m | Downtown | -486.0 -290.2 80.5 | `mint_door_15a_1m1_xx_b` |
| `0xB3FAB994` | Offices: door, 1.1 m | Downtown | -474.4 -311.1 88.4 | `mint_door_15a_1m1_xx_b` |
| `0xB80604C7` | Offices: door, 1.1 m | Downtown | -466.1 -302.8 80.5 | `mint_door_15a_1m1_xx_b` |
| `0xC4C35B25` | Offices: door, 1.1 m | Downtown | -474.7 -304.6 88.4 | `mint_door_15a_1m1_xx_b` |
| `0xCF76708B` | Offices: door, 1.1 m | Downtown | -465.6 -303.0 88.4 | `mint_door_15a_1m1_xx_b` |
| `0xD64D680A` | Offices: door, 1.1 m | Downtown | -470.2 -283.2 84.5 | `mint_door_15a_1m1_xx_b` |
| `0xE8A3E602` | Offices: door, 1.1 m | Downtown | -469.5 -283.3 80.5 | `mint_door_15a_1m1_xx_b` |
| `0xEA39E607` | Offices: door, 1.1 m | Downtown | -480.8 -291.0 80.5 | `mint_door_15a_1m1_xx_b` |
| `0xFB052C25` | Offices: door, 1.1 m | Downtown | -482.9 -301.7 80.5 | `mint_door_15a_1m1_xx_b` |
| `0xA5709442` | Quick Picks Mini Mart: door, 1.1 m | Downtown | -790.5 -280.1 2.1 | `mint_door_36a_1m1_ba_r` |
| `0xCC8AA67B` | Shady Grove Mall: door, 1.1 m | Downtown | -783.3 -275.6 2.1 | `mint_door_36a_1m1_st_b` |
| `0xE91B2AFA` | Shady Grove Mall: door, 1.1 m | Downtown | -786.5 -278.3 2.1 | `mint_door_36a_1m1_ba_l` |
| `0x01B39E16` | Vice Civic Center: door | Downtown | -850.2 77.6 11.0 | `prop_am_door_comind_01a_r` |
| `0x1766FE69` | Vice Civic Center: door | Downtown | -856.6 91.0 2.0 | `prop_am_door_comind_01a_r` |
| `0x3CBDAC5C` | Vice Civic Center: door | Downtown | -858.1 85.2 2.0 | `prop_am_door_comind_01a_r` |
| `0xABF27291` | Vice Civic Center: door | Downtown | -858.0 77.6 11.0 | `prop_am_door_comind_01a_r` |
| `0xC54B5A33` | Vice Civic Center: door | Downtown | -856.6 85.2 2.0 | `prop_am_door_comind_01a_r` |
| `0xE78D0234` | Vice Civic Center: door | Downtown | -858.1 91.0 2.0 | `prop_am_door_comind_01a_r` |
| `0x5ECE265F` | Vice Civic Center: door, 1.1 m | Downtown | -853.7 101.4 11.0 | `mint_door_36a_1m1_of_l` |
| `0x1A3DA0F1` | Vice Civic Center: door, commercial | Downtown | -856.4 99.4 2.0 | `prop_am_door_com_01a_r` |
| `0x95AA97C9` | Vice Civic Center: door, commercial | Downtown | -858.4 99.4 2.0 | `prop_am_door_com_01a_l` |
| `0x083D1EC6` | Gray Storage: door, 1 m | Emerald River | -4700.5 1840.9 10.6 | `mint_door_36a_1m_ut_l` |
| `0x1197317A` | Gray Storage: door, 1 m | Emerald River | -4700.5 1838.9 10.6 | `mint_door_36a_1m_ut_r` |
| `0x23A8D59D` | Gray Storage: door, 1 m | Emerald River | -4704.9 1842.6 10.6 | `mint_door_36a_1m_xx_b` |
| `0x2CDBE803` | Gray Storage: door, 1 m | Emerald River | -4706.9 1842.6 10.6 | `mint_door_36a_1m_xx_b` |
| `0x519A826E` | Gray Storage: door, 1.1 m | Emerald River | -4720.5 1846.6 10.6 | `mint_door_36a_1m1_st_b` |
| `0x3A213FE4` | 247 Gas Station: door, 1.1 m | Emerald Springs | -3379.5 2817.5 11.7 | `mint_door_36a_1m1_sr_l` |
| `0x794B1F7E` | 247 Gas Station: door, 1.1 m | Emerald Springs | -3376.2 2822.6 11.7 | `mint_door_36a_1m1_xx_b` |
| `0x8DAF4846` | 247 Gas Station: door, 1.1 m | Emerald Springs | -3380.1 2813.7 11.7 | `mint_door_36a_1m1_ba_l` |
| `0x9C206528` | 247 Gas Station: door, 1.1 m | Emerald Springs | -3373.0 2824.7 11.7 | `mint_door_36a_1m1_ba_r` |
| `0xCD7EA4D2` | House: door, 1.1 m | Frogswater | -5119.7 4261.9 15.2 | `mint_door_26a_1m1_xx_b` |
| `0x7BE66E53` | McKittrick Farm: door | Frogswater | -3965.5 4024.6 45.1 | `prop_am_door_comind_01a_r` |
| `0xA97CFCF0` | McKittrick Farm: door | Frogswater | -3943.4 4024.3 45.1 | `prop_am_door_comind_01a_l` |
| `0xABA8F51C` | Starlet Motel: door, 1.1 m | Frogswater | -5349.7 3510.6 65.8 | `mint_door_36a_1m1_ut_b` |
| `0xE8810083` | Starlet Motel: door, 1.1 m | Frogswater | -5369.0 3480.8 65.8 | `mint_door_44a_1m1_xx_b` |
| `0x2A906749` | Chuck's Tackle & Shot: shop counter, door | Gambit Bay | -2147.9 -5536.3 4.6 | `mint_counter_retail_door_01b` |
| `0xFF55729F` | Chuck's Tackle & Shot: shop counter, door | Gambit Bay | -2146.3 -5529.3 4.6 | `mint_counter_retail_door_01b` |
| `0x425BF3CD` | House: door, 1.1 m | Gambit Bay | -1940.5 -5446.9 2.3 | `mint_door_26a_1m1_xx_b` |
| `0xE238D68C` | House: door, 1.1 m | Gambit Bay | -1937.6 -5436.4 2.3 | `mint_door_26a_1m1_xx_b` |
| `0xB8A3ED46` | Jason's House: door, 1.1 m | Gambit Bay | -2349.2 -5533.9 6.0 | `mint_door_26a_1m1_xx_b` |
| `0xA23EBE70` | Keyline Painters: door, 1 m | Gambit Bay | -2243.4 -5648.2 3.5 | `mint_door_40a_1m_xx_b` |
| `0xB0725AD7` | Keyline Painters: door, 1 m | Gambit Bay | -2242.6 -5650.0 3.5 | `mint_door_40a_1m_xx_b` |
| `0xE563C5B0` | Keyline Painters: door, 1.1 m | Gambit Bay | -2242.9 -5640.6 3.5 | `mint_door_36a_1m1_of_l` |
| `0x23E48559` | Residential House: door, 1.1 m | Gambit Bay | -2203.4 -5455.4 2.6 | `mint_door_26a_1m1_xx_b` |
| `0x4080F4AB` | Residential House: door, 1.1 m | Gambit Bay | -2204.4 -5456.5 2.6 | `mint_door_26a_1m1_xx_b` |
| `0x684E5E97` | Residential House: door, 1.1 m | Gambit Bay | -2204.5 -5454.4 2.6 | `mint_door_26a_1m1_xx_b` |
| `0xAE18661F` | Residential House: door, 1.1 m | Gambit Bay | -2203.7 -5452.4 2.6 | `mint_door_26a_1m1_xx_b` |
| `0xB44872AA` | Residential House: door, 1.1 m | Gambit Bay | -2206.6 -5453.2 2.6 | `mint_door_26a_1m1_xx_b` |
| `0x3321AF85` | The Rusty Anchor: door, 1.1 m | Gambit Bay | -2250.4 -5270.3 3.0 | `mint_door_26b_1m1_xx_b` |
| `0x3B000B53` | The Rusty Anchor: door, 1.1 m | Gambit Bay | -2256.0 -5256.9 3.0 | `mint_door_26a_1m1_xx_b` |
| `0x5EFF686A` | The Rusty Anchor: door, 1.1 m | Gambit Bay | -2248.6 -5264.0 3.0 | `mint_door_26b_1m1_xx_b` |
| `0xA1B15FAC` | The Rusty Anchor: toilet stall, door | Gambit Bay | -2245.6 -5265.0 3.3 | `mint_toilet_stall_door_01a` |
| `0xD7D33D59` | The Rusty Anchor: toilet stall, door | Gambit Bay | -2247.3 -5269.9 3.3 | `mint_toilet_stall_door_01a` |
| `0xFE3D72F0` | The Rusty Anchor: toilet stall, door | Gambit Bay | -2246.9 -5268.5 3.3 | `mint_toilet_stall_door_01a` |
| `0x5AFE448A` | Eager Beaver: door, shop | Gellhorn | -6341.2 2738.0 11.6 | `prop_am_door_shop_secure_01a_l` |
| `0x1DDDC843` | Whisler Motorsport: door, 1.1 m | Gellhorn | -6433.8 2593.3 16.7 | `mint_door_36a_1m1_of_r` |
| `0x2EF45928` | Whisler Motorsport: door, 1.1 m | Gellhorn | -6438.9 2593.8 16.7 | `mint_door_36a_1m1_of_r` |
| `0x71215DBF` | National Coast Guard: door, 1.1 m | Gellhorn Raceway | -7567.9 1963.4 5.8 | `mint_door_30a_1m1_of_r` |
| `0xDC100DEE` | Recovery Center: door, 1.1 m | Gellhorn Raceway | -7539.9 2013.2 1.8 | `mint_door_36a_1m1_ba_r` |
| `0x0A187EFC` | Aqua Stadium: door, 1.1 m | Gloriana Key | 589.8 -1828.8 2.0 | `mint_door_40a_1m1_xx_b` |
| `0x50C1698B` | UFO: bunker, door | Grassrivers | -4943.4 -2427.9 150.0 | `mint_bunker_door_01` |
| `0xC02D0942` | UFO: bunker, door | Grassrivers | -4945.4 -2435.2 150.0 | `mint_bunker_door_01` |
| `0xF7930CE1` | UFO: bunker, door | Grassrivers | -4945.9 -2420.7 150.0 | `mint_bunker_door_01` |
| `0xAA4EA41F` | UFO: door, UFO, black | Grassrivers | -5124.8 -2430.4 150.0 | `prop_am_door_ufo_black_to_black_01a` |
| `0xD93E2949` | UFO: door, UFO, black | Grassrivers | -5010.9 -2426.4 150.0 | `prop_am_door_ufo_black_to_black_01a` |
| `0xDECCBE80` | UFO: door, UFO, black | Grassrivers | -4980.8 -2430.4 150.0 | `prop_am_door_ufo_black_to_black_01a` |
| `0x5C368176` | UFO: door, UFO, black, white | Grassrivers | -5082.9 -2426.4 150.0 | `prop_am_door_ufo_black_to_white_01a` |
| `0x845B9885` | UFO: door, UFO, black, white | Grassrivers | -5052.7 -2430.4 150.0 | `prop_am_door_ufo_black_to_white_01a` |
| `0xBC1F564F` | UFO: door, UFO, white, black | Grassrivers | -5154.9 -2426.4 150.0 | `prop_am_door_ufo_white_to_black_01a` |
| `0x005FAA34` | Globe Oil + Hucks: door, 1.1 m | Grayson | -5755.6 6622.5 13.8 | `mint_door_36a_1m1_ba_l` |
| `0xF2850C02` | Globe Oil + Hucks: door, 1.1 m | Grayson | -5756.5 6623.2 13.8 | `mint_door_37a_1m1_of_l` |
| `0x44087D77` | Caminos Associates: door, 1.1 m | Hamlet | -2597.1 -3177.2 8.2 | `mint_door_30a_1m1_xx_b` |
| `0x1A747807` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2780.4 -2911.4 11.4 | `mint_door_07a_1m1_xx_b` |
| `0x667E0D03` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2785.4 -2910.3 11.4 | `mint_door_40a_1m1_xx_b` |
| `0x8A8B550D` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2777.3 -2916.4 11.4 | `mint_door_07a_1m1_xx_b` |
| `0x9BAE7763` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2777.3 -2913.6 11.4 | `mint_door_07a_1m1_xx_b` |
| `0xBC86BC2D` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2788.9 -2918.2 11.4 | `mint_door_36x_1m1_xx_b` |
| `0xE8F7150D` | Dept. Of Corrections: door, 1.1 m | Hamlet | -2784.4 -2913.3 11.4 | `mint_door_40a_1m1_xx_b` |
| `0x9EEE1F01` | Hamlet Police Dept.: door, 1 m | Hamlet | -2640.5 -3526.1 13.7 | `mint_door_30b_1m_fo_b` |
| `0xF7142FA3` | Hamlet Police Dept.: door, 1 m | Hamlet | -2640.7 -3528.1 13.7 | `mint_door_30b_1m_fo_b` |
| `0x14D1A7C8` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2674.2 -3521.1 9.4 | `mint_door_30a_1m1_of_l` |
| `0x16346F7F` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2651.5 -3525.6 9.4 | `mint_door_30b_1m1_fo_b` |
| `0x20D04F6F` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2670.1 -3531.1 9.4 | `mint_door_30a_1m1_ba_r` |
| `0x35D5C7C6` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2629.9 -3533.7 9.4 | `mint_door_30a_1m1_ba_l` |
| `0x4E5CAAE3` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2677.0 -3529.8 9.4 | `mint_door_30a_1m1_ba_r` |
| `0x53D0D9EC` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2681.1 -3517.9 9.4 | `mint_door_36a_1m1_st_b` |
| `0x7622AED7` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2677.3 -3526.4 9.4 | `mint_door_36a_1m1_st_b` |
| `0x7F585834` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2644.4 -3522.8 9.4 | `mint_door_30a_1m1_of_l` |
| `0x9D379373` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2641.2 -3532.6 13.7 | `mint_door_30b_1m1_fo_b` |
| `0xA8A05719` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2658.2 -3523.5 13.7 | `mint_door_30b_1m1_fo_b` |
| `0xAF1F908C` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2677.0 -3523.0 9.4 | `mint_door_36a_1m1_of_l` |
| `0xB4E41C5E` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2673.8 -3524.4 9.4 | `mint_door_30a_1m1_st_b` |
| `0xC325B8E1` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2668.6 -3525.0 9.4 | `mint_door_30a_1m1_st_b` |
| `0xC5BFE91B` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2666.7 -3522.3 9.4 | `mint_door_30a_1m1_xx_b` |
| `0xDB9E90D7` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2643.2 -3525.6 9.4 | `mint_door_30a_1m1_ba_r` |
| `0xF84C4A32` | Hamlet Police Dept.: door, 1.1 m | Hamlet | -2634.0 -3531.5 9.4 | `mint_door_30b_1m1_fo_b` |
| `0x0AC3EF21` | Hamlet Police Dept.: door, reinforced | Hamlet | -2648.1 -3524.5 13.7 | `prop_am_ld_door_reinforced_01a_r` |
| `0x42E2BD0B` | Hamlet Storage: door, 1.1 m | Hamlet | -2509.3 -3614.6 6.8 | `mint_door_40a_1m1_sr_l` |
| `0x0D40140D` | House: door, 1.1 m | Hamlet | -2867.5 -3344.0 6.6 | `mint_door_26a_1m1_xx_b` |
| `0x872936BA` | House: door, 1.1 m | Hamlet | -2866.6 -3349.0 6.6 | `mint_door_26a_1m1_xx_b` |
| `0x5D093DEB` | LTD Gas Station: door, 1.1 m | Hamlet | -2577.9 -3053.8 10.2 | `mint_door_36a_1m1_ba_l` |
| `0x257838ED` | Lisandra's Clothing: door | Hamlet | -2619.5 -3356.6 8.2 | `prop_am_door_comind_02a_l` |
| `0x03844D44` | McClane Ventilation: door, 1 m | Hamlet | -2338.0 -3428.3 8.1 | `mint_door_40a_1m_st_b` |
| `0x54C8811F` | McClane Ventilation: door, 1 m | Hamlet | -2338.0 -3426.3 8.1 | `mint_door_40a_1m_st_b` |
| `0x917AA684` | Righto Cash & Carry: door, 1 m | Hamlet | -2759.1 -3364.6 3.5 | `mint_door_36a_1m_ba_r` |
| `0xAAC35915` | Righto Cash & Carry: door, 1 m | Hamlet | -2757.1 -3364.8 3.5 | `mint_door_36a_1m_ba_l` |
| `0x5AF54AD0` | Righto Cash & Carry: door, shop | Hamlet | -2747.5 -3356.7 3.5 | `prop_am_door_shop_secure_01a_l` |
| `0x6E8603B6` | Brian's Marina: door | Key Lento | -2544.2 -5862.0 2.3 | `prop_am_door_comind_06a_r` |
| `0x08F49F67` | Brian's Marina: door, 1.1 m | Key Lento | -2546.7 -5859.4 5.7 | `mint_door_30a_1m1_ba_r` |
| `0x51A0667A` | Brian's Marina: door, 1.1 m | Key Lento | -2550.1 -5856.5 5.7 | `mint_door_30a_1m1_ba_r` |
| `0x66D17610` | Brian's Marina: door, 1.1 m | Key Lento | -2546.4 -5865.3 5.7 | `mint_door_30a_1m1_ba_r` |
| `0x3B268686` | Fleeca Bank: door, 1.1 m | Key Lento | -2695.9 -6140.5 3.9 | `mint_door_18a_1m1_xx_b` |
| `0x9812A722` | Fleeca Bank: door, 1.1 m | Key Lento | -2700.8 -6143.6 3.9 | `mint_door_36a_1m1_of_l` |
| `0xA420DCFE` | Fleeca Bank: door, 1.1 m | Key Lento | -2695.7 -6141.9 3.9 | `mint_door_36a_1m1_ba_r` |
| `0xD0727968` | Fleeca Bank: door, reinforced | Key Lento | -2699.6 -6146.7 3.9 | `prop_am_ld_door_reinforced_01a_l` |
| `0xB3EB1045` | Island Dreams: door, 1.1 m | Key Lento | -2005.9 -5708.0 1.2 | `mint_door_26a_1m1_of_l` |
| `0x81C3AECE` | Mobile home: cupboard door | Key Lento | -2680.1 -6053.1 4.4 | `prop_am_ld_ky44_trl_cupboarddoor_01a` |
| `0xE7506C09` | Moonstone Boutique: door, metal bars | Key Lento | -2953.0 -6365.3 2.1 | `prop_am_door_metalbars_01a_l` |
| `0x0F980A6E` | The Siren's Chest: gate, jewellery | Key Lento | -3175.6 -6669.6 2.3 | `prop_am_gate_jewel_02a` |
| `0x45DA2ABA` | The Siren's Chest: gate, jewellery | Key Lento | -3174.5 -6668.8 2.3 | `prop_am_gate_jewel_02a` |
| `0x3562AF54` | Three Sheets Liquor: door, 1.1 m | Key Lento | -2474.1 -5977.0 3.4 | `mint_door_36a_1m1_ba_r` |
| `0x9DF98376` | Three Sheets Liquor: door, 1.1 m | Key Lento | -2478.6 -5975.9 3.4 | `mint_door_36a_1m1_ba_r` |
| `0xC2679F0E` | Three Sheets Liquor: door, 1.1 m | Key Lento | -2472.4 -5981.4 3.4 | `mint_door_36a_1m1_sr_r` |
| `0xD427C28E` | Three Sheets Liquor: door, 1.1 m | Key Lento | -2467.8 -5973.1 3.4 | `mint_door_36a_1m1_sr_l` |
| `0xC8D6F415` | Drip Drops: door, 1.1 m | La Perle | -1004.4 1490.4 3.5 | `mint_door_36a_1m1_ba_l` |
| `0x1359ED19` | Kirkwood Distribution: door, 1.1 m | La Perle | -673.9 1347.8 1.6 | `mint_door_40a_1m1_xx_b` |
| `0x28173F04` | Kirkwood Distribution: door, 1.1 m | La Perle | -660.1 1350.2 1.6 | `mint_door_40a_1m1_sr_l` |
| `0x7A4880EE` | Lockup: door, 1.1 m | La Perle | -987.8 1346.6 3.6 | `mint_door_36a_1m1_ut_b` |
| `0x37B5C7D1` | Palmis Liquor: door, 1.1 m | La Perle | -1071.7 1260.4 4.2 | `mint_door_36a_1m1_ba_r` |
| `0x18603302` | Quick Buck: door, 1.1 m | La Perle | -625.3 1638.5 2.2 | `mint_door_40a_1m1_ba_r` |
| `0x94740803` | Vetiver Minimarket: door, 1 m | La Perle | -1002.5 1540.7 3.6 | `mint_door_36a_1m_ba_r` |
| `0xE8DCCCBA` | Vetiver Minimarket: door, refrigeration, 1.1 m | La Perle | -994.5 1538.0 3.6 | `mint_door_refrigeration_02b_1m1_xx` |
| `0xB4C1C86C` | Bunker: door | Lake Leonida | -2543.1 5450.8 33.7 | `prop_am_door_metalbunker_01a_r` |
| `0x1FFCDF8D` | Bunker: door, 1.1 m | Lake Leonida | -2534.7 5448.2 33.5 | `mint_door_40a_1m1_xx_b` |
| `0x9110B375` | Bunker: door, 1.1 m | Lake Leonida | -2563.2 5446.4 33.7 | `mint_door_43a_1m1_ba_b` |
| `0x8E5D97C4` | Bunker: door, 1.3 m | Lake Leonida | -2546.6 5450.0 33.7 | `mint_door_36a_1m3_xx_b` |
| `0x07591219` | Food Court: door, commercial | Leith River | -205.6 3998.0 5.6 | `prop_am_door_com_01a_l` |
| `0x1F7E106D` | Food Court: door, commercial | Leith River | -205.6 4016.2 5.6 | `prop_am_door_com_18a_r` |
| `0x314098E9` | Food Court: door, commercial | Leith River | -205.6 3976.6 5.6 | `prop_am_door_com_01a_r` |
| `0x3C827358` | Food Court: door, commercial | Leith River | -180.3 4008.2 5.6 | `prop_am_door_com_01a_l` |
| `0x3FEBFA2F` | Food Court: door, commercial | Leith River | -180.3 4006.2 5.6 | `prop_am_door_com_01a_r` |
| `0x7C8C4A8C` | Food Court: door, commercial | Leith River | -205.6 4014.2 5.6 | `prop_am_door_com_18a_l` |
| `0xA935556F` | Food Court: door, commercial | Leith River | -205.6 4000.0 5.6 | `prop_am_door_com_01a_r` |
| `0xDE2272AA` | Food Court: door, commercial | Leith River | -205.6 3974.6 5.6 | `prop_am_door_com_01a_l` |
| `0x3E428EA1` | House: door, 1.1 m | Leith River | -1.6 3512.5 2.7 | `mint_door_26a_1m1_xx_b` |
| `0x5388FB9C` | House: door, 1.1 m | Leith River | -2.9 3512.7 2.7 | `mint_door_26a_1m1_xx_b` |
| `0x36A56B7A` | Kowalski: door, 1.1 m | Leith River | -199.0 4074.8 5.6 | `mint_door_36a_1m1_ba_r` |
| `0x9ECEF889` | Kowalski: door, 1.1 m | Leith River | -200.1 4077.2 5.6 | `mint_door_41a_1m1_of_l` |
| `0x95F8E248` | Skala: door, 1.1 m | Leith River | -126.2 3976.7 5.6 | `mint_door_36a_1m1_ba_r` |
| `0x595A3AD8` | Xero Gas Station: door, 1.1 m | Leith River | 162.6 4045.1 3.6 | `mint_door_36a_1m1_of_l` |
| `0xF210995C` | Xero Gas Station: door, 1.1 m | Leith River | 152.3 4039.2 3.6 | `mint_door_36a_1m1_ba_l` |
| `0xFE365ED7` | House: door, 1.1 m | Leonida State Prison | -5614.2 1085.3 53.5 | `mint_door_26a_1m1_xx_b` |
| `0x1F68ADCD` | 247: door, 1.1 m | Little Cuba | -897.9 111.0 11.0 | `mint_door_36a_1m1_of_l` |
| `0x473C58D2` | 247: door, 1.1 m | Little Cuba | -894.9 109.8 11.0 | `mint_door_36a_1m1_ba_l` |
| `0x808E3F89` | Fast Cash: door, 1.1 m | Little Cuba | -1177.9 229.8 0.6 | `mint_door_36a_1m1_ba_l` |
| `0x86617B93` | Liquor Store: door, 1.1 m | Little Cuba | -1299.3 -405.3 2.3 | `mint_door_36a_1m1_ba_l` |
| `0x01024D42` | Payday Loans Store: door, 1.1 m | Little Cuba | -1290.7 446.6 5.4 | `mint_door_40a_1m1_ba_r` |
| `0x331423F7` | Payday Loans Store: door, 1.1 m | Little Cuba | -1294.9 450.7 1.4 | `mint_door_36a_1m1_of_l` |
| `0xA5829640` | Payday Loans Store: door, 1.1 m | Little Cuba | -1298.3 453.2 5.4 | `mint_door_40a_1m1_ba_l` |
| `0xD96CFB6A` | Payday Loans Store: door, 1.1 m | Little Cuba | -1288.0 452.0 5.4 | `mint_door_36a_1m1_st_b` |
| `0xEE344089` | Payday Loans Store: door, 1.1 m | Little Cuba | -1292.9 451.9 5.4 | `mint_door_36a_1m1_ba_r` |
| `0x6CAAF4DA` | RON Gas Station: door, 1.1 m | Little Cuba | -1045.7 216.9 2.2 | `mint_door_36a_1m1_sr_r` |
| `0x947CA9A0` | RON Gas Station: door, 1.1 m | Little Cuba | -1047.9 222.3 2.2 | `mint_door_36a_1m1_of_l` |
| `0xB49AA5D0` | RON Gas Station: door, 1.1 m | Little Cuba | -1059.5 219.9 2.2 | `mint_door_36a_1m1_ba_l` |
| `0x04F5657B` | Roof access: door, 1 m | Little Cuba | -880.0 72.6 149.0 | `mint_door_36a_1m_st_b` |
| `0xE66BA868` | Roof access: door, 1 m | Little Cuba | -880.0 70.6 149.0 | `mint_door_36a_1m_st_b` |
| `0x4C447CF0` | Tropik Haze: door, 1.1 m | Little Cuba | -1229.4 83.9 0.2 | `mint_door_48a_1m1_xx_b` |
| `0x50192214` | Tropik Haze: door, 1.1 m | Little Cuba | -1221.2 89.2 0.1 | `mint_door_36a_1m1_to_l` |
| `0xC26899A5` | Tropik Haze: door, 1.1 m | Little Cuba | -1218.8 86.3 0.1 | `mint_door_36a_1m1_ba_r` |
| `0xC5A37C88` | Tropik Haze: door, 1.1 m | Little Cuba | -1222.0 85.4 0.1 | `mint_door_36a_1m1_sr_l` |
| `0x1DC6ECF8` | Vice Civic Center: door | Little Cuba | -901.3 93.3 11.0 | `prop_am_door_comind_01a_r` |
| `0xCBD14912` | Vice Civic Center: door | Little Cuba | -895.5 93.3 11.0 | `prop_am_door_comind_01a_r` |
| `0x371D84C8` | Vice Civic Center: door, commercial | Little Cuba | -896.0 99.4 2.0 | `prop_am_door_com_01a_r` |
| `0xE9AE69EF` | Vice Civic Center: door, commercial | Little Cuba | -898.0 99.4 2.0 | `prop_am_door_com_01a_l` |
| `0x37FFD5F7` | Vice Civic Center: door, gas station | Little Cuba | -898.0 101.7 11.0 | `prop_am_door_gasstation_02a_l` |
| `0x6B06BC04` | Vice Civic Center: door, gas station | Little Cuba | -896.0 101.7 11.0 | `prop_am_door_gasstation_02a_r` |
| `0x0DE1045B` | Vice-Dale Water Dept.: door, 1.1 m | Little Cuba | -1249.3 -414.4 3.3 | `mint_door_40a_1m1_ba_l` |
| `0x13BA1AF1` | Vice-Dale Water Dept.: door, 1.1 m | Little Cuba | -1229.1 -405.7 2.3 | `mint_door_36a_1m1_ba_l` |
| `0x302ED3D6` | Vice-Dale Water Dept.: door, 1.1 m | Little Cuba | -1232.4 -408.6 3.3 | `mint_door_36a_1m1_st_b` |
| `0x4171765B` | Vice-Dale Water Dept.: door, 1.1 m | Little Cuba | -1236.8 -410.6 3.3 | `mint_door_36a_1m1_st_b` |
| `0x42E3F944` | Vice-Dale Water Dept.: door, 1.1 m | Little Cuba | -1227.6 -408.9 2.3 | `mint_door_36a_1m1_ut_b` |
| `0x4946A51E` | Vice-Dale Water Dept.: door, 1.1 m | Little Cuba | -1234.0 -408.3 7.3 | `mint_door_36a_1m1_st_b` |
| `0x303C1AB9` | Warehouse: door, 1.1 m | Little Cuba | -1431.8 185.4 1.6 | `mint_door_30a_1m1_ba_r` |
| `0xFAFCFAEC` | Warehouse: door, 1.1 m | Little Cuba | -1432.9 178.0 2.2 | `mint_door_30a_1m1_of_l` |
| `0x65C4C379` | 247: door, 1.1 m | MacAlister Gold Mine | -4049.8 7174.0 64.8 | `mint_door_36a_1m1_sr_l` |
| `0x68C01BBF` | 247: door, 1.1 m | MacAlister Gold Mine | -4047.6 7169.7 64.8 | `mint_door_36a_1m1_of_l` |
| `0x62E88468` | Grayson Motel: door | MacAlister Gold Mine | -4207.0 7354.0 39.6 | `prop_am_door_synthetics_cook_01a_l` |
| `0x1AC9BB56` | Grayson Motel: door, 1.1 m | MacAlister Gold Mine | -4235.4 7351.2 46.2 | `mint_door_30a_1m1_xx_b` |
| `0x59BB8BC3` | Grayson Motel: door, 1.1 m | MacAlister Gold Mine | -4242.7 7351.1 49.6 | `mint_door_30a_1m1_xx_b` |
| `0x69A9D915` | Grayson Motel: door, 1.1 m | MacAlister Gold Mine | -4235.9 7353.6 46.2 | `mint_door_30a_1m1_xx_b` |
| `0x937D7F46` | Grayson Motel: door, 1.1 m | MacAlister Gold Mine | -4239.1 7350.9 49.6 | `mint_door_30a_1m1_ba_r` |
| `0x8D655C1E` | 247 Gas Station: door, 1.1 m | Millport | -1428.7 6368.1 40.2 | `mint_door_36a_1m1_ba_r` |
| `0xF61BC6A2` | 247 Gas Station: door, 1.1 m | Millport | -1433.3 6372.5 40.2 | `mint_door_36a_1m1_sr_l` |
| `0x2A549214` | Jacob's Tavern: door, 1.1 m | Millport | -1106.3 6497.1 29.6 | `mint_door_40a_1m1_to_l` |
| `0x707DC8AF` | Jacob's Tavern: door, 1.1 m | Millport | -1103.3 6490.6 29.6 | `mint_door_40a_1m1_ba_l` |
| `0xA9C9624C` | Jacob's Tavern: door, 1.1 m | Millport | -1100.2 6480.2 29.6 | `mint_door_40a_1m1_xx_b` |
| `0xAC69CF7F` | Jacob's Tavern: door, 1.1 m | Millport | -1101.6 6483.8 34.0 | `mint_door_17a_1m1_xx_b` |
| `mint_toilet_stall_door_01a` | Jacob's Tavern: toilet stall, door | Millport | -1102.6 6495.9 29.9 | `mint_toilet_stall_door_01a` |
| `0x5268996D` | Mount Hailes Club: door, 1.1 m | Mount Hailes Club | -1154.8 5338.7 34.3 | `mint_door_27a_1m1_fo_b` |
| `0x7894F128` | Calder House: door, 1.1 m | Ocean Beach | 1865.3 365.4 6.7 | `mint_door_28x_1m1_fo_b` |
| `0x08F49FD8` | Doigt d'Or: door, 1.1 m | Ocean Beach | 2033.4 1135.6 26.8 | `mint_door_41a_1m1_xx_b` |
| `0x35DECAE4` | Doigt d'Or: door, 1.1 m | Ocean Beach | 1987.3 1131.6 5.5 | `mint_door_36a_1m1_fo_b` |
| `0x37487C7F` | Doigt d'Or: door, 1.1 m | Ocean Beach | 2033.4 1140.1 26.8 | `mint_door_41a_1m1_xx_b` |
| `0x07142986` | Flat: door, 1.1 m | Ocean Beach | 1804.4 21.7 2.0 | `mint_door_26a_1m1_xx_b` |
| `0x52ECF508` | Flat: door, 1.1 m | Ocean Beach | 1805.9 21.6 2.0 | `mint_door_26a_1m1_xx_b` |
| `0x166A5A0A` | Fleeca Bank: door, 1.1 m | Ocean Beach | 1718.0 58.9 2.4 | `mint_door_36a_1m1_fo_b` |
| `0x16A7D114` | Fleeca Bank: door, 1.1 m | Ocean Beach | 1702.3 54.7 2.4 | `mint_door_36a_1m1_of_r` |
| `0x6801E041` | Fleeca Bank: door, 1.1 m | Ocean Beach | 1713.8 61.2 2.4 | `mint_door_36a_1m1_fo_b` |
| `0x6CFAEE77` | Fleeca Bank: door, 1.1 m | Ocean Beach | 1709.8 62.2 2.4 | `mint_door_36a_1m1_st_b` |
| `0x9F5E54AC` | Fleeca Bank: door, 1.1 m | Ocean Beach | 1721.8 59.7 2.4 | `mint_door_36a_1m1_of_l` |
| `0xFEE077FC` | Fleeca Bank: door, 1.1 m | Ocean Beach | 1719.8 61.0 2.4 | `mint_door_36a_1m1_to_r` |
| `0x28F275A9` | Fleeca Bank: door, reinforced | Ocean Beach | 1706.5 61.2 2.4 | `prop_am_ld_door_reinforced_01a_l` |
| `0xC21379BF` | Fleeca Bank: door, reinforced | Ocean Beach | 1797.6 517.7 2.5 | `prop_am_ld_door_reinforced_01a_l` |
| `0x0001776E` | Fleeca Bank: vault door, 1.1 m | Ocean Beach | 1703.7 61.7 2.4 | `mint_door_vault_01b_1m1_l` |
| `0x931615D0` | Gabriel Wexler: door, 1.1 m | Ocean Beach | 1826.3 602.0 3.1 | `mint_door_41a_1m1_of_l` |
| `0xEB375C8D` | Legendary Jewelry: door, 1.1 m | Ocean Beach | 1560.0 228.8 8.0 | `mint_door_31a_1m1_ba_l` |
| `0x08500A87` | Lombank: door, 1.1 m | Ocean Beach | 1398.8 363.5 2.7 | `mint_door_36a_1m1_to_r` |
| `0x344EE413` | Lombank: door, 1.1 m | Ocean Beach | 1400.4 369.7 2.7 | `mint_door_36a_1m1_ba_l` |
| `0x9529CC82` | Lombank: door, 1.1 m | Ocean Beach | 1639.0 40.1 2.2 | `mint_door_36a_1m1_ba_r` |
| `0xA7C990CE` | Lombank: door, 1.1 m | Ocean Beach | 1396.6 362.3 2.7 | `mint_door_36a_1m1_of_l` |
| `0x0F557C6C` | Lombank: door, reinforced | Ocean Beach | 1402.5 370.4 2.7 | `prop_am_ld_door_reinforced_01a_r` |
| `0xA3BB4B8C` | Lombank: door, reinforced | Ocean Beach | 1631.1 33.6 2.2 | `prop_am_ld_door_reinforced_01a_l` |
| `0xF8FEA617` | Lombank: door, reinforced | Ocean Beach | 1626.7 24.8 2.2 | `prop_am_ld_door_reinforced_01a_l` |
| `0x310BA103` | Lombank: vault door, 1.1 m | Ocean Beach | 1627.6 39.9 2.2 | `mint_door_vault_01b_1m1_r` |
| `0x506CACDE` | Lombank: vault door, 1.1 m | Ocean Beach | 1397.3 371.0 2.7 | `mint_door_vault_01b_1m1_l` |
| `0xB16B5EF4` | Ocean Bay Apts: door, 1.1 m | Ocean Beach | 2042.0 976.6 54.8 | `mint_door_30a_1m1_ut_b` |
| `0xDF1B3A53` | Ocean Bay Apts: door, 1.1 m | Ocean Beach | 2044.4 979.2 54.8 | `mint_door_30a_1m1_ut_b` |
| `0xC777FD8A` | Ocean Beach Liquor: door, 1.1 m | Ocean Beach | 1668.8 392.0 2.3 | `mint_door_36a_1m1_ba_l` |
| `0xF356D9F6` | Ocean Beach Liquor: door, 1.1 m | Ocean Beach | 1660.8 394.1 2.3 | `mint_door_36a_1m1_sr_l` |
| `0x45FBABC7` | Raul's Houseboat: door | Ocean Beach | 1304.9 -49.6 1.3 | `prop_am_door_int_hsb_closetdoor_01a` |
| `0xD80BCFC5` | Raul's Houseboat: door | Ocean Beach | 1304.3 -50.8 1.3 | `prop_am_door_int_hsb_closetdoor_01a` |
| `0x80C977BF` | ShoreFront: door, 1.1 m | Ocean Beach | 1622.5 241.6 8.0 | `mint_door_36b_1m1_of_b` |
| `0xFDD31113` | Sunlite Motel: door, 1.1 m | Ocean Beach | 1916.7 423.6 6.2 | `mint_door_26a_1m1_xx_b` |
| `0x14B5F4FB` | Warehouse: door, 1.1 m | Ocean Beach | 1807.0 602.5 3.3 | `mint_door_26a_1m1_of_l` |
| `0x55E8F188` | Warehouse: door, 1.1 m | Ocean Beach | 1816.9 607.7 3.3 | `mint_door_07a_1m1_xx_b` |
| `0x347E9D81` | ¡Superprecios! Market: door, 1.1 m | Ocean Beach | 1803.6 38.1 2.5 | `mint_door_36a_1m1_sr_r` |
| `0x0002EF5E` | Ajax Gym: door, 1 m | Oldby Island | 1443.9 1752.4 4.7 | `mint_door_36a_1m_xx_b` |
| `0x09560208` | Ajax Gym: door, 1 m | Oldby Island | 1445.9 1752.4 4.7 | `mint_door_36a_1m_xx_b` |
| `0x25BBAC10` | Ajax Gym: door, 1 m | Oldby Island | 1428.5 1735.1 9.5 | `mint_door_36a_1m_xx_b` |
| `0x3075C184` | Ajax Gym: door, 1 m | Oldby Island | 1428.5 1737.1 9.5 | `mint_door_36a_1m_xx_b` |
| `0x3F1A91E3` | Ajax Gym: door, 1 m | Oldby Island | 1422.5 1751.9 6.3 | `mint_door_36a_1m_xx_b` |
| `0x5085649E` | Ajax Gym: door, 1 m | Oldby Island | 1408.0 1748.3 6.3 | `mint_door_36a_1m_xx_b` |
| `0x70B97520` | Ajax Gym: door, 1 m | Oldby Island | 1422.5 1749.9 6.3 | `mint_door_36a_1m_xx_b` |
| `0x9E08FFA4` | Ajax Gym: door, 1 m | Oldby Island | 1410.0 1748.3 6.3 | `mint_door_36a_1m_xx_b` |
| `0xDAF3B300` | Ajax Gym: door, 1 m | Oldby Island | 1405.7 1748.3 6.3 | `mint_door_36a_1m_xx_b` |
| `0xF8CBEEB0` | Ajax Gym: door, 1 m | Oldby Island | 1407.7 1748.3 6.3 | `mint_door_36a_1m_xx_b` |
| `0x0DA910D6` | Ajax Gym: door, 1.1 m | Oldby Island | 1429.4 1747.6 12.7 | `mint_door_36a_1m1_ba_l` |
| `0x1F68B455` | Ajax Gym: door, 1.1 m | Oldby Island | 1430.7 1739.6 12.7 | `mint_door_36a_1m1_ba_r` |
| `0x21027C5D` | Ajax Gym: door, 1.1 m | Oldby Island | 1427.8 1735.5 12.7 | `mint_door_36a_1m1_xx_b` |
| `0x2EB2DC9A` | Ajax Gym: door, 1.1 m | Oldby Island | 1448.8 1735.0 4.7 | `mint_door_36a_1m1_xx_b` |
| `0x41B2A15A` | Ajax Gym: door, 1.1 m | Oldby Island | 1420.9 1748.3 6.3 | `mint_door_36a_1m1_xx_b` |
| `0x4D41167C` | Ajax Gym: door, 1.1 m | Oldby Island | 1456.7 1735.7 5.7 | `mint_door_36a_1m1_xx_b` |
| `0x5BF7150A` | Ajax Gym: door, 1.1 m | Oldby Island | 1412.4 1753.6 16.3 | `mint_door_36a_1m1_xx_b` |
| `0x5C29B939` | Ajax Gym: door, 1.1 m | Oldby Island | 1414.6 1749.5 12.7 | `mint_door_36a_1m1_xx_b` |
| `0x815539FA` | Ajax Gym: door, 1.1 m | Oldby Island | 1406.1 1741.5 10.3 | `mint_door_36a_1m1_xx_b` |
| `0xDE644F71` | Ajax Gym: door, 1.1 m | Oldby Island | 1412.1 1741.5 6.3 | `mint_door_36a_1m1_xx_b` |
| `0xDFED1D03` | Ajax Gym: door, 1.1 m | Oldby Island | 1414.9 1766.0 6.3 | `mint_door_36x_1m1_xx_b` |
| `0xEBB111BB` | Ajax Gym: door, 1.1 m | Oldby Island | 1425.6 1735.5 12.7 | `mint_door_36a_1m1_xx_b` |
| `0xF62617C4` | Ajax Gym: door, 1.1 m | Oldby Island | 1422.6 1741.5 6.3 | `mint_door_36a_1m1_xx_b` |
| `0x0AFBFE07` | Ajax Gym: door, commercial | Oldby Island | 1421.4 1743.0 12.7 | `prop_am_door_com_06c_l` |
| `0x209DD684` | Ajax Gym: door, commercial | Oldby Island | 1409.5 1748.7 10.3 | `prop_am_door_com_06a_l` |
| `0x2E687219` | Ajax Gym: door, commercial | Oldby Island | 1411.5 1748.7 10.3 | `prop_am_door_com_06a_l` |
| `0x036AF5E6` | Ajax Gym: shower stall door | Oldby Island | 1427.1 1737.3 6.3 | `mint_shower_stall_door_01a_r` |
| `0x43257786` | Ayoka Jewelers: door, 1.1 m | Oldby Island | 1659.9 1356.6 2.0 | `mint_door_41a_1m1_ba_r` |
| `0x09BF4AC8` | Doigt d'Or: door, 1 m | Oldby Island | 1975.5 1163.6 4.7 | `mint_door_45a_1m_fr_b` |
| `0x0A2EF385` | Doigt d'Or: door, 1 m | Oldby Island | 1981.5 1178.1 4.7 | `mint_door_40a_1m_xx_b` |
| `0x279F2E65` | Doigt d'Or: door, 1 m | Oldby Island | 1981.5 1180.1 4.7 | `mint_door_40a_1m_xx_b` |
| `0x651B818F` | Doigt d'Or: door, 1 m | Oldby Island | 1975.5 1161.6 4.7 | `mint_door_45a_1m_fr_b` |
| `0xEFFB3F1E` | Doigt d'Or: door, 1 m | Oldby Island | 1978.0 1180.7 4.7 | `mint_door_40a_1m_xx_b` |
| `0xFC7ED825` | Doigt d'Or: door, 1 m | Oldby Island | 1976.0 1180.7 4.7 | `mint_door_40a_1m_xx_b` |
| `0x5B897853` | Doigt d'Or: door, 1.1 m | Oldby Island | 1965.9 1172.2 4.7 | `mint_door_36a_1m1_to_l` |
| `0x61E38517` | Doigt d'Or: door, 1.1 m | Oldby Island | 1965.9 1173.1 4.7 | `mint_door_36a_1m1_to_r` |
| `0x38E8774E` | Fleeca Bank: door, 1.1 m | Oldby Island | 1513.0 1834.9 4.9 | `mint_door_36a_1m1_ba_l` |
| `0x6F6E6459` | Fleeca Bank: vault door, 1.1 m | Oldby Island | 1517.1 1830.9 4.9 | `mint_door_vault_01b_1m1_l` |
| `0x013EE4F3` | Lombank: door, 1.1 m | Oldby Island | 1760.0 1316.6 2.9 | `mint_door_18a_1m1_xx_b` |
| `0x44BB95C6` | Lombank: door, 1.1 m | Oldby Island | 1763.7 1304.5 2.9 | `mint_door_36a_1m1_of_r` |
| `0xB96C80A6` | Lombank: door, 1.1 m | Oldby Island | 1762.4 1299.2 2.9 | `mint_door_36a_1m1_fo_b` |
| `0xC16163BD` | Lombank: door, 1.1 m | Oldby Island | 1757.4 1308.8 2.9 | `mint_door_36a_1m1_ba_l` |
| `0xF90F95FA` | Lombank: door, 1.1 m | Oldby Island | 1755.5 1297.2 2.9 | `mint_door_36a_1m1_of_r` |
| `0x58D7A85A` | Lombank: door, reinforced | Oldby Island | 1754.3 1297.9 2.9 | `prop_am_ld_door_reinforced_01a_r` |
| `0xC8F8EE35` | Lombank: door, reinforced | Oldby Island | 1756.8 1299.5 2.9 | `prop_am_ld_door_reinforced_01a_l` |
| `0x4D8A1B56` | Lombank: vault door, 1.1 m | Oldby Island | 1758.2 1310.2 2.9 | `mint_door_vault_01b_1m1_r` |
| `0x45E30FFB` | Nightclub: door, 1 m | Oldby Island | 2009.8 1157.1 1.1 | `mint_door_36a_1m_xx_b` |
| `0x475AAC51` | Nightclub: door, 1 m | Oldby Island | 2011.1 1190.7 4.7 | `mint_door_36a_1m_xx_b` |
| `0x7342FDF7` | Nightclub: door, 1 m | Oldby Island | 2009.7 1182.2 1.1 | `mint_door_36a_1m_sr_r` |
| `0xA4A3AEED` | Nightclub: door, 1 m | Oldby Island | 2013.1 1190.7 4.7 | `mint_door_36a_1m_xx_b` |
| `0xB367CC17` | Nightclub: door, 1 m | Oldby Island | 1987.0 1178.1 4.7 | `mint_door_36a_1m_xx_b` |
| `0xD923C9BF` | Nightclub: door, 1 m | Oldby Island | 2009.1 1180.3 1.1 | `mint_door_36a_1m_sr_l` |
| `0xE9CE38E3` | Nightclub: door, 1 m | Oldby Island | 1987.0 1180.1 4.7 | `mint_door_36a_1m_xx_b` |
| `0xEC9A5D67` | Nightclub: door, 1 m | Oldby Island | 2009.1 1159.0 1.1 | `mint_door_36a_1m_xx_b` |
| `0x0388B404` | Nightclub: door, 1.1 m | Oldby Island | 1985.6 1180.7 8.3 | `mint_door_36a_1m1_st_b` |
| `0x275D8A8F` | Nightclub: door, 1.1 m | Oldby Island | 2016.0 1193.9 4.7 | `mint_door_36a_1m1_sr_r` |
| `0x445A31F4` | Nightclub: door, 1.1 m | Oldby Island | 2028.2 1167.0 1.1 | `mint_door_36a_1m1_xx_b` |
| `0x452C697F` | Nightclub: door, 1.1 m | Oldby Island | 1985.6 1180.7 4.7 | `mint_door_36a_1m1_st_b` |
| `0x5C0A1A23` | Nightclub: door, 1.1 m | Oldby Island | 1992.4 1176.6 8.3 | `mint_door_36a_1m1_st_b` |
| `0x80548D8E` | Nightclub: door, 1.1 m | Oldby Island | 1987.0 1175.5 8.3 | `mint_door_36a_1m1_st_b` |
| `0x906FC212` | Nightclub: door, 1.1 m | Oldby Island | 1998.1 1161.3 1.1 | `mint_door_36a_1m1_xx_b` |
| `0xAD2334DF` | Nightclub: door, 1.1 m | Oldby Island | 1994.4 1184.9 10.1 | `mint_door_36a_1m1_st_b` |
| `0xB3A675E4` | Nightclub: door, 1.1 m | Oldby Island | 1985.8 1162.5 8.3 | `mint_door_36a_1m1_st_b` |
| `0xB425897D` | Nightclub: door, 1.1 m | Oldby Island | 1995.7 1179.7 1.1 | `mint_door_36a_1m1_xx_b` |
| `0xC7199959` | Nightclub: door, 1.1 m | Oldby Island | 2028.2 1172.2 1.1 | `mint_door_36a_1m1_xx_b` |
| `0xD7803A26` | Nightclub: door, 1.1 m | Oldby Island | 2025.4 1178.3 1.1 | `mint_door_36a_1m1_xx_b` |
| `0xE4B5ABE9` | Nightclub: door, 1.1 m | Oldby Island | 2022.2 1160.2 1.1 | `mint_door_36a_1m1_xx_b` |
| `0xF07F7105` | Nightclub: door, 1.1 m | Oldby Island | 2022.2 1179.1 1.1 | `mint_door_36a_1m1_sr_r` |
| `0xDCF3E6E7` | Nightclub: toilet stall, door | Oldby Island | 1984.5 1163.9 1.1 | `mint_toilet_stall_door_02a` |
| `0x9A7F967E` | RON Gas Station: door, 1.1 m | Oldby Island | 1652.8 1733.2 3.2 | `mint_door_36a_1m1_of_l` |
| `0xD2E15859` | RON Gas Station: door, 1.1 m | Oldby Island | 1653.4 1731.2 3.2 | `mint_door_36a_1m1_ba_r` |
| `0x3B678096` | Y Hotel: door, 1.1 m | Oldby Island | 1907.1 1578.9 24.8 | `mint_door_30a_1m1_fr_l` |
| `0x4F5B5F9F` | Y Hotel: door, 1.1 m | Oldby Island | 1993.1 1583.2 24.8 | `mint_door_30a_1m1_fr_l` |
| `0x5DA4FC32` | Y Hotel: door, 1.1 m | Oldby Island | 1963.1 1583.2 24.8 | `mint_door_30a_1m1_fr_l` |
| `0x6D9A72A7` | Y Hotel: door, 1.1 m | Oldby Island | 2004.7 1589.9 24.8 | `mint_door_54a_1m1_xx_b` |
| `0x74566666` | Y Hotel: door, 1.1 m | Oldby Island | 1999.1 1586.4 24.8 | `mint_door_30b_1m1_fr_l` |
| `0xD5989C5B` | Y Hotel: door, 1.1 m | Oldby Island | 2007.1 1588.5 24.8 | `mint_door_54a_1m1_xx_b` |
| `0xFF5F1632` | Y Hotel: door, 1.1 m | Oldby Island | 1999.8 1589.1 24.8 | `mint_door_54a_1m1_xx_b` |
| `0x098F347B` | Chatfield Storage: door, 1.1 m | Panos Plaza | 117.7 361.7 6.1 | `mint_door_42a_1m1_xx_b` |
| `0x29A6AE16` | Eris: door, 1 m | Panos Plaza | -214.1 405.3 6.2 | `mint_door_40a_1m_st_b` |
| `0x96528774` | Eris: door, 1 m | Panos Plaza | -214.1 407.3 6.2 | `mint_door_40a_1m_st_b` |
| `0x368D3A29` | Eris: door, 1.1 m | Panos Plaza | -211.7 401.6 6.6 | `mint_door_40a_1m1_ba_l` |
| `0x1572DD37` | Galina Opera House: door, 1 m | Panos Plaza | -525.7 690.8 20.7 | `mint_door_41a_1m_st_b` |
| `0x26E39E57` | Galina Opera House: door, 1 m | Panos Plaza | -527.9 698.8 20.7 | `mint_door_41a_1m_fo_b` |
| `0x3576C414` | Galina Opera House: door, 1 m | Panos Plaza | -526.5 692.3 14.7 | `mint_door_41a_1m_st_b` |
| `0x3894A386` | Galina Opera House: door, 1 m | Panos Plaza | -523.9 691.8 20.7 | `mint_door_41a_1m_st_b` |
| `0xEFEEB91D` | Galina Opera House: door, 1 m | Panos Plaza | -524.8 693.3 14.7 | `mint_door_41a_1m_st_b` |
| `0xFACCC626` | Galina Opera House: door, 1 m | Panos Plaza | -529.6 697.8 20.7 | `mint_door_41a_1m_fo_b` |
| `0x3840DC9F` | Fleeca Bank: door, reinforced | Peacock Bay | -1278.0 -1685.0 3.0 | `prop_am_ld_door_reinforced_01a_r` |
| `0xB2EC2850` | Fleeca Bank: door, reinforced | Peacock Bay | -1283.3 -1690.1 3.0 | `prop_am_ld_door_reinforced_01a_r` |
| `0xFDB6EBD4` | Fleeca Bank: vault door, 1.1 m | Peacock Bay | -1289.3 -1684.9 3.0 | `mint_door_vault_01b_1m1_r` |
| `0x1CB0214E` | Lombank: door, 1.1 m | Peacock Bay | -1330.3 -1789.3 3.0 | `mint_door_36a_1m1_of_l` |
| `0xEAD6DEF7` | Lombank: door, 1.1 m | Peacock Bay | -1318.2 -1797.2 3.0 | `mint_door_36a_1m1_ba_r` |
| `0xA90BA2BF` | Lombank: door, reinforced | Peacock Bay | -1328.2 -1794.3 3.0 | `prop_am_ld_door_reinforced_01a_r` |
| `0x197E6545` | Lombank: vault door, 1.1 m | Peacock Bay | -1321.1 -1792.6 3.0 | `mint_door_vault_01b_1m1_r` |
| `0x196F5D20` | Mansion: door, 0.825 m | Peacock Estates | -1032.5 -2671.3 2.6 | `mint_door_20b_m825_xx_b` |
| `0xE1F6EE1C` | Mansion: door, 0.825 m | Peacock Estates | -1031.5 -2672.6 2.6 | `mint_door_20c_m825_xx_l` |
| `0x95837351` | Research Facility: door, 1.1 m | Pelican Valley | -3956.8 -4094.2 2.4 | `mint_door_44a_1m1_xx_b` |
| `0x271C2898` | St. Vitus Medical: door, 1 m | Penmarch Isle | 1033.7 2103.4 2.0 | `mint_door_30a_1m_st_b` |
| `0x9DF39645` | St. Vitus Medical: door, 1 m | Penmarch Isle | 1035.6 2103.7 2.0 | `mint_door_30a_1m_st_b` |
| `0x54794682` | St. Vitus Medical: door, 1.1 m | Penmarch Isle | 1019.5 2116.5 2.0 | `mint_door_30a_1m1_st_b` |
| `0xD9004F8A` | St. Vitus Medical: door, 1.1 m | Penmarch Isle | 1020.0 2119.3 2.0 | `mint_door_30a_1m1_st_b` |
| `0x10C6D16C` | Avery Pawn: door, 1.1 m | Port Gellhorn | -6381.1 3846.5 16.7 | `mint_door_36a_1m1_of_l` |
| `0xC7C04DE0` | Avery Pawn: door, 1.1 m | Port Gellhorn | -6378.5 3843.6 16.7 | `mint_door_36a_1m1_ba_l` |
| `0x4557A7A7` | Brooks Boatworks: door | Port Gellhorn | -6551.7 4319.7 4.9 | `prop_am_door_comind_10b_l` |
| `0x6CFE8EE3` | Brooks Boatworks: door, 1.1 m | Port Gellhorn | -6574.3 4290.5 6.2 | `mint_door_26a_1m1_to_l` |
| `0x6D3BBBDB` | Brooks Boatworks: door, 1.1 m | Port Gellhorn | -6566.0 4328.8 4.9 | `mint_door_07a_1m1_xx_b` |
| `0x85FECDF4` | Buck's Pawn Shop: door, 1.1 m | Port Gellhorn | -6430.8 3059.5 4.8 | `mint_door_36a_1m1_ba_l` |
| `0xA1FE3AA5` | Buck's Pawn Shop: door, 1.1 m | Port Gellhorn | -6436.4 3066.2 4.8 | `mint_door_36a_1m1_sr_l` |
| `0x2A16879F` | Cash Flow Loans: door, 1.1 m | Port Gellhorn | -6408.8 3916.2 16.7 | `mint_door_40a_1m1_ba_r` |
| `0x77B37493` | Cash Flow Loans: door, 1.1 m | Port Gellhorn | -6418.9 3912.6 16.7 | `mint_door_37a_1m1_xx_b` |
| `0x68FFD72C` | Cash Flow Loans: door, reinforced | Port Gellhorn | -6412.0 3912.9 16.7 | `prop_am_ld_door_reinforced_01a_l` |
| `0xFB0DB216` | Dale's Shopwell: door, 1.1 m | Port Gellhorn | -6335.8 3303.2 4.5 | `mint_door_36a_1m1_ba_l` |
| `0x3BA143E3` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6382.8 3586.8 6.7 | `mint_door_26a_1m1_xx_b` |
| `0x58C13624` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6377.3 3586.4 6.7 | `mint_door_20a_1m1_to_l` |
| `0x70D1AE47` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6380.9 3578.7 6.7 | `mint_door_40a_1m1_kt_b` |
| `0xC51AEEF8` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6379.3 3593.9 6.7 | `mint_door_40c_1m1_st_b` |
| `0xE498907C` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6385.5 3586.0 6.7 | `mint_door_40a_1m1_kt_b` |
| `0xF0FF00DF` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6361.2 3565.0 6.7 | `mint_door_26a_1m1_xx_b` |
| `0xF9F9C396` | Delights Cabaret: door, 1.1 m | Port Gellhorn | -6366.7 3592.1 6.7 | `mint_door_26a_1m1_xx_b` |
| `0x1117F2D7` | Delights Cabaret: shop counter, door | Port Gellhorn | -6376.6 3580.0 7.3 | `mint_counter_retail_door_01b` |
| `0x26145D06` | Hank's Waffles: door, 1.1 m | Port Gellhorn | -6187.4 4541.0 13.9 | `mint_door_36a_1m1_of_l` |
| `0x346DF9B9` | Hank's Waffles: door, 1.1 m | Port Gellhorn | -6181.4 4541.8 13.9 | `mint_door_36a_1m1_of_l` |
| `0x5D5116A2` | Hank's Waffles: door, 1.1 m | Port Gellhorn | -6187.0 4533.5 13.9 | `mint_door_36a_1m1_xx_b` |
| `0x8C5D299A` | Hank's Waffles: door, 1.1 m | Port Gellhorn | -6183.6 4531.6 13.9 | `mint_door_36a_1m1_ba_r` |
| `0x56817F5F` | June Import & Export: door, 1.1 m | Port Gellhorn | -6496.2 3563.8 4.2 | `mint_door_36a_1m1_to_r` |
| `0xAC9C2E97` | Kingpin Bowling: door, 1.1 m | Port Gellhorn | -6369.3 3218.3 4.4 | `mint_door_36a_1m1_sr_r` |
| `0x6C198B52` | Pearl Hair Salon: door, metal bars | Port Gellhorn | -6334.4 3280.2 4.5 | `prop_am_door_metalbars_01a_l` |
| `0x448A2F43` | Uncle Jack's Liquor: door, 1 m | Port Gellhorn | -6379.8 3865.1 16.7 | `mint_door_36a_1m_ba_r` |
| `0xC8803729` | Uncle Jack's Liquor: door, 1 m | Port Gellhorn | -6379.8 3863.1 16.7 | `mint_door_36a_1m_ba_l` |
| `0xB9171857` | Uncle Jack's Liquor: door, 1.1 m | Port Gellhorn | -6391.1 3861.7 16.7 | `mint_door_36a_1m1_of_r` |
| `0x57CDFB00` | Otaria: door, 1.1 m | Rialto Islands | 363.4 1706.0 1.8 | `mint_door_30a_1m1_xx_b` |
| `0xE0F6D689` | Presidential Bunker: door | Richard Barebone State Park | 139.2 5279.4 -0.1 | `prop_am_door_comind_04a_l` |
| `0x16ABC1F2` | Presidential Bunker: door, 1.1 m | Richard Barebone State Park | 141.7 5279.4 -0.1 | `mint_door_36a_1m1_ut_b` |
| `0xCC7C2D94` | Presidential Bunker: door, 1.1 m | Richard Barebone State Park | 136.2 5279.5 0.1 | `mint_door_36a_1m1_xx_b` |
| `0x5498302D` | Blessed Market: door, 1.1 m | Rockridge | -1097.3 1210.6 4.4 | `mint_door_36a_1m1_ba_l` |
| `0x0730DB10` | Hospital: door | Rockridge | -1038.9 919.6 5.5 | `prop_am_door_sn34_hsp_01a_r` |
| `0x4FA5EBED` | Hospital: door | Rockridge | -1040.9 920.6 5.5 | `prop_am_door_sn34_hsp_01a_l` |
| `0x18667D7B` | Hospital: door, 1.1 m | Rockridge | -1029.0 975.2 11.6 | `mint_door_30a_1m1_st_b` |
| `0x19DB8059` | Hospital: door, 1.1 m | Rockridge | -1050.2 967.5 5.5 | `mint_door_40b_1m1_st_b` |
| `0x258A995A` | Hospital: door, 1.1 m | Rockridge | -1051.3 969.9 11.6 | `mint_door_40a_1m1_st_b` |
| `0x29640AB9` | Hospital: door, 1.1 m | Rockridge | -1078.6 960.9 11.6 | `mint_door_40a_1m1_st_b` |
| `0x50E50B50` | Hospital: door, 1.1 m | Rockridge | -1062.0 973.2 11.6 | `mint_door_30a_1m1_to_l` |
| `0x628211A5` | Hospital: door, 1.1 m | Rockridge | -1048.0 968.0 5.5 | `mint_door_40a_1m1_st_b` |
| `0x7BE6CB62` | Hospital: door, 1.1 m | Rockridge | -1024.9 950.0 5.3 | `mint_door_40a_1m1_st_b` |
| `0x87214636` | Hospital: door, 1.1 m | Rockridge | -1079.1 963.0 11.6 | `mint_door_40a_1m1_st_b` |
| `0x8A0E6260` | Hospital: door, 1.1 m | Rockridge | -1043.4 971.7 5.5 | `mint_door_40b_1m1_st_b` |
| `0x8FD77815` | Hospital: door, 1.1 m | Rockridge | -1031.0 946.8 5.9 | `mint_door_36a_1m1_sr_l` |
| `0xA0D28AA1` | Hospital: door, 1.1 m | Rockridge | -1060.5 967.9 11.6 | `mint_door_30a_1m1_st_b` |
| `0xAC0AA4C5` | Hospital: door, 1.1 m | Rockridge | -1017.3 974.6 11.6 | `mint_door_40a_1m1_st_b` |
| `0xAE00AF99` | Hospital: door, 1.1 m | Rockridge | -1027.0 949.5 5.3 | `mint_door_40a_1m1_st_b` |
| `0xBE724B27` | Hospital: door, 1.1 m | Rockridge | -1038.5 970.5 11.6 | `mint_door_40a_1m1_st_b` |
| `0xBEA7C9FF` | Hospital: door, 1.1 m | Rockridge | -1025.8 973.1 11.6 | `mint_door_40b_1m1_st_b` |
| `0xD0596D62` | Hospital: door, 1.1 m | Rockridge | -1026.3 975.3 11.6 | `mint_door_40a_1m1_st_b` |
| `0xD0B2EFA8` | Hospital: door, 1.1 m | Rockridge | -1042.9 969.6 5.5 | `mint_door_40b_1m1_st_b` |
| `0xDA4D02E0` | Hospital: door, 1.1 m | Rockridge | -1050.8 967.7 11.6 | `mint_door_40b_1m1_st_b` |
| `0xE2B0120F` | Hospital: door, 1.1 m | Rockridge | -1034.1 937.5 5.9 | `mint_door_30a_1m1_st_b` |
| `0xE96EA123` | Hospital: door, 1.1 m | Rockridge | -1039.0 972.6 11.6 | `mint_door_40c_1m1_st_b` |
| `0xFCED3A2D` | Hospital: door, 1.1 m | Rockridge | -1033.6 974.2 11.6 | `mint_door_30a_1m1_st_b` |
| `0x966AFE56` | Parlor Apts: door, 1.1 m | Rockridge | -1328.0 721.2 3.7 | `mint_door_07a_1m1_xx_b` |
| `0xA564182C` | Parlor Apts: door, 1.1 m | Rockridge | -1331.8 698.3 3.7 | `mint_door_07a_1m1_xx_b` |
| `0xCE5CC7CC` | Parlor Apts: door, 1.1 m | Rockridge | -1322.0 737.3 3.7 | `mint_door_07b_1m1_xx_b` |
| `0xDDB0A363` | Parlor Apts: door, 1.1 m | Rockridge | -1335.4 704.2 3.7 | `mint_door_36a_1m1_xx_b` |
| `0xFD27F870` | Parlor Apts: door, 1.1 m | Rockridge | -1332.6 709.0 3.7 | `mint_door_26a_1m1_fr_b` |
| `0x2EF427A3` | Payday Loans Store: door, 1.1 m | Rockridge | -1156.2 1011.5 5.8 | `mint_door_40a_1m1_ba_r` |
| `0x101111E6` | Peewees: door, 1.1 m | Rockridge | -1340.1 520.7 1.8 | `mint_door_36a_1m1_ba_r` |
| `0xDE63E43A` | Peewees: door, 1.1 m | Rockridge | -1339.6 522.9 1.8 | `mint_door_36a_1m1_to_l` |
| `0x78752EC5` | Rico's Convenience Store: door, 1.1 m | Rockridge | -1283.8 800.2 5.5 | `mint_door_36a_1m1_ba_l` |
| `0x9B6D06BB` | Rico's Convenience Store: door, shop | Rockridge | -1280.8 800.6 5.5 | `prop_am_door_shop_secure_01a_l` |
| `0xC4862E2E` | Saber Shipping: door, 1.1 m | Rockridge | -1557.6 597.2 7.7 | `mint_door_30a_1m1_of_l` |
| `0x42EB7AE5` | ShoreFront: door, 1.1 m | Rockridge | -1360.5 810.6 3.7 | `mint_door_36a_1m1_fo_b` |
| `0x4A6BD0DB` | ShoreFront: door, 1.1 m | Rockridge | -1358.2 810.5 3.7 | `mint_door_36a_1m1_of_l` |
| `0x8D4275F8` | ShoreFront: door, reinforced | Rockridge | -1358.9 808.6 3.7 | `prop_am_ld_door_reinforced_01a_r` |
| `0xE512EE25` | ShoreFront: vault door, 1.1 m | Rockridge | -1365.4 811.7 3.7 | `mint_door_vault_01b_1m1_l` |
| `0x03105913` | Venture Apts: door, 1.1 m | Rockridge | -1316.2 649.2 8.5 | `mint_door_36a_1m1_st_b` |
| `0x2CA3F368` | Venture Apts: door, 1.1 m | Rockridge | -1350.0 615.3 26.5 | `mint_door_36a_1m1_st_b` |
| `0x3025620F` | Venture Apts: door, 1.1 m | Rockridge | -1342.4 619.8 5.5 | `mint_door_26x_1m1_fr_b` |
| `0x3257F29A` | Venture Apts: door, 1.1 m | Rockridge | -1342.9 624.9 26.5 | `mint_door_26a_1m1_fr_b` |
| `0x43456476` | Venture Apts: door, 1.1 m | Rockridge | -1310.7 650.6 2.5 | `mint_door_07a_1m1_xx_b` |
| `0x4F46DA09` | Venture Apts: door, 1.1 m | Rockridge | -1316.2 649.2 11.5 | `mint_door_36a_1m1_st_b` |
| `0x516870AF` | Venture Apts: door, 1.1 m | Rockridge | -1316.2 649.2 26.5 | `mint_door_36a_1m1_st_b` |
| `0x51CD214A` | Venture Apts: door, 1.1 m | Rockridge | -1301.5 659.3 5.5 | `mint_door_36a_1m1_st_b` |
| `0x536098D5` | Venture Apts: door, 1.1 m | Rockridge | -1301.5 659.3 8.5 | `mint_door_36a_1m1_st_b` |
| `0x627026DA` | Venture Apts: door, 1.1 m | Rockridge | -1301.5 659.3 23.5 | `mint_door_36a_1m1_st_b` |
| `0x67667372` | Venture Apts: door, 1.1 m | Rockridge | -1316.2 649.2 2.5 | `mint_door_36a_1m1_st_b` |
| `0x690F49DF` | Venture Apts: door, 1.1 m | Rockridge | -1301.5 659.3 2.5 | `mint_door_36a_1m1_st_b` |
| `0x6A7F6520` | Venture Apts: door, 1.1 m | Rockridge | -1334.8 632.2 26.5 | `mint_door_26a_1m1_fr_b` |
| `0x79AF8380` | Venture Apts: door, 1.1 m | Rockridge | -1301.5 659.3 26.5 | `mint_door_07a_1m1_xx_b` |
| `0x992C86A7` | Venture Apts: door, 1.1 m | Rockridge | -1315.8 658.9 2.5 | `mint_door_07a_1m1_xx_b` |
| `0x9D84A925` | Venture Apts: door, 1.1 m | Rockridge | -1304.9 659.4 8.5 | `mint_door_26a_1m1_fr_b` |
| `0x9E38B500` | Venture Apts: door, 1.1 m | Rockridge | -1342.4 619.8 8.5 | `mint_door_26a_1m1_xx_b` |
| `0xADF51B68` | Venture Apts: door, 1.1 m | Rockridge | -1316.2 649.2 5.5 | `mint_door_36a_1m1_st_b` |
| `0xCA546170` | Venture Apts: door, 1.1 m | Rockridge | -1350.2 622.8 26.5 | `mint_door_26a_1m1_xx_b` |
| `0xCE175F6B` | Venture Apts: door, 1.1 m | Rockridge | -1316.2 649.2 23.5 | `mint_door_36a_1m1_st_b` |
| `0xCEAFF59C` | Venture Apts: door, 1.1 m | Rockridge | -1350.0 615.3 23.5 | `mint_door_36a_1m1_st_b` |
| `0xE2578929` | Venture Apts: door, 1.1 m | Rockridge | -1311.1 653.8 2.5 | `mint_door_07a_1m1_xx_b` |
| `0xE427542A` | Venture Apts: door, 1.1 m | Rockridge | -1323.1 638.9 2.5 | `mint_door_07a_1m1_xx_b` |
| `0xE7F6320C` | Venture Apts: door, 1.1 m | Rockridge | -1305.8 660.9 8.5 | `mint_door_26a_1m1_xx_b` |
| `0xF47BB9A7` | Venture Apts: door, 1.1 m | Rockridge | -1349.2 614.5 8.5 | `mint_door_36a_1m1_st_b` |
| `0xFD3DA3D0` | Venture Apts: door, 1.1 m | Rockridge | -1349.2 614.5 5.5 | `mint_door_36a_1m1_st_b` |
| `0x0A764F5E` | Venture Apts: door, construction site | Rockridge | -1310.7 650.6 5.5 | `prop_am_door_construction_01a_l` |
| `0x5B0FF0D2` | Venture Apts: door, construction site | Rockridge | -1325.4 635.1 8.5 | `prop_am_door_construction_01a_l` |
| `0x5915C24D` | Venture Apts: door, peephole | Rockridge | -1325.1 641.0 26.5 | `prop_am_door_peephole_01a_r` |
| `0x01BF99EE` | Vice City Hospital: door, 1.1 m | Rockridge | -1010.7 890.7 4.8 | `mint_door_30a_1m1_st_b` |
| `0x01F4A9E7` | Vice City Hospital: door, 1.1 m | Rockridge | -1106.5 922.0 6.0 | `mint_door_30a_1m1_sr_l` |
| `0x11DC39CF` | Vice City Hospital: door, 1.1 m | Rockridge | -1015.2 914.4 4.8 | `mint_door_40a_1m1_st_b` |
| `0x1E635335` | Vice City Hospital: door, 1.1 m | Rockridge | -1016.3 912.5 4.8 | `mint_door_40a_1m1_st_b` |
| `0x20228E2D` | Vice City Hospital: door, 1.1 m | Rockridge | -1032.3 911.6 5.5 | `mint_door_40a_1m1_st_b` |
| `0x301C2E20` | Vice City Hospital: door, 1.1 m | Rockridge | -1020.9 895.0 4.8 | `mint_door_40a_1m1_ba_r` |
| `0x30A4F7B8` | Vice City Hospital: door, 1.1 m | Rockridge | -1008.8 889.6 4.8 | `mint_door_30a_1m1_st_b` |
| `0x46CC580A` | Vice City Hospital: door, 1.1 m | Rockridge | -1042.7 919.8 5.5 | `mint_door_40c_1m1_st_b` |
| `0x4A990C36` | Vice City Hospital: door, 1.1 m | Rockridge | -1043.3 951.7 6.0 | `mint_door_40a_1m1_ba_l` |
| `0x53D8F599` | Vice City Hospital: door, 1.1 m | Rockridge | -1031.2 913.5 5.5 | `mint_door_40a_1m1_st_b` |
| `0x58C3A88B` | Vice City Hospital: door, 1.1 m | Rockridge | -1043.8 949.5 6.0 | `mint_door_40a_1m1_ba_r` |
| `0x5E36225A` | Vice City Hospital: door, 1.1 m | Rockridge | -1078.4 953.8 5.5 | `mint_door_30a_1m1_st_b` |
| `0x72BFEB4E` | Vice City Hospital: door, 1.1 m | Rockridge | -1017.0 891.3 4.8 | `mint_door_40a_1m1_ba_l` |
| `0x81AB6928` | Vice City Hospital: door, 1.1 m | Rockridge | -1085.0 966.1 5.5 | `mint_door_30a_1m1_st_b` |
| `0x90785E98` | Vice City Hospital: door, 1.1 m | Rockridge | -1086.7 935.5 5.5 | `mint_door_30a_1m1_st_b` |
| `0x970704C3` | Vice City Hospital: door, 1.1 m | Rockridge | -1109.2 931.0 5.5 | `mint_door_30a_1m1_st_b` |
| `0x9798951E` | Vice City Hospital: door, 1.1 m | Rockridge | -1089.2 962.1 5.5 | `mint_door_30a_1m1_st_b` |
| `0xA0383773` | Vice City Hospital: door, 1.1 m | Rockridge | -1043.2 916.4 5.5 | `mint_door_40a_1m1_st_b` |
| `0xA55A30A1` | Vice City Hospital: door, 1.1 m | Rockridge | -1085.6 960.8 5.5 | `mint_door_30a_1m1_st_b` |
| `0xAE71D3E6` | Vice City Hospital: door, 1.1 m | Rockridge | -1041.2 915.4 5.5 | `mint_door_40a_1m1_st_b` |
| `0xD261D637` | Vice City Hospital: door, 1.1 m | Rockridge | -1015.4 897.0 4.8 | `mint_door_30a_1m1_st_b` |
| `0xDCFC8478` | Vice City Hospital: door, 1.1 m | Rockridge | -1043.8 917.8 5.5 | `mint_door_40a_1m1_st_b` |
| `0xDBD2314E` | Vice City Hospital: door, commercial | Rockridge | -1053.4 943.8 6.0 | `prop_am_door_com_06c_l` |
| `0xEE18D5DB` | Vice City Hospital: door, commercial | Rockridge | -1053.9 941.7 6.0 | `prop_am_door_com_06c_r` |
| `0xF3A35FF8` | Vice City Hospital: door, commercial | Rockridge | -1052.4 948.2 6.0 | `prop_am_door_com_06c_l` |
| `0xFBD4705A` | Vice City Hospital: door, commercial | Rockridge | -1052.9 946.0 6.0 | `prop_am_door_com_06c_r` |
| `0x4BBD5C1D` | White Sand Pawn: door, 1.1 m | Rockridge | -1169.1 1107.8 4.3 | `mint_door_36a_1m1_ba_l` |
| `0x21065422` | Delgado & Sons: door, 1 m | Salton | -1838.0 363.1 2.3 | `mint_door_36a_1m_sr_l` |
| `0x8BB1297E` | Delgado & Sons: door, 1 m | Salton | -1838.1 365.1 2.3 | `mint_door_36a_1m_sr_r` |
| `0xEE8C6C62` | Delgado & Sons: door, 1.1 m | Salton | -1837.8 369.0 2.3 | `mint_door_36a_1m1_ba_r` |
| `0xF96D8CB3` | Delgado & Sons: door, 1.1 m | Salton | -1836.0 367.9 2.3 | `mint_door_36a_1m1_of_l` |
| `0x9F0500C6` | Fleeca Bank: door, 1.1 m | Salton | -1736.1 -493.7 3.7 | `mint_door_36a_1m1_of_l` |
| `0xA9CE4101` | Fleeca Bank: door, 1.1 m | Salton | -1731.0 -504.4 3.7 | `mint_door_36a_1m1_ba_l` |
| `0xBC898AB4` | Fleeca Bank: door, 1.1 m | Salton | -1733.9 -494.8 3.7 | `mint_door_36a_1m1_of_l` |
| `0xFFFDA524` | Fleeca Bank: door, 1.1 m | Salton | -1736.4 -509.0 3.7 | `mint_door_36a_1m1_ba_l` |
| `0x6B6EF1F8` | Fleeca Bank: door, reinforced | Salton | -1729.1 -495.9 3.7 | `prop_am_ld_door_reinforced_01a_l` |
| `0xBA451803` | Fleeca Bank: door, reinforced | Salton | -1726.2 -494.9 3.7 | `prop_am_ld_door_reinforced_01a_l` |
| `0x5A0804E2` | Fleeca Bank: vault door, 1.1 m | Salton | -1741.0 -496.3 3.7 | `mint_door_vault_01b_1m1_r` |
| `0xB833EBE4` | RON Gas Station: door, 1.1 m | Salton | -1971.7 184.2 2.5 | `mint_door_36a_1m1_ba_l` |
| `0x187E3931` | Xero Gas Station: door, 1.1 m | Salton | -1562.9 -87.0 2.4 | `mint_door_36a_1m1_of_l` |
| `0x7E995C7E` | Xero Gas Station: door, 1.1 m | Salton | -1562.3 -89.1 2.4 | `mint_door_36a_1m1_ba_r` |
| `0x006E578D` | Abandoned Site: bunker, door | Shoeless Keys | -2654.7 -4165.9 -9.0 | `mint_bunker_door_01` |
| `0x295BC2EA` | Abandoned Site: bunker, door | Shoeless Keys | -2659.9 -4191.4 -9.0 | `mint_bunker_door_01` |
| `0x43281755` | Abandoned Site: bunker, door | Shoeless Keys | -2671.7 -4216.7 -9.0 | `mint_bunker_door_01` |
| `0x501E23A2` | Abandoned Site: bunker, door | Shoeless Keys | -2653.5 -4201.6 -9.0 | `mint_bunker_door_01` |
| `0x93C8E965` | Abandoned Site: bunker, door | Shoeless Keys | -2662.8 -4204.0 -9.0 | `mint_bunker_door_01` |
| `0xBFCD1F8E` | Abandoned Site: bunker, door | Shoeless Keys | -2640.7 -4210.5 -9.0 | `mint_bunker_door_01` |
| `0xF3220E23` | Abandoned Site: bunker, door | Shoeless Keys | -2657.6 -4204.7 -9.0 | `mint_bunker_door_01` |
| `0xA0F2AD7D` | Abandoned Site: door | Shoeless Keys | -2643.7 -4160.8 -9.0 | `prop_am_door_comind_04a_l` |
| `0xF6BC21A6` | Abandoned Site: door, bunker, 1.1 m | Shoeless Keys | -2645.0 -4159.0 -1.3 | `mint_door_bunker_1m1_xx_b` |
| `mint_door_40a_1m1_xx_b` | Grassrivers Center: door, 1.1 m | Shoeless Keys | -2642.1 -4731.7 1.8 | `mint_door_40a_1m1_xx_b` |
| `0x2B945836` | Grassrivers Center: door, 1.1 m | Shoeless Keys | -2656.8 -4722.9 1.8 | `mint_door_36a_1m1_xx_b` |
| `0x16B20915` | Marbles: door, 1.1 m | Shoeless Keys | -1989.1 -5340.9 5.2 | `mint_door_40a_1m1_ba_r` |
| `0x4060ACE6` | House: door, 1.1 m | Southside | -1878.6 -1922.7 4.6 | `mint_door_26a_1m1_xx_b` |
| `0x6F839741` | House: door, 1.1 m | Southside | -1869.6 -2073.1 4.8 | `mint_door_26a_1m1_xx_b` |
| `0xA29A895C` | House: door, 1.1 m | Southside | -1871.3 -1920.5 4.6 | `mint_door_26a_1m1_xx_b` |
| `0xB84E4B93` | House: door, 1.1 m | Southside | -1877.5 -1921.7 4.6 | `mint_door_26a_1m1_xx_b` |
| `0xC0A748DF` | House: door, 1.1 m | Southside | -1876.3 -1923.4 4.6 | `mint_door_26a_1m1_xx_b` |
| `0xEE3EA2BD` | Payday Loans Store: door, 1.1 m | Southside | -1661.4 -2046.7 4.0 | `mint_door_40a_1m1_ba_l` |
| `0xF036F1CD` | RON Gas Station: door, 1.1 m | Southside | -1714.1 -1780.2 5.8 | `mint_door_36a_1m1_sr_l` |
| `0xA6A82EF0` | Bridge Control: door, 1.1 m | Starfish Island | 1179.4 70.4 18.1 | `mint_door_07b_1m1_xx_b` |
| `0x0A4C54BA` | Mansion: door, 1 m | Starfish Island | 586.2 376.8 -0.2 | `mint_door_31b_1m_fo_b` |
| `0x3070A11A` | Mansion: door, 1 m | Starfish Island | 588.0 377.7 -0.2 | `mint_door_31b_1m_fo_b` |
| `0x685AA4F0` | Mansion: door, 1 m | Starfish Island | 573.1 389.5 7.8 | `mint_door_41a_1m_fo_b` |
| `0x801CD474` | Mansion: door, 1 m | Starfish Island | 572.1 391.3 7.8 | `mint_door_41a_1m_fo_b` |
| `0x01D74F42` | Mansion: door, 1.1 m | Starfish Island | 576.6 387.6 -0.5 | `mint_door_39a_1m1_xx_b` |
| `0x428B5791` | Mansion: door, 1.1 m | Starfish Island | 573.4 385.9 -0.5 | `mint_door_39a_1m1_xx_b` |
| `0x8E571766` | Mansion: door, 1.1 m | Starfish Island | 574.5 382.7 -0.5 | `mint_door_39a_1m1_xx_b` |
| `0x1D2467AE` | Mansion: door, closet | Starfish Island | 595.9 396.0 7.9 | `prop_am_door_int_vi08_closet` |
| `0x52A752E7` | Mansion: door, closet | Starfish Island | 594.6 398.2 7.9 | `prop_am_door_int_vi08_closet` |
| `0x1975477B` | Pronto Art: door, 1.1 m | Stockyard | -333.9 1679.0 5.2 | `mint_door_40a_1m1_xx_b` |
| `0x203AC0D0` | Pronto Art: door, 1.1 m | Stockyard | -319.2 1667.9 2.1 | `mint_door_40x_1m1_xx_b` |
| `0x7C3F10F5` | Pronto Art: door, 1.1 m | Stockyard | -333.3 1675.3 5.2 | `mint_door_40a_1m1_xx_b` |
| `0x40BCD395` | RON Gas Station: door, 1.1 m | Stockyard | -62.2 1938.3 2.9 | `mint_door_36a_1m1_of_r` |
| `0x4D0EEC39` | RON Gas Station: door, 1.1 m | Stockyard | -65.2 1932.9 2.9 | `mint_door_36a_1m1_sr_l` |
| `0x726AB6F0` | RON Gas Station: door, 1.1 m | Stockyard | -66.3 1941.2 2.3 | `mint_door_36a_1m1_ba_l` |
| `0x206FFC7E` | Sound4Sound: door, 1.1 m | Stockyard | -392.8 1916.4 2.4 | `mint_door_36x_1m1_xx_b` |
| `0x3A2DAFF9` | Sound4Sound: door, 1.1 m | Stockyard | -393.2 1911.7 2.4 | `mint_door_36a_1m1_fo_b` |
| `0x6E2D489A` | Sound4Sound: door, 1.1 m | Stockyard | -401.5 1904.7 2.4 | `mint_door_36a_1m1_sr_l` |
| `0x7FA83AE1` | Sound4Sound: door, 1.1 m | Stockyard | -395.3 1919.7 2.4 | `mint_door_36x_1m1_xx_b` |
| `0x7FA8511B` | Sound4Sound: door, 1.1 m | Stockyard | -389.7 1920.3 2.4 | `mint_door_36a_1m1_st_b` |
| `0xB7DB2B56` | Sound4Sound: door, 1.1 m | Stockyard | -395.9 1907.0 2.4 | `mint_door_36a_1m1_fo_b` |
| `0xEF2619EB` | Sound4Sound: door, 1.1 m | Stockyard | -404.6 1907.4 2.4 | `mint_door_36a_1m1_sr_r` |
| `0xFEC0B920` | Sound4Sound: door, 1.1 m | Stockyard | -395.1 1905.3 2.4 | `mint_door_36a_1m1_xx_b` |
| `0x24A4912C` | Xero Gas Station: door, 1.1 m | Stockyard | -620.4 1924.4 2.1 | `mint_door_36a_1m1_sr_r` |
| `0x9562F2A7` | Xero Gas Station: door, 1.1 m | Stockyard | -624.8 1924.6 2.1 | `mint_door_36a_1m1_ba_l` |
| `0xD8CB384F` | Xero Gas Station: door, 1.1 m | Stockyard | -614.8 1916.2 2.1 | `mint_door_36a_1m1_ba_r` |
| `0x7C9D1002` | Apartment building: door, 1 m | Tequesta | -1051.4 -1302.3 137.1 | `mint_door_36a_1m_ut_r` |
| `0x8EFBB4BF` | Apartment building: door, 1 m | Tequesta | -1050.7 -1300.4 137.1 | `mint_door_36a_1m_ut_l` |
| `0x03B94E88` | Fleeca Bank: door, 1.1 m | Tequesta | -939.5 -1081.7 1.6 | `mint_door_36a_1m1_of_r` |
| `0x148A7423` | Fleeca Bank: door, 1.1 m | Tequesta | -935.7 -1080.1 1.6 | `mint_door_36a_1m1_to_r` |
| `0x27851DDB` | Fleeca Bank: door, 1.1 m | Tequesta | -945.9 -1092.4 1.6 | `mint_door_36a_1m1_of_l` |
| `0x3D34078C` | Fleeca Bank: door, 1.1 m | Tequesta | -936.1 -1082.9 1.6 | `mint_door_36a_1m1_sr_l` |
| `0x64BD81DD` | Fleeca Bank: door, 1.1 m | Tequesta | -938.3 -1087.0 1.6 | `mint_door_18a_1m1_xx_b` |
| `0x657F8AEB` | Fleeca Bank: door, 1.1 m | Tequesta | -936.1 -1075.2 1.6 | `mint_door_36a_1m1_fo_b` |
| `0x829B926D` | Fleeca Bank: door, 1.1 m | Tequesta | -932.6 -1075.8 1.6 | `mint_door_40b_1m1_st_b` |
| `0xAA76D8C4` | Fleeca Bank: door, 1.1 m | Tequesta | -941.3 -1088.2 1.6 | `mint_door_18a_1m1_xx_b` |
| `0xB6A4E4A5` | Fleeca Bank: door, 1.1 m | Tequesta | -940.9 -1094.7 1.6 | `mint_door_18a_1m1_xx_b` |
| `0xE07D65F9` | Fleeca Bank: door, 1.1 m | Tequesta | -937.2 -1095.4 1.6 | `mint_door_18a_1m1_xx_b` |
| `0x950DA96B` | Fleeca Bank: door, reinforced | Tequesta | -945.0 -1094.8 1.6 | `prop_am_ld_door_reinforced_01a_l` |
| `0xB1F01BE1` | Fleeca Bank: door, reinforced | Tequesta | -943.5 -1092.6 1.6 | `prop_am_ld_door_reinforced_01a_l` |
| `0x7DB9D6F4` | Fleeca Bank: vault door, 1.1 m | Tequesta | -947.6 -1089.1 1.6 | `mint_door_vault_01b_1m1_r` |
| `0xE3E709C0` | Frank's Waffles: door, 1.1 m | Tequesta | -1209.9 -1211.7 2.0 | `mint_door_36a_1m1_to_l` |
| `0xA089BECB` | Grand Majestic: door, 1 m | Tequesta | -1050.3 -1285.6 40.5 | `mint_door_36a_1m_fo_b` |
| `0xCF8074E7` | Grand Majestic: door, 1 m | Tequesta | -1059.3 -1296.5 2.8 | `mint_door_36a_1m_ba_r` |
| `0xD6F553A9` | Grand Majestic: door, 1 m | Tequesta | -1058.6 -1294.7 2.8 | `mint_door_36a_1m_ba_l` |
| `0xEAC8D348` | Grand Majestic: door, 1 m | Tequesta | -1052.2 -1284.9 40.5 | `mint_door_36a_1m_fo_b` |
| `0x441BA941` | Residential House: door, 1.1 m | Tequesta | -1347.0 -732.3 2.7 | `mint_door_26a_1m1_xx_b` |
| `0x6AED0B89` | Residential House: door, 1.1 m | Tequesta | -1349.3 -731.4 2.7 | `mint_door_26a_1m1_xx_b` |
| `0x6BEFAFCA` | Residential House: door, 1.1 m | Tequesta | -1355.5 -734.5 2.7 | `mint_door_26a_1m1_xx_b` |
| `0x62674B95` | Roof access: door, 1 m | Tequesta | -857.8 -1557.9 116.5 | `mint_door_37a_1m_fo_b` |
| `0x88471754` | Roof access: door, 1 m | Tequesta | -856.5 -1559.4 116.5 | `mint_door_37a_1m_fo_b` |
| `0x8D069B83` | Roof access: door, 1 m | Tequesta | -867.9 -1566.4 116.5 | `mint_door_37a_1m_fo_b` |
| `0xFAF9F768` | Roof access: door, 1 m | Tequesta | -866.7 -1567.9 116.5 | `mint_door_37a_1m_fo_b` |
| `0x8D4616CE` | Sinfrontera Bank: door | Tequesta | -951.0 -1256.3 4.0 | `prop_am_door_dn_14_01b_l` |
| `0xB79B6B78` | Sinfrontera Bank: door | Tequesta | -943.2 -1238.0 4.0 | `prop_am_door_dn_14_01b_l` |
| `0xC0840BDE` | Sinfrontera Bank: door | Tequesta | -956.2 -1218.3 4.0 | `prop_am_door_snb_01a_l` |
| `0xEDF266BA` | Sinfrontera Bank: door | Tequesta | -958.1 -1217.6 4.0 | `prop_am_door_snb_01a_r` |
| `0x18F6BA04` | Sinfrontera Bank: door, 1 m | Tequesta | -959.1 -1255.0 4.7 | `mint_door_18b_1m_xx_b` |
| `0x1E46E7C2` | Sinfrontera Bank: door, 1 m | Tequesta | -964.8 -1236.5 -1.1 | `mint_door_43a_1m_sc_b_r` |
| `0x2BA55F61` | Sinfrontera Bank: door, 1 m | Tequesta | -958.4 -1253.1 4.7 | `mint_door_18b_1m_xx_b` |
| `0x337E9235` | Sinfrontera Bank: door, 1 m | Tequesta | -966.7 -1235.8 -1.1 | `mint_door_43a_1m_sc_b_l` |
| `0x36388912` | Sinfrontera Bank: door, 1 m | Tequesta | -980.2 -1243.3 4.7 | `mint_door_36a_1m_ba_r` |
| `0x46BF2A1F` | Sinfrontera Bank: door, 1 m | Tequesta | -969.4 -1243.2 -1.1 | `mint_door_43a_1m_sc_b_r` |
| `0x62955FB9` | Sinfrontera Bank: door, 1 m | Tequesta | -967.5 -1243.9 -1.1 | `mint_door_43a_1m_sc_b_l` |
| `0x651B64C5` | Sinfrontera Bank: door, 1 m | Tequesta | -976.7 -1241.4 -1.1 | `mint_door_43a_1m_sc_b_r` |
| `0x7B32130C` | Sinfrontera Bank: door, 1 m | Tequesta | -979.9 -1243.3 -1.1 | `mint_door_43b_1m_sc_b_l` |
| `0x9B424B4D` | Sinfrontera Bank: door, 1 m | Tequesta | -951.2 -1233.5 4.7 | `mint_door_18b_1m_xx_b` |
| `0xA8DB667F` | Sinfrontera Bank: door, 1 m | Tequesta | -951.9 -1235.4 4.7 | `mint_door_18b_1m_xx_b` |
| `0xAF307B08` | Sinfrontera Bank: door, 1 m | Tequesta | -979.2 -1241.4 -1.1 | `mint_door_43b_1m_sc_b_r` |
| `0xB7F18C8A` | Sinfrontera Bank: door, 1 m | Tequesta | -980.9 -1245.2 4.7 | `mint_door_36a_1m_ba_l` |
| `0xB95D310C` | Sinfrontera Bank: door, 1 m | Tequesta | -959.5 -1251.4 -1.1 | `mint_door_36a_1m_sr_r` |
| `0xC60B4A68` | Sinfrontera Bank: door, 1 m | Tequesta | -958.8 -1249.5 -1.1 | `mint_door_36a_1m_sr_l` |
| `0xFE011692` | Sinfrontera Bank: door, 1 m | Tequesta | -974.9 -1242.1 -1.1 | `mint_door_43a_1m_sc_b_l` |
| `0x020E396A` | Sinfrontera Bank: door, 1.1 m | Tequesta | -949.0 -1254.2 4.0 | `mint_door_43a_1m1_xx_b` |
| `0x0BF0B271` | Sinfrontera Bank: door, 1.1 m | Tequesta | -969.8 -1251.7 -1.1 | `mint_door_36a_1m1_ut_b` |
| `0x23675D73` | Sinfrontera Bank: door, 1.1 m | Tequesta | -975.8 -1253.4 8.7 | `mint_door_30a_1m1_ba_l` |
| `0x23AEA7C2` | Sinfrontera Bank: door, 1.1 m | Tequesta | -980.2 -1240.8 12.7 | `mint_door_30a_1m1_fo_b` |
| `0x24505F41` | Sinfrontera Bank: door, 1.1 m | Tequesta | -964.3 -1257.6 8.7 | `mint_door_30a_1m1_ba_l` |
| `0x279BC71D` | Sinfrontera Bank: door, 1.1 m | Tequesta | -979.2 -1253.0 4.7 | `mint_door_30a_1m1_ba_r` |
| `0x31804365` | Sinfrontera Bank: door, 1.1 m | Tequesta | -966.6 -1223.4 12.7 | `mint_door_30a_1m1_xx_b` |
| `0x3181F9A8` | Sinfrontera Bank: door, 1.1 m | Tequesta | -975.9 -1256.6 8.7 | `mint_door_30a_1m1_ba_l` |
| `0x31CEFA3E` | Sinfrontera Bank: door, 1.1 m | Tequesta | -967.8 -1259.5 8.7 | `mint_door_30a_1m1_ba_r` |
| `0x467FC418` | Sinfrontera Bank: door, 1.1 m | Tequesta | -974.4 -1252.5 4.7 | `mint_door_30a_1m1_ba_r` |
| `0x5BD2D446` | Sinfrontera Bank: door, 1.1 m | Tequesta | -984.5 -1238.6 -1.1 | `mint_door_36a_1m1_st_b` |
| `0x65A4F97A` | Sinfrontera Bank: door, 1.1 m | Tequesta | -972.0 -1225.9 8.7 | `mint_door_18b_1m1_xx_b` |
| `0x6EB7D554` | Sinfrontera Bank: door, 1.1 m | Tequesta | -963.7 -1258.7 4.7 | `mint_door_30a_1m1_ba_r` |
| `0x72B01302` | Sinfrontera Bank: door, 1.1 m | Tequesta | -959.1 -1255.0 12.7 | `mint_door_18b_1m1_xx_b` |
| `0x79D8FC5B` | Sinfrontera Bank: door, 1.1 m | Tequesta | -956.9 -1248.0 -1.1 | `mint_door_36a_1m1_xx_b` |
| `0x7EE4146F` | Sinfrontera Bank: door, 1.1 m | Tequesta | -963.4 -1222.5 8.7 | `mint_door_30a_1m1_ba_l` |
| `0x84FEB79F` | Sinfrontera Bank: door, 1.1 m | Tequesta | -966.0 -1252.9 12.7 | `mint_door_18b_1m1_xx_b` |
| `0x8D85B7B3` | Sinfrontera Bank: door, 1.1 m | Tequesta | -984.5 -1238.6 4.7 | `mint_door_30a_1m1_st_b` |
| `0x92715316` | Sinfrontera Bank: door, 1.1 m | Tequesta | -956.7 -1248.5 8.7 | `mint_door_18b_1m1_xx_b` |
| `0x966BDA79` | Sinfrontera Bank: door, 1.1 m | Tequesta | -964.8 -1228.1 12.7 | `mint_door_18b_1m1_xx_b` |
| `0x9E0752B5` | Sinfrontera Bank: door, 1.1 m | Tequesta | -980.2 -1240.8 8.7 | `mint_door_30a_1m1_fo_b` |
| `0xA8717E84` | Sinfrontera Bank: door, 1.1 m | Tequesta | -951.2 -1233.5 12.7 | `mint_door_18b_1m1_xx_b` |
| `0xB0458E2C` | Sinfrontera Bank: door, 1.1 m | Tequesta | -972.0 -1225.9 12.7 | `mint_door_18b_1m1_xx_b` |
| `0xB6B10404` | Sinfrontera Bank: door, 1.1 m | Tequesta | -955.1 -1227.6 8.7 | `mint_door_30a_1m1_ba_l` |
| `0xC51AA0D7` | Sinfrontera Bank: door, 1.1 m | Tequesta | -955.0 -1224.4 8.7 | `mint_door_30a_1m1_ba_l` |
| `0xCB7047C2` | Sinfrontera Bank: door, 1.1 m | Tequesta | -967.8 -1230.3 -1.1 | `mint_door_36a_1m1_of_l` |
| `0xD88B1271` | Sinfrontera Bank: door, 1.1 m | Tequesta | -961.4 -1230.2 -1.1 | `mint_door_36a_1m1_xx_b` |
| `0xD95FE3AD` | Sinfrontera Bank: door, 1.1 m | Tequesta | -973.2 -1233.1 -1.1 | `mint_door_36a_1m1_of_l` |
| `0xD98EC9BF` | Sinfrontera Bank: door, 1.1 m | Tequesta | -966.6 -1223.4 8.7 | `mint_door_30a_1m1_ba_l` |
| `0xDCA2EE7B` | Sinfrontera Bank: door, 1.1 m | Tequesta | -951.8 -1250.4 8.7 | `mint_door_18a_1m1_xx_b` |
| `0xEEC13EDD` | Sinfrontera Bank: door, 1.1 m | Tequesta | -963.2 -1235.3 -1.1 | `mint_door_36a_1m1_to_l` |
| `0xF44C9DE7` | Sinfrontera Bank: door, 1.1 m | Tequesta | -944.1 -1240.6 4.0 | `mint_door_43a_1m1_xx_b` |
| `0xF84450EE` | Sinfrontera Bank: door, 1.1 m | Tequesta | -964.3 -1257.6 12.7 | `mint_door_30a_1m1_xx_b` |
| `0x70D15DE5` | Sinfrontera Bank: door, bank | Tequesta | -948.3 -1254.5 8.6 | `prop_am_door_ds13_bank_01a` |
| `0x9AFFB241` | Sinfrontera Bank: door, bank | Tequesta | -943.3 -1240.8 8.6 | `prop_am_door_ds13_bank_01a` |
| `0x8029F838` | Sinfrontera Bank: door, reinforced | Tequesta | -969.2 -1256.3 4.7 | `prop_am_ld_door_reinforced_01a_l` |
| `0x78BE830F` | Slator Towing Inc: door, 1.1 m | Tequesta | -1437.1 -1350.1 3.0 | `mint_door_40a_1m1_ba_l` |
| `0xF2C2B0C3` | Slator Towing Inc: door, 1.1 m | Tequesta | -1438.5 -1352.1 3.0 | `mint_door_40a_1m1_sr_l` |
| `0x5DD71D20` | Southside Storage: door, 1 m | Tequesta | -1406.0 -1309.7 2.0 | `mint_door_36a_1m_of_l` |
| `0x760C4A5F` | Southside Storage: door, 1 m | Tequesta | -1405.2 -1302.6 2.0 | `mint_door_40a_1m_xx_b` |
| `0xAB88355E` | Southside Storage: door, 1 m | Tequesta | -1403.3 -1303.3 2.0 | `mint_door_40a_1m_xx_b` |
| `0xEC2F39D2` | Southside Storage: door, 1 m | Tequesta | -1407.8 -1309.0 2.0 | `mint_door_36a_1m_of_r` |
| `0x65E74A4C` | The Borough Condos: door, 1.1 m | Tequesta | -844.1 -1539.3 7.5 | `mint_door_27a_1m1_xx_b` |
| `0x80CBFB94` | Xero Gas Station: door, 1.1 m | Tequesta | -1111.5 -879.3 1.7 | `mint_door_36a_1m1_ba_l` |
| `0xDEF4D57D` | Zenith: door, 1.1 m | Tequesta | -840.6 -556.6 2.0 | `mint_door_41a_1m1_xx_b` |
| `0x409D17D9` | Pegassi Residences: door, 1.1 m | Tequesta Retreat | 4.7 -956.5 183.8 | `mint_door_47a_1m1_xx_b` |
| `0x95160109` | Pegassi Residences: door, 1.1 m | Tequesta Retreat | 3.6 -955.8 183.3 | `mint_door_47a_1m1_xx_b` |
| `0x98D0C83B` | Pegassi Residences: door, 1.1 m | Tequesta Retreat | 6.9 -956.3 183.8 | `mint_door_47a_1m1_xx_b` |
| `0x710F4121` | Pegassi Residences: door, flat | Tequesta Retreat | 6.8 -928.4 183.3 | `mint_bk04_apt_1_door_cold_room` |
| `0x00E6E3AF` | Pegassi Residences: penthouse, door | Tequesta Retreat | -14.2 -958.1 193.3 | `mint_bk04_penthouse_door_01e` |
| `0x121A5977` | Pegassi Residences: penthouse, door | Tequesta Retreat | 5.9 -942.0 183.3 | `mint_bk04_penthouse_door_02a` |
| `0x1452ACF8` | Pegassi Residences: penthouse, door | Tequesta Retreat | -2.4 -938.8 183.3 | `mint_bk04_penthouse_door_01b` |
| `0x14A06924` | Pegassi Residences: penthouse, door | Tequesta Retreat | -14.2 -958.1 188.3 | `mint_bk04_penthouse_door_01e` |
| `0x26D60D8F` | Pegassi Residences: penthouse, door | Tequesta Retreat | -12.5 -953.5 188.3 | `mint_bk04_penthouse_door_01e` |
| `0x29B82B10` | Pegassi Residences: penthouse, door | Tequesta Retreat | 0.9 -957.3 183.3 | `mint_bk04_penthouse_door_01a` |
| `0x59215BCF` | Pegassi Residences: penthouse, door | Tequesta Retreat | 3.2 -958.6 183.3 | `mint_bk04_penthouse_door_01a` |
| `0x643DCCCD` | Pegassi Residences: penthouse, door | Tequesta Retreat | -7.4 -944.8 183.3 | `mint_bk04_penthouse_door_01b` |
| `0x6CAA4265` | Pegassi Residences: penthouse, door | Tequesta Retreat | -12.5 -953.5 193.3 | `mint_bk04_penthouse_door_01e` |
| `0x739863F8` | Pegassi Residences: penthouse, door | Tequesta Retreat | 4.6 -952.7 188.3 | `mint_bk04_penthouse_door_02a` |
| `0x73C68CD6` | Pegassi Residences: penthouse, door | Tequesta Retreat | 0.2 -961.4 193.5 | `mint_bk04_penthouse_door_01b` |
| `0x8191286B` | Pegassi Residences: penthouse, door | Tequesta Retreat | -9.1 -962.7 193.5 | `mint_bk04_penthouse_door_01a` |
| `0x8CC6C48A` | Pegassi Residences: penthouse, door | Tequesta Retreat | -9.1 -962.7 193.5 | `mint_bk04_penthouse_door_01a` |
| `0x8EC510E9` | Pegassi Residences: penthouse, door | Tequesta Retreat | -12.5 -953.5 183.3 | `mint_bk04_penthouse_door_01e` |
| `0x9D0CDFAA` | Pegassi Residences: penthouse, door | Tequesta Retreat | -14.2 -958.1 193.3 | `mint_bk04_penthouse_door_01e` |
| `0xA07AB454` | Pegassi Residences: penthouse, door | Tequesta Retreat | -14.2 -958.1 183.3 | `mint_bk04_penthouse_door_01e` |
| `0xB13A1597` | Pegassi Residences: penthouse, door | Tequesta Retreat | 6.6 -944.5 188.3 | `mint_bk04_penthouse_door_01b` |
| `0xC2D73AF2` | Pegassi Residences: penthouse, door | Tequesta Retreat | 4.7 -936.8 183.3 | `mint_bk04_penthouse_door_01b` |
| `0xCB15C44E` | Pegassi Residences: penthouse, door | Tequesta Retreat | 6.9 -940.6 188.3 | `mint_bk04_penthouse_door_01a` |
| `0xE2A87873` | Pegassi Residences: penthouse, door | Tequesta Retreat | 0.9 -952.2 188.3 | `mint_bk04_penthouse_door_01b` |
| `0xF59F22C9` | Pegassi Residences: penthouse, door | Tequesta Retreat | 5.9 -934.0 183.3 | `mint_bk04_penthouse_door_01d` |
| `0xD95AA2B3` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | 7.0 -946.4 188.4 | `mint_bk04_penthouse_sliding_door_04` |
| `0x46B35F03` | Sky Garage: penthouse, door | Tequesta Retreat | -14.2 -958.1 167.3 | `mint_bk04_penthouse_door_01e` |
| `0x533777FF` | Sky Garage: penthouse, door | Tequesta Retreat | -12.5 -953.5 167.3 | `mint_bk04_penthouse_door_01e` |
| `0x96C4094C` | Sky Garage: penthouse, door | Tequesta Retreat | -12.5 -953.5 163.3 | `mint_bk04_penthouse_door_01e` |
| `0xA7812AC6` | Sky Garage: penthouse, door | Tequesta Retreat | -14.2 -958.1 163.3 | `mint_bk04_penthouse_door_01e` |
| `0x0A552363` | IAA Black Site: door, 1 m | Tola Bay | -5687.8 -1631.3 4.3 | `mint_door_36a_1m_xx_b` |
| `0x6499D7EB` | IAA Black Site: door, 1 m | Tola Bay | -5686.4 -1629.9 4.3 | `mint_door_36a_1m_xx_b` |
| `0x08AC2F83` | IAA Black Site: door, 1.1 m | Tola Bay | -5661.5 -1619.6 4.3 | `mint_door_40a_1m1_xx_b` |
| `0x3D48286C` | IAA Black Site: door, 1.1 m | Tola Bay | -5686.8 -1634.8 4.3 | `mint_door_40a_1m1_xx_b` |
| `0xFB6114ED` | IAA Black Site: door, 1.1 m | Tola Bay | -5667.7 -1628.4 4.3 | `mint_door_40a_1m1_xx_b` |
| `0x54040CE1` | Laboratory: door, 1 m | Tola Bay | -5731.9 -1523.5 -18.4 | `mint_door_40a_1m_xx_b` |
| `0x84D4EE82` | Laboratory: door, 1 m | Tola Bay | -5713.4 -1556.6 -18.4 | `mint_door_40a_1m_xx_b` |
| `0xD8D286E4` | Laboratory: door, 1 m | Tola Bay | -5729.9 -1523.5 -18.4 | `mint_door_40a_1m_xx_b` |
| `0xEB1DAB7A` | Laboratory: door, 1 m | Tola Bay | -5715.4 -1556.6 -18.4 | `mint_door_40a_1m_xx_b` |
| `0x2205B315` | Garage: cage door, animal, small | Tortoise Lake | -6658.7 823.3 2.3 | `prop_am_animal_cagedoor_small` |
| `0x33C9887E` | Garage: cage door, animal, small | Tortoise Lake | -6657.4 824.6 2.3 | `prop_am_animal_cagedoor_small` |
| `0xCE5EF8DF` | Garage: cage door, animal, small | Tortoise Lake | -6661.0 824.7 2.3 | `prop_am_animal_cagedoor_small` |
| `0xD613A23E` | Garage: cage door, animal, small | Tortoise Lake | -6659.9 825.6 2.3 | `prop_am_animal_cagedoor_small` |
| `0x34D3F9F3` | House: door, 1.1 m | Tortoise Lake | -6634.3 69.8 8.5 | `mint_door_26a_1m1_xx_b` |
| `0x71D1BA73` | House: door, 1.1 m | Tortoise Lake | -6534.4 13.2 7.2 | `mint_door_26a_1m1_xx_b` |
| `0xC834F443` | House: door, 1.1 m | Tortoise Lake | -6532.8 2.5 7.2 | `mint_door_26a_1m1_xx_b` |
| `0xD1790AB4` | House: door, 1.1 m | Tortoise Lake | -6634.3 80.7 8.5 | `mint_door_26a_1m1_xx_b` |
| `0x02FFE951` | Temner Technologies: door, house | Tortoise Lake | -6619.9 494.7 16.0 | `prop_am_door_res_16a_l` |
| `0x5E5763F4` | Station or terminal: door, 1 m | VCIA | -2319.6 -838.7 4.7 | `mint_door_40a_1m_st_b` |
| `0xEBE2FF09` | Station or terminal: door, 1 m | VCIA | -2321.6 -838.7 4.7 | `mint_door_40a_1m_st_b` |
| `0x0FC4DAAF` | Station or terminal: door, 1.1 m | VCIA | -2329.2 -810.4 5.9 | `mint_door_36a_1m1_to_r` |
| `0x3CDDFB98` | Station or terminal: door, 1.1 m | VCIA | -2329.9 -811.6 5.9 | `mint_door_36a_1m1_of_r` |
| `0x4AC0175C` | Station or terminal: door, 1.1 m | VCIA | -2331.8 -810.4 5.9 | `mint_door_36a_1m1_of_r` |
| `0x577BB0D3` | Station or terminal: door, 1.1 m | VCIA | -2341.5 -818.5 5.9 | `mint_door_36a_1m1_xx_b` |
| `0x0362A7D4` | Station or terminal: toilet stall, door | VCIA | -2424.8 -762.4 12.0 | `mint_toilet_stall_door_02a` |
| `0xDC315972` | Station or terminal: toilet stall, door | VCIA | -2425.8 -763.4 12.0 | `mint_toilet_stall_door_02a` |
| `0x287B2881` | Transport Security: door, 1.1 m | VCIA | -1855.4 -992.4 3.8 | `mint_door_30a_1m1_xx_b` |
| `0xB93287B7` | Transport Security: door, 1.1 m | VCIA | -1864.1 -982.9 3.8 | `mint_door_30a_1m1_st_b` |
| `0xCB07894E` | Transport Security: door, 1.1 m | VCIA | -1853.6 -996.7 7.5 | `mint_door_30a_1m1_of_r` |
| `0x0791B8E2` | VCIA Central Terminal: door, 1 m | VCIA | -2385.1 -759.4 10.0 | `mint_door_40a_1m_xx_b` |
| `0x296467AF` | VCIA Central Terminal: door, 1 m | VCIA | -2368.4 -774.5 -2.8 | `mint_door_36a_1m_xx_b` |
| `0x414DEDDB` | VCIA Central Terminal: door, 1 m | VCIA | -2344.3 -779.8 -2.8 | `mint_door_43b_1m_sc_b_r` |
| `0x47B39122` | VCIA Central Terminal: door, 1 m | VCIA | -2356.3 -758.9 -2.8 | `mint_door_40a_1m_xx_b` |
| `0x502628FB` | VCIA Central Terminal: door, 1 m | VCIA | -2359.3 -768.0 -2.8 | `mint_door_43b_1m_sc_b_l` |
| `0x5597C6F2` | VCIA Central Terminal: door, 1 m | VCIA | -2395.7 -763.7 10.0 | `mint_door_40a_1m_xx_b` |
| `0x648FB45E` | VCIA Central Terminal: door, 1 m | VCIA | -2344.3 -781.8 -2.8 | `mint_door_43b_1m_sc_b_l` |
| `0x64A046F2` | VCIA Central Terminal: door, 1 m | VCIA | -2357.3 -776.3 -2.8 | `mint_door_43a_1m_sc_b_r` |
| `0x70707A06` | VCIA Central Terminal: door, 1 m | VCIA | -2327.5 -788.5 -2.8 | `mint_door_40a_1m_xx_b` |
| `0x952E5415` | VCIA Central Terminal: door, 1 m | VCIA | -2383.1 -759.4 10.0 | `mint_door_40a_1m_xx_b` |
| `0xB7888B4E` | VCIA Central Terminal: door, 1 m | VCIA | -2397.7 -763.7 10.0 | `mint_door_40a_1m_xx_b` |
| `0xBB324571` | VCIA Central Terminal: door, 1 m | VCIA | -2332.5 -799.7 -2.8 | `mint_door_40a_1m_st_b` |
| `0xCBC3A030` | VCIA Central Terminal: door, 1 m | VCIA | -2357.3 -768.0 -2.8 | `mint_door_43b_1m_sc_b_r` |
| `0xD71CABF5` | VCIA Central Terminal: door, 1 m | VCIA | -2359.3 -776.3 -2.8 | `mint_door_43a_1m_sc_b_l` |
| `0xDA4DB658` | VCIA Central Terminal: door, 1 m | VCIA | -2356.3 -760.9 -2.8 | `mint_door_40a_1m_xx_b` |
| `0xDD0AD33D` | VCIA Central Terminal: door, 1 m | VCIA | -2327.5 -790.5 -2.8 | `mint_door_40a_1m_xx_b` |
| `0xDF97D413` | VCIA Central Terminal: door, 1 m | VCIA | -2366.4 -774.5 -2.8 | `mint_door_36a_1m_xx_b` |
| `0xE50E1994` | VCIA Central Terminal: door, 1 m | VCIA | -2334.5 -799.7 -2.8 | `mint_door_40a_1m_st_b` |
| `0x9646802B` | VCIA Central Terminal: door, 1.1 m | VCIA | -2352.9 -775.5 -2.8 | `mint_door_40a_1m1_ba_r` |
| `0xC820BBE6` | VCIA Central Terminal: door, 1.1 m | VCIA | -2347.4 -725.6 4.0 | `mint_door_40a_1m1_xx_b` |
| `0xEE787AF3` | VCIA Central Terminal: door, 1.1 m | VCIA | -2337.8 -704.8 4.0 | `mint_door_36a_1m1_of_l` |
| `0xFB30E285` | VCIA Central Terminal: door, 1.1 m | VCIA | -2343.9 -707.8 4.0 | `mint_door_40a_1m1_xx_b` |
| `0x45515FD9` | VCIA Central Terminal: vault door | VCIA | -2398.8 -770.9 -2.1 | `mint_door_vault_04a` |
| `0x70122C4E` | VCIA Central Terminal: vault door | VCIA | -2363.0 -770.3 -2.8 | `mint_door_vault_03a_r` |
| `0xDF440AA0` | VCIA Central Terminal: vault door | VCIA | -2363.0 -773.9 -2.8 | `mint_door_vault_03a_l` |
| `0x544B16C9` | Mansion: door, 1.1 m | Vespucci Island | 495.1 1215.3 5.9 | `mint_door_41a_1m1_xx_b` |
| `0x663DFF49` | Mansion: door, 1.1 m | Vespucci Island | 483.0 1213.6 5.9 | `mint_door_41b_1m1_fo_b` |
| `0x994117C8` | Mansion: door, 1.1 m | Vespucci Island | 492.1 1213.4 5.9 | `mint_door_41b_1m1_fo_b` |
| `0xF347F960` | Mansion: door, 1.1 m | Vespucci Island | 484.3 1209.0 5.9 | `mint_door_41a_1m1_xx_b` |
| `0x5ABF2A5B` | First Pointe: door, 1.1 m | Vice Beach | 1360.3 1381.3 11.3 | `mint_door_36a_1m1_xx_b` |
| `0x82994A7B` | First Pointe: door, 1.1 m | Vice Beach | 1354.1 1381.8 11.3 | `mint_door_26a_1m1_fr_b` |
| `0x1C3A7942` | ShoreFront: door, 1.1 m | Vice Beach | 1769.6 1167.1 3.1 | `mint_door_36a_1m1_to_l` |
| `0x52743AD3` | ShoreFront: door, 1.1 m | Vice Beach | 1787.9 1150.0 3.1 | `mint_door_36a_1m1_ba_l` |
| `0x621EFFE3` | ShoreFront: door, 1.1 m | Vice Beach | 1776.5 1167.1 3.1 | `mint_door_36a_1m1_fo_b` |
| `0x9131CAA2` | ShoreFront: door, 1.1 m | Vice Beach | 1778.4 1146.6 3.1 | `mint_door_18b_1m1_xx_b` |
| `0x941B3E27` | ShoreFront: door, 1.1 m | Vice Beach | 1773.9 1165.9 3.1 | `mint_door_18a_1m1_xx_b` |
| `0xB109B164` | ShoreFront: door, 1.1 m | Vice Beach | 1787.3 1158.7 3.1 | `mint_door_36a_1m1_of_l` |
| `0xB6013635` | ShoreFront: door, 1.1 m | Vice Beach | 1773.8 1162.0 3.1 | `mint_door_36a_1m1_ba_l` |
| `0xE31E12F5` | ShoreFront: door, 1.1 m | Vice Beach | 1771.8 1169.5 3.1 | `mint_door_18a_1m1_xx_b` |
| `0xE782B5A2` | ShoreFront: door, 1.1 m | Vice Beach | 1784.3 1166.1 3.1 | `mint_door_36a_1m1_of_r` |
| `0xEDA418A8` | ShoreFront: door, 1.1 m | Vice Beach | 1787.3 1152.3 3.1 | `mint_door_36a_1m1_to_r` |
| `0xF64DC477` | ShoreFront: door, 1.1 m | Vice Beach | 1789.0 1162.6 3.1 | `mint_door_36a_1m1_fo_b` |
| `0x91502606` | ShoreFront: door, reinforced | Vice Beach | 1785.2 1155.3 3.1 | `prop_am_ld_door_reinforced_01a_l` |
| `0xC0CEBA99` | ShoreFront: door, reinforced | Vice Beach | 1777.4 1162.0 3.1 | `prop_am_ld_door_reinforced_01a_l` |
| `0x609C7A49` | ShoreFront: vault door, 1.1 m | Vice Beach | 1787.6 1166.6 3.1 | `mint_door_vault_01b_1m1_r` |
| `0x8833403D` | Urban Edge: door, glass | Vice Beach | 1498.1 1339.9 2.8 | `prop_am_door_glass_01a_r` |
| `0xB3E197AD` | Urban Edge: door, glass | Vice Beach | 1498.3 1338.0 2.8 | `prop_am_door_glass_01a_l` |
| `0x13F81A92` | Albany Hotel: door, 1.1 m | Washington Beach | 1972.4 1819.2 16.1 | `mint_door_30a_1m1_fr_l` |
| `0x71A455A5` | Albany Hotel: door, 1.1 m | Washington Beach | 1984.6 1822.1 16.1 | `mint_door_30a_1m1_fr_l` |
| `0x7BEF6A3B` | Albany Hotel: door, 1.1 m | Washington Beach | 1990.9 1822.1 16.1 | `mint_door_30a_1m1_fr_l` |
| `0x95691D32` | Albany Hotel: door, 1.1 m | Washington Beach | 1993.6 1820.6 16.1 | `mint_door_30a_1m1_fr_r` |
| `0x9F2F30BE` | Albany Hotel: door, 1.1 m | Washington Beach | 1966.2 1819.2 16.1 | `mint_door_30a_1m1_fr_l` |
| `0xAAA547AA` | Albany Hotel: door, 1.1 m | Washington Beach | 1978.7 1819.2 16.1 | `mint_door_30a_1m1_fr_l` |
| `0xCE330EC5` | Albany Hotel: door, 1.1 m | Washington Beach | 1985.0 1819.2 16.1 | `mint_door_30a_1m1_fr_l` |
| `0xD868232F` | Albany Hotel: door, 1.1 m | Washington Beach | 1972.0 1822.1 16.1 | `mint_door_30a_1m1_fr_l` |
| `0xFBE8EA30` | Albany Hotel: door, 1.1 m | Washington Beach | 1978.3 1822.1 16.1 | `mint_door_30a_1m1_fr_l` |
| `0x0CA294D6` | Apartment building: door, 1.1 m | Washington Island | 1492.8 2647.0 125.9 | `mint_door_41a_1m1_st_b` |
| `0x7A9E1254` | Apartment building: door, 1.1 m | Washington Island | 1484.4 2623.5 125.9 | `mint_door_40a_1m1_st_b` |
| `0xAA372565` | Caliber Jewelry: door | Washington Island | 1542.8 2082.7 5.4 | `prop_am_door_comind_09a_l` |
| `0x9CF73A00` | Caliber Jewelry: door, glass | Washington Island | 1538.0 2081.1 8.6 | `prop_am_door_glass_01a_l` |
| `0xD0362079` | Caliber Jewelry: door, glass | Washington Island | 1537.0 2082.8 8.6 | `prop_am_door_glass_01a_r` |
| `0x171FE3D0` | Breakwater Yard: door, 1.1 m | Watson Bay | -5260.1 -3017.7 2.3 | `mint_door_40a_1m1_sr_r` |
| `0x3C9C42DD` | Breakwater Yard: door, 1.1 m | Watson Bay | -5267.6 -3006.2 2.3 | `mint_door_40a_1m1_sr_l` |
| `0xBB8E2CAE` | Breakwater Yard: door, 1.1 m | Watson Bay | -5275.2 -3007.2 2.3 | `mint_door_36a_1m1_of_l` |
| `0xE8E20755` | Breakwater Yard: door, 1.1 m | Watson Bay | -5271.0 -3015.2 2.3 | `mint_door_40a_1m1_sr_l` |
| `0xFF74DDF8` | Breakwater Yard: door, 1.1 m | Watson Bay | -5259.2 -3022.7 2.3 | `mint_door_07a_1m1_xx_b` |
| `0xFC1ADA1E` | Globe Oil + Randy's: door, 1.1 m | Watson Bay | -4842.4 -3373.6 2.2 | `mint_door_36a_1m1_ba_r` |
| `0xDD359678` | Jim's Mini Mart: door, 1.1 m | Watson Bay | -5147.4 -3188.7 2.5 | `mint_door_36a_1m1_ba_l` |
| `0xCE5BB1FD` | Jim's Mini Mart: door, shop | Watson Bay | -5147.4 -3191.8 2.5 | `prop_am_door_shop_secure_01a_l` |
| `0x6CBBA7C2` | ShoreFront: door, 1.1 m | Watson Bay | -5056.6 -3284.1 2.2 | `mint_door_36a_1m1_of_l` |
| `0x9720C73A` | ShoreFront: vault door, 1.1 m | Watson Bay | -5052.9 -3284.4 2.2 | `mint_door_vault_01b_1m1_r` |
| `0x0F18DEA2` | Watson Bay Safehouse: door, 1.1 m | Watson Bay | -4585.2 -2933.8 5.2 | `mint_door_31a_1m1_xx_b` |
| `0x048D9B03` | National Coast Guard: door, 1 m | Waxman Island | 1084.9 -27.2 4.0 | `mint_door_36a_1m_st_b` |
| `0x05638B31` | National Coast Guard: door, 1 m | Waxman Island | 1088.9 -17.6 4.0 | `mint_door_40a_1m_xx_b` |
| `0x0D085D53` | National Coast Guard: door, 1 m | Waxman Island | 1097.6 -47.0 4.0 | `mint_door_36a_1m_sr_r` |
| `0x1F012814` | National Coast Guard: door, 1 m | Waxman Island | 1097.9 -39.6 4.0 | `mint_door_36a_1m_xx_b` |
| `0x2E314D93` | National Coast Guard: door, 1 m | Waxman Island | 1088.9 -36.8 4.0 | `mint_door_36a_1m_st_b` |
| `0x2F3821DA` | National Coast Guard: door, 1 m | Waxman Island | 1096.7 -45.2 4.0 | `mint_door_36a_1m_sr_l` |
| `0x413482DA` | National Coast Guard: door, 1 m | Waxman Island | 1090.7 -16.6 4.0 | `mint_door_40a_1m_xx_b` |
| `0x876F2563` | National Coast Guard: door, 1 m | Waxman Island | 1089.6 -22.5 4.0 | `mint_door_36a_1m_ut_l` |
| `0xA9CB40D9` | National Coast Guard: door, 1 m | Waxman Island | 1084.0 -25.4 4.0 | `mint_door_36a_1m_st_b` |
| `0xAA183E4C` | National Coast Guard: door, 1 m | Waxman Island | 1096.1 -40.5 4.0 | `mint_door_36a_1m_xx_b` |
| `0xB71C001D` | National Coast Guard: door, 1 m | Waxman Island | 1088.0 -35.1 4.0 | `mint_door_36a_1m_st_b` |
| `0xF4BBFB5C` | National Coast Guard: door, 1 m | Waxman Island | 1090.5 -24.3 4.0 | `mint_door_36a_1m_ut_r` |
| `0x116533D5` | National Coast Guard: door, 1.1 m | Waxman Island | 1074.2 -11.7 4.0 | `mint_door_36a_1m1_of_l` |
| `0x204A527C` | National Coast Guard: door, 1.1 m | Waxman Island | 1083.4 -30.6 4.0 | `mint_door_36a_1m1_st_b` |
| `0x2C0569F2` | National Coast Guard: door, 1.1 m | Waxman Island | 1081.0 -21.7 4.0 | `mint_door_36a_1m1_ba_l` |
| `0x8B33A7CB` | National Coast Guard: door, 1.1 m | Waxman Island | 1085.6 -34.9 7.0 | `mint_door_36a_1m1_st_b` |
| `0x9B25A680` | National Coast Guard: door, 1.1 m | Waxman Island | 1082.4 -22.4 4.0 | `mint_door_36a_1m1_to_l` |
| `0xA9516488` | National Coast Guard: door, 1.1 m | Waxman Island | 1085.6 -34.9 4.0 | `mint_door_36a_1m1_st_b` |
| `0xAB86C742` | National Coast Guard: door, 1.1 m | Waxman Island | 1089.9 -38.8 4.0 | `mint_door_36a_1m1_sr_l` |
| `0x17C4EC54` | Port VC Terminal: door, 1 m | Waxman Island | 244.0 -332.1 4.0 | `mint_door_36a_1m_sr_r` |
| `0x3CA27828` | Port VC Terminal: door, 1 m | Waxman Island | 245.0 -328.6 4.0 | `mint_door_36a_1m_sr_l` |
| `0x3E8AEBE1` | Port VC Terminal: door, 1 m | Waxman Island | 235.9 -329.9 4.0 | `mint_door_36a_1m_sr_r` |
| `0x5F303D43` | Port VC Terminal: door, 1 m | Waxman Island | 246.9 -329.1 4.0 | `mint_door_36a_1m_sr_r` |
| `0x5FB62E37` | Port VC Terminal: door, 1 m | Waxman Island | 237.9 -330.4 4.0 | `mint_door_36a_1m_sr_l` |
| `0x663C4A3B` | Port VC Terminal: door, 1 m | Waxman Island | 238.8 -326.9 4.0 | `mint_door_36a_1m_sr_r` |
| `0xD4CBA75C` | Port VC Terminal: door, 1 m | Waxman Island | 236.9 -326.4 4.0 | `mint_door_36a_1m_sr_l` |
| `0xEEFCDF02` | Port VC Terminal: door, 1 m | Waxman Island | 246.0 -332.6 4.0 | `mint_door_36a_1m_sr_l` |
| `0x609B0823` | Port VC Terminal: door, 1.1 m | Waxman Island | 250.8 -319.9 4.0 | `mint_door_36a_1m1_sr_l` |
| `0x72B7AFBA` | Port VC Terminal: door, 1.1 m | Waxman Island | 380.3 -367.0 4.0 | `mint_door_36a_1m1_of_l` |
| `0xA523801B` | Port VC Terminal: door, 1.1 m | Waxman Island | 381.9 -373.8 4.0 | `mint_door_36a_1m1_sr_l` |
| `0x05C8AF2D` | Ship: door, 1.1 m | Waxman Island | 238.5 -270.5 6.5 | `mint_door_40a_1m1_st_b` |
| `0x1767C8F2` | Radio Station: door | Wild Hog Point | -7495.7 3269.5 36.0 | `prop_am_door_comind_10b_l` |

## Outside

| Door | What it is | Near | Place | Model |
|---|---|---|---|---|
| `0x257052F1` | Ambrosia: barrier, train | Ambrosia | -3039.2 4382.6 22.8 | `prop_am_barrier_train_01a` |
| `0x9909965E` | Ambrosia: barrier, train | Ambrosia | -3049.5 4362.5 23.2 | `prop_am_barrier_train_01b` |
| `0x0DCF3643` | Ambrosia: door | Ambrosia | -2030.1 3906.6 24.5 | `prop_am_door_comind_01a_r` |
| `0x273438A3` | Ambrosia: door | Ambrosia | -2783.5 4063.7 22.7 | `prop_am_door_comind_06a_l` |
| `0x359C453D` | Ambrosia: door | Ambrosia | -2788.3 4055.0 22.7 | `prop_am_door_comind_05a_l` |
| `0x48BD63D8` | Ambrosia: door | Ambrosia | -2896.2 3717.7 17.1 | `prop_am_door_comind_07a_l` |
| `0x57539C3B` | Ambrosia: door | Ambrosia | -2963.5 3406.2 14.7 | `prop_am_door_comind_02a_l` |
| `0x6221FC50` | Ambrosia: door | Ambrosia | -2699.0 4326.5 22.2 | `prop_am_door_ky35_01a_r` |
| `0x78DD6D41` | Ambrosia: door | Ambrosia | -2023.8 3917.7 24.5 | `prop_am_door_comind_01a_l` |
| `0x8AD1E2E6` | Ambrosia: door | Ambrosia | -2033.1 3898.1 24.4 | `prop_am_door_comind_10b_r` |
| `0x98A2BCA8` | Ambrosia: door | Ambrosia | -3033.3 3523.4 19.8 | `prop_am_door_comind_06a_r` |
| `0xB33CB8D9` | Ambrosia: door | Ambrosia | -2895.2 3719.3 17.1 | `prop_am_door_comind_07a_r` |
| `0xB437EF27` | Ambrosia: door | Ambrosia | -2048.2 3789.5 24.9 | `prop_am_door_nm01_01a_l` |
| `0x0DCF92D5` | Ambrosia: door, commercial | Ambrosia | -2022.4 3900.6 25.1 | `prop_am_door_com_25a_r` |
| `0x23C1BE45` | Ambrosia: door, commercial | Ambrosia | -2973.2 4640.6 27.9 | `prop_am_door_com_09a_l` |
| `0x1598B1EB` | Ambrosia: door, commercial, narrow | Ambrosia | -2917.4 4487.0 22.5 | `prop_am_door_com_07a_nrrw_l` |
| `0x406D0797` | Ambrosia: door, commercial, narrow | Ambrosia | -2916.8 4488.5 22.5 | `prop_am_door_com_07a_nrrw_r` |
| `0x2D6D987C` | Ambrosia: door, food truck | Ambrosia | -2981.4 4610.6 23.9 | `prop_am_door_billy_foodtruck_01a_l` |
| `0x0184511C` | Ambrosia: door, house | Ambrosia | -3215.5 4244.9 27.4 | `prop_am_door_res_07a_l` |
| `0x0BC1BE34` | Ambrosia: door, house | Ambrosia | -2584.0 4245.5 22.2 | `prop_am_door_res_01a_l` |
| `0x0D515FA7` | Ambrosia: door, house | Ambrosia | -2640.4 4350.5 22.2 | `prop_am_door_res_01a_r` |
| `0x0D640E3F` | Ambrosia: door, house | Ambrosia | -2806.8 4514.1 22.9 | `prop_am_door_res_07a_r` |
| `0x1822BA29` | Ambrosia: door, house | Ambrosia | -3592.9 3988.8 49.5 | `prop_am_door_res_07a_l` |
| `0x2588537C` | Ambrosia: door, house | Ambrosia | -2633.8 4361.0 22.2 | `prop_am_door_res_01a_r` |
| `0x25A83D93` | Ambrosia: door, house | Ambrosia | -3246.9 4084.7 29.0 | `prop_am_door_res_01a_r` |
| `0x2FEE688C` | Ambrosia: door, house | Ambrosia | -2628.5 4354.3 22.2 | `prop_am_door_res_03b_r` |
| `0x3BB57FD6` | Ambrosia: door, house | Ambrosia | -2630.7 4358.6 22.2 | `prop_am_door_res_03b_r` |
| `0x40A9925F` | Ambrosia: door, house | Ambrosia | -2571.5 4248.3 22.2 | `prop_am_door_res_02a_r` |
| `0x525B35C2` | Ambrosia: door, house | Ambrosia | -2575.2 4250.0 22.2 | `prop_am_door_res_01a_r` |
| `0x63745DC5` | Ambrosia: door, house | Ambrosia | -2692.7 4294.9 22.3 | `prop_am_door_res_02a_r` |
| `0xAE966E37` | Ambrosia: door, house | Ambrosia | -2569.2 4244.1 22.2 | `prop_am_door_res_02a_l` |
| `0xB3A0A735` | Ambrosia: door, house | Ambrosia | -2587.2 4091.6 22.2 | `prop_am_door_res_01a_r` |
| `0xBB953C30` | Ambrosia: door, house | Ambrosia | -2580.9 4102.4 22.2 | `prop_am_door_res_01a_r` |
| `0xC239A82A` | Ambrosia: door, house | Ambrosia | -3163.4 4042.8 26.0 | `prop_am_door_res_04a_l` |
| `0xC45BE319` | Ambrosia: door, house | Ambrosia | -3078.9 4132.0 24.2 | `prop_am_door_res_01a_r` |
| `0xC5113940` | Ambrosia: door, house | Ambrosia | -2686.0 4305.4 22.3 | `prop_am_door_res_01a_r` |
| `0xC5A9CB47` | Ambrosia: door, house | Ambrosia | -2591.2 4093.4 22.2 | `prop_am_door_res_01a_l` |
| `0xCB61D8F3` | Ambrosia: door, house | Ambrosia | -3178.1 3752.3 23.8 | `prop_am_door_res_04a_l` |
| `0xD76B6ECA` | Ambrosia: door, house | Ambrosia | -2593.6 4097.6 22.2 | `prop_am_door_res_02a_r` |
| `0xE77654E3` | Ambrosia: door, house | Ambrosia | -3257.9 4079.2 29.0 | `prop_am_door_res_02a_l` |
| `0xB213D476` | Ambrosia: door, reinforced | Ambrosia | -2769.3 4386.0 22.3 | `prop_am_ld_door_reinforced_01a_l` |
| `0x9E7F9781` | Ambrosia: door, trailer, truck | Ambrosia | -3168.5 4044.9 26.0 | `prop_am_door_trailer_truck_01a_r` |
| `0x0F73927A` | Ambrosia: garage door, 3.5 × 3 m | Ambrosia | -3084.2 4142.4 27.2 | `prop_am_door_gar_03a_3m5x3mx4m5_break` |
| `0x2235E8CB` | Ambrosia: gate | Ambrosia | -2840.1 4595.2 22.8 | `prop_am_gate_swing_02a` |
| `0x4CA91C40` | Ambrosia: gate | Ambrosia | -2867.1 4544.6 23.0 | `prop_am_gate_swing_02a` |
| `0x527F27EC` | Ambrosia: gate | Ambrosia | -2968.0 4580.3 24.0 | `prop_am_gate_swing_02a` |
| `0x5D3C987F` | Ambrosia: gate | Ambrosia | -2017.3 3926.4 24.4 | `prop_am_gate_finalchap_01a_r` |
| `0xE0552A85` | Ambrosia: gate | Ambrosia | -3016.4 4610.1 23.2 | `prop_am_gate_swing_02a` |
| `0xEC2D55BB` | Ambrosia: gate | Ambrosia | -2020.4 3921.4 24.5 | `prop_am_gate_finalchap_01a_l` |
| `0x509E6645` | Ambrosia: gate, wire fence | Ambrosia | -2179.4 3990.2 27.2 | `prop_am_gate_fencewire_01c` |
| `0x74AE9A21` | Ambrosia: gate, wire fence | Ambrosia | -3012.7 4873.4 23.2 | `prop_am_gate_fencewire_01a` |
| `0xB6F732F9` | Ambrosia: gate, wire fence | Ambrosia | -2180.9 3981.9 27.2 | `prop_am_gate_fencewire_01c` |
| `0xC6703DAF` | Ambrosia: gate, wire fence | Ambrosia | -3013.4 4865.3 23.2 | `prop_am_gate_fencewire_01a` |
| `0x57341912` | Balsero: barrier, bridge | Balsero | -1858.3 1005.4 13.1 | `prop_am_barrier_bridge_01a_l` |
| `0x68216290` | Balsero: barrier, bridge | Balsero | -1931.0 1017.6 13.2 | `prop_am_barrier_bridge_01a_l` |
| `0x7D605051` | Balsero: barrier, bridge | Balsero | -1918.5 989.2 13.1 | `prop_am_barrier_bridge_01a_r` |
| `0xC33D265B` | Balsero: barrier, bridge | Balsero | -1859.4 1037.1 13.1 | `prop_am_barrier_bridge_01a_r` |
| `0x37DDE311` | Balsero: door | Balsero | -2622.7 833.3 2.5 | `prop_am_door_comind_07a_l` |
| `0x65C941B8` | Balsero: door | Balsero | -2604.9 1393.7 7.6 | `prop_am_door_comind_04a_l` |
| `0x67214193` | Balsero: door | Balsero | -2623.9 835.0 2.5 | `prop_am_door_comind_07a_r` |
| `0x6E93C25A` | Balsero: door | Balsero | -2336.4 688.2 3.3 | `prop_am_door_comind_02a_r` |
| `0x9818EB0D` | Balsero: door | Balsero | -2635.8 852.0 2.5 | `prop_am_door_nm01_01a_l` |
| `0xF82B62BD` | Balsero: door | Balsero | -2628.6 841.8 2.5 | `prop_am_door_nm01_01a_l` |
| `0x677737C5` | Balsero: door, commercial | Balsero | -2641.6 826.2 2.5 | `prop_am_door_com_03b_r` |
| `0xCAD27E76` | Balsero: door, commercial | Balsero | -2642.8 827.8 2.5 | `prop_am_door_com_03b_l` |
| `0xCEC29BDF` | Balsero: door, commercial | Balsero | -2640.2 824.1 2.5 | `prop_am_door_com_03b_r` |
| `0xEF3FDCD9` | Balsero: door, commercial | Balsero | -2641.3 825.7 2.5 | `prop_am_door_com_03b_l` |
| `0x8F491CC2` | Balsero: door, trailer, truck | Balsero | -2675.4 546.6 3.0 | `prop_am_door_trailer_truck_01a_l` |
| `0xB9737116` | Balsero: door, trailer, truck | Balsero | -2678.9 540.0 3.0 | `prop_am_door_trailer_truck_01a_l` |
| `0x63BA218F` | Balsero: gate | Balsero | -1913.4 966.6 4.6 | `prop_am_gate_compound_02b_r` |
| `0xA4A4C5EB` | Balsero: gate | Balsero | -1907.6 973.6 4.6 | `prop_am_gate_compound_02b_l` |
| `0x3ABC4EE4` | Balsero: gate, wire fence | Balsero | -1915.4 1583.2 2.6 | `prop_am_gate_fencewire_01c` |
| `0xA4BAA2E7` | Balsero: gate, wire fence | Balsero | -1917.7 1575.0 2.5 | `prop_am_gate_fencewire_01c` |
| `0x2BA682FA` | Bayside: door | Bayside | -380.6 1285.8 2.1 | `prop_am_door_comind_01a_r` |
| `0x00FA0186` | Bayside: door, commercial | Bayside | -439.4 1619.2 3.0 | `prop_am_door_com_03a_l` |
| `0x091B67A5` | Bayside: door, commercial | Bayside | -428.7 1631.1 3.0 | `prop_am_door_com_03a_l` |
| `0x2746EC27` | Bayside: door, commercial | Bayside | -349.1 1613.9 1.9 | `prop_am_door_com_03b_r` |
| `0x5BCB74CF` | Bayside: door, commercial | Bayside | -467.0 1233.1 2.9 | `prop_am_door_com_03b_r` |
| `0x5C088D1E` | Bayside: door, commercial | Bayside | -429.7 1629.4 3.0 | `prop_am_door_com_03a_r` |
| `0x5E9A3C01` | Bayside: door, commercial | Bayside | -351.0 1618.0 1.9 | `prop_am_door_com_03b_r` |
| `0x6DA35AD7` | Bayside: door, commercial | Bayside | -440.4 1617.5 3.0 | `prop_am_door_com_03a_r` |
| `0x8AA9F851` | Bayside: door, commercial | Bayside | -431.7 1625.9 3.0 | `prop_am_door_com_03a_r` |
| `0x8CD39883` | Bayside: door, commercial | Bayside | -349.8 1616.4 1.9 | `prop_am_door_com_03b_l` |
| `0xB547082D` | Bayside: door, commercial | Bayside | -349.3 1611.9 1.9 | `prop_am_door_com_03b_l` |
| `0xCB5B53F1` | Bayside: door, commercial | Bayside | -467.2 1231.1 2.9 | `prop_am_door_com_03b_l` |
| `0xF95155A2` | Bayside: door, commercial | Bayside | -430.7 1627.6 3.0 | `prop_am_door_com_03a_l` |
| `0x1E0A90EE` | Bayside: door, house | Bayside | -479.5 1234.6 2.9 | `prop_am_door_res_07a_l` |
| `0x452193E5` | Bayside: door, house | Bayside | -466.8 1237.2 2.9 | `prop_am_door_res_07a_l` |
| `0xE0DB08CF` | Bayside: door, house | Bayside | -482.2 1224.0 2.9 | `prop_am_door_res_07a_l` |
| `0xF8350D38` | Bayside: door, house | Bayside | -475.9 1233.8 27.0 | `prop_am_door_res_07a_l` |
| `0x0A0CBCAF` | Bayside: gate | Bayside | -488.7 1384.9 2.0 | `prop_am_gate_swing_02a` |
| `0x77E8185C` | Bayside: gate | Bayside | -489.4 1384.3 2.0 | `prop_am_gate_swing_02a` |
| `0xB563B491` | Bayside: gate | Bayside | -425.3 1446.5 2.0 | `prop_am_gate_compound_02b_r` |
| `0xDA596F6F` | Bayside: gate | Bayside | -465.1 1354.8 2.0 | `prop_am_gate_compound_02b_l` |
| `0xE25D8E90` | Bayside: gate | Bayside | -422.7 1455.2 2.0 | `prop_am_gate_compound_02b_l` |
| `0xEBB5120A` | Bayside: gate | Bayside | -458.7 1361.2 2.0 | `prop_am_gate_compound_02b_r` |
| `0x1E0E292A` | Bayside: gate, wire fence | Bayside | -546.2 1345.4 2.1 | `prop_am_gate_fencewire_01a` |
| `0x74204CA7` | Bayside: gate, wire fence | Bayside | -609.3 1269.1 2.0 | `prop_am_gate_fencewire_01d_l` |
| `0x8441758F` | Bayside: gate, wire fence | Bayside | -550.8 1352.1 2.1 | `prop_am_gate_fencewire_01a` |
| `0xABEB4432` | Bayside: gate, wire fence | Bayside | -516.5 1438.3 1.9 | `prop_am_gate_fencewire_01a` |
| `0xCA2378A8` | Bayside: gate, wire fence | Bayside | -611.8 1266.0 2.0 | `prop_am_gate_fencewire_01d_r` |
| `0xECB74615` | Bayside: gate, wire fence | Bayside | -510.7 1443.9 2.0 | `prop_am_gate_fencewire_01a` |
| `0x09C9531E` | Belpoint: door | Belpoint | -10314.6 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0x13EC3491` | Belpoint: door | Belpoint | -10027.5 -2820.9 33.4 | `prop_am_door_comind_07a_l` |
| `0x1FB27EF0` | Belpoint: door | Belpoint | -10313.1 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0x2D451A15` | Belpoint: door | Belpoint | -10311.5 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0x77445F05` | Belpoint: door | Belpoint | -9943.8 -2800.2 10.2 | `prop_am_door_comind_07a_l` |
| `0xB6E7AD5C` | Belpoint: door | Belpoint | -10309.8 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0xC59E4AC9` | Belpoint: door | Belpoint | -10308.3 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0xDA6C7465` | Belpoint: door | Belpoint | -10306.6 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0xDC89352F` | Belpoint: door | Belpoint | -9944.4 -2823.4 5.6 | `prop_am_door_metalbunker_01a_r` |
| `0xFBFFB78B` | Belpoint: door | Belpoint | -10316.3 -2816.1 10.1 | `prop_am_door_comind_01a_r` |
| `0x4D033A4E` | Belpoint: door, house | Belpoint | -9982.0 -2866.0 5.2 | `prop_am_door_res_17a_r` |
| `0x627A653C` | Belpoint: door, house | Belpoint | -9990.5 -2861.0 5.2 | `prop_am_door_res_17a_r` |
| `0x802B0174` | Belpoint: door, house | Belpoint | -10044.3 -2765.7 29.0 | `prop_am_door_res_17a_l` |
| `0x06271B86` | Belpoint: door, peach, house | Belpoint | -9816.8 -2860.3 6.3 | `prop_am_door_peach_orc_house_01a_l` |
| `0x873F597C` | Belpoint: door, peach, house | Belpoint | -10133.8 -2876.6 1.0 | `prop_am_door_peach_orc_house_01a_l` |
| `0xF7777E23` | Belpoint: door, peach, house | Belpoint | -9824.4 -2854.9 6.3 | `prop_am_door_peach_orc_house_01a_l` |
| `0x8CF80F67` | Belville: chain-link gate | Belville | -1016.0 2885.0 9.9 | `prop_am_gate_fencechainlink_01d` |
| `0xD6572224` | Belville: chain-link gate | Belville | -1027.6 2883.0 9.9 | `prop_am_gate_fencechainlink_01d` |
| `0x08007697` | Belville: door | Belville | -1408.6 2523.7 13.7 | `prop_am_door_comind_06a_r` |
| `0x108D8167` | Belville: door | Belville | -999.7 2965.4 11.1 | `prop_am_door_comind_02a_l` |
| `0x2C6E03AE` | Belville: door | Belville | -1034.5 2929.5 11.1 | `prop_am_door_comind_07a_r` |
| `0x560656DE` | Belville: door | Belville | -1036.5 2929.2 11.1 | `prop_am_door_comind_07a_l` |
| `0x62ECCADC` | Belville: door | Belville | -1005.7 2922.2 11.1 | `prop_am_door_comind_06a_l` |
| `0x9C24B0A4` | Belville: door | Belville | -1423.0 2529.5 13.7 | `prop_am_door_comind_06a_r` |
| `0x9C628009` | Belville: door | Belville | -1194.7 3736.0 34.5 | `prop_am_door_comind_04a_l` |
| `0xB304BF39` | Belville: door | Belville | -1176.3 3736.0 34.5 | `prop_am_door_comind_04a_r` |
| `0xC569C4B5` | Belville: door | Belville | -979.2 2921.6 10.5 | `prop_am_door_comind_06a_l` |
| `0x06BB2B5B` | Belville: door, house | Belville | -1457.2 2751.6 10.5 | `prop_am_door_res_02a_r` |
| `0x2BC97C24` | Belville: door, house | Belville | -1416.2 3001.9 13.8 | `prop_am_door_res_02a_l` |
| `0x2D5E0A40` | Belville: door, house | Belville | -1436.7 2999.4 14.2 | `prop_am_door_res_01a_l` |
| `0x406F7EE6` | Belville: door, house | Belville | -1439.7 3003.6 14.2 | `prop_am_door_res_02a_r` |
| `0x52D22F49` | Belville: door, house | Belville | -1417.2 3366.7 32.7 | `prop_am_door_res_10a_l` |
| `0x539BCBC8` | Belville: door, house | Belville | -1411.5 3003.0 13.8 | `prop_am_door_res_02a_r` |
| `0x5CF9D45C` | Belville: door, house | Belville | -1473.2 2750.5 10.5 | `prop_am_door_res_01a_r` |
| `0x7AD158B1` | Belville: door, house | Belville | -1444.7 2999.7 14.2 | `prop_am_door_res_12b_l` |
| `0x8D1A7D4F` | Belville: door, house | Belville | -1447.3 2999.7 14.2 | `prop_am_door_res_12b_r` |
| `0x926BB382` | Belville: door, house | Belville | -1419.5 2999.4 13.8 | `prop_am_door_res_02a_l` |
| `0xAB7F2A05` | Belville: door, house | Belville | -1419.8 2989.5 13.8 | `prop_am_door_res_01a_l` |
| `0xBDB44DB2` | Belville: door, house | Belville | -1399.1 2803.3 13.9 | `prop_am_door_res_03b_r` |
| `0xD295CF60` | Belville: door, house | Belville | -1444.8 2988.0 14.2 | `prop_am_door_res_01a_l` |
| `0xE13E5E7A` | Belville: door, house | Belville | -1417.9 3368.6 32.7 | `prop_am_door_res_10a_r` |
| `0x08DFE11C` | Belville: door, house, hangar, 16.5 × 5 m | Belville | -1621.6 3303.9 27.7 | `prop_am_door_res_hangar_01a_16m5x5m` |
| `0xA4BCC9EC` | Belville: door, reinforced | Belville | -1379.3 2789.8 9.8 | `prop_am_ld_door_reinforced_01a_r` |
| `0x3BE9514B` | Belville: gate | Belville | -1656.0 3077.2 21.0 | `prop_am_gate_nb_lel02_01a_r` |
| `0x501B2E1E` | Belville: gate | Belville | -1273.6 3334.5 26.2 | `prop_am_gate_nb_lel02_01a_r` |
| `0x69C32D02` | Belville: gate | Belville | -1658.0 3071.5 21.0 | `prop_am_gate_nb_lel02_01a_l` |
| `0xC7161C12` | Belville: gate | Belville | -1274.6 3328.6 26.2 | `prop_am_gate_nb_lel02_01a_r` |
| `0xFC5E8C43` | Belville: gate, fence, wire | Belville | -1250.7 3713.7 34.5 | `prop_am_gate_fence_wire_03a_l` |
| `0x6B126B27` | Big Pine: door | Big Pine | -5419.8 -1091.9 47.8 | `prop_am_door_comind_09a_r` |
| `0x82A24462` | Big Pine: door | Big Pine | -5325.4 -1169.8 60.7 | `prop_am_door_comind_09a_r` |
| `0x62D787B2` | Big Pine: door, swimming pool | Big Pine | -5108.8 -1791.5 6.3 | `prop_am_door_swimmingpool_01a_l` |
| `0x9750F268` | Big Pine: gate | Big Pine | -5280.1 -1288.7 36.5 | `prop_am_gate_compound_02b_l_nc` |
| `0xFEFBC1B0` | Big Pine: gate | Big Pine | -5267.8 -1290.0 36.5 | `prop_am_gate_compound_02b_r_nc` |
| `0x34709F87` | Big Pine: gate, farm | Big Pine | -5139.3 -1785.0 5.8 | `prop_am_gate_farm_04a` |
| `0x73E91E6B` | Big Pine: gate, farm | Big Pine | -5026.9 -1739.7 3.0 | `prop_am_gate_farm_04a` |
| `0xB73E3D3E` | Big Pine: gate, farm | Big Pine | -5021.0 -1743.6 3.1 | `prop_am_gate_farm_04a` |
| `0x29A69332` | Bluegrass: chain-link gate | Bluegrass | -2520.4 -2342.0 2.2 | `prop_am_gate_fencechainlink_06a` |
| `0x3BE537AF` | Bluegrass: chain-link gate | Bluegrass | -2522.1 -2336.2 2.2 | `prop_am_gate_fencechainlink_06a` |
| `0x36B6DD19` | Bluegrass: door, house | Bluegrass | -2393.4 -2550.7 2.9 | `prop_am_door_res_01a_l` |
| `0x7A4993B5` | Bluegrass: gate | Bluegrass | -3522.8 -1987.1 2.6 | `prop_am_gate_compound_02b_l` |
| `0xEBF97713` | Bluegrass: gate | Bluegrass | -3514.8 -1991.5 2.6 | `prop_am_gate_compound_02b_r` |
| `0x01D959E1` | Bluegrass: gate, farm | Bluegrass | -2421.3 -2648.3 5.8 | `prop_am_gate_farm_01c` |
| `0x33CDFC5F` | Bluegrass: gate, farm | Bluegrass | -3308.4 -1961.5 2.9 | `prop_am_gate_farm_04a` |
| `0x3DD5EFAB` | Bluegrass: gate, farm | Bluegrass | -3321.7 -1962.0 3.1 | `prop_am_gate_farm_04a` |
| `0xA101E0C5` | Bluegrass: gate, farm | Bluegrass | -2658.3 -2452.4 2.3 | `prop_am_gate_farm_01c` |
| `0xC697063C` | Bluegrass: gate, farm | Bluegrass | -2597.2 -1750.5 2.4 | `prop_am_gate_farm_04a` |
| `0xD166C13E` | Bluegrass: gate, farm | Bluegrass | -2548.4 -2566.5 2.3 | `prop_am_gate_farm_01c` |
| `0x203ECD70` | Bluegrass: gate, security | Bluegrass | -2508.6 -1624.1 2.9 | `prop_am_gate_security_06a` |
| `0x2E7069D3` | Bluegrass: gate, security | Bluegrass | -2532.5 -1631.4 2.9 | `prop_am_gate_security_06a` |
| `0x41FE10F2` | Bluegrass: gate, security | Bluegrass | -2503.4 -1600.7 2.9 | `prop_am_gate_security_06a` |
| `0x7D2B874C` | Bluegrass: gate, security | Bluegrass | -2544.7 -1591.5 2.9 | `prop_am_gate_security_06a` |
| `0xC3A29439` | Bluegrass: gate, security | Bluegrass | -2520.8 -1584.2 2.9 | `prop_am_gate_security_06a` |
| `0xFEE18AB6` | Bluegrass: gate, security | Bluegrass | -2550.0 -1614.9 2.9 | `prop_am_gate_security_06a` |
| `0x24AA0D3A` | Bobcat Key: door | Bobcat Key | -6003.0 -2447.7 1.3 | `prop_am_door_comind_06a_l` |
| `0x3A9BB273` | Bobcat Key: door | Bobcat Key | -6025.5 -2454.8 1.3 | `prop_am_door_comind_06a_l` |
| `0x4ECEC656` | Bobcat Key: door | Bobcat Key | -5922.5 -2436.3 1.7 | `prop_am_door_ky35_01a_l` |
| `0x22509F20` | Bobcat Key: door, hangar | Bobcat Key | -5924.0 -2376.6 1.6 | `prop_am_door_tr_mari_hangar_01a_r` |
| `0x3511C4A2` | Bobcat Key: door, hangar | Bobcat Key | -5913.6 -2392.1 1.6 | `prop_am_door_tr_mari_hangar_01a_l` |
| `0x92B9EA22` | Bobcat Key: door, hangar | Bobcat Key | -5890.0 -2464.0 1.7 | `prop_am_door_tr_mari_hangar_02a_l` |
| `0xC119682F` | Bobcat Key: door, hangar | Bobcat Key | -5900.0 -2449.1 1.7 | `prop_am_door_tr_mari_hangar_02a_r` |
| `0xD60D3980` | Bobcat Key: door, industrial, 16.3 × 5.9 m | Bobcat Key | -6031.5 -2445.1 1.3 | `prop_am_door_ind_01a_16m3x5m9x7m5` |
| `0xB4967085` | Bonanza: door, barn | Bonanza | -4004.7 8296.7 51.5 | `prop_am_door_barn_02a_r` |
| `0xE38A955C` | Bonanza: door, barn | Bonanza | -4006.9 8293.9 51.5 | `prop_am_door_barn_02a_l` |
| `0x2CF37888` | Bonanza: door, house | Bonanza | -4004.6 8298.4 51.5 | `prop_am_door_res_16a_l` |
| `0x40926852` | Boone Speedway: door | Boone Speedway | -3288.6 -2953.0 8.5 | `prop_am_door_comind_01a_l` |
| `0xA9791B16` | Boone Speedway: door, commercial | Boone Speedway | -3275.7 -2944.0 7.9 | `prop_am_door_com_03e_l` |
| `0xA03B8E39` | Boone Speedway: gate, security | Boone Speedway | -3012.9 -4112.7 1.9 | `prop_am_gate_security_06a` |
| `0x37CF1BBF` | Boone Speedway: gate, yard | Boone Speedway | -2927.6 -3399.3 6.2 | `prop_am_gate_yard_03b_l` |
| `0x4AA68BB8` | Breakwater Quarry: door | Breakwater Quarry | -3754.9 -995.3 23.4 | `prop_am_door_comind_12a_l` |
| `0x63D22386` | Buckskin Swamp: door | Buckskin Swamp | -3882.5 708.4 4.1 | `prop_am_door_comind_01a_l` |
| `0x31F8EB6D` | Capri: door | Capri | -6932.3 288.0 13.3 | `prop_am_door_comind_06a_r` |
| `0x43CC817D` | Capri: door | Capri | -6990.6 215.2 18.0 | `prop_am_door_ky35_01a_r` |
| `0x76696097` | Capri: door | Capri | -6847.3 176.0 18.1 | `prop_am_door_tw4_26_01a_l` |
| `0xBDBDF583` | Capri: door | Capri | -6830.3 -6.4 8.5 | `prop_am_door_comind_06a_l` |
| `0xCEDBA530` | Capri: door | Capri | -6941.7 295.9 16.8 | `prop_am_door_comind_06a_r` |
| `0xD565BE8C` | Capri: door | Capri | -6956.3 173.1 12.7 | `prop_am_door_comind_01a_l` |
| `0x51048542` | Capri: door, Andrews | Capri | -6847.0 185.9 12.5 | `prop_am_door_andrews_antiques_01a_r` |
| `0x1238D566` | Capri: door, commercial | Capri | -6846.9 -129.9 5.6 | `prop_am_door_com_06d_r` |
| `0x837EB7F4` | Capri: door, commercial | Capri | -6847.6 -131.7 5.6 | `prop_am_door_com_06d_l` |
| `0xA97366A8` | Capri: door, commercial | Capri | -6935.7 178.3 13.3 | `prop_am_door_com_19a_l` |
| `0x403387E2` | Capri: door, commercial, narrow | Capri | -6931.0 280.9 13.3 | `prop_am_door_com_07a_nrrw_l` |
| `0x4EAB24D1` | Capri: door, commercial, narrow | Capri | -6933.7 271.5 13.3 | `prop_am_door_com_07a_nrrw_r` |
| `0x68E65947` | Capri: door, commercial, narrow | Capri | -6935.3 271.0 13.3 | `prop_am_door_com_07a_nrrw_l` |
| `0xADEEE357` | Capri: door, commercial, narrow | Capri | -6931.2 282.5 13.3 | `prop_am_door_com_07a_nrrw_r` |
| `0x00DD5885` | Capri: door, house | Capri | -6821.7 163.6 11.1 | `prop_am_door_res_01a_r` |
| `0x1437FF3A` | Capri: door, house | Capri | -6796.3 138.9 14.3 | `prop_am_door_res_01a_r` |
| `0x183D0850` | Capri: door, house | Capri | -6813.3 132.7 11.1 | `prop_am_door_res_01a_r` |
| `0x27B1262C` | Capri: door, house | Capri | -6792.5 147.8 11.1 | `prop_am_door_res_01a_r` |
| `0x2A93ACFD` | Capri: door, house | Capri | -6825.5 154.8 14.4 | `prop_am_door_res_01a_r` |
| `0x2B2CAE2B` | Capri: door, house | Capri | -6817.7 134.7 11.1 | `prop_am_door_res_01a_r` |
| `0x3D76D2BF` | Capri: door, house | Capri | -6817.7 134.7 14.3 | `prop_am_door_res_01a_r` |
| `0x4F0075D2` | Capri: door, house | Capri | -6813.3 132.7 14.3 | `prop_am_door_res_01a_r` |
| `0x71B6DD51` | Capri: door, house | Capri | -6988.6 208.1 14.0 | `prop_am_door_res_02a_l` |
| `0x8605EBF9` | Capri: door, house | Capri | -6823.6 159.2 14.4 | `prop_am_door_res_01a_r` |
| `0x8700E5D6` | Capri: door, house | Capri | -6821.7 163.6 14.4 | `prop_am_door_res_01a_r` |
| `0x97220510` | Capri: door, house | Capri | -6825.5 154.8 11.1 | `prop_am_door_res_01a_r` |
| `0xA7C3A653` | Capri: door, house | Capri | -6823.6 159.2 11.1 | `prop_am_door_res_01a_r` |
| `0xC77C9CB7` | Capri: door, house | Capri | -6822.1 136.6 11.1 | `prop_am_door_res_01a_r` |
| `0xD34DB459` | Capri: door, house | Capri | -6794.4 143.3 14.3 | `prop_am_door_res_01a_r` |
| `0xD828F557` | Capri: door, house | Capri | -6749.7 29.9 9.8 | `prop_am_door_res_01a_r` |
| `0xDD4C9168` | Capri: door, house | Capri | -6796.3 138.9 11.1 | `prop_am_door_res_01a_r` |
| `0xEF643597` | Capri: door, house | Capri | -6794.4 143.3 11.1 | `prop_am_door_res_01a_r` |
| `0xEF8D35E5` | Capri: door, house | Capri | -6792.5 147.8 14.3 | `prop_am_door_res_01a_r` |
| `0xEFCCAD85` | Capri: door, house | Capri | -6737.9 31.5 9.8 | `prop_am_door_res_06a_l` |
| `0xF4F9C1CA` | Capri: door, house | Capri | -6822.1 136.6 14.3 | `prop_am_door_res_01a_r` |
| `0x7AC2FD00` | Capri: door, reinforced | Capri | -6940.1 280.0 13.3 | `prop_am_ld_door_reinforced_01a_r` |
| `0x050C1194` | Capri: door, reinforced, narrow | Capri | -6941.7 293.7 12.4 | `prop_am_door_reinforced_nrrw_01a_r` |
| `0x17B9B6EF` | Capri: door, reinforced, narrow | Capri | -6941.9 295.3 12.4 | `prop_am_door_reinforced_nrrw_01a_l` |
| `0x1C7386BE` | Capri: door, swimming pool | Capri | -6737.8 23.7 9.7 | `prop_am_door_swimmingpool_01a_l` |
| `0xE1EC91C5` | Capri: door, swimming pool | Capri | -6731.7 33.2 9.7 | `prop_am_door_swimmingpool_01a_r` |
| `0xB07E4E43` | Capri: garage door | Capri | -6623.3 -129.8 7.0 | `prop_am_door_garage_05b_l` |
| `0xAAB5E448` | Catalan Bay: barrier, mechanical | Catalan Bay | 716.8 -442.5 4.1 | `prop_am_barrier_mechanical_02b` |
| `0xB0C8B1A5` | Catalan Bay: chain-link gate | Catalan Bay | 1243.2 -538.7 4.3 | `prop_am_gate_fencechainlink_01d` |
| `0xB478B90D` | Catalan Bay: chain-link gate | Catalan Bay | 1252.3 -546.1 4.3 | `prop_am_gate_fencechainlink_01d` |
| `0xEEDC0B50` | Catalan Bay: chain-link gate | Catalan Bay | 1148.1 -360.9 4.0 | `prop_am_gate_fencechainlink_01d` |
| `0x22BA97E4` | Catalan Bay: door | Catalan Bay | 463.6 -1232.6 3.5 | `prop_am_door_comind_07a_r` |
| `0x676D2144` | Catalan Bay: door | Catalan Bay | 465.5 -1232.4 3.5 | `prop_am_door_comind_07a_l` |
| `0xB2DF1851` | Catalan Bay: door | Catalan Bay | 1287.5 -582.8 4.3 | `prop_am_door_nm01_01a_l` |
| `0x62443A5C` | Catalan Bay: gate, fence, wire | Catalan Bay | 453.1 -1230.9 3.6 | `prop_am_gate_fence_wire_03a_r` |
| `0xC4737C95` | Catalan Bay: gate, wire fence | Catalan Bay | 486.7 -757.6 4.3 | `prop_am_gate_fencewire_01a` |
| `0xE20237D6` | Catalan Bay: gate, wire fence | Catalan Bay | 488.8 -749.8 4.4 | `prop_am_gate_fencewire_01a` |
| `0x212E4199` | Catalan Island: door, narrow | Catalan Island | 291.2 1123.5 61.0 | `prop_am_door_comind_03c_nrrw_r` |
| `0x479C8673` | Catalan Island: door, narrow | Catalan Island | 319.3 1129.3 61.0 | `prop_am_door_comind_03c_nrrw_r` |
| `0x72F45D22` | Catalan Island: door, narrow | Catalan Island | 318.8 1130.9 61.0 | `prop_am_door_comind_03c_nrrw_l` |
| `0xE719B80B` | Catalan Island: door, narrow | Catalan Island | 291.6 1121.9 61.0 | `prop_am_door_comind_03c_nrrw_l` |
| `0x169BBA36` | Catalan Key: door, house | Catalan Key | -354.8 -2645.6 2.8 | `prop_am_door_res_13a_l` |
| `0x4CB08231` | Catalan Key: door, house | Catalan Key | -365.2 -2630.1 6.4 | `prop_am_door_res_12a_l` |
| `0x526708C0` | Catalan Key: door, house | Catalan Key | 80.2 -3044.9 4.9 | `prop_am_door_res_07a_r` |
| `0x806DD2DA` | Catalan Key: door, house | Catalan Key | -377.2 -2652.1 2.4 | `prop_am_door_res_12a_l` |
| `0x9C514583` | Catalan Key: door, house | Catalan Key | -353.5 -2644.6 2.8 | `prop_am_door_res_13a_r` |
| `0xB18577F4` | Catalan Key: door, house | Catalan Key | -382.6 -2644.9 2.4 | `prop_am_door_res_12b_r` |
| `0xC2FB1AE3` | Catalan Key: door, house | Catalan Key | -379.7 -2642.6 2.4 | `prop_am_door_res_12b_l` |
| `0x0A0C8CC9` | Catalan Key: gate, fence, wire | Catalan Key | 68.3 -1799.3 2.8 | `prop_am_gate_fence_wire_03a_r` |
| `0x17488928` | Catalan Key: gate, fence, wire | Catalan Key | 40.3 -1786.2 3.3 | `prop_am_gate_fence_wire_03a_r` |
| `0x36DF96EA` | Catalan Key: gate, fence, wire | Catalan Key | 25.4 -1822.7 2.8 | `prop_am_gate_fence_wire_03a_l` |
| `0xB0950A57` | Catalan Key: gate, fence, wire | Catalan Key | 28.7 -1821.4 2.7 | `prop_am_gate_fence_wire_03a_r` |
| `0xB0CE75F0` | Catalan Key: gate, fence, wire | Catalan Key | 15.5 -1829.0 3.6 | `prop_am_gate_fence_wire_03a_l` |
| `0x15A30E73` | Catalan Key: turnstile | Catalan Key | -37.0 -1691.2 3.4 | `prop_am_turnstile_01a` |
| `0x3294C29D` | Catalan Key: turnstile | Catalan Key | -40.3 -1683.4 3.4 | `prop_am_turnstile_01a` |
| `0x388B543F` | Catalan Key: turnstile | Catalan Key | -36.1 -1690.7 3.4 | `prop_am_turnstile_01a` |
| `0x439764AE` | Catalan Key: turnstile | Catalan Key | -41.2 -1683.9 3.4 | `prop_am_turnstile_01a` |
| `0x94E59FA4` | Catalan Key: turnstile | Catalan Key | -40.4 -1687.2 3.4 | `prop_am_turnstile_01a` |
| `0xA626C226` | Catalan Key: turnstile | Catalan Key | -39.5 -1688.7 3.4 | `prop_am_turnstile_01a` |
| `0x0E90F190` | Corsair Key: door, single | Corsair Key | 1316.0 -6347.3 159.9 | `td_door_single_r` |
| `0x1CA98DC1` | Corsair Key: door, single | Corsair Key | 1314.0 -6347.4 159.9 | `td_door_single_l` |
| `0x8C0E34C3` | Corsair Key: door, single | Corsair Key | 1361.7 -6215.2 144.2 | `td_door_single_r` |
| `0xFCF41689` | Corsair Key: door, single | Corsair Key | 1361.2 -6217.1 144.2 | `td_door_single_l` |
| `0x0A38A183` | Corsair Key: double | Corsair Key | 1179.2 -6088.7 156.1 | `a_td_dcdoor_double_l` |
| `0xA9375F82` | Corsair Key: double | Corsair Key | 1183.4 -6088.7 156.1 | `a_td_dcdoor_double_r` |
| `0x880537C6` | Corsair Key: house door, double | Corsair Key | 1170.3 -6357.6 164.4 | `a_td_resdoor_double_l` |
| `0xA29AFA11` | Corsair Key: house door, double | Corsair Key | 1351.6 -6342.0 159.9 | `a_td_resdoor_double_r` |
| `0xBD0A8B24` | Corsair Key: house door, double | Corsair Key | 1159.6 -6359.5 164.4 | `a_td_resdoor_double_l` |
| `0xC0B06F29` | Corsair Key: house door, double | Corsair Key | 1351.1 -6346.9 159.9 | `a_td_resdoor_double_l` |
| `0xCCD34161` | Corsair Key: house door, double | Corsair Key | 1160.4 -6364.3 164.4 | `a_td_resdoor_double_r` |
| `0xEAD3E6B2` | Corsair Key: house door, double | Corsair Key | 1171.2 -6362.4 164.4 | `a_td_resdoor_double_r` |
| `0x07A48B0E` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3422.1 -4498.2 1.5 | `prop_am_animal_cagedoor_large` |
| `0x084F04C8` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3406.8 -4502.8 1.8 | `prop_am_animal_cagedoor_large` |
| `0x19EF2FA3` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3418.8 -4500.1 1.5 | `prop_am_animal_cagedoor_large` |
| `0x23384235` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3415.7 -4491.9 1.6 | `prop_am_animal_cagedoor_large` |
| `0x23CBB735` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3425.3 -4496.3 1.5 | `prop_am_animal_cagedoor_large` |
| `0x28F64616` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3412.4 -4493.7 1.6 | `prop_am_animal_cagedoor_large` |
| `0x31795290` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3428.6 -4494.5 1.5 | `prop_am_animal_cagedoor_large` |
| `0x32C9E158` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3413.5 -4489.3 1.5 | `prop_am_animal_cagedoor_large` |
| `0x987AACBC` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3418.9 -4490.0 1.6 | `prop_am_animal_cagedoor_large` |
| `0xA8E94D99` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3403.7 -4494.9 1.5 | `prop_am_animal_cagedoor_large` |
| `0xCE259811` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3407.0 -4493.1 1.5 | `prop_am_animal_cagedoor_large` |
| `0xD7962353` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3425.2 -4483.4 1.9 | `prop_am_animal_cagedoor_large` |
| `0xD98022E3` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3452.4 -4483.4 1.6 | `prop_am_animal_cagedoor_large` |
| `0xDF18ADD0` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3457.5 -4466.3 1.6 | `prop_am_animal_cagedoor_large` |
| `0xEBB2532A` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3409.2 -4495.6 1.6 | `prop_am_animal_cagedoor_large` |
| `0xEBD1C786` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3455.9 -4469.7 1.6 | `prop_am_animal_cagedoor_large` |
| `0xECEB4975` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3479.5 -4481.1 1.8 | `prop_am_animal_cagedoor_large` |
| `0xFD0CE9FC` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3421.8 -4484.3 1.9 | `prop_am_animal_cagedoor_large` |
| `0xFD17F5F5` | Cottonmouth Lake: cage door, animal, large | Cottonmouth Lake | -3410.2 -4491.2 1.5 | `prop_am_animal_cagedoor_large` |
| `0x0CE58969` | Cottonmouth Lake: cage door, animal, small | Cottonmouth Lake | -3447.2 -4484.4 1.6 | `prop_am_animal_cagedoor_small` |
| `0x198EA747` | Cottonmouth Lake: cage door, animal, small | Cottonmouth Lake | -3460.9 -4468.2 1.5 | `prop_am_animal_cagedoor_small` |
| `0x3A99695C` | Cottonmouth Lake: cage door, animal, small | Cottonmouth Lake | -3400.6 -4494.9 1.5 | `prop_am_animal_cagedoor_small` |
| `0x6BBD4BA3` | Cottonmouth Lake: cage door, animal, small | Cottonmouth Lake | -3460.1 -4469.3 1.5 | `prop_am_animal_cagedoor_small` |
| `0xB2E7556E` | Cottonmouth Lake: cage door, animal, small | Cottonmouth Lake | -3421.7 -4489.1 1.5 | `prop_am_animal_cagedoor_small` |
| `0xC129F1F3` | Cottonmouth Lake: cage door, animal, small | Cottonmouth Lake | -3422.6 -4490.6 1.5 | `prop_am_animal_cagedoor_small` |
| `0x3EF383E1` | Cottonmouth Lake: chain-link gate | Cottonmouth Lake | -3447.6 -4397.0 1.7 | `prop_am_gate_fencechainlink_06a` |
| `0xDC3D7D4E` | Cottonmouth Lake: chain-link gate | Cottonmouth Lake | -3442.6 -4400.4 1.7 | `prop_am_gate_fencechainlink_06a` |
| `0x10845597` | Cottonmouth Lake: door | Cottonmouth Lake | -3473.5 -4553.5 1.4 | `prop_am_door_comind_gr_05a_r` |
| `0x68A3FBB7` | Cottonmouth Lake: door | Cottonmouth Lake | -3477.5 -4561.4 1.4 | `prop_am_door_comind_01a_r` |
| `0x268B1F7A` | Cottonmouth Lake: door, house | Cottonmouth Lake | -3496.5 -4518.7 2.4 | `prop_am_door_res_07a_r` |
| `0x3C85B800` | Cottonmouth Lake: door, house | Cottonmouth Lake | -3465.9 -4467.9 2.3 | `prop_am_door_res_16a_l` |
| `0x6057D553` | Cottonmouth Lake: door, house | Cottonmouth Lake | -3467.2 -4477.4 2.3 | `prop_am_door_res_16a_l` |
| `0x68283708` | Cottonmouth Lake: door, house | Cottonmouth Lake | -3496.4 -4453.2 1.4 | `prop_am_door_res_16a_l` |
| `0xC0CE3C14` | Cottonmouth Lake: door, house | Cottonmouth Lake | -3494.0 -4513.2 2.4 | `prop_am_door_res_07a_l` |
| `0xD0DF1385` | Cottonmouth Lake: door, house | Cottonmouth Lake | -3466.1 -4469.9 2.3 | `prop_am_door_res_04a_l` |
| `0x3CB08584` | Cottonmouth Lake: gate | Cottonmouth Lake | -3506.0 -4456.4 1.4 | `prop_am_gate_bearlake_01a_l` |
| `0xD227B074` | Cottonmouth Lake: gate | Cottonmouth Lake | -3503.1 -4457.8 1.4 | `prop_am_gate_bearlake_01a_r` |
| `0x3877F1EC` | Crosstown: chain-link gate | Crosstown | -635.4 750.1 2.0 | `prop_am_gate_fencechainlink_01d` |
| `0x3D08C7B5` | Crosstown: chain-link gate | Crosstown | -913.5 861.3 2.6 | `prop_am_gate_fencechainlink_01e` |
| `0x7EC46FE8` | Crosstown: chain-link gate | Crosstown | -807.9 866.8 2.0 | `prop_am_gate_fencechainlink_02a_nc` |
| `0xE5659870` | Crosstown: chain-link gate | Crosstown | -910.2 861.2 2.6 | `prop_am_gate_fencechainlink_01e` |
| `0x12A9B0BA` | Crosstown: door | Crosstown | -679.9 1177.6 2.3 | `prop_am_door_comind_07a_l` |
| `0x1484315D` | Crosstown: door | Crosstown | -652.9 665.5 10.9 | `prop_am_door_comind_05a_l` |
| `0x1837A38C` | Crosstown: door | Crosstown | -797.2 486.0 2.0 | `prop_am_door_comind_07a_r` |
| `0x1A44A7DA` | Crosstown: door | Crosstown | -795.2 486.0 2.0 | `prop_am_door_comind_07a_l` |
| `0x2110D4D0` | Crosstown: door | Crosstown | -691.6 1236.2 1.9 | `prop_am_door_comind_08a_r` |
| `0x2C935AD5` | Crosstown: door | Crosstown | -800.1 880.7 2.1 | `prop_am_door_comind_06a_r` |
| `0x2D4FD6AD` | Crosstown: door | Crosstown | -699.7 1162.8 2.2 | `prop_am_door_comind_06a_r` |
| `0x314B0D8F` | Crosstown: door | Crosstown | -690.8 1238.0 1.9 | `prop_am_door_comind_08a_l` |
| `0x32383D45` | Crosstown: door | Crosstown | -693.4 1230.3 14.6 | `prop_am_door_comind_01a_l` |
| `0x33C55989` | Crosstown: door | Crosstown | -671.7 1183.0 2.3 | `prop_am_door_comind_10a_l` |
| `0x3742D79F` | Crosstown: door | Crosstown | -621.0 710.7 30.1 | `prop_am_door_comind_01a_l` |
| `0x420A8F7F` | Crosstown: door | Crosstown | -660.8 1205.1 2.0 | `prop_am_door_comind_06a_l` |
| `0x46C939D0` | Crosstown: door | Crosstown | -622.7 739.9 26.1 | `prop_am_door_comind_01a_l` |
| `0x5E052DEC` | Crosstown: door | Crosstown | -673.1 1184.4 2.3 | `prop_am_door_comind_10a_r` |
| `0x702F6BC8` | Crosstown: door | Crosstown | -678.5 1176.2 2.3 | `prop_am_door_comind_07a_r` |
| `0x81E964B0` | Crosstown: door | Crosstown | -786.1 877.3 2.1 | `prop_am_door_comind_06a_r` |
| `0x8A4A85A7` | Crosstown: door | Crosstown | -770.1 654.3 2.1 | `prop_am_door_comind_05a_r` |
| `0x8D2FFABE` | Crosstown: door | Crosstown | -753.2 486.8 2.0 | `prop_am_door_comind_07a_r` |
| `0x9E88BE97` | Crosstown: door | Crosstown | -689.1 1151.3 2.2 | `prop_am_door_comind_06a_r` |
| `0xCB1D51EB` | Crosstown: door | Crosstown | -672.2 1192.4 2.3 | `prop_am_door_comind_05a_r` |
| `0xD8C811E9` | Crosstown: door | Crosstown | -753.2 484.8 2.0 | `prop_am_door_comind_07a_l` |
| `0xE97F9E7A` | Crosstown: door | Crosstown | -652.9 659.4 8.3 | `prop_am_door_comind_05a_l` |
| `0xEDADF725` | Crosstown: door | Crosstown | -667.6 1197.0 2.3 | `prop_am_door_comind_02a_l` |
| `0x726D395C` | Crosstown: door, Nine1Nine | Crosstown | -671.4 473.6 2.6 | `prop_am_door_nine1nine_01b_l` |
| `0x868DE19D` | Crosstown: door, Nine1Nine | Crosstown | -671.6 475.6 2.6 | `prop_am_door_nine1nine_01b_r` |
| `0x1C7EC5DF` | Crosstown: door, commercial | Crosstown | -864.9 964.3 2.0 | `prop_am_door_com_15a_l` |
| `0x2203CD51` | Crosstown: door, commercial | Crosstown | -611.5 739.5 2.1 | `prop_am_door_com_03b_r` |
| `0x55CCE00F` | Crosstown: door, commercial | Crosstown | -762.4 662.3 2.1 | `prop_am_door_com_09c_l` |
| `0x8C5D25DA` | Crosstown: door, commercial | Crosstown | -863.4 965.7 2.0 | `prop_am_door_com_15a_r` |
| `0x9A353E25` | Crosstown: door, commercial | Crosstown | -884.2 890.1 2.5 | `prop_am_door_com_09c_l` |
| `0xEC1FE14E` | Crosstown: door, commercial | Crosstown | -609.5 739.5 2.1 | `prop_am_door_com_03b_l` |
| `0x31662AEF` | Crosstown: door, gas station | Crosstown | -704.5 1151.9 2.2 | `prop_am_door_gasstation_01a_r` |
| `0x68B09983` | Crosstown: door, gas station | Crosstown | -706.0 1153.4 2.2 | `prop_am_door_gasstation_01a_l` |
| `0x1AF7093D` | Crosstown: door, house | Crosstown | -828.6 1088.4 2.1 | `prop_am_door_res_01a_r` |
| `0x2D30ADB0` | Crosstown: door, house | Crosstown | -837.3 1092.7 2.1 | `prop_am_door_res_02a_l` |
| `0x6812A0C8` | Crosstown: door, house | Crosstown | -768.9 1077.9 2.0 | `prop_am_door_res_01a_l` |
| `0xB1CE0DDC` | Crosstown: door, house | Crosstown | -782.8 1129.8 2.1 | `prop_am_door_res_01a_l` |
| `0xC423FA0B` | Crosstown: door, house | Crosstown | -763.3 1247.2 5.2 | `prop_am_door_res_07a_r` |
| `0xEC12C593` | Crosstown: door, house | Crosstown | -649.1 1113.1 5.2 | `prop_am_door_res_07a_r` |
| `0xF272AF67` | Crosstown: door, house | Crosstown | -876.4 987.4 2.0 | `prop_am_door_res_07a_l` |
| `0xFD4AE6F0` | Crosstown: door, house | Crosstown | -788.6 1136.7 2.1 | `prop_am_door_res_07a_r` |
| `0x2A22AD40` | Crosstown: door, narrow | Crosstown | -892.7 881.4 2.5 | `prop_am_door_comind_03a_nrrw_r` |
| `0x568F0604` | Crosstown: door, narrow | Crosstown | -894.2 882.3 2.5 | `prop_am_door_comind_03a_nrrw_l` |
| `0x51F7E5D8` | Crosstown: door, strip club | Crosstown | -676.0 1231.0 1.8 | `prop_am_door_stripclub_01a_l` |
| `0x7872DCFB` | Crosstown: door, strip club | Crosstown | -696.5 1192.3 2.6 | `prop_am_door_stripclub_02a_r` |
| `0xA82BAD62` | Crosstown: door, strip club | Crosstown | -698.0 1193.0 2.6 | `prop_am_door_stripclub_02a_l` |
| `0xAFD1AF16` | Crosstown: door, strip club | Crosstown | -699.9 1193.9 2.6 | `prop_am_door_stripclub_02a_l` |
| `0xDA2CB4AE` | Crosstown: door, strip club | Crosstown | -677.7 1232.0 1.8 | `prop_am_door_stripclub_01a_r` |
| `0xFED85D72` | Crosstown: door, strip club | Crosstown | -698.4 1193.2 2.6 | `prop_am_door_stripclub_02a_r` |
| `0xBED06814` | Crosstown: gate | Crosstown | -823.2 1139.5 2.1 | `prop_am_gate_compound_02b_l` |
| `0x701A6D41` | Crosstown: gate, security | Crosstown | -660.2 1258.2 1.7 | `prop_am_gate_security_06a` |
| `0x15241126` | Crosstown: gate, wire fence | Crosstown | -651.6 1210.3 2.0 | `prop_am_gate_fencewire_01d_l` |
| `0x2243034F` | Crosstown: gate, wire fence | Crosstown | -646.7 1273.0 1.9 | `prop_am_gate_fencewire_01e` |
| `0x38A96B60` | Crosstown: gate, wire fence | Crosstown | -931.2 837.0 2.1 | `prop_am_gate_fencewire_01d_l` |
| `0x48990392` | Crosstown: gate, wire fence | Crosstown | -767.6 869.6 2.7 | `prop_am_gate_fencewire_01c_nc` |
| `0x7003CF8D` | Crosstown: gate, wire fence | Crosstown | -648.6 1207.6 2.0 | `prop_am_gate_fencewire_01d_r` |
| `0x83F581FB` | Crosstown: gate, wire fence | Crosstown | -927.2 837.0 2.1 | `prop_am_gate_fencewire_01d_r` |
| `0x6B4A1E07` | Crosstown: roller door, 3 × 2.7 m | Crosstown | -909.9 912.7 3.5 | `prop_am_door_roller_02a_3mx2m7xm5_pl` |
| `0x0987D71F` | Dalton Island: cargo ship, doors | Dalton Island | 4572.8 -3666.8 10.7 | `prefab_am_cargo_ship_doors_01` |
| `0x1025659E` | Dalton Island: cargo ship, doors | Dalton Island | 4588.4 -3660.3 17.3 | `prefab_am_cargo_ship_doors_01` |
| `0x1B49FAA3` | Dalton Island: cargo ship, doors | Dalton Island | 4572.8 -3666.8 7.4 | `prefab_am_cargo_ship_doors_01` |
| `0x2A5F1555` | Dalton Island: cargo ship, doors | Dalton Island | 4700.7 -3727.5 19.8 | `prefab_am_cargo_ship_doors_01` |
| `0x2CC29EE8` | Dalton Island: cargo ship, doors | Dalton Island | 4588.4 -3660.3 20.6 | `prefab_am_cargo_ship_doors_01` |
| `0x4A1E589F` | Dalton Island: cargo ship, doors | Dalton Island | 4588.4 -3660.3 14.0 | `prefab_am_cargo_ship_doors_01` |
| `0x5BEC7D3B` | Dalton Island: cargo ship, doors | Dalton Island | 4588.4 -3660.3 23.9 | `prefab_am_cargo_ship_doors_01` |
| `0x6F1A2236` | Dalton Island: cargo ship, doors | Dalton Island | 4578.7 -3671.7 14.0 | `prefab_am_cargo_ship_doors_01_r` |
| `0x8121C7A5` | Dalton Island: cargo ship, doors | Dalton Island | 4588.4 -3660.3 27.2 | `prefab_am_cargo_ship_doors_01` |
| `0x9D497E94` | Dalton Island: cargo ship, doors | Dalton Island | 4578.7 -3671.7 17.3 | `prefab_am_cargo_ship_doors_01_r` |
| `0xC0384471` | Dalton Island: cargo ship, doors | Dalton Island | 4578.7 -3671.7 23.9 | `prefab_am_cargo_ship_doors_01_r` |
| `0xD28E691D` | Dalton Island: cargo ship, doors | Dalton Island | 4578.7 -3671.7 20.6 | `prefab_am_cargo_ship_doors_01_r` |
| `0xE6C811F4` | Dalton Island: cargo ship, doors | Dalton Island | 4578.7 -3671.7 27.2 | `prefab_am_cargo_ship_doors_01_r` |
| `0xFBDA3C18` | Dalton Island: cargo ship, doors | Dalton Island | 4582.5 -3655.3 10.7 | `prefab_am_cargo_ship_doors_01_r` |
| `0x246D1FF6` | Dalton Island: gate | Dalton Island | 1994.1 -1199.4 7.6 | `prop_am_gate_compound_02b_l` |
| `0x8966FB58` | Dalton Island: gate | Dalton Island | 1827.8 -960.1 2.3 | `prop_am_gate_swing_02a` |
| `0x9605BA62` | Dalton Island: gate | Dalton Island | 1874.8 -1114.8 4.0 | `prop_am_gate_compound_02b_l` |
| `0x2BFBEE0B` | Dawson Dam: door | Dawson Dam | -2785.5 7375.2 69.2 | `prop_am_door_collehunt_01a_l` |
| `0x7B801B96` | Dawson Dam: door, commercial | Dawson Dam | -3168.3 6971.7 138.8 | `prop_am_door_com_25a_l` |
| `0xCC37DD2C` | Dawson Dam: door, shop | Dawson Dam | -2790.6 7375.9 69.2 | `prop_am_door_shop_secure_01a_l` |
| `0x38BE0C2A` | Decor District: door | Decor District | -314.8 2281.7 2.5 | `prop_am_door_comind_01a_l` |
| `0x48B3A547` | Decor District: door | Decor District | -332.7 2312.8 2.1 | `prop_am_door_pg_medcenter_01a_r` |
| `0x5C25FA2C` | Decor District: door | Decor District | -387.8 2240.6 2.1 | `prop_am_door_comind_06a_r` |
| `0x7846A309` | Decor District: door | Decor District | -200.8 2022.9 2.1 | `prop_am_door_comind_04a_r` |
| `0x8E24B00C` | Decor District: door | Decor District | -330.7 2313.0 2.1 | `prop_am_door_pg_medcenter_01a_l` |
| `0x92D01F62` | Decor District: door | Decor District | 52.8 2091.7 2.3 | `prop_am_door_comind_01a_l` |
| `0x9E4E365E` | Decor District: door | Decor District | 56.4 2096.5 2.3 | `prop_am_door_comind_01a_l` |
| `0x3783FC11` | Decor District: door, commercial | Decor District | -332.9 2255.7 2.0 | `prop_am_door_com_06a_r` |
| `0x8E31D18D` | Decor District: door, commercial | Decor District | -334.9 2255.5 2.0 | `prop_am_door_com_06a_l` |
| `0x06E6ADC9` | Decor District: gate, flea market | Decor District | -349.6 2168.6 2.1 | `prop_am_gate_fleamarket_01a_l` |
| `0x174BE868` | Decor District: gate, flea market | Decor District | -342.4 2145.3 2.1 | `prop_am_gate_fleamarket_01a_r` |
| `0x41DC3D98` | Decor District: gate, flea market | Decor District | -347.9 2149.6 2.1 | `prop_am_gate_fleamarket_01a_l` |
| `0x59BDD566` | Decor District: gate, flea market | Decor District | -298.6 2149.0 1.7 | `prop_am_gate_fleamarket_01a_l` |
| `0x6B64F6C4` | Decor District: gate, flea market | Decor District | -349.0 2161.6 2.1 | `prop_am_gate_fleamarket_01a_r` |
| `0x9EFACE76` | Decor District: gate, flea market | Decor District | -351.3 2189.1 2.1 | `prop_am_gate_fleamarket_01a_r` |
| `0xED306AE8` | Decor District: gate, flea market | Decor District | -351.8 2196.1 2.1 | `prop_am_gate_fleamarket_01a_l` |
| `0xFF9B2126` | Decor District: gate, flea market | Decor District | -291.5 2149.6 1.7 | `prop_am_gate_fleamarket_01a_r` |
| `0x0505F3CB` | Downtown: door | Downtown | -474.1 -286.5 110.2 | `prop_am_door_comind_10b_r` |
| `0x05F94CC2` | Downtown: door | Downtown | -712.7 -98.5 2.0 | `prop_am_door_comind_01a_l` |
| `0x077611CE` | Downtown: door | Downtown | -480.8 -283.9 3.0 | `prop_am_door_slidingc_01a_l` |
| `0x1F2C6A9D` | Downtown: door | Downtown | -509.9 -459.6 3.6 | `prop_am_door_comind_10a_r` |
| `0x242BB8AC` | Downtown: door | Downtown | -480.8 -283.9 3.0 | `prop_am_door_slidingc_01a_l` |
| `0x383DBBD8` | Downtown: door | Downtown | -509.5 -457.6 3.6 | `prop_am_door_comind_10a_l` |
| `0x4BC08170` | Downtown: door | Downtown | -704.1 146.2 48.0 | `prop_am_door_comind_06a_r` |
| `0x4C016465` | Downtown: door | Downtown | -713.4 -144.3 44.3 | `prop_am_door_comind_02a_l` |
| `0x54AD075C` | Downtown: door | Downtown | -770.8 -277.1 2.1 | `prop_am_door_comind_01a_l` |
| `0x5FE6AD2B` | Downtown: door | Downtown | -726.1 -135.4 2.0 | `prop_am_door_comind_05a_r` |
| `0x90D8A4D1` | Downtown: door | Downtown | -480.8 -283.9 3.0 | `prop_am_door_slidingc_01a_r` |
| `0x9D157713` | Downtown: door | Downtown | -709.2 -176.2 2.5 | `prop_am_door_dn_20_01a_r` |
| `0x9DFC5F94` | Downtown: door | Downtown | -480.8 -283.9 3.0 | `prop_am_door_slidingc_01a_r` |
| `0xA8C6DB15` | Downtown: door | Downtown | -477.1 -304.7 3.0 | `prop_am_door_slidingc_01a_r` |
| `0xAD402331` | Downtown: door | Downtown | -477.1 -304.7 3.0 | `prop_am_door_slidingc_01a_r` |
| `0xAE812A48` | Downtown: door | Downtown | -620.6 -300.7 2.4 | `prop_am_door_comind_01a_r` |
| `0xCE3B0341` | Downtown: door | Downtown | -477.1 -304.7 3.0 | `prop_am_door_slidingc_01a_l` |
| `0xE9F1E7EC` | Downtown: door | Downtown | -711.2 -176.2 2.5 | `prop_am_door_dn_20_01a_l` |
| `0xED66E454` | Downtown: door | Downtown | -477.1 -304.7 3.0 | `prop_am_door_slidingc_01a_l` |
| `0x4C405279` | Downtown: door, commercial | Downtown | -548.3 189.0 1.6 | `prop_am_door_com_06c_r` |
| `0x4F352EC0` | Downtown: door, commercial | Downtown | -478.0 -283.4 3.0 | `prop_am_door_com_06c_l` |
| `0x7BE7AD01` | Downtown: door, commercial | Downtown | -483.6 -284.4 3.0 | `prop_am_door_com_06c_r` |
| `0x860EF60C` | Downtown: door, commercial | Downtown | -704.1 150.4 37.0 | `prop_am_door_com_03b_r` |
| `0x9F472E88` | Downtown: door, commercial | Downtown | -474.3 -304.2 3.0 | `prop_am_door_com_06c_l` |
| `0xBDDDE5A5` | Downtown: door, commercial | Downtown | -704.1 152.4 37.0 | `prop_am_door_com_03b_l` |
| `0xD844EA50` | Downtown: door, commercial | Downtown | -550.5 189.0 1.6 | `prop_am_door_com_06c_l` |
| `0xE03DF177` | Downtown: door, commercial | Downtown | -480.0 -305.2 3.0 | `prop_am_door_com_06c_r` |
| `0xD195320C` | Downtown: door, reinforced | Downtown | -730.7 -154.0 2.0 | `prop_am_ld_door_reinforced_01a_r` |
| `0x27B8CAF6` | Draper Island: barrier, mechanical | Draper Island | -7641.7 4756.8 5.1 | `prop_am_barrier_mechanical_02b` |
| `0x1B27C657` | Draper Island: door | Draper Island | -7664.1 4690.7 5.0 | `prop_am_door_comind_01a_r` |
| `0x8D56F9E6` | Emerald River: door | Emerald River | -4725.1 1846.1 10.6 | `prop_am_door_comind_02a_l` |
| `0x75462A29` | Emerald River: door, commercial | Emerald River | -4712.8 1817.4 8.6 | `prop_am_door_com_03f_l` |
| `0x53EE2137` | Emerald Springs: door | Emerald Springs | -3382.6 2823.2 11.7 | `prop_am_door_comind_04a_r` |
| `0xC13D62FC` | Emerald Springs: door, commercial | Emerald Springs | -3371.1 2816.0 11.7 | `prop_am_door_com_10a_r` |
| `0xB92B10CE` | Emerald Springs: door, houseboat | Emerald Springs | -4284.1 2686.4 9.4 | `prop_am_door_houseboat_01a_r` |
| `0xDDE6DA1D` | Emerald Springs: door, houseboat | Emerald Springs | -4284.7 2679.4 9.4 | `prop_am_door_houseboat_01a_r` |
| `0xF289C094` | Frampton Islands: door | Frampton Islands | -1781.5 8534.6 6.0 | `prop_am_door_metalbunker_01b_r` |
| `0x1A80FC0B` | Frogswater: door | Frogswater | -5366.7 3490.0 65.8 | `prop_am_door_lo_int101_01a_r` |
| `0x2E985693` | Frogswater: door | Frogswater | -5359.7 3497.5 65.8 | `prop_am_door_lo_int101_01a_r` |
| `0x572F63CB` | Frogswater: door | Frogswater | -5447.6 3588.6 67.0 | `prop_am_door_comind_07a_l` |
| `0x74C3C4DD` | Frogswater: door | Frogswater | -5364.4 3494.9 65.8 | `prop_am_door_lo_int101_01a_r` |
| `0x78752059` | Frogswater: door | Frogswater | -5357.3 3473.0 65.8 | `prop_am_door_lo_int101_01a_l` |
| `0x80E7D794` | Frogswater: door | Frogswater | -5272.8 3591.2 64.2 | `prop_am_door_comind_04a_r` |
| `0xA9E0892C` | Frogswater: door | Frogswater | -5445.7 3588.2 67.0 | `prop_am_door_comind_07a_r` |
| `0xBA4257AA` | Frogswater: door | Frogswater | -5344.7 3450.2 65.8 | `prop_am_door_lo_int101_01a_l` |
| `0xDEEEF571` | Frogswater: door | Frogswater | -5446.7 3603.4 67.1 | `prop_am_door_comind_09a_l` |
| `0xE516113A` | Frogswater: door | Frogswater | -5350.2 3502.8 65.8 | `prop_am_door_lo_int101_01a_r` |
| `0xEA99B858` | Frogswater: door | Frogswater | -5343.6 3448.2 65.8 | `prop_am_door_lo_int101_01a_r` |
| `0xB0959694` | Frogswater: door, Vicki | Frogswater | -5349.9 3459.7 65.8 | `prop_am_door_lo_int101_vicki_01a_l` |
| `0xEC07F22D` | Frogswater: door, Vicki | Frogswater | -5362.6 3482.5 65.8 | `prop_am_door_lo_int101_vicki_01b_l` |
| `0x1633AB4E` | Frogswater: door, barn | Frogswater | -5065.7 3666.9 35.9 | `prop_am_door_barn_01a_l` |
| `0x2C265737` | Frogswater: door, barn | Frogswater | -5070.0 3663.4 35.9 | `prop_am_door_barn_01a_r` |
| `0x6499DDBD` | Frogswater: door, barn | Frogswater | -5055.2 3645.7 35.9 | `prop_am_door_barn_01a_l` |
| `0xF8E08650` | Frogswater: door, barn | Frogswater | -5050.9 3649.3 35.9 | `prop_am_door_barn_01a_r` |
| `0x8E683E02` | Frogswater: door, commercial | Frogswater | -5339.5 3508.8 65.8 | `prop_am_door_com_03f_l` |
| `0x9530447F` | Frogswater: door, commercial | Frogswater | -5326.2 3443.4 65.8 | `prop_am_door_com_03f_l` |
| `0xA3B9E192` | Frogswater: door, commercial | Frogswater | -5332.0 3443.6 65.8 | `prop_am_door_com_03b_r` |
| `0x25ABED33` | Frogswater: door, house | Frogswater | -5068.2 3664.7 39.8 | `prop_am_door_res_17a_r` |
| `0x53F3959B` | Frogswater: door, house | Frogswater | -5018.6 3116.4 47.3 | `prop_am_door_res_01a_l` |
| `0x87E13629` | Frogswater: door, house | Frogswater | -5121.9 4263.2 15.2 | `prop_am_door_res_01a_l` |
| `0x9470DAD5` | Frogswater: door, house | Frogswater | -4710.9 4141.9 41.7 | `prop_am_door_res_17a_r` |
| `0xBC6F0C9E` | Frogswater: door, house | Frogswater | -4738.8 4143.6 42.0 | `prop_am_door_res_17a_r` |
| `0xF3D4196F` | Frogswater: door, house | Frogswater | -3996.0 4006.2 46.9 | `prop_am_door_res_01a_r` |
| `0xFF55F857` | Frogswater: door, house | Frogswater | -5113.6 4264.7 15.2 | `prop_am_door_res_01a_l` |
| `0x01BF8732` | Frogswater: gate, farm | Frogswater | -4738.7 3327.9 37.8 | `prop_am_gate_farm_01c` |
| `0x104D190D` | Frogswater: gate, farm | Frogswater | -4738.6 3392.0 38.0 | `prop_am_gate_farm_01c` |
| `0x2A97D8E2` | Frogswater: gate, farm | Frogswater | -4747.7 3328.0 37.9 | `prop_am_gate_farm_01c` |
| `0x43117B11` | Frogswater: gate, farm | Frogswater | -4753.6 3413.2 38.6 | `prop_am_gate_farm_01c` |
| `0x75D0E2A7` | Frogswater: gate, farm | Frogswater | -4747.9 3360.5 38.2 | `prop_am_gate_farm_01c` |
| `0x7AC26A4A` | Frogswater: gate, farm | Frogswater | -4753.6 3422.3 38.6 | `prop_am_gate_farm_01c` |
| `0x93F81EF1` | Frogswater: gate, farm | Frogswater | -4747.9 3351.4 38.2 | `prop_am_gate_farm_01c` |
| `0xAD03DC0C` | Frogswater: gate, farm | Frogswater | -4683.1 3308.2 37.7 | `prop_am_gate_farm_01c` |
| `0xB90A74C1` | Frogswater: gate, farm | Frogswater | -4599.3 3308.3 38.0 | `prop_am_gate_farm_01c` |
| `0xCA820D78` | Frogswater: gate, farm | Frogswater | -4747.7 3392.0 38.3 | `prop_am_gate_farm_01c` |
| `0x808E1974` | Frogswater: roller door, 4 × 4 m | Frogswater | -5448.9 3593.6 67.0 | `prop_am_door_roller_08a_4mx4mxm5_gr` |
| `0x386289F7` | Frogswater: shopfront, door | Frogswater | -5282.3 3580.6 64.2 | `prop_am_shopfront_01b_door_l` |
| `0xC2019D3F` | Frogswater: shopfront, door | Frogswater | -5280.3 3580.2 64.2 | `prop_am_shopfront_01b_door_r` |
| `0xFBA702E0` | Frogswater: shopfront, door | Frogswater | -5271.0 3581.9 64.2 | `prop_am_shopfront_01b_door_l` |
| `0x7853B9A5` | Gambit Bay: chain-link gate | Gambit Bay | -2300.9 -5543.5 2.0 | `prop_am_gate_fencechainlink_07a` |
| `0x1C96ABBD` | Gambit Bay: door | Gambit Bay | -2350.6 -5536.6 6.0 | `prop_am_door_ky35_01a_l` |
| `0xDE960813` | Gambit Bay: door | Gambit Bay | -2242.2 -5638.9 3.5 | `prop_am_door_comind_05a_r` |
| `0x0BB56205` | Gambit Bay: door, commercial | Gambit Bay | -2244.2 -5639.8 3.5 | `prop_am_door_com_06a_l` |
| `0xE1830DA1` | Gambit Bay: door, commercial | Gambit Bay | -2246.0 -5640.6 3.5 | `prop_am_door_com_06a_r` |
| `0x0126BF99` | Gambit Bay: door, house | Gambit Bay | -2209.8 -5456.2 2.6 | `prop_am_door_res_01a_l` |
| `0x01A426C2` | Gambit Bay: door, house | Gambit Bay | -2295.2 -5526.6 2.1 | `prop_am_door_res_04a_l` |
| `0x02960A8C` | Gambit Bay: door, house | Gambit Bay | -2265.4 -5267.1 3.0 | `prop_am_door_res_12c_r` |
| `0x0EB7160D` | Gambit Bay: door, house | Gambit Bay | -1932.9 -5444.0 2.3 | `prop_am_door_res_01a_l` |
| `0x2DD3A8A6` | Gambit Bay: door, house | Gambit Bay | -2246.5 -5273.2 3.0 | `prop_am_door_res_01a_r` |
| `0x8394DCA6` | Gambit Bay: door, house | Gambit Bay | -2214.7 -5453.4 2.6 | `prop_am_door_res_01a_l` |
| `0x96B33421` | Gambit Bay: door, house | Gambit Bay | -2264.8 -5265.5 3.0 | `prop_am_door_res_12c_l` |
| `0x9FF5F781` | Gambit Bay: door, house | Gambit Bay | -2237.5 -5382.1 5.8 | `prop_am_door_res_03b_r` |
| `0xAD291629` | Gambit Bay: door, house | Gambit Bay | -1944.3 -5442.0 2.3 | `prop_am_door_res_02a_l` |
| `0xB143B29E` | Gambit Bay: door, house | Gambit Bay | -2293.0 -5517.5 2.1 | `prop_am_door_res_04a_l` |
| `0xB465D92B` | Gambit Bay: door, house | Gambit Bay | -2350.6 -5562.9 3.5 | `prop_am_door_res_04a_l` |
| `0xD30762C0` | Gambit Bay: door, house | Gambit Bay | -2349.4 -5524.1 1.9 | `prop_am_door_res_01a_l` |
| `0xD492178E` | Gambit Bay: door, house | Gambit Bay | -2222.2 -5466.3 3.6 | `prop_am_door_res_01a_l` |
| `0xD4BA6618` | Gambit Bay: door, house | Gambit Bay | -2348.6 -5569.8 3.5 | `prop_am_door_res_04a_l` |
| `0xECF47D63` | Gambit Bay: door, house | Gambit Bay | -2293.0 -5526.6 2.1 | `prop_am_door_res_04a_r` |
| `0x7A337A33` | Gellhorn: door | Gellhorn | -6424.5 2610.3 16.7 | `prop_am_door_comind_07a_r` |
| `0x8EC32352` | Gellhorn: door | Gellhorn | -6424.0 2608.3 16.7 | `prop_am_door_comind_07a_l` |
| `0x26090CC5` | Gellhorn: door, commercial | Gellhorn | -6355.3 2776.3 11.4 | `prop_am_door_com_03b_l` |
| `0xB054A15E` | Gellhorn: door, commercial | Gellhorn | -6356.8 2777.7 11.4 | `prop_am_door_com_03b_r` |
| `0x58F39041` | Gellhorn: door, house | Gellhorn | -6401.5 2742.3 10.1 | `prop_am_door_res_04a_l` |
| `0x5D25251D` | Gellhorn: door, house | Gellhorn | -6507.6 2952.3 4.8 | `prop_am_door_res_07a_r` |
| `0xDDDE7C2C` | Gellhorn: door, house | Gellhorn | -6417.3 2715.1 8.4 | `prop_am_door_res_16a_r` |
| `0xFB2EF14C` | Gellhorn: door, house | Gellhorn | -6493.5 2859.8 5.1 | `prop_am_door_res_02a_l` |
| `0x2D1E90DB` | Gellhorn Raceway: door | Gellhorn Raceway | -7534.9 2020.7 1.8 | `prop_am_door_comind_01a_l` |
| `0xEBEFADAD` | Gellhorn Raceway: door | Gellhorn Raceway | -7541.8 2010.8 1.8 | `prop_am_door_comind_10b_r` |
| `0xF1F09A80` | Gellhorn Raceway: door | Gellhorn Raceway | -7545.3 2029.2 1.8 | `prop_am_door_comind_01a_r` |
| `0x4F0A9B25` | Gloriana Key: chain-link gate | Gloriana Key | 716.7 -1883.9 1.8 | `prop_am_gate_fencechainlink_01d` |
| `0x7D27258E` | Gloriana Key: chain-link gate | Gloriana Key | 836.5 -1849.3 2.7 | `prop_am_gate_fencechainlink_02a` |
| `0xC0852C45` | Gloriana Key: chain-link gate | Gloriana Key | 845.2 -1840.9 2.7 | `prop_am_gate_fencechainlink_02a` |
| `0xE6ACD9CE` | Gloriana Key: chain-link gate | Gloriana Key | 713.8 -1872.6 1.4 | `prop_am_gate_fencechainlink_01d` |
| `0x903C32E8` | Gloriana Key: door | Gloriana Key | 460.3 -1262.7 4.5 | `prop_am_door_comind_01a_l` |
| `0x113EB407` | Gloriana Key: gate, wire fence | Gloriana Key | 619.1 -1907.1 1.7 | `prop_am_gate_fencewire_01c` |
| `0x311239A8` | Gloriana Key: gate, wire fence | Gloriana Key | 369.1 -1308.0 3.5 | `prop_am_gate_fencewire_01d_r` |
| `0x41B703CF` | Gloriana Key: gate, wire fence | Gloriana Key | 611.2 -1910.1 1.8 | `prop_am_gate_fencewire_01c` |
| `0xDB218DC4` | Gloriana Key: gate, wire fence | Gloriana Key | 369.5 -1312.0 3.5 | `prop_am_gate_fencewire_01d_l` |
| `0x1E112163` | Goose Key: chain-link gate | Goose Key | -7169.0 -7132.4 3.2 | `prop_am_gate_fencechainlink_02a_nc` |
| `0x42903B85` | Goose Key: chain-link gate | Goose Key | -6962.9 -7039.2 2.8 | `prop_am_gate_fencechainlink_06b_nc` |
| `0x641CC5BD` | Goose Key: chain-link gate | Goose Key | -7043.2 -7062.0 3.1 | `prop_am_gate_fencechainlink_06b_nc` |
| `0x717688A0` | Goose Key: door | Goose Key | -7175.4 -6876.2 3.0 | `prop_am_door_comind_10b_l` |
| `0x834D2C4D` | Goose Key: door | Goose Key | -7180.9 -6858.6 3.0 | `prop_am_door_comind_10b_r` |
| `0xA3CFA0F8` | Goose Key: door, hangar | Goose Key | -7153.6 -6942.8 3.0 | `prop_am_door_tr_abi_18_hangar_01a_l` |
| `0xBA0D4D63` | Goose Key: door, hangar | Goose Key | -7167.1 -6901.2 3.0 | `prop_am_door_tr_abi_18_hangar_01a_r` |
| `0x374ED3AD` | Goose Key: gate | Goose Key | -7104.0 -7069.2 3.0 | `prop_am_gate_compound_02b_r_nc` |
| `0x866AAA8E` | Goose Key: gate | Goose Key | -7239.7 -7068.9 2.8 | `prop_am_gate_compound_02b_l_nc` |
| `0xA88917EF` | Goose Key: gate | Goose Key | -7168.2 -7083.6 3.1 | `prop_am_gate_compound_02b_l_nc` |
| `0xA9F1719B` | Goose Key: gate | Goose Key | -7231.0 -7066.2 2.8 | `prop_am_gate_compound_02b_r_nc` |
| `0xC48F6DE8` | Goose Key: gate | Goose Key | -7112.7 -7071.9 3.0 | `prop_am_gate_compound_02b_l_nc` |
| `0xE291A294` | Goose Key: gate | Goose Key | -7178.2 -6867.4 2.9 | `prop_am_gate_hydraulichanger_01a` |
| `0xFBF63EC0` | Goose Key: gate | Goose Key | -7159.5 -7080.9 3.0 | `prop_am_gate_compound_02b_r_nc` |
| `0x84326DAC` | Goose Key: gate, wire fence | Goose Key | -6949.5 -7099.8 2.5 | `prop_am_gate_fencewire_01c_nc` |
| `0xCBB1C841` | Goose Key: gate, wire fence | Goose Key | -7123.5 -7050.9 3.0 | `prop_am_gate_fencewire_01a` |
| `0xE7E280A2` | Goose Key: gate, wire fence | Goose Key | -7121.1 -7058.6 3.0 | `prop_am_gate_fencewire_01a` |
| `0x05BF4997` | Grassrivers: chain-link gate | Grassrivers | -4930.9 -2508.3 1.8 | `prop_am_gate_fencechainlink_06a` |
| `0x35244001` | Grassrivers: chain-link gate | Grassrivers | -4927.9 -2503.0 1.7 | `prop_am_gate_fencechainlink_06a` |
| `0x3EFE8D7B` | Grassrivers: chain-link gate | Grassrivers | -4916.4 -2498.6 1.7 | `prop_am_gate_fencechainlink_06a` |
| `0x51550277` | Grassrivers: chain-link gate | Grassrivers | -4941.5 -2526.3 1.7 | `prop_am_gate_fencechainlink_06a` |
| `0xBB2DA335` | Grassrivers: chain-link gate | Grassrivers | -4922.5 -2499.1 1.7 | `prop_am_gate_fencechainlink_06a` |
| `0x0D334F1F` | Grassrivers: door | Grassrivers | -4562.5 -2932.3 1.7 | `prop_am_door_ky35_01a_r` |
| `0x15C07515` | Grassrivers: door | Grassrivers | -4946.6 -2559.1 1.9 | `prop_am_door_comind_07a_l` |
| `0x26ED9773` | Grassrivers: door | Grassrivers | -4945.6 -2557.4 1.9 | `prop_am_door_comind_07a_r` |
| `0x4CE7557C` | Grassrivers: door | Grassrivers | -4967.6 -2558.3 6.9 | `prop_am_door_comind_02a_r` |
| `0x6E38B4D6` | Grassrivers: door | Grassrivers | -4582.0 -2926.7 5.2 | `prop_am_door_ky35_01a_l` |
| `0x7CC2A22A` | Grassrivers: door | Grassrivers | -4942.2 -2551.6 1.9 | `prop_am_door_comind_07a_r` |
| `0x991B07D2` | Grassrivers: door | Grassrivers | -4981.0 -2557.3 6.7 | `prop_am_door_comind_02a_l` |
| `0xA89D79DF` | Grassrivers: door | Grassrivers | -4943.2 -2553.3 1.9 | `prop_am_door_comind_07a_l` |
| `0xAACF9CDB` | Grassrivers: door | Grassrivers | -4946.8 -2541.3 1.9 | `prop_am_door_comind_gr_04a_r` |
| `0xB3F7DDA1` | Grassrivers: door | Grassrivers | -4970.9 -2562.2 1.9 | `prop_am_door_comind_07a_r` |
| `0xE3FD3DAB` | Grassrivers: door | Grassrivers | -4969.9 -2560.5 1.9 | `prop_am_door_comind_07a_l` |
| `0x6C857FA1` | Grassrivers: gate, security | Grassrivers | -4605.2 -2908.6 1.0 | `prop_am_gate_security_06a` |
| `0x21569286` | Grayson: door | Grayson | -5616.6 6791.2 14.8 | `prop_am_door_comind_04a_r` |
| `0x0CEC38C9` | Grayson: door, commercial | Grayson | -5759.5 6616.5 13.8 | `prop_am_door_com_02d_l` |
| `0x0362F53D` | Grayson: door, house | Grayson | -5615.0 6782.8 14.8 | `prop_am_door_res_01a_l` |
| `0x196CF412` | Grayson: door, house | Grayson | -5657.3 6754.2 18.2 | `prop_am_door_res_01a_r` |
| `0x57E01D47` | Grayson: door, house | Grayson | -5086.9 7072.3 31.5 | `prop_am_door_res_04a_l` |
| `0x5CEE6ABA` | Grayson: door, house | Grayson | -5072.4 7069.0 30.7 | `prop_am_door_res_16a_l` |
| `0x962C8B87` | Grayson: door, house | Grayson | -5087.3 7068.2 31.5 | `prop_am_door_res_04a_l` |
| `0xC1F577FF` | Grayson: door, shop | Grayson | -5703.0 6786.9 6.2 | `prop_am_door_nb_nrb_01_shop_04_r` |
| `0xC8609D5B` | Grayson: garage door, frame, 3.5 × 3 m | Grayson | -5638.1 6763.6 16.3 | `prop_am_door_gar_03a_3m5x3mx4m5_frame` |
| `0x4C8DB16B` | Gullet Marsh: door, house | Gullet Marsh | -4110.5 -3782.5 1.2 | `prop_am_door_res_17a_r` |
| `0x54F928D0` | Hamlet: chain-link gate | Hamlet | -2808.4 -3531.3 4.9 | `prop_am_gate_fencechainlink_06a` |
| `0x5F74E977` | Hamlet: chain-link gate | Hamlet | -2653.1 -3585.8 7.7 | `prop_am_gate_fencechainlink_06a` |
| `0xD2E5248E` | Hamlet: chain-link gate | Hamlet | -2808.1 -3525.3 4.8 | `prop_am_gate_fencechainlink_06a` |
| `0xDD4FE52F` | Hamlet: chain-link gate | Hamlet | -2647.1 -3586.6 7.7 | `prop_am_gate_fencechainlink_06a` |
| `0x1FD5F908` | Hamlet: door | Hamlet | -2631.1 -3472.6 9.1 | `prop_am_door_comind_02a_r` |
| `0x32F4BB00` | Hamlet: door | Hamlet | -2613.7 -3348.2 8.4 | `prop_am_door_comind_10b_l` |
| `0x39868AFA` | Hamlet: door | Hamlet | -2497.2 -3613.4 6.8 | `prop_am_door_comind_02a_l` |
| `0x4E5276A5` | Hamlet: door | Hamlet | -2618.7 -3351.8 8.2 | `prop_am_door_comind_06a_l` |
| `0x57928613` | Hamlet: door | Hamlet | -2486.8 -3416.1 8.9 | `prop_am_door_comind_10a_r` |
| `0x60E8E9A0` | Hamlet: door | Hamlet | -2506.4 -3601.3 6.8 | `prop_am_door_comind_02a_l` |
| `0x6A6C6104` | Hamlet: door | Hamlet | -2508.8 -3603.2 6.8 | `prop_am_door_comind_07a_l` |
| `0x7A958B49` | Hamlet: door | Hamlet | -2831.2 -3345.2 4.8 | `prop_am_door_comind_07a_r` |
| `0x8D04EB4B` | Hamlet: door | Hamlet | -2678.6 -3540.2 8.2 | `prop_am_door_comind_04a_l` |
| `0x91A57431` | Hamlet: door | Hamlet | -2480.8 -3400.3 8.9 | `prop_am_door_comind_02a_l` |
| `0xAC07586C` | Hamlet: door | Hamlet | -2488.8 -3416.0 8.9 | `prop_am_door_comind_10a_l` |
| `0xC44D1227` | Hamlet: door | Hamlet | -2513.2 -3621.4 6.8 | `prop_am_door_comind_02a_r` |
| `0xD3FB2679` | Hamlet: door | Hamlet | -2489.9 -3401.3 8.9 | `prop_am_door_comind_05a_l` |
| `0xE26A5AF9` | Hamlet: door | Hamlet | -2828.4 -3349.3 4.8 | `prop_am_door_comind_07a_r` |
| `0xEBE08A7B` | Hamlet: door | Hamlet | -2945.2 -2659.7 8.1 | `prop_am_door_comind_04a_r` |
| `0xED74670E` | Hamlet: door | Hamlet | -2508.9 -3605.2 6.8 | `prop_am_door_comind_07a_r` |
| `0xF0D6B8F3` | Hamlet: door | Hamlet | -2612.7 -3336.3 9.3 | `prop_am_door_comind_10b_l` |
| `0x19AB0903` | Hamlet: door, commercial | Hamlet | -2663.1 -3539.3 9.4 | `prop_am_door_com_03b_l` |
| `0x416B5D9E` | Hamlet: door, commercial | Hamlet | -2550.7 -3639.3 8.3 | `prop_am_door_com_05a_l` |
| `0x56A2DEFB` | Hamlet: door, commercial | Hamlet | -2653.4 -3537.6 13.7 | `prop_am_door_com_03b_r` |
| `0x58F77E85` | Hamlet: door, commercial | Hamlet | -2592.2 -3177.7 8.2 | `prop_am_door_com_05a_l` |
| `0x9BE51345` | Hamlet: door, commercial | Hamlet | -2663.8 -3534.3 13.7 | `prop_am_door_com_03b_l` |
| `0xAB7A0737` | Hamlet: door, commercial | Hamlet | -2661.1 -3539.6 9.4 | `prop_am_door_com_03b_r` |
| `0xC179DE66` | Hamlet: door, commercial | Hamlet | -2663.6 -3532.3 13.7 | `prop_am_door_com_03b_r` |
| `0xE1E67580` | Hamlet: door, commercial | Hamlet | -2653.1 -3535.6 13.7 | `prop_am_door_com_03b_l` |
| `0x4E9BEE4B` | Hamlet: door, house | Hamlet | -2661.5 -3179.8 8.8 | `prop_am_door_res_07a_r` |
| `0x64C0CAC5` | Hamlet: door, house | Hamlet | -2687.3 -3177.3 8.7 | `prop_am_door_res_07a_r` |
| `0x72A8A697` | Hamlet: door, house | Hamlet | -2620.7 -3529.5 8.6 | `prop_am_door_res_12a_l` |
| `0x83092D13` | Hamlet: door, house | Hamlet | -2664.6 -3234.9 6.1 | `prop_am_door_res_03b_r` |
| `0x98D9D93B` | Hamlet: door, house | Hamlet | -2870.1 -3336.4 6.6 | `prop_am_door_res_01a_l` |
| `0x9A6A1FCE` | Hamlet: door, house | Hamlet | -2799.4 -3328.5 3.6 | `prop_am_door_res_04a_r` |
| `0xA709D8DD` | Hamlet: door, house | Hamlet | -2822.2 -3331.5 3.5 | `prop_am_door_res_16a_l` |
| `0xB4CE11B0` | Hamlet: door, house | Hamlet | -2667.5 -3226.9 6.1 | `prop_am_door_res_01a_l` |
| `0xC65B18B6` | Hamlet: door, house | Hamlet | -2645.7 -3520.1 9.4 | `prop_am_door_res_13a_r` |
| `0xE2C4D189` | Hamlet: door, house | Hamlet | -2644.1 -3520.3 9.4 | `prop_am_door_res_13a_l` |
| `0xE3CD69F4` | Hamlet: door, house | Hamlet | -2862.2 -3347.0 6.6 | `prop_am_door_res_01a_l` |
| `0xF581125B` | Hamlet: door, house | Hamlet | -2693.6 -3176.7 8.7 | `prop_am_door_res_07a_r` |
| `0x9A8A4D08` | Hamlet: door, metal bars | Hamlet | -2674.4 -3518.5 9.4 | `prop_am_door_metalbars_01a_l` |
| `0x72EEBDD8` | Hamlet: gate, security | Hamlet | -2645.4 -3518.4 9.5 | `prop_am_gate_security_06a` |
| `0x93C03250` | Hamlet: gate, yard | Hamlet | -2677.2 -3621.4 7.6 | `prop_am_gate_yard_02a_r_nc` |
| `0xE5FB56C5` | Hamlet: gate, yard | Hamlet | -2683.6 -3620.7 7.7 | `prop_am_gate_yard_02a_l_nc` |
| `0x77CCBF6F` | Key Lento: cage door, animal, small | Key Lento | -2454.8 -5980.5 3.4 | `prop_am_animal_cagedoor_small` |
| `0xE2961504` | Key Lento: cage door, animal, small | Key Lento | -2458.4 -5989.7 3.6 | `prop_am_animal_cagedoor_small` |
| `0xF2045AC9` | Key Lento: cage door, animal, small | Key Lento | -2460.2 -5982.2 3.5 | `prop_am_animal_cagedoor_small` |
| `0xF4F039B8` | Key Lento: cage door, animal, small | Key Lento | -2457.2 -5990.3 3.5 | `prop_am_animal_cagedoor_small` |
| `0x34A0F4BF` | Key Lento: chain-link gate | Key Lento | -2462.2 -5973.5 3.1 | `prop_am_gate_fencechainlink_06a` |
| `0x7F7E3771` | Key Lento: chain-link gate | Key Lento | -2425.8 -5996.1 2.6 | `prop_am_gate_fencechainlink_06a_nc` |
| `0xB1E2B879` | Key Lento: chain-link gate | Key Lento | -2422.9 -5990.8 2.4 | `prop_am_gate_fencechainlink_06a_nc` |
| `0x29CF3AAF` | Key Lento: door | Key Lento | -2812.2 -6305.4 3.4 | `prop_am_door_comind_07a_r` |
| `0x395A67E3` | Key Lento: door | Key Lento | -2463.6 -5975.5 3.4 | `prop_am_door_comind_02a_r` |
| `0x3A1E87C3` | Key Lento: door | Key Lento | -2704.2 -6144.9 3.9 | `prop_am_door_comind_01a_l` |
| `0x4574A580` | Key Lento: door | Key Lento | -3092.8 -6608.9 2.4 | `prop_am_door_comind_04a_r` |
| `0x5736EEF2` | Key Lento: door | Key Lento | -3254.1 -6552.1 1.9 | `prop_am_door_comind_05a_r` |
| `0x7F31371E` | Key Lento: door | Key Lento | -2551.4 -5882.7 2.6 | `prop_am_door_comind_06a_r` |
| `0x8B4897BD` | Key Lento: door | Key Lento | -2806.1 -6287.8 3.4 | `prop_am_door_comind_04a_r` |
| `0x8EF184F6` | Key Lento: door | Key Lento | -2813.6 -6304.0 3.4 | `prop_am_door_comind_07a_l` |
| `0x90AE21C6` | Key Lento: door | Key Lento | -2951.0 -6525.2 3.4 | `prop_am_door_comind_02a_l` |
| `0x9C2DAEF3` | Key Lento: door | Key Lento | -2948.3 -6366.6 2.1 | `prop_am_door_comind_02a_l` |
| `0xCE7E2CCE` | Key Lento: door | Key Lento | -2957.0 -6366.5 2.1 | `prop_am_door_comind_01a_r` |
| `0xD01AE482` | Key Lento: door | Key Lento | -3105.0 -6508.3 3.4 | `prop_am_door_comind_02a_r` |
| `0xF9BD5455` | Key Lento: door | Key Lento | -2311.2 -5718.4 3.0 | `prop_am_door_comind_02a_l` |
| `0x68AE5D75` | Key Lento: door, commercial | Key Lento | -2174.2 -5765.9 3.9 | `prop_am_door_com_01a_l` |
| `0x83BBFCDD` | Key Lento: door, commercial | Key Lento | -2955.2 -6513.0 3.4 | `prop_am_door_com_09a_l` |
| `0xB3FD330C` | Key Lento: door, commercial | Key Lento | -2695.5 -6148.7 3.9 | `prop_am_door_com_06a_l` |
| `0xBDD487C4` | Key Lento: door, commercial | Key Lento | -2173.5 -5767.8 3.9 | `prop_am_door_com_01a_r` |
| `0xBDEB33DF` | Key Lento: door, commercial | Key Lento | -3104.3 -6614.4 2.4 | `prop_am_door_com_03e_r` |
| `0xE826FDEC` | Key Lento: door, commercial | Key Lento | -2478.8 -5967.6 3.4 | `prop_am_door_com_03e_l` |
| `0xF99255BD` | Key Lento: door, commercial | Key Lento | -2689.9 -6150.5 3.9 | `prop_am_door_com_06a_l` |
| `0xFB56D94A` | Key Lento: door, commercial | Key Lento | -2688.9 -6148.8 3.9 | `prop_am_door_com_06a_r` |
| `0x2BDCD9A2` | Key Lento: door, house | Key Lento | -2748.3 -6202.3 3.0 | `prop_am_door_res_03a_l` |
| `0x4955D3FB` | Key Lento: door, house | Key Lento | -2950.8 -6375.0 2.1 | `prop_am_door_res_03a_l` |
| `0x541D28B4` | Key Lento: door, house | Key Lento | -2556.0 -5831.9 2.3 | `prop_am_door_res_04a_r` |
| `0x9B517825` | Key Lento: door, house | Key Lento | -2949.3 -6373.7 2.1 | `prop_am_door_res_03a_r` |
| `0xAA889B8A` | Key Lento: door, house | Key Lento | -2860.0 -6497.0 2.6 | `prop_am_door_res_01a_r` |
| `0xB16E4046` | Key Lento: door, house | Key Lento | -2969.0 -6651.3 6.3 | `prop_am_door_res_03a_l` |
| `0xB35AA543` | Key Lento: door, house | Key Lento | -2271.3 -5917.7 5.7 | `prop_am_door_res_06a_l` |
| `0xB6546E93` | Key Lento: door, house | Key Lento | -2747.0 -6200.8 3.0 | `prop_am_door_res_03a_r` |
| `0xB93E38F5` | Key Lento: door, house | Key Lento | -2851.5 -6502.0 2.6 | `prop_am_door_res_01a_r` |
| `0xD195B588` | Key Lento: door, house | Key Lento | -2002.3 -5711.7 1.2 | `prop_am_door_res_12a_l` |
| `0xE28F60E2` | Key Lento: door, house | Key Lento | -2012.1 -5711.7 1.2 | `prop_am_door_res_12a_r` |
| `0xF573B0A3` | Key Lento: door, house | Key Lento | -2776.5 -6498.3 6.6 | `prop_am_door_res_01a_l` |
| `0x20C15CF4` | Key Lento: door, trailer, truck | Key Lento | -2684.3 -6050.0 3.1 | `prop_am_door_trailer_truck_01a_r` |
| `0xE82FB906` | Key Lento: gate, fence, wire | Key Lento | -2454.3 -5990.2 3.4 | `prop_am_gate_fence_wire_03a_r` |
| `0x3CBE2860` | Key Lento: gate, wire fence | Key Lento | -3064.1 -6645.2 2.1 | `prop_am_gate_fencewire_01a` |
| `0x4A9A341B` | Key Lento: gate, wire fence | Key Lento | -3070.5 -6650.2 2.0 | `prop_am_gate_fencewire_01a` |
| `0x697708FF` | Key Lento: gate, wire fence | Key Lento | -2633.5 -6068.9 3.0 | `prop_am_gate_fencewire_01a` |
| `0x8783C518` | Key Lento: gate, wire fence | Key Lento | -2629.3 -6061.9 3.0 | `prop_am_gate_fencewire_01a` |
| `0x0755B0E4` | Key Lento: wooden gate, house | Key Lento | -2752.6 -6398.6 3.9 | `prop_am_gate_fencewood_res_02a` |
| `0x6FDF71B4` | Key Lento: wooden gate, house | Key Lento | -2821.7 -6298.0 3.4 | `prop_am_gate_fencewood_res_01a` |
| `0x884132BD` | Key Lento: wooden gate, house | Key Lento | -2754.9 -6400.8 3.9 | `prop_am_gate_fencewood_res_02a` |
| `0x667E5319` | La Perle: barrier, bridge | La Perle | -958.7 1802.6 8.2 | `prop_am_barrier_bridge_01c_r` |
| `0xAD4AA978` | La Perle: barrier, bridge | La Perle | -909.6 1765.1 8.0 | `prop_am_barrier_bridge_01c_r` |
| `0x5AB9CCCF` | La Perle: chain-link gate | La Perle | -1081.2 1430.6 3.7 | `prop_am_gate_fencechainlink_06b` |
| `0x991B1909` | La Perle: chain-link gate | La Perle | -994.6 1244.6 3.9 | `prop_am_gate_fencechainlink_02a` |
| `0xD3700DB2` | La Perle: chain-link gate | La Perle | -1034.0 1245.6 4.0 | `prop_am_gate_fencechainlink_02a` |
| `0x15F92366` | La Perle: door | La Perle | -666.4 1339.9 1.6 | `prop_am_door_comind_06a_l` |
| `0x54E5405A` | La Perle: door | La Perle | -984.2 1353.2 3.6 | `prop_am_door_comind_06a_l` |
| `0x774FBB63` | La Perle: door | La Perle | -651.3 1339.8 1.6 | `prop_am_door_comind_06a_l` |
| `0x9617EB75` | La Perle: door | La Perle | -687.3 1369.3 2.6 | `prop_am_door_comind_06a_l` |
| `0x97CE166D` | La Perle: door | La Perle | -997.6 1489.4 3.5 | `prop_am_door_comind_07a_r` |
| `0xB3BFBFE7` | La Perle: door | La Perle | -1075.2 1256.8 4.2 | `prop_am_door_comind_06a_l` |
| `0xBCDC5B3B` | La Perle: door | La Perle | -719.1 1320.2 12.0 | `prop_am_door_tigercage_01a` |
| `0xBFCBE668` | La Perle: door | La Perle | -997.7 1487.4 3.5 | `prop_am_door_comind_07a_l` |
| `0xE6BFA642` | La Perle: door | La Perle | -1036.1 1602.5 3.6 | `prop_am_door_comind_06a_r` |
| `0xF9439226` | La Perle: door | La Perle | -1093.2 1212.3 4.4 | `prop_am_door_comind_06a_r` |
| `prop_am_door_com_03f_l` | La Perle: door, commercial | La Perle | -1013.3 1492.5 3.5 | `prop_am_door_com_03f_l` |
| `0x477B9803` | La Perle: door, construction site | La Perle | -1083.0 1486.5 4.3 | `prop_am_door_construction_01a_l` |
| `0x6958F5E2` | La Perle: door, construction site | La Perle | -1116.4 1470.0 4.3 | `prop_am_door_construction_01a_l` |
| `0x0AFD13D2` | La Perle: door, house | La Perle | -1127.2 1355.4 4.5 | `prop_am_door_res_02a_r` |
| `0x129A252B` | La Perle: door, house | La Perle | -782.5 1716.3 4.8 | `prop_am_door_res_01a_r` |
| `0x12A1B6BB` | La Perle: door, house | La Perle | -773.6 1479.6 2.9 | `prop_am_door_res_01a_r` |
| `0x30D3147A` | La Perle: door, house | La Perle | -837.6 1447.6 3.0 | `prop_am_door_res_07a_r` |
| `0x382E81D4` | La Perle: door, house | La Perle | -777.8 1470.7 2.9 | `prop_am_door_res_01a_r` |
| `0x3C37F647` | La Perle: door, house | La Perle | -1118.3 1358.4 4.5 | `prop_am_door_res_02a_l` |
| `0x42FC5BBD` | La Perle: door, house | La Perle | -699.1 1323.2 5.0 | `prop_am_door_res_07a_l` |
| `0x62568239` | La Perle: door, house | La Perle | -871.3 1580.9 4.2 | `prop_am_door_res_02a_r` |
| `0x703D17FF` | La Perle: door, house | La Perle | -868.0 1527.2 3.6 | `prop_am_door_res_02a_r` |
| `0x80FACD88` | La Perle: door, house | La Perle | -710.1 1302.0 5.0 | `prop_am_door_res_07a_l` |
| `0x82C7BD14` | La Perle: door, house | La Perle | -863.7 1536.1 3.6 | `prop_am_door_res_02a_r` |
| `0x86C43C8B` | La Perle: door, house | La Perle | -983.0 1491.1 6.5 | `prop_am_door_res_07a_l` |
| `0xAC161BCE` | La Perle: door, house | La Perle | -791.9 1714.4 4.8 | `prop_am_door_res_04a_l` |
| `0xCBE0ECB6` | La Perle: door, house | La Perle | -786.9 1704.3 4.8 | `prop_am_door_res_04a_l` |
| `0xD0395473` | La Perle: door, house | La Perle | -748.2 1779.4 3.5 | `prop_am_door_res_07a_l` |
| `0xDD778DC4` | La Perle: door, house | La Perle | -812.6 1420.1 6.1 | `prop_am_door_res_07a_r` |
| `0xE3D40532` | La Perle: door, house | La Perle | -862.3 1576.6 4.2 | `prop_am_door_res_02a_l` |
| `0x648626D3` | La Perle: door, trailer, truck | La Perle | -689.5 1558.2 2.8 | `prop_am_door_trailer_truck_01a_l` |
| `0x7F9A5C7D` | La Perle: door, trailer, truck | La Perle | -1180.7 1345.4 4.9 | `prop_am_door_trailer_truck_01a_r` |
| `0x9C031556` | La Perle: door, trailer, truck | La Perle | -1186.0 1340.2 4.9 | `prop_am_door_trailer_truck_01a_l` |
| `0xC6FEEF30` | La Perle: door, trailer, truck | La Perle | -689.5 1549.9 2.8 | `prop_am_door_trailer_truck_01a_l` |
| `0x47EE156E` | La Perle: gate, fence, wire | La Perle | -1060.0 1486.9 3.6 | `prop_am_gate_fence_wire_03a_l` |
| `0x64C63C8E` | La Perle: gate, fence, wire | La Perle | -1123.1 1454.4 4.1 | `prop_am_gate_fence_wire_03a_l` |
| `0x956DB070` | La Perle: gate, fence, wire | La Perle | -1060.1 1483.8 3.6 | `prop_am_gate_fence_wire_03a_l` |
| `0x1A2F86EC` | La Perle: gate, wire fence | La Perle | -1405.6 1557.0 2.8 | `prop_am_gate_fencewire_01a` |
| `0x5033BF67` | La Perle: gate, wire fence | La Perle | -1176.2 1305.2 4.5 | `prop_am_gate_fencewire_01a` |
| `0x5916F4DD` | La Perle: gate, wire fence | La Perle | -1717.7 1713.3 2.9 | `prop_am_gate_fencewire_01c` |
| `0x600E1A35` | La Perle: gate, wire fence | La Perle | -1131.6 1454.6 4.1 | `prop_am_gate_fencewire_01a` |
| `0x870054F2` | La Perle: gate, wire fence | La Perle | -1157.8 1275.5 4.5 | `prop_am_gate_fencewire_01a` |
| `0x93AAB624` | La Perle: gate, wire fence | La Perle | -1156.6 1335.2 4.3 | `prop_am_gate_fencewire_01a` |
| `0xB8267F1B` | La Perle: gate, wire fence | La Perle | -1156.4 1327.1 4.3 | `prop_am_gate_fencewire_01a` |
| `0xCADC4568` | La Perle: gate, wire fence | La Perle | -1059.9 1491.3 3.7 | `prop_am_gate_fencewire_01a` |
| `0xD7E04EBA` | La Perle: gate, wire fence | La Perle | -1168.1 1305.1 4.5 | `prop_am_gate_fencewire_01a` |
| `0xDCD793C2` | La Perle: gate, wire fence | La Perle | -1139.7 1454.9 4.1 | `prop_am_gate_fencewire_01a` |
| `0xE273D9C9` | La Perle: gate, wire fence | La Perle | -1398.8 1561.5 2.8 | `prop_am_gate_fencewire_01a` |
| `0xE445F08A` | La Perle: gate, wire fence | La Perle | -1080.0 1588.0 3.7 | `prop_am_gate_fencewire_01a` |
| `0xE90581BA` | La Perle: gate, wire fence | La Perle | -1059.8 1499.4 3.6 | `prop_am_gate_fencewire_01a` |
| `0xF4FF2CAB` | La Perle: gate, wire fence | La Perle | -1725.5 1710.1 3.0 | `prop_am_gate_fencewire_01c` |
| `0x438AAA96` | Lake Leonida: door | Lake Leonida | -1517.6 4499.9 20.9 | `prop_am_door_nm01_01a_l` |
| `0x5CFD2D4D` | Lake Leonida: door | Lake Leonida | -2527.6 5450.6 33.5 | `prop_am_door_metalbunker_01a_r` |
| `0xB8715F0A` | Lake Leonida: door | Lake Leonida | -1515.3 4477.2 20.9 | `prop_am_door_nm01_01a_l` |
| `0x3C087506` | Lake Leonida: door, bunker | Lake Leonida | -2527.9 5451.4 33.5 | `prop_am_door_surv_bunker_01a_l` |
| `0x533CA376` | Lake Leonida: door, bunker | Lake Leonida | -2529.0 5456.0 33.5 | `prop_am_door_surv_bunker_01a_r` |
| `0x163A44A1` | Lake Leonida: door, house | Lake Leonida | -1849.8 5650.2 27.0 | `prop_am_door_res_willie_01a_l` |
| `0x4C112F92` | Lake Tallaloko: door | Lake Tallaloko | -1186.8 7615.4 3.0 | `prop_am_door_comind_07a_r` |
| `0x574D15D3` | Lake Tallaloko: door | Lake Tallaloko | -1419.1 7149.5 31.9 | `prop_am_door_comind_10a_l` |
| `0xCE0EB45D` | Lake Tallaloko: door | Lake Tallaloko | -1355.2 7127.5 31.2 | `prop_am_door_comind_10b_r` |
| `0xE04C5802` | Lake Tallaloko: door | Lake Tallaloko | -1188.6 7616.3 3.0 | `prop_am_door_comind_07a_l` |
| `0xEB56DED5` | Lake Tallaloko: door | Lake Tallaloko | -1425.0 7149.5 31.9 | `prop_am_door_comind_10a_r` |
| `0xF586FD00` | Lake Tallaloko: door | Lake Tallaloko | -1362.5 7107.5 31.2 | `prop_am_door_comind_10b_l` |
| `0x3B931A1D` | Leaf Links: door, house | Leaf Links | 544.3 2219.4 3.5 | `prop_am_door_res_12c_r` |
| `0x401FBEE8` | Leaf Links: door, house | Leaf Links | 543.2 2206.3 3.5 | `prop_am_door_res_12c_l` |
| `0x452E52E6` | Leaf Links: door, house | Leaf Links | 537.2 2206.1 3.5 | `prop_am_door_res_12c_r` |
| `0x808FC9B4` | Leaf Links: door, house | Leaf Links | 535.6 2206.1 3.5 | `prop_am_door_res_12c_l` |
| `0x8A2352F2` | Leaf Links: door, house | Leaf Links | 544.9 2206.4 3.5 | `prop_am_door_res_12c_r` |
| `0x93B6ABAB` | Leaf Links: door, house | Leaf Links | 536.9 2219.2 3.5 | `prop_am_door_res_12c_r` |
| `0xA65DD085` | Leaf Links: door, house | Leaf Links | 535.2 2219.1 3.5 | `prop_am_door_res_12c_l` |
| `0xE6B6F05E` | Leaf Links: door, house | Leaf Links | 542.7 2219.4 3.5 | `prop_am_door_res_12c_l` |
| `0xF5C556E1` | Leaf Links: door, house | Leaf Links | 541.0 2206.2 3.5 | `prop_am_door_res_12c_r` |
| `0xFB59620D` | Leaf Links: door, house | Leaf Links | 539.4 2206.2 3.5 | `prop_am_door_res_12c_l` |
| `0x11100923` | Leaf Links: gate, house | Leaf Links | 538.3 2286.2 3.4 | `prop_am_gate_res_06a_l` |
| `0x32155E0C` | Leaf Links: gate, house | Leaf Links | 563.6 2287.1 3.3 | `prop_am_gate_res_04b_l` |
| `0x5ED52E37` | Leaf Links: gate, house | Leaf Links | 512.9 2213.5 2.9 | `prop_am_gate_res_06a_r` |
| `0x73AC4E5A` | Leaf Links: gate, house | Leaf Links | 536.7 2286.1 3.4 | `prop_am_gate_res_06a_r` |
| `0x7B5BD70E` | Leaf Links: gate, house | Leaf Links | 515.1 2252.7 2.8 | `prop_am_gate_res_04a_l` |
| `0x8949ED60` | Leaf Links: gate, house | Leaf Links | 511.4 2285.3 3.3 | `prop_am_gate_res_04b_r` |
| `0x8FF519D2` | Leaf Links: gate, house | Leaf Links | 559.5 2286.9 3.3 | `prop_am_gate_res_04b_r` |
| `0xC0806152` | Leaf Links: gate, house | Leaf Links | 511.6 2252.5 2.8 | `prop_am_gate_res_04a_r` |
| `0xEEB14DED` | Leaf Links: gate, house | Leaf Links | 514.6 2213.6 2.9 | `prop_am_gate_res_06a_l` |
| `0xF5E6468F` | Leaf Links: gate, house | Leaf Links | 515.4 2285.5 3.3 | `prop_am_gate_res_04b_l` |
| `0x36BD87D8` | Leaf Links: gate, wire fence | Leaf Links | 261.0 2353.7 5.4 | `prop_am_gate_fencewire_01a` |
| `0x924BDA80` | Leaf Links: gate, wire fence | Leaf Links | 267.7 2349.2 5.4 | `prop_am_gate_fencewire_01a` |
| `0x07923D98` | Leith River: door, commercial | Leith River | -203.2 4059.4 5.6 | `prop_am_door_com_04a_l` |
| `0x08BFAE66` | Leith River: door, commercial | Leith River | -201.6 4019.1 5.6 | `prop_am_door_com_01a_l` |
| `0x0EA72FD7` | Leith River: door, commercial | Leith River | -155.3 3953.3 5.6 | `prop_am_door_com_01a_r` |
| `0x2C1FF28E` | Leith River: door, commercial | Leith River | -131.7 3963.3 5.6 | `prop_am_door_com_23a_r` |
| `0x464D1C2E` | Leith River: door, commercial | Leith River | -186.6 3971.6 5.6 | `prop_am_door_com_01a_r` |
| `0x58B9DFEA` | Leith River: door, commercial | Leith River | -201.2 4059.4 5.6 | `prop_am_door_com_04a_r` |
| `0x5C7855EE` | Leith River: door, commercial | Leith River | -184.6 4019.1 5.6 | `prop_am_door_com_01a_r` |
| `0x76C17D06` | Leith River: door, commercial | Leith River | -201.6 3971.6 5.6 | `prop_am_door_com_01a_r` |
| `0x79D88344` | Leith River: door, commercial | Leith River | -184.6 3971.6 5.6 | `prop_am_door_com_01a_l` |
| `0x83B0CA59` | Leith River: door, commercial | Leith River | -153.3 3953.3 5.6 | `prop_am_door_com_01a_l` |
| `0x877F42AE` | Leith River: door, commercial | Leith River | -180.2 4048.4 5.6 | `prop_am_door_com_01a_l` |
| `0x8E4366AB` | Leith River: door, commercial | Leith River | -133.7 3963.3 5.6 | `prop_am_door_com_23a_l` |
| `0x9569C7D0` | Leith River: door, commercial | Leith River | -199.6 4019.1 5.6 | `prop_am_door_com_01a_r` |
| `0x984780E6` | Leith River: door, commercial | Leith River | -180.2 4046.4 5.6 | `prop_am_door_com_01a_r` |
| `0xA994E2AC` | Leith River: door, commercial | Leith River | -199.6 3971.7 5.6 | `prop_am_door_com_01a_l` |
| `0xB079FDF0` | Leith River: door, commercial | Leith River | -186.6 4019.1 5.6 | `prop_am_door_com_01a_l` |
| `0x14B90670` | Leith River: door, house | Leith River | 96.9 3563.6 2.7 | `prop_am_door_res_03b_r` |
| `0x344C1220` | Leith River: door, house | Leith River | -14.1 3507.6 2.7 | `prop_am_door_res_03b_r` |
| `0xCD7A8BB6` | Leith River: door, house | Leith River | -79.3 3595.0 2.7 | `prop_am_door_res_03b_r` |
| `0x79B67FE0` | Leith River: gate, garden | Leith River | 12.9 3523.7 2.8 | `prop_am_gate_garden_01a` |
| `0xACB4D38E` | Leith River: gate, garden | Leith River | 13.4 3505.2 2.7 | `prop_am_gate_garden_01a` |
| `0x24742034` | Leith River: gate, security | Leith River | -8.9 4275.9 3.4 | `prop_am_gate_int_ter2b_security_01a_l` |
| `0x7D6F237E` | Leith River: gate, security | Leith River | -44.3 4272.4 3.4 | `prop_am_gate_int_ter2b_security_01a_l` |
| `0xDB4A5F2B` | Leith River: gate, security | Leith River | -42.1 4273.1 3.4 | `prop_am_gate_int_ter2b_security_01a_r` |
| `0x22CEFECF` | Leonida Bay: cargo ship, door | Leonida Bay | -6463.9 -4309.6 -24.6 | `prefab_am_cargo_ship_door_dyn_01` |
| `0x490A0C8E` | Leonida Bay: cargo ship, door | Leonida Bay | -6449.4 -4319.0 2.0 | `prefab_am_cargo_ship_door_dyn_01` |
| `0xF74EF6E3` | Leonida Bay: cargo ship, door | Leonida Bay | -6450.3 -4319.0 -27.8 | `prefab_am_cargo_ship_door_dyn_01` |
| `0x0300D7D3` | Leonida Bay: cargo ship, doors | Leonida Bay | -6506.1 -4393.1 1.5 | `prefab_am_cargo_ship_doors_01` |
| `0x049B7523` | Leonida Bay: cargo ship, doors | Leonida Bay | -6502.0 -4406.4 7.8 | `prefab_am_cargo_ship_doors_01` |
| `0x175CB7EB` | Leonida Bay: cargo ship, doors | Leonida Bay | -6504.9 -4389.2 29.1 | `prefab_am_cargo_ship_doors_01` |
| `0x1BFFE0DA` | Leonida Bay: cargo ship, doors | Leonida Bay | -6497.0 -4400.3 14.2 | `prefab_am_cargo_ship_doors_01_r` |
| `0x276060E0` | Leonida Bay: cargo ship, doors | Leonida Bay | -6496.5 -4400.5 17.4 | `prefab_am_cargo_ship_doors_01_r` |
| `0x33E74090` | Leonida Bay: cargo ship, doors | Leonida Bay | -6497.5 -4400.1 10.9 | `prefab_am_cargo_ship_doors_01_r` |
| `0x3EF91B0E` | Leonida Bay: cargo ship, doors | Leonida Bay | -6495.4 -4401.0 24.0 | `prefab_am_cargo_ship_doors_01_r` |
| `0x579FC162` | Leonida Bay: cargo ship, doors | Leonida Bay | -6509.1 -4392.9 20.0 | `prefab_am_cargo_ship_doors_01` |
| `0x5F7CAC2F` | Leonida Bay: cargo ship, doors | Leonida Bay | -6492.8 -4400.6 1.7 | `prefab_am_cargo_ship_doors_01_r` |
| `0x61970792` | Leonida Bay: cargo ship, doors | Leonida Bay | -6502.5 -4406.2 4.6 | `prefab_am_cargo_ship_doors_01` |
| `0x6A40C1A7` | Leonida Bay: cargo ship, doors | Leonida Bay | -6500.3 -4407.1 -13.6 | `prefab_am_cargo_ship_doors_01` |
| `0x6C23810C` | Leonida Bay: cargo ship, doors | Leonida Bay | -6509.6 -4392.7 16.8 | `prefab_am_cargo_ship_doors_01` |
| `0x7B8B643C` | Leonida Bay: cargo ship, doors | Leonida Bay | -6501.1 -4407.1 -16.8 | `prefab_am_cargo_ship_doors_01` |
| `0x7E72C171` | Leonida Bay: cargo ship, doors | Leonida Bay | -6515.2 -4398.6 7.2 | `prefab_am_cargo_ship_doors_01` |
| `0x8DE3F490` | Leonida Bay: cargo ship, doors | Leonida Bay | -6510.2 -4392.4 13.5 | `prefab_am_cargo_ship_doors_01` |
| `0x96DC9AEE` | Leonida Bay: cargo ship, doors | Leonida Bay | -6495.0 -4400.5 -8.0 | `prefab_am_cargo_ship_doors_01_r` |
| `0xA0C09354` | Leonida Bay: cargo ship, doors | Leonida Bay | -6513.7 -4399.6 -13.8 | `prefab_am_cargo_ship_doors_01_r` |
| `0xA54A67AB` | Leonida Bay: cargo ship, doors | Leonida Bay | -6508.0 -4393.4 26.6 | `prefab_am_cargo_ship_doors_01` |
| `0xA735275F` | Leonida Bay: cargo ship, doors | Leonida Bay | -6508.5 -4393.1 23.3 | `prefab_am_cargo_ship_doors_01` |
| `0xA8AE3E91` | Leonida Bay: cargo ship, doors | Leonida Bay | -6495.8 -4400.5 -11.2 | `prefab_am_cargo_ship_doors_01_r` |
| `0xAAE7AEC8` | Leonida Bay: cargo ship, doors | Leonida Bay | -6495.9 -4400.8 20.7 | `prefab_am_cargo_ship_doors_01_r` |
| `0xB37A5429` | Leonida Bay: cargo ship, doors | Leonida Bay | -6493.5 -4400.6 -1.5 | `prefab_am_cargo_ship_doors_01_r` |
| `0xB6F959DC` | Leonida Bay: cargo ship, doors | Leonida Bay | -6514.6 -4398.8 10.4 | `prefab_am_cargo_ship_doors_01_r` |
| `0xBC4D4A6D` | Leonida Bay: cargo ship, doors | Leonida Bay | -6508.4 -4393.0 -8.2 | `prefab_am_cargo_ship_doors_01` |
| `0xC58B784B` | Leonida Bay: cargo ship, doors | Leonida Bay | -6494.3 -4400.5 -4.8 | `prefab_am_cargo_ship_doors_01_r` |
| `0xC9976501` | Leonida Bay: cargo ship, doors | Leonida Bay | -6512.9 -4399.6 -10.6 | `prefab_am_cargo_ship_doors_01_r` |
| `0xD5D37D7D` | Leonida Bay: cargo ship, doors | Leonida Bay | -6506.9 -4393.0 -1.7 | `prefab_am_cargo_ship_doors_01` |
| `0xE38B18E8` | Leonida Bay: cargo ship, doors | Leonida Bay | -6507.6 -4393.0 -5.0 | `prefab_am_cargo_ship_doors_01` |
| `0xF1523476` | Leonida Bay: cargo ship, doors | Leonida Bay | -6505.4 -4393.1 4.7 | `prefab_am_cargo_ship_doors_01` |
| `0xF1B5EC9A` | Leonida Bay: cargo ship, doors | Leonida Bay | -6492.3 -4396.8 26.5 | `prefab_am_cargo_ship_doors_01_r` |
| `0x38B74FC2` | Leonida State Prison: door, house | Leonida State Prison | -5612.7 1083.6 53.5 | `prop_am_door_res_01a_l` |
| `0xE311EFDC` | Leonida State Prison: door, house | Leonida State Prison | -5617.5 1095.0 53.5 | `prop_am_door_res_01a_l` |
| `0xFDE30A9F` | Leonida State Prison: door, house | Leonida State Prison | -4976.0 2105.0 25.5 | `prop_am_door_res_17a_l` |
| `0x08B6EC00` | Little Cuba: barrier, train | Little Cuba | -1542.6 453.0 2.8 | `prop_am_barrier_train_01c` |
| `0x45379F49` | Little Cuba: barrier, train | Little Cuba | -1437.7 -375.6 3.0 | `prop_am_barrier_train_01c` |
| `0xBC9C53CC` | Little Cuba: barrier, train | Little Cuba | -1545.9 477.7 2.8 | `prop_am_barrier_train_01c` |
| `0xC4EDC9E0` | Little Cuba: barrier, train | Little Cuba | -1534.5 478.3 3.0 | `prop_am_barrier_train_01c` |
| `0xDA690F65` | Little Cuba: barrier, train | Little Cuba | -1527.5 458.6 3.1 | `prop_am_barrier_train_01c` |
| `0x717E4CE1` | Little Cuba: chain-link gate | Little Cuba | -1394.4 -213.8 2.8 | `prop_am_gate_fencechainlink_06a` |
| `0x9B6520B6` | Little Cuba: chain-link gate | Little Cuba | -1394.8 -207.7 2.6 | `prop_am_gate_fencechainlink_06a` |
| `0x07CB8432` | Little Cuba: door | Little Cuba | -1131.8 400.6 2.9 | `prop_am_door_comind_08a_l` |
| `0x1280B78E` | Little Cuba: door | Little Cuba | -880.0 70.6 152.0 | `prop_am_door_comind_10a_r` |
| `0x35345C15` | Little Cuba: door | Little Cuba | -1511.1 234.1 2.3 | `prop_am_door_comind_01a_r` |
| `0x38B815F5` | Little Cuba: door | Little Cuba | -1339.5 438.4 1.2 | `prop_am_door_comind_05a_r` |
| `0x6878389D` | Little Cuba: door | Little Cuba | -1430.7 175.6 2.2 | `prop_am_door_comind_06a_r` |
| `0x71499B38` | Little Cuba: door | Little Cuba | -1224.7 -412.6 2.3 | `prop_am_door_comind_07a_l` |
| `0x7BDFFA60` | Little Cuba: door | Little Cuba | -1135.0 380.5 2.7 | `prop_am_door_comind_10a_l` |
| `0x81AC062C` | Little Cuba: door | Little Cuba | -1133.0 380.5 2.7 | `prop_am_door_comind_10a_r` |
| `0x8268B86B` | Little Cuba: door | Little Cuba | -1168.8 227.2 1.6 | `prop_am_door_comind_04a_l` |
| `0x8A408630` | Little Cuba: door | Little Cuba | -1511.1 212.0 2.3 | `prop_am_door_comind_01a_l` |
| `0x8CB42BF7` | Little Cuba: door | Little Cuba | -880.0 72.6 152.0 | `prop_am_door_comind_10a_l` |
| `0x907C4669` | Little Cuba: door | Little Cuba | -1151.1 -93.9 0.9 | `prop_am_door_comind_06a_l` |
| `0x9F22E45F` | Little Cuba: door | Little Cuba | -1128.1 392.0 2.7 | `prop_am_door_comind_02a_r` |
| `0xBB91AFC7` | Little Cuba: door | Little Cuba | -1222.9 -411.7 2.3 | `prop_am_door_comind_07a_r` |
| `0xDAFCCD64` | Little Cuba: door | Little Cuba | -1153.6 15.5 0.4 | `prop_am_door_comind_05a_l` |
| `0xDFC5B4B5` | Little Cuba: door | Little Cuba | -1412.1 187.6 1.6 | `prop_am_door_comind_06a_r` |
| `0xE4A056C9` | Little Cuba: door | Little Cuba | -1531.6 243.9 2.7 | `prop_am_door_comind_04a_l` |
| `0xF366156E` | Little Cuba: door | Little Cuba | -1223.7 -404.5 2.3 | `prop_am_door_comind_05a_r` |
| `0xF95177B1` | Little Cuba: door | Little Cuba | -1133.8 400.6 2.9 | `prop_am_door_comind_08a_r` |
| `0x61D88C36` | Little Cuba: door, 1.1 m | Little Cuba | -1172.3 17.5 0.3 | `mint_door_07a_1m1_xx_b` |
| `0x12BF4A3C` | Little Cuba: door, commercial | Little Cuba | -1297.6 441.8 5.4 | `prop_am_door_com_03b_r` |
| `0x1E3EA98F` | Little Cuba: door, commercial | Little Cuba | -1164.9 -134.2 0.9 | `prop_am_door_com_03b_r` |
| `0x2279E9B1` | Little Cuba: door, commercial | Little Cuba | -1303.7 452.2 5.4 | `prop_am_door_com_03f_l` |
| `0x48F9B678` | Little Cuba: door, commercial | Little Cuba | -1299.6 441.5 5.4 | `prop_am_door_com_03b_l` |
| `0x4DDC4F53` | Little Cuba: door, commercial | Little Cuba | -1193.1 226.5 0.6 | `prop_am_door_com_03b_l` |
| `0x680F03BC` | Little Cuba: door, commercial | Little Cuba | -1192.8 224.5 0.6 | `prop_am_door_com_03b_r` |
| `0x7EBEC427` | Little Cuba: door, commercial | Little Cuba | -1175.1 -112.1 0.9 | `prop_am_door_com_03b_r` |
| `prop_am_door_com_03g_l` | Little Cuba: door, commercial | Little Cuba | -1289.1 401.3 1.3 | `prop_am_door_com_03g_l` |
| `0x95D07246` | Little Cuba: door, commercial | Little Cuba | -1175.1 -110.1 0.9 | `prop_am_door_com_03b_l` |
| `0xBF154A87` | Little Cuba: door, commercial | Little Cuba | -1213.6 83.1 0.1 | `prop_am_door_com_01a_l` |
| `0xDB940388` | Little Cuba: door, commercial | Little Cuba | -1213.6 85.1 0.1 | `prop_am_door_com_01a_r` |
| `0xF51DD74E` | Little Cuba: door, commercial | Little Cuba | -1166.9 -134.2 0.9 | `prop_am_door_com_03b_l` |
| `0x21223860` | Little Cuba: door, house | Little Cuba | -1252.0 -84.6 2.6 | `prop_am_door_res_07a_r` |
| `0x30CF57BA` | Little Cuba: door, house | Little Cuba | -1247.3 -75.9 2.6 | `prop_am_door_res_07a_r` |
| `0x36632799` | Little Cuba: door, house | Little Cuba | -1034.9 92.7 2.7 | `prop_am_door_res_01a_l` |
| `0xA6F19110` | Little Cuba: door, house | Little Cuba | -1050.6 -55.5 2.2 | `prop_am_door_res_01a_r` |
| `0xA8D23D9A` | Little Cuba: door, house | Little Cuba | -1163.2 -219.6 5.1 | `prop_am_door_res_07a_r` |
| `0xBA8AEB33` | Little Cuba: door, house | Little Cuba | -1256.7 -80.8 2.6 | `prop_am_door_res_07a_l` |
| `0x2202F333` | Little Cuba: gate, fence, wire | Little Cuba | -1126.5 378.9 2.2 | `prop_am_gate_fence_wire_03a_r` |
| `prop_am_gate_fencewire_01d_l` | Little Cuba: gate, fence, wire | Little Cuba | -1547.4 259.8 2.5 | `prop_am_gate_fence_wire_03a_r` |
| `prop_am_gate_fencewire_01d_r` | Little Cuba: gate, fence, wire | Little Cuba | -1547.5 255.8 2.5 | `prop_am_gate_fence_wire_03a_r` |
| `0x941F298A` | Little Cuba: gate, fence, wire | Little Cuba | -1122.4 378.9 2.2 | `prop_am_gate_fence_wire_03a_r` |
| `0x3A89AD87` | Little Cuba: gate, wire fence | Little Cuba | -1270.5 -379.9 2.4 | `prop_am_gate_fencewire_01c` |
| `0x60EE9127` | Little Hardin Island: door, house | Little Hardin Island | 523.7 6418.0 4.9 | `prop_am_door_res_17a_r` |
| `0x1C6A5318` | MacAlister Gold Mine: door | MacAlister Gold Mine | -4248.6 7354.6 46.8 | `prop_am_door_comind_11a_r` |
| `0x2EB9F7B7` | MacAlister Gold Mine: door | MacAlister Gold Mine | -4248.5 7356.3 46.8 | `prop_am_door_comind_11a_l` |
| `0x1EAA839A` | MacAlister Gold Mine: door, commercial | MacAlister Gold Mine | -4237.5 7356.1 49.6 | `prop_am_door_com_06c_l` |
| `0xE85BB4B6` | MacAlister Gold Mine: door, construction site | MacAlister Gold Mine | -4548.3 7528.2 2.9 | `prop_am_door_construction_01a_l` |
| `0x9D170E4E` | MacAlister Gold Mine: door, house | MacAlister Gold Mine | -4237.5 7346.4 49.6 | `prop_am_door_res_03b_r` |
| `0xD902963D` | MacAlister Gold Mine: door, house | MacAlister Gold Mine | -3880.2 7914.2 106.9 | `prop_am_door_res_17a_l` |
| `0xD3BAF0EF` | Manifest Canyon: door | Manifest Canyon | -5243.5 5573.4 204.2 | `prop_am_door_comind_02a_l` |
| `0x6C7CEDF6` | Manifest Canyon: door, peach, house | Manifest Canyon | -5863.8 5226.9 68.5 | `prop_am_door_peach_orc_house_01a_l` |
| `0x0652753E` | Millport: door | Millport | -1434.8 6374.0 40.2 | `prop_am_door_comind_06a_r` |
| `0x27308F68` | Millport: door | Millport | -1110.3 6488.2 29.6 | `prop_am_door_comind_01a_r` |
| `0x8971A2EC` | Millport: door | Millport | -1101.5 6492.9 29.6 | `prop_am_door_comind_01a_r` |
| `0x60008C6A` | Millport: door, house | Millport | -1047.4 6384.1 30.9 | `prop_am_door_res_02a_l` |
| `0xBA1F5532` | Millport: door, house | Millport | -1098.3 6479.6 29.6 | `prop_am_door_res_07a_r` |
| `0x3BB1B4B1` | Millport: garage door, frame, 3.5 × 3 m | Millport | -1043.7 6362.3 30.8 | `prop_am_door_gar_03a_3m5x3mx4m5_frame` |
| `0x9B9D62F0` | Moreau: door | Moreau | -3502.5 7598.3 72.2 | `prop_am_door_comind_01a_l` |
| `0x93F3C31C` | Moreau: gate, yard | Moreau | -3463.8 7786.3 85.3 | `prop_am_gate_yard_03a_l` |
| `0xB960836D` | Moreau: gate, yard, post | Moreau | -3463.8 7786.3 85.3 | `prop_am_gate_yard_03a_post` |
| `0xA911279A` | Mount Hailes Club: barrier, train | Mount Hailes Club | -1289.6 5093.9 27.9 | `prop_am_barrier_train_01c` |
| `0xBD444AE4` | Mount Hailes Club: barrier, train | Mount Hailes Club | -1685.9 5621.3 28.0 | `prop_am_barrier_train_01a` |
| `0xD5B9D8B3` | Mount Hailes Club: barrier, train | Mount Hailes Club | -1260.8 5090.6 28.3 | `prop_am_barrier_train_01c` |
| `0xD2B23FB3` | Mount Hailes Club: door, house | Mount Hailes Club | -1149.8 5334.3 34.3 | `prop_am_door_res_03b_r` |
| `0xF8EE35C2` | Mount Hailes Club: door, house | Mount Hailes Club | -1154.7 5345.6 34.3 | `prop_am_door_res_03b_r` |
| `0x02B33E7A` | Mount Kalaga National Park: door, house | Mount Kalaga National Park | -4252.6 6546.2 278.3 | `prop_am_door_res_17a_l` |
| `0x7E30628B` | Nehrling River: door | Nehrling River | -5965.3 -183.9 2.1 | `prop_am_door_comind_06a_r` |
| `0x2E6DB51A` | Nehrling River: door, barn | Nehrling River | -5115.8 478.8 13.2 | `prop_am_door_barn_02a_r` |
| `0x9DA79388` | Nehrling River: door, barn | Nehrling River | -5114.7 482.1 13.2 | `prop_am_door_barn_02a_l` |
| `0xA6180845` | Nehrling River: door, house | Nehrling River | -5161.6 459.4 15.2 | `prop_am_door_res_01a_l` |
| `0xB779BA26` | Nehrling River: door, house | Nehrling River | -5109.7 481.4 13.2 | `prop_am_door_res_16a_r` |
| `0x1199967A` | Nehrling River: garage door, Wyman | Nehrling River | -5989.3 -172.3 2.0 | `prop_am_door_garage_wyman_01a_l` |
| `0x15C9C36A` | Nehrling River: garage door, Wyman | Nehrling River | -5969.4 -185.2 2.0 | `prop_am_door_garage_wyman_01a_r` |
| `0x7F61ABFF` | Nehrling River: garage door, Wyman | Nehrling River | -5986.4 -174.2 2.0 | `prop_am_door_garage_wyman_01a_r` |
| `0x90E22084` | Nehrling River: garage door, Wyman | Nehrling River | -5980.7 -177.8 2.0 | `prop_am_door_garage_wyman_01a_r` |
| `0xF261EBA3` | Nehrling River: garage door, Wyman | Nehrling River | -5972.4 -183.3 2.0 | `prop_am_door_garage_wyman_01a_l` |
| `0xFFE60AA7` | Nehrling River: garage door, Wyman | Nehrling River | -5983.7 -176.0 2.0 | `prop_am_door_garage_wyman_01a_l` |
| `0x01AFB17D` | Ocean Beach: door | Ocean Beach | 1869.5 -111.3 13.8 | `prop_am_door_dn_14_01b_r` |
| `0x14A338B3` | Ocean Beach: door | Ocean Beach | 1853.6 188.8 2.0 | `prop_am_door_comind_01a_l` |
| `0x2F570550` | Ocean Beach: door | Ocean Beach | 1933.1 834.9 3.5 | `prop_am_door_comind_01a_l` |
| `0x33208A1D` | Ocean Beach: door | Ocean Beach | 1729.6 58.0 2.4 | `prop_am_door_comind_01a_l` |
| `0x40398FEF` | Ocean Beach: door | Ocean Beach | 1853.2 186.6 2.0 | `prop_am_door_comind_01a_r` |
| `0x41A845BF` | Ocean Beach: door | Ocean Beach | 1810.8 35.8 2.1 | `prop_am_door_comind_07a_r` |
| `0x4F51E112` | Ocean Beach: door | Ocean Beach | 1810.4 33.9 2.1 | `prop_am_door_comind_07a_l` |
| `0x53B03D25` | Ocean Beach: door | Ocean Beach | 1945.9 720.1 19.2 | `prop_am_door_comind_01a_l` |
| `0x6136F3D4` | Ocean Beach: door | Ocean Beach | 1304.9 -43.6 1.3 | `prop_am_door_dn_14_01b_dmgd_l` |
| `0x8FD9BD1D` | Ocean Beach: door | Ocean Beach | 1853.3 177.3 2.1 | `prop_am_door_comind_05a_r` |
| `0xAC817085` | Ocean Beach: door | Ocean Beach | 1819.7 608.8 2.7 | `prop_am_door_comind_07a_r` |
| `0xACA643EB` | Ocean Beach: door | Ocean Beach | 1607.9 47.9 2.2 | `prop_am_door_comind_07a_l` |
| `0xC0E91A7C` | Ocean Beach: door | Ocean Beach | 1821.7 608.6 2.7 | `prop_am_door_comind_07a_l` |
| `0xC1CA19CF` | Ocean Beach: door | Ocean Beach | 2042.6 981.6 54.8 | `prop_am_door_comind_01a_l` |
| `0xC2516F41` | Ocean Beach: door | Ocean Beach | 1608.0 45.9 2.2 | `prop_am_door_comind_07a_r` |
| `0xC9CCB252` | Ocean Beach: door | Ocean Beach | 1799.8 605.7 2.1 | `prop_am_door_comind_05a_r` |
| `0xE409BD2C` | Ocean Beach: door | Ocean Beach | 1357.7 561.9 3.5 | `prop_am_door_comind_01a_l` |
| `0xF48CCF63` | Ocean Beach: door | Ocean Beach | 1590.8 -171.5 86.0 | `prop_am_door_comind_01a_r` |
| `0x200F2E97` | Ocean Beach: door, Fleeca | Ocean Beach | 1684.8 49.3 2.4 | `prop_am_door_fleeca_01a_l` |
| `0x9E97A0AC` | Ocean Beach: door, Fleeca | Ocean Beach | 1682.0 56.8 2.4 | `prop_am_door_fleeca_01a_r` |
| `0xA9D8C22C` | Ocean Beach: door, Fleeca | Ocean Beach | 1686.8 49.3 2.4 | `prop_am_door_fleeca_01a_r` |
| `0xD1D5872B` | Ocean Beach: door, Fleeca | Ocean Beach | 1681.8 58.8 2.4 | `prop_am_door_fleeca_01a_l` |
| `0x0A8CD7F9` | Ocean Beach: door, commercial | Ocean Beach | 1566.2 208.6 1.8 | `prop_am_door_com_01a_r` |
| `0x0D3AF8F9` | Ocean Beach: door, commercial | Ocean Beach | 1966.9 716.7 4.2 | `prop_am_door_com_01a_r` |
| `0x1BA93E32` | Ocean Beach: door, commercial | Ocean Beach | 1762.4 659.7 3.3 | `prop_am_door_com_03f_l` |
| `0x2AFFB45A` | Ocean Beach: door, commercial | Ocean Beach | 2059.1 949.3 3.2 | `prop_am_door_com_06a_l` |
| `0x46FFEC8E` | Ocean Beach: door, commercial | Ocean Beach | 1950.0 729.0 2.1 | `prop_am_door_com_01a_l` |
| `0x49A15615` | Ocean Beach: door, commercial | Ocean Beach | 1607.0 252.2 13.4 | `prop_am_door_com_03b_r` |
| `0x56F17B9F` | Ocean Beach: door, commercial | Ocean Beach | 1880.5 164.3 1.9 | `prop_am_door_com_06c_l` |
| `0x5DC30240` | Ocean Beach: door, commercial | Ocean Beach | 1755.1 -147.0 3.0 | `prop_am_door_com_01a_l` |
| `0x60809DB1` | Ocean Beach: door, commercial | Ocean Beach | 1795.6 510.1 2.5 | `prop_am_door_com_09a_l` |
| `0x60E2B582` | Ocean Beach: door, commercial | Ocean Beach | 1969.4 1125.3 6.1 | `prop_am_door_com_18a_l` |
| `0x658060C5` | Ocean Beach: door, commercial | Ocean Beach | 1964.8 724.6 15.9 | `prop_am_door_com_01a_l` |
| `0x678891E3` | Ocean Beach: door, commercial | Ocean Beach | 1565.8 210.8 1.8 | `prop_am_door_com_01a_r` |
| `0x7568AEA6` | Ocean Beach: door, commercial | Ocean Beach | 1428.9 478.7 10.9 | `prop_am_door_com_01a_l` |
| `0x77D6327E` | Ocean Beach: door, commercial | Ocean Beach | 1565.4 212.8 1.8 | `prop_am_door_com_01a_l` |
| `0x7BEE21DE` | Ocean Beach: door, commercial | Ocean Beach | 1911.7 823.1 14.5 | `prop_am_door_com_06c_l` |
| `0x8548CD63` | Ocean Beach: door, commercial | Ocean Beach | 1565.8 210.5 1.8 | `prop_am_door_com_01a_l` |
| `0x88B9BD58` | Ocean Beach: door, commercial | Ocean Beach | 1650.7 33.0 2.2 | `prop_am_door_com_18a_r` |
| `0x8C4A7722` | Ocean Beach: door, commercial | Ocean Beach | 1965.5 725.7 4.2 | `prop_am_door_com_01a_r` |
| `0x8E04DEC4` | Ocean Beach: door, commercial | Ocean Beach | 1600.9 201.6 1.9 | `prop_am_door_com_01a_r` |
| `0x93CA85D6` | Ocean Beach: door, commercial | Ocean Beach | 2061.1 949.3 3.2 | `prop_am_door_com_06a_r` |
| `0x9A1C12C5` | Ocean Beach: door, commercial | Ocean Beach | 1963.6 726.2 4.2 | `prop_am_door_com_01a_l` |
| `0x9BE07A7B` | Ocean Beach: door, commercial | Ocean Beach | 1602.1 203.3 1.9 | `prop_am_door_com_01a_r` |
| `0xA0598384` | Ocean Beach: door, commercial | Ocean Beach | 1607.0 252.2 8.2 | `prop_am_door_com_03b_r` |
| `0xA20E59E4` | Ocean Beach: door, commercial | Ocean Beach | 1964.3 722.7 15.9 | `prop_am_door_com_01a_r` |
| `0xA417742B` | Ocean Beach: door, commercial | Ocean Beach | 1650.9 31.0 2.2 | `prop_am_door_com_18a_l` |
| `0xACE0384D` | Ocean Beach: door, commercial | Ocean Beach | 1960.4 711.5 4.2 | `prop_am_door_com_01a_r` |
| `0xBE88DB9E` | Ocean Beach: door, commercial | Ocean Beach | 1962.3 711.0 4.2 | `prop_am_door_com_01a_l` |
| `0xC1DF1989` | Ocean Beach: door, commercial | Ocean Beach | 1952.0 728.6 2.1 | `prop_am_door_com_01a_r` |
| `0xC57DD18C` | Ocean Beach: door, commercial | Ocean Beach | 1753.1 -147.0 3.0 | `prop_am_door_com_01a_r` |
| `0xC7A60307` | Ocean Beach: door, commercial | Ocean Beach | 1971.4 1125.3 6.1 | `prop_am_door_com_18a_r` |
| `0xCBE65A9D` | Ocean Beach: door, commercial | Ocean Beach | 1608.9 251.7 13.4 | `prop_am_door_com_03b_l` |
| `0xDB84958D` | Ocean Beach: door, commercial | Ocean Beach | 1967.3 718.6 4.2 | `prop_am_door_com_01a_l` |
| `0xDE28FF22` | Ocean Beach: door, commercial | Ocean Beach | 1608.9 251.7 8.2 | `prop_am_door_com_03b_l` |
| `0xE80BAE9B` | Ocean Beach: door, commercial | Ocean Beach | 1951.2 715.2 5.5 | `prop_am_door_com_01a_l` |
| `0xFFF543BD` | Ocean Beach: door, commercial | Ocean Beach | 1430.9 479.1 10.9 | `prop_am_door_com_01a_r` |
| `0x194F721C` | Ocean Beach: door, commercial, narrow | Ocean Beach | 1921.8 820.7 14.5 | `prop_am_door_com_07a_nrrw_r` |
| `0xCB4255FF` | Ocean Beach: door, commercial, narrow | Ocean Beach | 1921.3 819.1 14.5 | `prop_am_door_com_07a_nrrw_l` |
| `0x413C068C` | Ocean Beach: door, gas station | Ocean Beach | 1806.3 314.8 2.8 | `prop_am_door_gasstation_02a_r` |
| `0xD8E1B026` | Ocean Beach: door, gas station | Ocean Beach | 1806.1 312.8 2.8 | `prop_am_door_gasstation_02a_l` |
| `0x47EB3931` | Ocean Beach: door, house | Ocean Beach | 1816.6 35.5 2.0 | `prop_am_door_res_01a_r` |
| `0x4E3645C7` | Ocean Beach: door, house | Ocean Beach | 1804.0 26.9 5.1 | `prop_am_door_res_01a_r` |
| `0x7AD30B72` | Ocean Beach: door, house | Ocean Beach | 1941.4 725.6 2.4 | `prop_am_door_res_01a_l` |
| `0x88CA2760` | Ocean Beach: door, house | Ocean Beach | 1941.4 725.6 5.7 | `prop_am_door_res_01a_l` |
| `0x8AE07A7E` | Ocean Beach: door, house | Ocean Beach | 1804.0 26.9 2.0 | `prop_am_door_res_01a_r` |
| `0x9E85D2D7` | Ocean Beach: door, house | Ocean Beach | 1941.4 725.6 9.6 | `prop_am_door_res_01a_l` |
| `0xAC57EE7B` | Ocean Beach: door, house | Ocean Beach | 1941.4 725.6 13.6 | `prop_am_door_res_01a_l` |
| `0xD8BE90E7` | Ocean Beach: door, house | Ocean Beach | 1914.2 415.7 6.2 | `prop_am_door_res_07a_l` |
| `0x45D22F80` | Ocean Beach: door, reinforced | Ocean Beach | 1709.4 66.7 2.4 | `prop_am_ld_door_reinforced_01a_r` |
| `0x3FEAF90E` | Ocean Beach: gate | Ocean Beach | 1497.2 195.3 2.1 | `prop_am_gate_compound_02b_l` |
| `0x5716BDDC` | Ocean Beach: gate | Ocean Beach | 1836.0 23.5 2.1 | `prop_am_gate_dn_06_01a_l` |
| `0x7B11A131` | Ocean Beach: gate | Ocean Beach | 1503.5 340.1 3.7 | `prop_am_gate_compound_02b_r` |
| `0x91528378` | Ocean Beach: gate | Ocean Beach | 1463.3 225.7 2.0 | `prop_am_gate_compound_02b_l` |
| `0xC11111D3` | Ocean Beach: gate | Ocean Beach | 1835.0 18.6 2.0 | `prop_am_gate_dn_06_01a_l` |
| `0xE3C4A837` | Ocean Beach: gate | Ocean Beach | 1466.2 217.0 2.0 | `prop_am_gate_compound_02b_r` |
| `0xECAD846B` | Ocean Beach: gate | Ocean Beach | 1512.6 340.4 3.9 | `prop_am_gate_compound_02b_l` |
| `0x74792058` | Ocean Beach: gate, security | Ocean Beach | 1791.0 32.4 1.8 | `prop_am_gate_security_06a` |
| `0xAE48066D` | Ocean Beach: gate, security | Ocean Beach | 1881.0 375.9 2.5 | `prop_am_gate_security_06a` |
| `0xF8E7A933` | Ocean Beach: gate, security | Ocean Beach | 1791.5 35.0 1.8 | `prop_am_gate_security_06a` |
| `0x00AC487C` | Oldby Island: door | Oldby Island | 1958.9 1193.2 7.1 | `prop_am_door_comind_10a_l` |
| `0x0FAA6064` | Oldby Island: door | Oldby Island | 1411.8 1735.6 20.7 | `prop_am_door_comind_04a_r` |
| `0x37811A57` | Oldby Island: door | Oldby Island | 1979.1 1189.5 4.1 | `prop_am_door_comind_01a_r` |
| `0x39DBD874` | Oldby Island: door | Oldby Island | 1452.0 1735.8 20.1 | `prop_am_door_comind_04a_r` |
| `0x505F6314` | Oldby Island: door | Oldby Island | 1763.9 1298.4 2.9 | `prop_am_door_comind_01a_r` |
| `0x6B333F90` | Oldby Island: door | Oldby Island | 2015.5 1198.2 4.7 | `prop_am_door_comind_07a_l` |
| `0x89182358` | Oldby Island: door | Oldby Island | 1445.9 1734.6 4.7 | `prop_am_door_comind_07a_r` |
| `0x8AAA9AD5` | Oldby Island: door | Oldby Island | 1513.5 1843.9 4.9 | `prop_am_door_comind_01a_r` |
| `0x9AD1C6CB` | Oldby Island: door | Oldby Island | 1415.2 1733.4 5.1 | `prop_am_door_comind_04a_r` |
| `0x9C830ABA` | Oldby Island: door | Oldby Island | 1450.8 1732.1 4.7 | `prop_am_door_comind_04a_r` |
| `0xB98F0445` | Oldby Island: door | Oldby Island | 1443.9 1734.6 4.7 | `prop_am_door_comind_07a_l` |
| `0xD59E5687` | Oldby Island: door | Oldby Island | 2013.5 1198.2 4.7 | `prop_am_door_comind_07a_r` |
| `0xF46D2FEE` | Oldby Island: door | Oldby Island | 1956.9 1193.2 7.1 | `prop_am_door_comind_10a_r` |
| `0xC067524C` | Oldby Island: door, 1.1 m | Oldby Island | 1938.1 1578.9 72.0 | `mint_door_43a_1m1_xx_b` |
| `0x0F5D63FD` | Oldby Island: door, Fleeca | Oldby Island | 1501.8 1813.7 4.9 | `prop_am_door_fleeca_01a_l` |
| `0x906DA65B` | Oldby Island: door, Fleeca | Oldby Island | 1502.9 1841.5 4.9 | `prop_am_door_fleeca_01a_r` |
| `0xE02EC5DC` | Oldby Island: door, Fleeca | Oldby Island | 1503.1 1812.2 4.9 | `prop_am_door_fleeca_01a_r` |
| `0xE3930C69` | Oldby Island: door, Fleeca | Oldby Island | 1504.9 1841.4 4.9 | `prop_am_door_fleeca_01a_l` |
| `0x29CEEE1A` | Oldby Island: door, commercial | Oldby Island | 1423.0 1751.8 12.7 | `prop_am_door_com_06a_r` |
| `0x3FC2E619` | Oldby Island: door, commercial | Oldby Island | 1935.4 1579.6 72.0 | `prop_am_door_com_19a_l` |
| `0x48CF88EE` | Oldby Island: door, commercial | Oldby Island | 1961.4 1572.1 3.6 | `prop_am_door_com_23a_r` |
| `0x4F2C0749` | Oldby Island: door, commercial | Oldby Island | 1659.2 1343.9 2.0 | `prop_am_door_com_01a_r` |
| `prop_am_door_com_19a_r` | Oldby Island: door, commercial | Oldby Island | 1996.8 1582.1 3.6 | `prop_am_door_com_19a_r` |
| `0x67F0B1DD` | Oldby Island: door, commercial | Oldby Island | 1958.1 1572.1 3.6 | `prop_am_door_com_23a_l` |
| `0x6CDC4290` | Oldby Island: door, commercial | Oldby Island | 1996.8 1576.8 3.6 | `prop_am_door_com_19a_r` |
| `0x74F01547` | Oldby Island: door, commercial | Oldby Island | 1941.9 1152.4 4.2 | `prop_am_door_com_18a_r` |
| `0x75621C33` | Oldby Island: door, commercial | Oldby Island | 1892.9 1601.4 4.5 | `prop_am_door_com_18a_l` |
| `0x75ACCD55` | Oldby Island: door, commercial | Oldby Island | 1962.8 1572.1 3.6 | `prop_am_door_com_23a_r` |
| `0x76FDE54A` | Oldby Island: door, commercial | Oldby Island | 1959.4 1572.1 3.6 | `prop_am_door_com_23a_l` |
| `0x79A3DC38` | Oldby Island: door, commercial | Oldby Island | 1657.2 1343.6 2.0 | `prop_am_door_com_01a_l` |
| `0x7D110656` | Oldby Island: door, commercial | Oldby Island | 1892.2 1599.5 4.5 | `prop_am_door_com_18a_r` |
| `0x84D8A1AC` | Oldby Island: door, commercial | Oldby Island | 1941.9 1156.6 4.2 | `prop_am_door_com_18a_l` |
| `0x96A74549` | Oldby Island: door, commercial | Oldby Island | 1941.9 1154.6 4.2 | `prop_am_door_com_18a_r` |
| `0xA1F8670A` | Oldby Island: door, commercial | Oldby Island | 1411.7 1766.0 6.3 | `prop_am_door_com_06a_l` |
| `0xA9AE7EC3` | Oldby Island: door, commercial | Oldby Island | 1941.9 1154.4 4.2 | `prop_am_door_com_18a_l` |
| `0xA9CD3C75` | Oldby Island: door, commercial | Oldby Island | 1996.8 1574.6 3.6 | `prop_am_door_com_19a_l` |
| `prop_am_door_com_19a_l` | Oldby Island: door, commercial | Oldby Island | 1996.8 1579.9 3.6 | `prop_am_door_com_19a_l` |
| `0xBA079DD0` | Oldby Island: door, commercial | Oldby Island | 1405.0 1766.0 6.3 | `prop_am_door_com_06a_r` |
| `0xDE140F70` | Oldby Island: door, commercial | Oldby Island | 1407.3 1764.8 6.3 | `prop_am_door_com_06a_r` |
| `0xF152BDF2` | Oldby Island: door, commercial | Oldby Island | 1409.3 1764.8 6.3 | `prop_am_door_com_06a_l` |
| `0xF15A7D16` | Oldby Island: door, commercial | Oldby Island | 1425.0 1751.8 12.7 | `prop_am_door_com_06a_l` |
| `0x84DF1388` | Oldby Island: door, commercial, narrow | Oldby Island | 1935.1 1582.8 24.8 | `prop_am_door_com_06a_nrrw_r` |
| `0x91A02D0A` | Oldby Island: door, commercial, narrow | Oldby Island | 1908.3 1582.8 24.8 | `prop_am_door_com_06a_nrrw_l` |
| `0x9FD9C97D` | Oldby Island: door, commercial, narrow | Oldby Island | 1908.3 1584.5 24.8 | `prop_am_door_com_06a_nrrw_r` |
| `0xDA9DBF04` | Oldby Island: door, commercial, narrow | Oldby Island | 1946.7 1590.9 24.8 | `prop_am_door_com_06a_nrrw_l` |
| `0xE95D5C83` | Oldby Island: door, commercial, narrow | Oldby Island | 1945.0 1590.9 24.8 | `prop_am_door_com_06a_nrrw_r` |
| `0xF61D7603` | Oldby Island: door, commercial, narrow | Oldby Island | 1935.1 1584.5 24.8 | `prop_am_door_com_06a_nrrw_l` |
| `0x66ED76DC` | Oldby Island: door, narrow | Oldby Island | 1658.0 1734.0 3.2 | `prop_am_door_comind_03a_nrrw_r` |
| `0x232B82A8` | Oldby Island: gate, house | Oldby Island | 2088.2 1585.7 4.7 | `prop_am_gate_res_31b_r` |
| `0x65511D8C` | Oldby Island: gate, house | Oldby Island | 2024.6 1573.2 3.2 | `prop_am_gate_res_31b_r` |
| `0x795C3FBE` | Oldby Island: gate, house | Oldby Island | 2006.7 1563.2 3.2 | `prop_am_gate_res_31b_r` |
| `0x07B4DEE3` | Panos Plaza: door | Panos Plaza | -190.3 401.3 6.6 | `prop_am_door_slidingd_01a_l` |
| `0x10FEB33B` | Panos Plaza: door | Panos Plaza | -221.0 395.0 6.3 | `prop_am_door_comind_10a_r` |
| `0x3DEB827D` | Panos Plaza: door | Panos Plaza | 120.2 361.5 6.1 | `prop_am_door_comind_01a_r` |
| `0x464A3C91` | Panos Plaza: door | Panos Plaza | -197.6 457.3 10.1 | `prop_am_door_comind_07a_l` |
| `0x69080210` | Panos Plaza: door | Panos Plaza | -197.9 459.2 10.1 | `prop_am_door_comind_07a_r` |
| `0x80E092C9` | Panos Plaza: door | Panos Plaza | -222.5 396.3 6.3 | `prop_am_door_comind_10a_l` |
| `0xB20CB394` | Panos Plaza: door | Panos Plaza | -190.3 401.3 6.6 | `prop_am_door_slidingd_01a_r` |
| `prop_am_door_comind_01a_l` | Panos Plaza: door | Panos Plaza | -221.1 459.5 10.1 | `prop_am_door_comind_01a_l` |
| `0x006EEEEF` | Panos Plaza: door, commercial | Panos Plaza | -212.6 728.8 7.8 | `prop_am_door_com_17a_l` |
| `0x09910137` | Panos Plaza: door, commercial | Panos Plaza | -218.8 730.5 7.8 | `prop_am_door_com_17a_r` |
| `0x0D0679C6` | Panos Plaza: door, commercial | Panos Plaza | -259.5 669.0 7.8 | `prop_am_door_com_17a_r` |
| `0x39F24715` | Panos Plaza: door, commercial | Panos Plaza | -216.7 729.9 7.8 | `prop_am_door_com_17a_r` |
| `0x3C4AC8B5` | Panos Plaza: door, commercial | Panos Plaza | -541.7 722.1 20.7 | `prop_am_door_com_06c_r` |
| `0x442D766F` | Panos Plaza: door, commercial | Panos Plaza | -264.4 697.8 7.8 | `prop_am_door_com_17a_r` |
| `0x4834E39A` | Panos Plaza: door, commercial | Panos Plaza | -214.7 729.4 7.8 | `prop_am_door_com_17a_l` |
| `0x5DA50E7E` | Panos Plaza: door, commercial | Panos Plaza | -209.6 700.6 7.8 | `prop_am_door_com_17a_r` |
| `0x60A72F66` | Panos Plaza: door, commercial | Panos Plaza | -260.5 712.1 7.8 | `prop_am_door_com_17a_r` |
| `0x651FA9FF` | Panos Plaza: door, commercial | Panos Plaza | -244.1 667.5 7.8 | `prop_am_door_com_17a_l` |
| `0x6BC0AAB5` | Panos Plaza: door, commercial | Panos Plaza | -210.2 698.6 7.8 | `prop_am_door_com_17a_l` |
| `0x6E6DCAF3` | Panos Plaza: door, commercial | Panos Plaza | -263.9 699.7 7.8 | `prop_am_door_com_17a_l` |
| `0x7A2CD419` | Panos Plaza: door, commercial | Panos Plaza | -242.1 666.9 7.8 | `prop_am_door_com_17a_r` |
| `0x8B8376C6` | Panos Plaza: door, commercial | Panos Plaza | -214.0 684.3 7.8 | `prop_am_door_com_17a_l` |
| `0x9ED99D72` | Panos Plaza: door, commercial | Panos Plaza | -213.5 686.2 7.8 | `prop_am_door_com_17a_r` |
| `0xAE693C91` | Panos Plaza: door, commercial | Panos Plaza | -259.3 668.9 7.8 | `prop_am_door_com_17a_l` |
| `0xBC52D864` | Panos Plaza: door, commercial | Panos Plaza | -257.4 668.4 7.8 | `prop_am_door_com_17a_r` |
| `0xCA40D266` | Panos Plaza: door, commercial | Panos Plaza | -492.4 702.2 8.7 | `prop_am_door_com_01a_r` |
| `0xCF86EF2B` | Panos Plaza: door, commercial | Panos Plaza | -541.3 724.3 20.7 | `prop_am_door_com_06c_l` |
| `0xD3FB07B4` | Panos Plaza: door, commercial | Panos Plaza | -257.1 668.3 7.8 | `prop_am_door_com_17a_l` |
| `0xD6341A7A` | Panos Plaza: door, commercial | Panos Plaza | -214.5 729.4 7.8 | `prop_am_door_com_17a_r` |
| `0xE1B5A329` | Panos Plaza: door, commercial | Panos Plaza | -255.2 667.8 7.8 | `prop_am_door_com_17a_r` |
| `0xE3C23596` | Panos Plaza: door, commercial | Panos Plaza | -216.9 730.0 7.8 | `prop_am_door_com_17a_l` |
| `0xFA0631EC` | Panos Plaza: door, commercial | Panos Plaza | -491.4 700.5 8.7 | `prop_am_door_com_01a_l` |
| `0xFAE563E0` | Panos Plaza: door, commercial | Panos Plaza | -260.0 714.1 7.8 | `prop_am_door_com_17a_l` |
| `0xFE50DC5B` | Panos Plaza: door, commercial | Panos Plaza | -261.5 669.5 7.8 | `prop_am_door_com_17a_l` |
| `0x5A7EAE3E` | Peacock Bay: door | Peacock Bay | -1332.6 -1788.8 3.0 | `prop_am_door_comind_06a_r` |
| `0x74797999` | Peacock Bay: door | Peacock Bay | -793.6 -1994.7 1.3 | `prop_am_door_dn_14_01b_l` |
| `0xAC86663F` | Peacock Bay: door | Peacock Bay | -781.4 -1973.4 1.3 | `prop_am_door_dn_14_01b_r` |
| `0xEEFD7A4C` | Peacock Bay: door | Peacock Bay | -1287.6 -1697.0 3.0 | `prop_am_door_comind_06a_r` |
| `0x186A0A95` | Peacock Bay: door, commercial | Peacock Bay | -1139.2 -2048.0 88.8 | `prop_am_door_com_06c_l` |
| `0x1CA683D8` | Peacock Bay: door, house | Peacock Bay | -1062.7 -1725.2 3.0 | `prop_am_door_res_12a_r` |
| `0x67AD8F89` | Peacock Estates: door | Peacock Estates | -1819.4 -2881.3 3.9 | `prop_am_door_comind_08a_l` |
| `0xA4E30F82` | Peacock Estates: door | Peacock Estates | -1822.8 -2889.2 3.9 | `prop_am_door_comind_02a_l` |
| `0xC5B0D770` | Peacock Estates: door | Peacock Estates | -1819.7 -2879.4 3.9 | `prop_am_door_comind_08a_r` |
| `0x24AE93C1` | Peacock Estates: door, house | Peacock Estates | -1099.8 -2782.5 2.0 | `prop_am_door_res_01a_l` |
| `0x49D4DADE` | Peacock Estates: door, house | Peacock Estates | -1173.5 -2669.6 2.6 | `prop_am_door_res_13a_r` |
| `0xD76D760D` | Peacock Estates: door, house | Peacock Estates | -1172.5 -2670.8 2.6 | `prop_am_door_res_13a_l` |
| `0x026F3408` | Peacock Estates: door, mansion | Peacock Estates | -1044.2 -2674.0 2.1 | `prop_am_door_mansion_ds_42_01a` |
| `0xC0330034` | Peacock Estates: door, mansion | Peacock Estates | -1034.6 -2664.2 2.2 | `prop_am_door_mansion_ds_42_01a` |
| `0x0102F9FF` | Peacock Estates: gate, house | Peacock Estates | -1120.5 -2790.4 2.0 | `prop_am_gate_res_55a_l` |
| `0x326E5CD1` | Peacock Estates: gate, house | Peacock Estates | -1122.7 -2795.4 2.0 | `prop_am_gate_res_55a_r` |
| `0xE2192D3F` | Pelican River: door | Pelican River | -3986.1 -3516.1 1.7 | `prop_am_door_comind_01a_r` |
| `0x04932607` | Pelican Valley: chain-link gate | Pelican Valley | -3380.3 -4343.8 1.2 | `prop_am_gate_fencechainlink_06a` |
| `0x16C720C8` | Pelican Valley: chain-link gate | Pelican Valley | -3973.3 -4083.0 1.5 | `prop_am_gate_fencechainlink_04a` |
| `0x7CD381EA` | Pelican Valley: chain-link gate | Pelican Valley | -3381.9 -4337.9 1.2 | `prop_am_gate_fencechainlink_06a` |
| `0x6B8034B7` | Pelican Valley: door | Pelican Valley | -3999.8 -4131.1 1.1 | `prop_am_door_comind_05a_r` |
| `0x193DF7E1` | Pelican Valley: door, house | Pelican Valley | -3027.4 -4114.2 1.8 | `prop_am_door_res_07a_r` |
| `0x6B00333A` | Pelican Valley: door, house | Pelican Valley | -3017.6 -4118.9 1.8 | `prop_am_door_res_07a_r` |
| `0xB363919B` | Pelican Valley: door, house | Pelican Valley | -3969.1 -4092.1 1.6 | `prop_am_door_res_17a_r` |
| `0xFDF17098` | Pelican Valley: door, house | Pelican Valley | -3953.7 -4093.5 2.4 | `prop_am_door_res_17a_l` |
| `0x04437BBD` | Pelican Valley: gate, fence, wire | Pelican Valley | -3968.5 -4121.8 1.6 | `prop_am_gate_fence_wire_03a_r` |
| `0x467A4D25` | Penmarch Isle: door | Penmarch Isle | 1033.6 2134.4 39.1 | `prop_am_door_comind_10b_l` |
| `0xD5626AF7` | Penmarch Isle: door | Penmarch Isle | 1035.8 2134.7 39.1 | `prop_am_door_comind_10b_r` |
| `0x0ED551E5` | Penmarch Isle: door, commercial, narrow | Penmarch Isle | 1043.0 2083.4 2.0 | `prop_am_door_com_06a_nrrw_r` |
| `0x8582BF42` | Penmarch Isle: door, commercial, narrow | Penmarch Isle | 1043.1 2081.8 2.0 | `prop_am_door_com_06a_nrrw_l` |
| `0x67B1B2E5` | Port Gellhorn: barrier, train | Port Gellhorn | -6601.5 3648.4 4.9 | `prop_am_barrier_train_01c` |
| `0xBD29CDDE` | Port Gellhorn: barrier, train | Port Gellhorn | -6608.0 3628.1 4.5 | `prop_am_barrier_train_01c` |
| `0xE2A77E09` | Port Gellhorn: chain-link gate | Port Gellhorn | -6322.9 3201.1 4.3 | `prop_am_gate_fencechainlink_02a_nc` |
| `0xECC71DCE` | Port Gellhorn: dog, animal, cage door | Port Gellhorn | -6485.6 3567.0 5.0 | `prop_am_animal_dog_cagedoor_01a` |
| `0x19545A22` | Port Gellhorn: door | Port Gellhorn | -6571.7 4281.9 2.2 | `prop_am_door_comind_07a_r` |
| `0x1B039020` | Port Gellhorn: door | Port Gellhorn | -6570.3 4317.5 2.1 | `prop_am_door_comind_07a_r` |
| `0x1B9AA436` | Port Gellhorn: door | Port Gellhorn | -6177.9 4543.8 13.9 | `prop_am_door_comind_01a_l` |
| `0x2B9AFEAF` | Port Gellhorn: door | Port Gellhorn | -6572.9 4283.5 2.2 | `prop_am_door_comind_07a_l` |
| `0x2E16A8FE` | Port Gellhorn: door | Port Gellhorn | -6567.2 4289.7 2.2 | `prop_am_door_comind_01a_l` |
| `0x33832D94` | Port Gellhorn: door | Port Gellhorn | -6849.9 3983.9 16.1 | `prop_am_door_comind_05a_r` |
| `0x390CC5F7` | Port Gellhorn: door | Port Gellhorn | -6429.2 4354.2 10.3 | `prop_am_door_comind_05a_l` |
| `0x3D110B8F` | Port Gellhorn: door | Port Gellhorn | -6308.8 4236.1 22.8 | `prop_am_door_comind_06a_r` |
| `0x479F90F4` | Port Gellhorn: door | Port Gellhorn | -6361.6 3589.8 6.7 | `prop_am_door_comind_08a_r` |
| `0x47A4A289` | Port Gellhorn: door | Port Gellhorn | -6411.1 3232.8 4.5 | `prop_am_door_comind_02a_l` |
| `0x5214CA58` | Port Gellhorn: door | Port Gellhorn | -6363.0 3859.8 16.7 | `prop_am_door_unclejackliquor_01a_l` |
| `0x604AE6C4` | Port Gellhorn: door | Port Gellhorn | -6363.0 3861.8 16.7 | `prop_am_door_unclejackliquor_01a_r` |
| `0x67FC1FC4` | Port Gellhorn: door | Port Gellhorn | -6360.9 3557.4 6.7 | `prop_am_door_comind_06a_r` |
| `0x72DBE893` | Port Gellhorn: door | Port Gellhorn | -6379.5 3597.6 6.6 | `prop_am_door_comind_05a_r` |
| `0x7F651861` | Port Gellhorn: door | Port Gellhorn | -6520.5 4328.5 5.7 | `prop_am_door_comind_01a_r` |
| `0x8F2A35E7` | Port Gellhorn: door | Port Gellhorn | -6229.7 3450.3 7.7 | `prop_am_door_comind_06a_r` |
| `0x95288C71` | Port Gellhorn: door | Port Gellhorn | -6946.0 3685.6 3.1 | `prop_am_door_comind_04a_r` |
| `0xA06A363A` | Port Gellhorn: door | Port Gellhorn | -6423.1 3913.4 16.7 | `prop_am_door_comind_05a_r` |
| `0xA5CAA5B0` | Port Gellhorn: door | Port Gellhorn | -6572.4 4344.2 2.1 | `prop_am_door_comind_05a_l` |
| `0xAAA8A066` | Port Gellhorn: door | Port Gellhorn | -6383.9 3843.0 16.7 | `prop_am_door_comind_05a_r` |
| `0xB7A36843` | Port Gellhorn: door | Port Gellhorn | -6525.5 4323.8 5.7 | `prop_am_door_comind_01a_r` |
| `0xBD6E4820` | Port Gellhorn: door | Port Gellhorn | -6362.7 3594.7 6.7 | `prop_am_door_comind_01a_l` |
| `0xCC01B214` | Port Gellhorn: door | Port Gellhorn | -6848.1 3781.2 2.6 | `prop_am_door_comind_04a_r` |
| `0xCDDE4BAE` | Port Gellhorn: door | Port Gellhorn | -6338.6 3307.4 4.5 | `prop_am_door_comind_01a_r` |
| `0xCF93A3E0` | Port Gellhorn: door | Port Gellhorn | -6337.8 3277.5 4.5 | `prop_am_door_comind_01a_r` |
| `0xD6D92F69` | Port Gellhorn: door | Port Gellhorn | -6361.5 3587.8 6.7 | `prop_am_door_comind_08a_l` |
| `0xE255DC79` | Port Gellhorn: door | Port Gellhorn | -6567.2 4289.6 6.2 | `prop_am_door_comind_09a_l` |
| `0xE82598CA` | Port Gellhorn: door | Port Gellhorn | -6499.1 3552.7 4.2 | `prop_am_door_comind_09a_l` |
| `0xF38DC135` | Port Gellhorn: door | Port Gellhorn | -6571.7 4318.9 2.1 | `prop_am_door_comind_07a_l` |
| `0xFCF3E6CB` | Port Gellhorn: door | Port Gellhorn | -6445.0 3281.7 3.6 | `prop_am_door_nm01_01a_l` |
| `0x1076E7C1` | Port Gellhorn: door, commercial | Port Gellhorn | -6537.7 3602.7 4.0 | `prop_am_door_com_15a_r` |
| `0x2D415A47` | Port Gellhorn: door, commercial | Port Gellhorn | -6326.2 3306.5 4.5 | `prop_am_door_com_03c_r` |
| `0x2E7A4B57` | Port Gellhorn: door, commercial | Port Gellhorn | -6403.0 3912.3 16.7 | `prop_am_door_com_03e_l` |
| `0x3AA936FF` | Port Gellhorn: door, commercial | Port Gellhorn | -6358.9 3696.5 10.8 | `prop_am_door_com_03a_r` |
| `0x57120D94` | Port Gellhorn: door, commercial | Port Gellhorn | -6197.3 4521.0 13.9 | `prop_am_door_com_18b_r` |
| `0x6D6F8C0C` | Port Gellhorn: door, commercial | Port Gellhorn | -6560.7 4276.8 2.2 | `prop_am_door_com_02a_r` |
| `0x7145A43B` | Port Gellhorn: door, commercial | Port Gellhorn | -6358.8 3694.5 10.8 | `prop_am_door_com_03a_l` |
| `0x7E438449` | Port Gellhorn: door, commercial | Port Gellhorn | -6324.3 3285.1 4.5 | `prop_am_door_com_03e_r` |
| `0x7F322F91` | Port Gellhorn: door, commercial | Port Gellhorn | -6562.2 4275.6 2.2 | `prop_am_door_com_02a_l` |
| `0x9F412E47` | Port Gellhorn: door, commercial | Port Gellhorn | -6186.5 4517.3 13.9 | `prop_am_door_com_18c_l` |
| `0xCEDD7D51` | Port Gellhorn: door, commercial | Port Gellhorn | -6199.1 4521.9 13.9 | `prop_am_door_com_18b_l` |
| `0xE6343CA0` | Port Gellhorn: door, commercial | Port Gellhorn | -6185.7 4519.1 13.9 | `prop_am_door_com_18b_r` |
| `0xFAF83CC4` | Port Gellhorn: door, commercial | Port Gellhorn | -6539.5 3603.6 4.0 | `prop_am_door_com_15a_l` |
| `0x08BCB2BC` | Port Gellhorn: door, house | Port Gellhorn | -6764.0 3777.2 3.0 | `prop_am_door_res_16a_l` |
| `0x0AF198EE` | Port Gellhorn: door, house | Port Gellhorn | -6386.3 3583.4 6.7 | `prop_am_door_res_08a_l` |
| `0x0FA88C26` | Port Gellhorn: door, house | Port Gellhorn | -6363.7 4316.5 12.0 | `prop_am_door_res_16a_r` |
| `0x1903B512` | Port Gellhorn: door, house | Port Gellhorn | -6386.4 3585.3 6.7 | `prop_am_door_res_08a_r` |
| `0x21AF1BFA` | Port Gellhorn: door, house | Port Gellhorn | -6363.8 4329.3 12.0 | `prop_am_door_res_16a_l` |
| `0x55E7A0C1` | Port Gellhorn: door, house | Port Gellhorn | -6422.7 4390.0 9.9 | `prop_am_door_res_07a_r` |
| `0x6BA9CC45` | Port Gellhorn: door, house | Port Gellhorn | -6427.6 4389.3 9.9 | `prop_am_door_res_07a_r` |
| `0x73BD2929` | Port Gellhorn: door, house | Port Gellhorn | -6356.7 4328.7 12.0 | `prop_am_door_res_16a_l` |
| `0x8D470995` | Port Gellhorn: door, house | Port Gellhorn | -6942.2 3680.3 3.1 | `prop_am_door_res_07a_r` |
| `0x9777E08E` | Port Gellhorn: door, house | Port Gellhorn | -6338.1 4555.5 9.9 | `prop_am_door_res_05a_l` |
| `0xA830C465` | Port Gellhorn: door, house | Port Gellhorn | -6356.5 4322.2 12.0 | `prop_am_door_res_16a_r` |
| `0xB72F8D87` | Port Gellhorn: door, house | Port Gellhorn | -6574.5 4287.2 6.2 | `prop_am_door_res_07a_l` |
| `0xC8F97EFB` | Port Gellhorn: door, house | Port Gellhorn | -6761.7 3801.8 3.2 | `prop_am_door_res_04a_l` |
| `0xCCF457D6` | Port Gellhorn: door, house | Port Gellhorn | -6756.9 3807.1 3.2 | `prop_am_door_res_04a_l` |
| `0xCD59DF9B` | Port Gellhorn: door, house | Port Gellhorn | -6839.6 3992.3 7.1 | `prop_am_door_res_07a_r` |
| `0xD4097D6E` | Port Gellhorn: door, house | Port Gellhorn | -6768.7 3778.9 3.0 | `prop_am_door_res_16a_r` |
| `0xD5D8AFCF` | Port Gellhorn: door, house | Port Gellhorn | -6431.2 3692.2 9.0 | `prop_am_door_res_04a_r` |
| `0xD79FF427` | Port Gellhorn: door, house | Port Gellhorn | -6838.8 3993.4 7.1 | `prop_am_door_res_07a_l` |
| `0xEA04A43D` | Port Gellhorn: door, house | Port Gellhorn | -6854.2 3987.8 13.1 | `prop_am_door_res_07a_r` |
| `0x77508266` | Port Gellhorn: door, trailer, truck | Port Gellhorn | -6437.4 3691.3 9.0 | `prop_am_door_trailer_truck_01a_l` |
| `0xDE6A9289` | Port Gellhorn: door, trailer, truck | Port Gellhorn | -6332.5 4555.2 9.9 | `prop_am_door_trailer_truck_01a_r` |
| `0x04CD3E6F` | Port Gellhorn: gate | Port Gellhorn | -6244.5 4502.4 11.9 | `prop_am_gate_swing_02a` |
| `0x44676EA3` | Port Gellhorn: gate | Port Gellhorn | -6243.6 4279.2 20.2 | `prop_am_gate_swing_02a` |
| `0x50C28A1A` | Port Gellhorn: gate | Port Gellhorn | -6320.7 4487.7 10.3 | `prop_am_gate_compound_02b_l` |
| `0x6D6A4369` | Port Gellhorn: gate | Port Gellhorn | -6324.1 4479.3 10.3 | `prop_am_gate_compound_02b_r` |
| `0xC6FE8FB8` | Port Gellhorn: gate | Port Gellhorn | -6023.2 4451.2 14.7 | `prop_am_gate_tw10_01a` |
| `0x93F7B3A1` | Port Gellhorn: gate, fence, wire, post | Port Gellhorn | -6179.3 4456.3 14.8 | `prop_am_gate_fence_wire_03a_post` |
| `0x28E66C6B` | Port Gellhorn: gate, metal trellis | Port Gellhorn | -6838.8 4000.7 11.6 | `prop_am_gate_metaltrellis_01a_l` |
| `0x53010C5D` | Port Gellhorn: gate, metal trellis | Port Gellhorn | -6844.5 3991.1 7.1 | `prop_am_gate_metaltrellis_01a_r` |
| `0xA79F3A17` | Port Gellhorn: gate, motel | Port Gellhorn | -6850.3 3995.9 7.1 | `prop_am_gate_motel_01a` |
| `0x0B5DD47D` | Port Gellhorn: gate, security | Port Gellhorn | -6843.7 3995.3 13.1 | `prop_am_gate_int_ter2b_security_01a_l` |
| `0x5843B10F` | Port Gellhorn: gate, security | Port Gellhorn | -6861.3 3975.6 16.1 | `prop_am_gate_int_ter2b_security_01a_l` |
| `0x2A6F6590` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6263.3 3571.0 7.8 | `prop_am_gate_fencewire_01c` |
| `0x704D96F4` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6230.5 4526.0 12.3 | `prop_am_gate_fencewire_01c` |
| `0x7287C04E` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6235.5 3652.1 10.4 | `prop_am_gate_fencewire_01a` |
| `0x81DB3EEA` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6227.4 3652.1 10.4 | `prop_am_gate_fencewire_01a` |
| `0x903523AA` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6284.6 3674.3 9.5 | `prop_am_gate_fencewire_01a` |
| `0x9D7B8708` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6284.6 3666.2 9.5 | `prop_am_gate_fencewire_01a` |
| `0xC076207E` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6264.4 3579.3 7.8 | `prop_am_gate_fencewire_01c` |
| `0xE3F63792` | Port Gellhorn: gate, wire fence | Port Gellhorn | -6238.3 4529.0 12.3 | `prop_am_gate_fencewire_01c` |
| `0xCF64E1CA` | Port Gellhorn: gate, yard | Port Gellhorn | -6505.9 3045.9 3.9 | `prop_am_gate_yard_03b_l` |
| `0x2897A534` | Port Gellhorn: netting, gate | Port Gellhorn | -6322.3 4539.2 9.7 | `prop_am_netting_gate_01a_r` |
| `0x7849E7AF` | Port Gellhorn: netting, gate | Port Gellhorn | -6326.0 4540.8 9.6 | `prop_am_netting_gate_01a_l` |
| `0x87988815` | Port Gellhorn: netting, gate | Port Gellhorn | -6307.8 4541.8 10.0 | `prop_am_netting_gate_01a_l` |
| `0xE3465507` | Port Gellhorn: netting, gate | Port Gellhorn | -6304.1 4540.3 10.0 | `prop_am_netting_gate_01a_r` |
| `0x000A4A90` | Rialto Islands: door, commercial | Rialto Islands | 562.3 1420.9 2.2 | `prop_am_door_com_17b_l` |
| `0x3F6DDF0E` | Rialto Islands: door, commercial | Rialto Islands | 562.8 1419.0 2.2 | `prop_am_door_com_17b_r` |
| `0x56DD67F7` | Richard Barebone State Park: door, bunker | Richard Barebone State Park | 131.9 5293.6 2.0 | `prop_am_door_bunker_01a_r` |
| `0x00857B7C` | Rockridge: chain-link gate | Rockridge | -1226.8 1282.3 4.3 | `prop_am_gate_fencechainlink_06a` |
| `0x933BE072` | Rockridge: chain-link gate | Rockridge | -1648.6 863.4 2.7 | `prop_am_gate_fencechainlink_01d` |
| `0x94B7CD29` | Rockridge: chain-link gate | Rockridge | -1689.2 584.0 2.3 | `prop_am_gate_fencechainlink_01d` |
| `0xDF585B56` | Rockridge: chain-link gate | Rockridge | -1403.9 612.4 2.5 | `prop_am_gate_fencechainlink_02a` |
| `0xF06340C0` | Rockridge: chain-link gate | Rockridge | -1226.9 1276.3 4.3 | `prop_am_gate_fencechainlink_06a` |
| `0xF4FF2649` | Rockridge: chain-link gate | Rockridge | -1429.5 655.8 2.8 | `prop_am_gate_fencechainlink_02a` |
| `0x09079B51` | Rockridge: door | Rockridge | -1043.6 969.0 20.6 | `prop_am_door_comind_07a_l` |
| `0x09C815BE` | Rockridge: door | Rockridge | -1067.1 877.6 17.5 | `prop_am_door_comind_07a_l` |
| `0x0B8082C0` | Rockridge: door | Rockridge | -1505.9 737.8 3.8 | `prop_am_door_comind_06a_l` |
| `0x167B2E04` | Rockridge: door | Rockridge | -1033.4 912.6 17.5 | `prop_am_door_comind_07a_l` |
| `0x290058AA` | Rockridge: door | Rockridge | -1075.8 964.3 20.6 | `prop_am_door_comind_07a_r` |
| `0x2B94631E` | Rockridge: door | Rockridge | -1135.1 758.4 4.4 | `prop_am_door_comind_06a_r` |
| `0x2C117F8B` | Rockridge: door | Rockridge | -1643.9 1411.9 2.9 | `prop_am_door_comind_07a_r` |
| `0x2D5503FF` | Rockridge: door | Rockridge | -1511.3 725.8 3.2 | `prop_am_door_comind_06a_l` |
| `0x42A9CDBA` | Rockridge: door | Rockridge | -1361.5 814.4 3.7 | `prop_am_door_comind_05a_l` |
| `0x53842663` | Rockridge: door | Rockridge | -1413.3 833.0 2.7 | `prop_am_door_comind_06a_r` |
| `0x593324D8` | Rockridge: door | Rockridge | -1540.7 717.6 3.2 | `prop_am_door_comind_07a_l` |
| `0x5B5853AD` | Rockridge: door | Rockridge | -1636.5 1417.1 2.9 | `prop_am_door_comind_05a_l` |
| `0x655CBADF` | Rockridge: door | Rockridge | -1258.3 1205.3 4.0 | `prop_am_door_comind_01a_r` |
| `0x660FCE4C` | Rockridge: door | Rockridge | -1065.4 878.7 17.5 | `prop_am_door_comind_07a_r` |
| `0x6A4D0F93` | Rockridge: door | Rockridge | -1486.0 891.8 26.7 | `prop_am_door_comind_06a_l` |
| `0x735CE7C6` | Rockridge: door | Rockridge | -1032.5 914.4 17.5 | `prop_am_door_comind_07a_r` |
| `0x78BA63E6` | Rockridge: door | Rockridge | -1540.7 719.6 3.2 | `prop_am_door_comind_07a_r` |
| `0x7B59FFF4` | Rockridge: door | Rockridge | -1045.5 968.6 20.6 | `prop_am_door_comind_07a_r` |
| `0x8626FE4E` | Rockridge: door | Rockridge | -1506.0 718.8 3.5 | `prop_am_door_comind_07a_l` |
| `0x8BF552F7` | Rockridge: door | Rockridge | -1557.1 592.2 10.9 | `prop_am_door_comind_02a_l` |
| `0xA11018EE` | Rockridge: door | Rockridge | -1186.4 685.7 2.9 | `prop_am_door_comind_02a_l` |
| `0xA30FB41B` | Rockridge: door | Rockridge | -1274.8 1205.2 3.9 | `prop_am_door_comind_01a_l` |
| `0xA60B52C2` | Rockridge: door | Rockridge | -1077.7 963.9 20.6 | `prop_am_door_comind_07a_l` |
| `0xA6D2A3C8` | Rockridge: door | Rockridge | -1403.9 830.7 2.7 | `prop_am_door_comind_06a_r` |
| `0xB45502CE` | Rockridge: door | Rockridge | -1546.5 596.1 3.4 | `prop_am_door_comind_04a_l` |
| `0xB960A90D` | Rockridge: door | Rockridge | -1071.6 784.7 7.8 | `prop_am_door_comind_05a_l` |
| `0xD05AEC14` | Rockridge: door | Rockridge | -1533.9 605.4 3.4 | `prop_am_door_comind_04a_l` |
| `0xD2A91755` | Rockridge: door | Rockridge | -1506.0 720.8 3.5 | `prop_am_door_comind_07a_r` |
| `0xD40BFE3A` | Rockridge: door | Rockridge | -1382.1 832.1 2.7 | `prop_am_door_comind_06a_r` |
| `0xD414EADA` | Rockridge: door | Rockridge | -1642.3 1413.0 2.9 | `prop_am_door_comind_07a_l` |
| `0xE1E2C8C4` | Rockridge: door | Rockridge | -1073.7 888.6 17.5 | `prop_am_door_comind_02a_r` |
| `0xEB81F6A3` | Rockridge: door | Rockridge | -1100.8 1211.3 4.4 | `prop_am_door_comind_06a_l` |
| `0xFDAFC6B1` | Rockridge: door | Rockridge | -1536.8 614.2 3.4 | `prop_am_door_comind_04a_l` |
| `0xFDE287BB` | Rockridge: door | Rockridge | -1132.4 731.3 3.8 | `prop_am_door_comind_04a_r` |
| `0x3B447F84` | Rockridge: door, Peewees | Rockridge | -1348.7 529.8 1.8 | `prop_am_door_peewees_01a_r` |
| `0x65B4545F` | Rockridge: door, Peewees | Rockridge | -1349.7 531.6 1.8 | `prop_am_door_peewees_01a_l` |
| `0xD438B2A6` | Rockridge: door, Peewees | Rockridge | -1340.2 538.0 1.8 | `prop_am_door_peewees_01a_r` |
| `0xF9B67DA1` | Rockridge: door, Peewees | Rockridge | -1338.5 538.9 1.8 | `prop_am_door_peewees_01a_l` |
| `0x3DE2F400` | Rockridge: door, commercial | Rockridge | -1331.0 730.4 3.7 | `prop_am_door_com_04a_l` |
| `0x52F144F2` | Rockridge: door, commercial | Rockridge | -1206.0 1165.8 4.7 | `prop_am_door_com_03b_r` |
| `0x56506BC0` | Rockridge: door, commercial | Rockridge | -1305.9 814.5 5.5 | `prop_am_door_com_03f_r` |
| `0x5F75DE44` | Rockridge: door, commercial | Rockridge | -1488.5 897.6 2.7 | `prop_am_door_com_18a_l` |
| `0x700FBB42` | Rockridge: door, commercial | Rockridge | -1050.9 758.1 3.8 | `prop_am_door_com_03f_r` |
| `0x710B7813` | Rockridge: door, commercial | Rockridge | -1091.0 926.2 4.9 | `prop_am_door_com_03b_l` |
| `0x7FA0BEC2` | Rockridge: door, commercial | Rockridge | -1323.7 648.8 2.5 | `prop_am_door_com_04a_r` |
| `0x86992332` | Rockridge: door, commercial | Rockridge | -1089.4 927.3 4.9 | `prop_am_door_com_03b_r` |
| `0x9284D6B3` | Rockridge: door, commercial | Rockridge | -1065.2 941.6 6.0 | `prop_am_door_com_03b_l` |
| `0x9DD9ED5D` | Rockridge: door, commercial | Rockridge | -1063.3 941.2 6.0 | `prop_am_door_com_03b_r` |
| `0xA793A04B` | Rockridge: door, commercial | Rockridge | -1078.9 940.7 4.9 | `prop_am_door_com_03b_r` |
| `0xB8BD156D` | Rockridge: door, commercial | Rockridge | -1331.5 728.5 3.7 | `prop_am_door_com_04a_r` |
| `0xC1344906` | Rockridge: door, commercial | Rockridge | -1486.4 897.6 2.7 | `prop_am_door_com_18a_l` |
| `0xC3633A16` | Rockridge: door, commercial | Rockridge | -1322.2 650.1 2.5 | `prop_am_door_com_04a_l` |
| `0xCB9DC9CE` | Rockridge: door, commercial | Rockridge | -1560.5 592.0 3.3 | `prop_am_door_com_03f_l` |
| `0xCEA2D283` | Rockridge: door, commercial | Rockridge | -1207.4 1164.4 4.7 | `prop_am_door_com_03b_l` |
| `0xD2158651` | Rockridge: door, commercial | Rockridge | -1079.7 938.8 4.9 | `prop_am_door_com_03b_l` |
| `0xD4BF2719` | Rockridge: door, commercial | Rockridge | -1488.4 897.6 2.7 | `prop_am_door_com_18a_r` |
| `0xDEE17F16` | Rockridge: door, commercial | Rockridge | -1490.5 897.6 2.7 | `prop_am_door_com_18a_r` |
| `0xE5F4F734` | Rockridge: door, commercial | Rockridge | -1287.6 804.9 5.5 | `prop_am_door_com_10a_r` |
| `0xF154E8F6` | Rockridge: door, commercial | Rockridge | -1378.4 799.9 3.7 | `prop_am_door_com_03f_r` |
| `0x2490439D` | Rockridge: door, commercial, narrow | Rockridge | -1319.9 725.0 3.7 | `prop_am_door_com_06a_nrrw_l` |
| `0x94143136` | Rockridge: door, commercial, narrow | Rockridge | -1314.7 640.6 2.5 | `prop_am_door_com_06a_nrrw_r` |
| `0xA7B7F348` | Rockridge: door, commercial, narrow | Rockridge | -1315.9 639.5 2.5 | `prop_am_door_com_06a_nrrw_l` |
| `0xCA79916D` | Rockridge: door, commercial, narrow | Rockridge | -1319.5 726.5 3.7 | `prop_am_door_com_06a_nrrw_r` |
| `0x648B607A` | Rockridge: door, gas station | Rockridge | -1093.5 1206.7 4.4 | `prop_am_door_gasstation_02a_r` |
| `0x76A484AC` | Rockridge: door, gas station | Rockridge | -1094.5 1205.0 4.4 | `prop_am_door_gasstation_02a_l` |
| `0x1651EA59` | Rockridge: door, house | Rockridge | -1420.9 798.8 6.1 | `prop_am_door_res_01a_r` |
| `0x1B035E2C` | Rockridge: door, house | Rockridge | -1265.7 837.0 8.9 | `prop_am_door_res_07a_l` |
| `0x1C57EEC3` | Rockridge: door, house | Rockridge | -1300.0 659.4 26.5 | `prop_am_door_res_07a_l` |
| `0x2928B523` | Rockridge: door, house | Rockridge | -1300.0 659.4 23.5 | `prop_am_door_res_07a_l` |
| `0x2E93CB03` | Rockridge: door, house | Rockridge | -1300.0 659.4 8.5 | `prop_am_door_res_07a_l` |
| `0x3C59E68F` | Rockridge: door, house | Rockridge | -1300.0 659.4 5.5 | `prop_am_door_res_07a_l` |
| `0x4B529080` | Rockridge: door, house | Rockridge | -1179.8 1105.4 4.3 | `prop_am_door_res_07a_l` |
| `0x81104790` | Rockridge: door, house | Rockridge | -1432.3 803.7 6.1 | `prop_am_door_res_01a_r` |
| `0x92F7A1C9` | Rockridge: door, house | Rockridge | -1178.8 1191.9 3.9 | `prop_am_door_res_07a_r` |
| `0xA78A5775` | Rockridge: door, house | Rockridge | -1338.7 683.7 3.7 | `prop_am_door_res_07a_r` |
| `0xC4D7D9B5` | Rockridge: door, house | Rockridge | -1319.5 659.6 2.5 | `prop_am_door_res_07a_l` |
| `0xC8AA7B05` | Rockridge: door, house | Rockridge | -1183.8 1179.7 3.9 | `prop_am_door_res_07a_r` |
| `0xD8FBA8C8` | Rockridge: door, house | Rockridge | -1188.4 830.8 4.9 | `prop_am_door_res_01a_r` |
| `0xE85FA8FC` | Rockridge: door, house | Rockridge | -1087.1 796.7 3.8 | `prop_am_door_res_01a_l` |
| `0x2F3C6402` | Rockridge: door, narrow | Rockridge | -1070.9 965.3 20.6 | `prop_am_door_comind_03a_nrrw_r` |
| `0x66F63664` | Rockridge: door, narrow | Rockridge | -1305.1 655.6 30.5 | `prop_am_door_comind_03a_nrrw_r` |
| `0x899518B6` | Rockridge: door, narrow | Rockridge | -1072.5 964.9 20.6 | `prop_am_door_comind_03a_nrrw_l` |
| `0x98F81A6B` | Rockridge: door, narrow | Rockridge | -1306.2 656.9 30.5 | `prop_am_door_comind_03a_nrrw_l` |
| `0x9F3A4254` | Rockridge: door, narrow | Rockridge | -1044.0 920.6 17.5 | `prop_am_door_comind_03a_nrrw_l` |
| `0xCCF09DC0` | Rockridge: door, narrow | Rockridge | -1044.8 919.1 17.5 | `prop_am_door_comind_03a_nrrw_r` |
| `0x173BD910` | Rockridge: fence, rail, gate | Rockridge | -1292.7 1222.4 3.3 | `prop_am_fence_rail_gate_03a_nc` |
| `0x91F3815C` | Rockridge: fence, rail, gate | Rockridge | -1292.7 1216.4 3.3 | `prop_am_fence_rail_gate_03a_nc` |
| `0x84E97224` | Rockridge: gate | Rockridge | -1116.8 1201.4 4.3 | `prop_am_gate_compound_02b_l` |
| `0xD6CD1DB3` | Rockridge: gate, fence, wire | Rockridge | -1173.3 1237.3 4.4 | `prop_am_gate_fence_wire_02a` |
| `0xE6FABE0E` | Rockridge: gate, fence, wire | Rockridge | -1166.0 1231.3 4.3 | `prop_am_gate_fence_wire_02a` |
| `0x2BE38CA9` | Rockridge: gate, security | Rockridge | -1289.7 1190.9 3.0 | `prop_am_gate_security_06a` |
| `0x0066BF79` | Rockridge: gate, wire fence | Rockridge | -1682.8 1262.6 2.5 | `prop_am_gate_fencewire_01a` |
| `0x02C8D756` | Rockridge: gate, wire fence | Rockridge | -1528.3 1437.7 2.6 | `prop_am_gate_fencewire_01a` |
| `0x1D870D10` | Rockridge: gate, wire fence | Rockridge | -1730.7 1403.5 4.1 | `prop_am_gate_fencewire_01a` |
| `0x2E640BA5` | Rockridge: gate, wire fence | Rockridge | -1687.6 1269.0 2.4 | `prop_am_gate_fencewire_01a` |
| `0x44CECA9D` | Rockridge: gate, wire fence | Rockridge | -1209.5 1085.9 4.6 | `prop_am_gate_fencewire_01a` |
| `0x54118948` | Rockridge: gate, wire fence | Rockridge | -1545.8 530.0 2.7 | `prop_am_gate_fencewire_01c_nc` |
| `0x709C9BCA` | Rockridge: gate, wire fence | Rockridge | -1534.3 1432.3 2.5 | `prop_am_gate_fencewire_01a` |
| `0x73997CCD` | Rockridge: gate, wire fence | Rockridge | -1726.0 1397.0 4.1 | `prop_am_gate_fencewire_01a` |
| `0xC9D0118C` | Rockridge: gate, wire fence | Rockridge | -1671.5 1248.3 2.3 | `prop_am_gate_fencewire_01a` |
| `0xCB5C6F49` | Rockridge: gate, wire fence | Rockridge | -1747.5 1218.2 2.7 | `prop_am_gate_fencewire_01c` |
| `0x82407E42` | Rockridge: roller door, 3.5 × 4 m | Rockridge | -1177.2 1229.3 4.2 | `prop_am_door_roller_02a_3m5x4mxm5_gr_02` |
| `0xD5BA6B83` | Salton: chain-link gate | Salton | -2030.7 314.4 2.3 | `prop_am_gate_fencechainlink_02a` |
| `0x07CBDB5B` | Salton: door | Salton | -1777.6 473.0 3.5 | `prop_am_door_comind_06a_l` |
| `0x19BFB832` | Salton: door | Salton | -1842.9 364.6 2.4 | `prop_am_door_tw4_26_01a_l` |
| `0x2A62032A` | Salton: door | Salton | -1717.5 -506.3 3.7 | `prop_am_door_comind_01a_r` |
| `0x323503B3` | Salton: door | Salton | -2023.4 327.6 2.5 | `prop_am_door_comind_04a_r` |
| `0x3E2EC820` | Salton: door | Salton | -1769.6 437.0 9.5 | `prop_am_door_comind_06a_r` |
| `0x533415C4` | Salton: door | Salton | -1617.9 400.6 2.4 | `prop_am_door_comind_01a_r` |
| `0x613BBAAF` | Salton: door | Salton | -2257.5 282.3 2.5 | `prop_am_door_comind_02a_r` |
| `0x697762E7` | Salton: door | Salton | -1868.3 -507.9 2.7 | `prop_am_door_comind_01a_l` |
| `0x958AE73A` | Salton: door | Salton | -1683.0 274.8 3.2 | `prop_am_door_comind_05a_r` |
| `0xA15FA727` | Salton: door | Salton | -1738.5 -510.4 3.7 | `prop_am_door_comind_01a_l` |
| `0xE29D4878` | Salton: door | Salton | -2117.3 343.8 2.6 | `prop_am_door_comind_06a_r` |
| `0x6ACED306` | Salton: door, commercial | Salton | -2233.0 296.0 2.5 | `prop_am_door_com_01a_l` |
| `0x7AEB72BF` | Salton: door, commercial | Salton | -2235.0 295.8 2.5 | `prop_am_door_com_01a_r` |
| `0xC674E544` | Salton: door, commercial | Salton | -1571.0 -89.6 2.4 | `prop_am_door_com_10a_r` |
| `0x21755631` | Salton: door, gas station | Salton | -1977.4 176.5 2.5 | `prop_am_door_gasstation_02a_r` |
| `0x7CE58D0C` | Salton: door, gas station | Salton | -1977.5 178.5 2.5 | `prop_am_door_gasstation_02a_l` |
| `0x80E9FA68` | Salton: door, house | Salton | -1966.7 181.6 2.5 | `prop_am_door_res_07a_r` |
| `0x9C5E7502` | Salton: door, house | Salton | -1620.8 410.2 2.4 | `prop_am_door_res_07a_r` |
| `0x39B78915` | Salton: door, narrow | Salton | -1558.6 -84.9 2.4 | `prop_am_door_comind_03a_nrrw_r` |
| `0x9290BACE` | Salton: door, narrow | Salton | -1557.7 -86.2 2.4 | `prop_am_door_comind_03a_nrrw_l` |
| `0x94705272` | Salton: gate, fence, wire | Salton | -1775.7 449.0 14.0 | `prop_am_gate_fence_wire_02a` |
| `0xF0EE4A7D` | Salton: gate, fence, wire | Salton | -1778.3 448.8 14.0 | `prop_am_gate_fence_wire_02a` |
| `0xC5C9DB7A` | Salton: gate, wire fence | Salton | -1710.6 324.8 2.4 | `prop_am_gate_fencewire_01a` |
| `0x9F4299DF` | Salton: roller door, 3 × 2.7 m | Salton | -1864.4 491.6 2.4 | `prop_am_door_roller_02a_3mx2m7xm5_pl` |
| `0x63CCAEC0` | Salton: roller door, 4 × 4 m | Salton | -1684.0 277.0 3.2 | `mint_door_roller_08a_4mx4mxm5` |
| `0x0F43FA24` | Shoeless Keys: chain-link gate | Shoeless Keys | -2687.7 -4183.8 1.9 | `prop_am_gate_fencechainlink_06a_nc` |
| `0x46D5B204` | Shoeless Keys: chain-link gate | Shoeless Keys | -2664.3 -4133.7 2.2 | `prop_am_gate_fencechainlink_06a_nc` |
| `0xB895958A` | Shoeless Keys: chain-link gate | Shoeless Keys | -2667.6 -4138.8 2.2 | `prop_am_gate_fencechainlink_06a_nc` |
| `0xD3C40321` | Shoeless Keys: chain-link gate | Shoeless Keys | -2686.3 -4189.7 1.9 | `prop_am_gate_fencechainlink_06a_nc` |
| `0x08E9AE21` | Shoeless Keys: door | Shoeless Keys | -1980.7 -5346.3 5.2 | `prop_am_door_comind_02a_l` |
| `0x3A809952` | Shoeless Keys: door | Shoeless Keys | -2648.6 -4171.7 1.7 | `prop_am_door_comind_07a_r` |
| `0x4B9E226D` | Shoeless Keys: door | Shoeless Keys | -1861.0 -5333.6 2.5 | `prop_am_door_comind_02a_l` |
| `0x95F4E7BB` | Shoeless Keys: door | Shoeless Keys | -2650.2 -4170.6 1.7 | `prop_am_door_comind_07a_l` |
| `0x159C4763` | Shoeless Keys: door, commercial | Shoeless Keys | -2641.3 -4734.8 1.8 | `prop_am_door_com_01a_l` |
| `prop_am_door_com_01a_l` | Shoeless Keys: door, commercial | Shoeless Keys | -2645.6 -4723.6 1.8 | `prop_am_door_com_01a_l` |
| `0x72980065` | Shoeless Keys: door, commercial | Shoeless Keys | -2653.2 -4734.0 1.8 | `prop_am_door_com_01a_r` |
| `0x88753BDB` | Shoeless Keys: door, commercial | Shoeless Keys | -2667.1 -4725.9 1.8 | `prop_am_door_com_01a_r` |
| `0x8A26B2B6` | Shoeless Keys: door, commercial | Shoeless Keys | -2651.7 -4722.6 1.8 | `prop_am_door_com_01a_l` |
| `0x8C293AA0` | Shoeless Keys: door, commercial | Shoeless Keys | -1994.6 -5186.4 3.8 | `prop_am_door_com_01a_l` |
| `0x9165C519` | Shoeless Keys: door, commercial | Shoeless Keys | -1996.3 -5185.4 3.8 | `prop_am_door_com_01a_r` |
| `0x945653A5` | Shoeless Keys: door, commercial | Shoeless Keys | -2667.2 -4723.9 1.8 | `prop_am_door_com_01a_l` |
| `0xA2A2616D` | Shoeless Keys: door, commercial | Shoeless Keys | -2640.7 -4732.9 1.8 | `prop_am_door_com_01a_r` |
| `0xA5398E37` | Shoeless Keys: door, commercial | Shoeless Keys | -2660.9 -4731.4 1.8 | `prop_am_door_com_01a_r` |
| `0xC5F7A727` | Shoeless Keys: door, commercial | Shoeless Keys | -2655.1 -4733.4 1.8 | `prop_am_door_com_01a_l` |
| `0xE12560BA` | Shoeless Keys: door, commercial | Shoeless Keys | -2653.6 -4722.7 1.8 | `prop_am_door_com_01a_r` |
| `0xE86384DA` | Shoeless Keys: door, commercial | Shoeless Keys | -2662.8 -4730.7 1.8 | `prop_am_door_com_01a_l` |
| `prop_am_door_com_01a_r` | Shoeless Keys: door, commercial | Shoeless Keys | -2647.5 -4723.0 1.8 | `prop_am_door_com_01a_r` |
| `0x72BF6949` | Shoeless Keys: door, exhibition | Shoeless Keys | -2686.7 -4792.0 1.8 | `prop_am_door_exhibition_centre_01a_l` |
| `0xB23C35D8` | Shoeless Keys: door, exhibition | Shoeless Keys | -2693.1 -4792.3 1.8 | `prop_am_door_exhibition_centre_01a_l` |
| `0xBD9D7F04` | Shoeless Keys: door, exhibition | Shoeless Keys | -2688.7 -4792.1 1.8 | `prop_am_door_exhibition_centre_01a_r` |
| `0xC027D1AF` | Shoeless Keys: door, exhibition | Shoeless Keys | -2695.1 -4792.4 1.8 | `prop_am_door_exhibition_centre_01a_r` |
| `0x4129EF76` | Shoeless Keys: door, fast food | Shoeless Keys | -2004.9 -5334.0 5.2 | `prop_am_door_fastfood_01a_r` |
| `0xAAA24265` | Shoeless Keys: door, fast food | Shoeless Keys | -2005.0 -5332.0 5.2 | `prop_am_door_fastfood_01a_l` |
| `0xA1B1D03D` | Shoeless Keys: door, house | Shoeless Keys | -1870.4 -5335.3 6.8 | `prop_am_door_res_06a_l` |
| `0xBE53BD1E` | Shoeless Keys: door, house | Shoeless Keys | -1871.1 -5346.1 6.8 | `prop_am_door_res_12a_l` |
| `0x2A6E1EEF` | Shoeless Keys: gate, house | Shoeless Keys | -1868.1 -5380.7 2.4 | `prop_am_gate_res_21a_r` |
| `0x6C178493` | Shoeless Keys: gate, house | Shoeless Keys | -1929.1 -5344.8 4.4 | `prop_am_gate_res_24a_r` |
| `0xBDF4C5FE` | Shoeless Keys: gate, house | Shoeless Keys | -1868.1 -5376.2 2.4 | `prop_am_gate_res_21a_l` |
| `0xC7A7BBB2` | Shoeless Keys: gate, house | Shoeless Keys | -1927.0 -5341.3 4.4 | `prop_am_gate_res_24a_l` |
| `0x68F39BA6` | Shoeless Keys: roller door, 3 × 2.7 m | Shoeless Keys | -2747.3 -4270.5 1.3 | `prop_am_door_roller_02a_3mx2m7xm5_pl` |
| `0x454F9C38` | Southside: barrier, bridge | Southside | -2117.3 -2303.8 5.2 | `prop_am_barrier_bridge_01c_l` |
| `0x6039021E` | Southside: chain-link gate | Southside | -1864.2 -1930.8 4.4 | `prop_am_gate_fencechainlink_07a` |
| `0x6436A7F8` | Southside: chain-link gate | Southside | -1910.1 -1570.5 4.6 | `prop_am_gate_fencechainlink_06a` |
| `0x7C6632E1` | Southside: chain-link gate | Southside | -1913.4 -1575.6 4.6 | `prop_am_gate_fencechainlink_06a` |
| `0x34B2A5AD` | Southside: door | Southside | -1719.6 -1778.5 5.8 | `prop_am_door_comind_02a_r` |
| `0x5E73F92F` | Southside: door | Southside | -1723.0 -1763.3 5.8 | `prop_am_door_comind_02a_r` |
| `0x80AF3DA5` | Southside: door | Southside | -1710.4 -1783.9 5.8 | `prop_am_door_comind_02a_r` |
| `0xB686F2ED` | Southside: door | Southside | -1695.1 -1965.7 4.1 | `prop_am_door_tw4_26_01a_l` |
| `0x0893F813` | Southside: door, commercial | Southside | -1653.9 -2047.9 4.0 | `prop_am_door_com_03b_l` |
| `0x550510F4` | Southside: door, commercial | Southside | -1654.0 -2045.9 4.0 | `prop_am_door_com_03b_r` |
| `0xCA6CCB1D` | Southside: door, commercial | Southside | -1718.6 -2276.7 4.0 | `prop_am_door_com_06a_l` |
| `0xFEDCB408` | Southside: door, commercial | Southside | -1717.0 -2275.4 4.0 | `prop_am_door_com_06a_r` |
| `0xDB5F6C90` | Southside: door, gas station | Southside | -1709.9 -1771.5 5.8 | `prop_am_door_gasstation_01a_r` |
| `0xEBBC8D56` | Southside: door, gas station | Southside | -1709.4 -1773.5 5.8 | `prop_am_door_gasstation_01a_l` |
| `0x0A25FA58` | Southside: door, house | Southside | -1877.4 -1917.9 4.6 | `prop_am_door_res_01a_l` |
| `0x1B69CD66` | Southside: door, house | Southside | -1871.6 -1925.1 4.6 | `prop_am_door_res_01a_l` |
| `0x1B7D887B` | Southside: door, house | Southside | -1876.1 -2065.9 4.8 | `prop_am_door_res_04a_l` |
| `0x1B80AD00` | Southside: door, house | Southside | -1712.5 -2154.2 4.7 | `prop_am_door_res_05a_l` |
| `0x402EF65C` | Southside: door, house | Southside | -1718.2 -2152.2 4.7 | `prop_am_door_res_01a_r` |
| `0x49A9AECF` | Southside: door, house | Southside | -1868.1 -2073.7 4.8 | `prop_am_door_res_04a_l` |
| `0x4A8BE31F` | Southside: door, house | Southside | -1686.1 -1967.4 4.1 | `prop_am_door_res_07a_r` |
| `0x6ABF06C0` | Southside: door, house | Southside | -1719.7 -2161.9 4.7 | `prop_am_door_res_01a_r` |
| `0xCB6F9C55` | Southside: door, house | Southside | -1874.2 -2073.6 4.8 | `prop_am_door_res_01a_r` |
| `0xDC539889` | Southside: door, house | Southside | -1867.9 -2061.0 4.8 | `prop_am_door_res_04a_r` |
| `0xE7A7EA4D` | Southside: door, house | Southside | -1873.8 -1914.5 4.6 | `prop_am_door_res_01a_l` |
| `0xD3958DC4` | Southside: door, metal bars | Southside | -1695.2 -1828.2 5.0 | `prop_am_door_metalbars_01a_r` |
| `0x55F9C7CE` | Southside: gate, wire fence | Southside | -2013.8 -1905.6 3.5 | `prop_am_gate_fencewire_01a` |
| `0x68C41BC7` | Southside: gate, wire fence | Southside | -2237.8 -2363.8 3.1 | `prop_am_gate_fencewire_01a` |
| `0x95C17EB2` | Southside: gate, wire fence | Southside | -2146.6 -1857.7 4.0 | `prop_am_gate_fencewire_01a` |
| `0xC60DA7F4` | Southside: gate, wire fence | Southside | -2005.9 -1904.4 3.4 | `prop_am_gate_fencewire_01a` |
| `0xB36E3D94` | Southside: gate, yard | Southside | -1754.7 -1829.9 3.7 | `prop_am_gate_yard_03b_r` |
| `0xD110F8D9` | Southside: gate, yard | Southside | -1763.8 -1823.4 3.7 | `prop_am_gate_yard_03b_r` |
| `0xAF6DC7CA` | Southwind: gate, wire fence | Southwind | -6694.7 -6341.6 2.6 | `prop_am_gate_fencewire_01c_nc` |
| `0xD981E249` | Southwind: gate, wire fence | Southwind | -6318.4 -6607.2 1.8 | `prop_am_gate_fencewire_01c` |
| `0xEBCA86DA` | Southwind: gate, wire fence | Southwind | -6326.6 -6605.5 1.8 | `prop_am_gate_fencewire_01c` |
| `0x1DD0F5DB` | Starfish Island: door | Starfish Island | 1177.3 71.6 18.1 | `prop_am_door_comind_04a_r` |
| `0x260B878B` | Starfish Island: door, commercial | Starfish Island | 601.0 393.3 7.8 | `prop_am_door_com_06d_l` |
| `0x4CC1BBB9` | Starfish Island: door, commercial | Starfish Island | 593.8 377.0 3.8 | `prop_am_door_com_17b_l` |
| `0x618089A0` | Starfish Island: door, commercial | Starfish Island | 592.8 378.7 7.8 | `prop_am_door_com_06d_r` |
| `0x79DD3A55` | Starfish Island: door, commercial | Starfish Island | 593.8 377.0 7.8 | `prop_am_door_com_06d_l` |
| `0x96EF9D67` | Starfish Island: door, commercial | Starfish Island | 562.0 381.9 7.8 | `prop_am_door_com_06d_l` |
| `0x9F41E0B4` | Starfish Island: door, commercial | Starfish Island | 592.8 378.7 3.8 | `prop_am_door_com_17b_r` |
| `0xBA98B0A7` | Starfish Island: door, commercial | Starfish Island | 600.0 395.0 7.8 | `prop_am_door_com_06d_r` |
| `0xFC13E7AE` | Starfish Island: door, commercial | Starfish Island | 563.0 380.1 7.8 | `prop_am_door_com_06d_r` |
| `0x535E4E14` | Starfish Island: door, house | Starfish Island | 971.7 541.7 2.8 | `prop_am_door_res_01a_l` |
| `0xAA60F810` | Starfish Island: door, house | Starfish Island | 593.4 468.4 2.1 | `prop_am_door_res_01a_l` |
| `0x0BEE8DCF` | Starfish Island: gate, house | Starfish Island | 642.8 388.9 4.5 | `prop_am_gate_res_04c_r` |
| `0x22759503` | Starfish Island: gate, house | Starfish Island | 635.4 424.5 4.2 | `prop_am_gate_res_04d_l` |
| `0x2DC6517E` | Starfish Island: gate, house | Starfish Island | 646.5 385.6 4.5 | `prop_am_gate_res_04c_l` |
| `0x7A91798A` | Starfish Island: gate, house | Starfish Island | 763.9 520.7 4.2 | `prop_am_gate_res_39a` |
| `0xB05E7462` | Starfish Island: gate, house | Starfish Island | 625.4 401.5 4.2 | `prop_am_gate_res_31c_r` |
| `0xC20ABD7E` | Starfish Island: gate, house | Starfish Island | 874.7 508.3 4.4 | `prop_am_gate_res_04d_l` |
| `0xD2C15EEB` | Starfish Island: gate, house | Starfish Island | 870.9 505.8 4.4 | `prop_am_gate_res_04d_r` |
| `0xD6B7B1D9` | Starfish Island: gate, house | Starfish Island | 768.5 523.8 4.2 | `prop_am_gate_res_39a` |
| `0xEE1D6FEB` | Starfish Island: gate, house | Starfish Island | 621.4 399.3 4.2 | `prop_am_gate_res_31c_l` |
| `0xF70D2786` | Starfish Island: gate, house | Starfish Island | 908.8 544.7 4.3 | `prop_am_gate_res_04a_r` |
| `0xF7993F47` | Starfish Island: gate, house | Starfish Island | 636.7 428.9 4.2 | `prop_am_gate_res_04d_r` |
| `0xF0861A78` | Starfish Island: gate, house, hinge | Starfish Island | 910.5 547.8 4.3 | `prop_am_gate_res_04a_hinge` |
| `0xB08D4CA7` | Starfish Island: sliding door | Starfish Island | 574.3 377.9 3.8 | `prop_am_door_sliding_vi_08_r` |
| `0xE4953522` | Starfish Island: sliding door | Starfish Island | 576.5 379.1 3.8 | `prop_am_door_sliding_vi_08_l` |
| `0x9550141B` | Stockyard: barrier, bridge | Stockyard | -707.7 2198.6 9.6 | `prop_am_barrier_bridge_01a_r` |
| `0xDC9AC0CA` | Stockyard: barrier, bridge | Stockyard | -640.2 2213.4 9.4 | `prop_am_barrier_bridge_01a_r` |
| `0x0AA8D0F0` | Stockyard: door | Stockyard | -405.8 1916.4 2.4 | `prop_am_door_sn02_stu_1_01a_l` |
| `0x23638265` | Stockyard: door | Stockyard | -405.8 1914.4 2.4 | `prop_am_door_sn02_stu_1_01a_r` |
| `0x3563F143` | Stockyard: door | Stockyard | -381.5 1689.5 6.2 | `prop_am_door_comind_01a_l` |
| `0x359D03B2` | Stockyard: door | Stockyard | -351.5 1675.7 2.1 | `prop_am_door_comind_gr_05a_r` |
| `0x5ACC866C` | Stockyard: door | Stockyard | -405.8 1909.3 2.4 | `prop_am_door_comind_01a_r` |
| `0x6089C648` | Stockyard: door | Stockyard | -71.8 1918.4 2.3 | `prop_am_door_comind_01a_l` |
| `0x9E22959D` | Stockyard: door | Stockyard | -59.8 1928.4 2.9 | `prop_am_door_comind_01a_l` |
| `0xA32213A1` | Stockyard: door | Stockyard | -317.1 1670.3 1.9 | `prop_am_door_comind_gr_04a_r` |
| `0xF86A7D60` | Stockyard: door | Stockyard | -615.2 1925.9 2.2 | `prop_am_door_comind_06a_r` |
| `0xFFCAA876` | Stockyard: door | Stockyard | -247.0 1947.9 2.8 | `prop_am_door_comind_05b_r` |
| `0x170AF30B` | Stockyard: door, commercial | Stockyard | -256.2 1786.8 2.3 | `prop_am_door_com_01a_l` |
| `0x25B192D1` | Stockyard: door, commercial | Stockyard | -336.2 1727.4 2.1 | `prop_am_door_com_01a_l` |
| `0x3F1CC68F` | Stockyard: door, commercial | Stockyard | -337.9 1728.4 2.1 | `prop_am_door_com_01a_r` |
| `0x59C6EE30` | Stockyard: door, commercial | Stockyard | -247.7 1801.6 2.3 | `prop_am_door_com_01a_r` |
| `0xB8F336DD` | Stockyard: door, commercial | Stockyard | -255.2 1788.6 2.3 | `prop_am_door_com_01a_r` |
| `0xC3DED382` | Stockyard: door, commercial | Stockyard | -401.2 1675.0 2.2 | `prop_am_door_com_03h_l` |
| `0xCCC5AD78` | Stockyard: door, commercial | Stockyard | -341.6 1765.5 2.0 | `prop_am_door_com_06c_l` |
| `0x10D2AEAD` | Stockyard: door, gas station | Stockyard | -73.6 1935.5 2.3 | `prop_am_door_gasstation_02a_r` |
| `0xACB8E5FA` | Stockyard: door, gas station | Stockyard | -624.9 1916.4 2.1 | `prop_am_door_gasstation_01a_l` |
| `0xBAD482B6` | Stockyard: door, gas station | Stockyard | -73.8 1937.5 2.3 | `prop_am_door_gasstation_01a_l` |
| `0xC2841194` | Stockyard: door, gas station | Stockyard | -623.3 1915.1 2.1 | `prop_am_door_gasstation_01a_r` |
| `0x1A2ADCDA` | Stockyard: gate | Stockyard | -358.9 1693.2 2.1 | `prop_am_gate_nm_05b_struct08_01a` |
| `0x07CA3819` | Stockyard: gate, fence | Stockyard | -371.1 1661.0 1.9 | `prop_am_gate_nm_05b_fence_03_01a` |
| `0xC1D32C1C` | Stockyard: gate, fence | Stockyard | -331.3 1705.3 2.1 | `prop_am_gate_nm_05b_fence_02_01a` |
| `0x2FF80F68` | Stockyard: gate, security | Stockyard | -354.3 1737.7 2.1 | `prop_am_gate_security_06a` |
| `0x520DFD3A` | Stockyard: gate, security | Stockyard | -379.1 1738.1 2.1 | `prop_am_gate_security_06a` |
| `0x4FEF5411` | Stockyard: roller door, 3.5 × 4 m | Stockyard | -346.5 1684.3 2.1 | `prop_am_door_roller_02a_3m5x4mxm5_gr_01` |
| `0x7B912B58` | Stockyard: roller door, 3.5 × 4 m | Stockyard | -348.8 1680.4 2.1 | `prop_am_door_roller_02a_3m5x4mxm5_gr_02` |
| `0x27231C90` | Tequesta: chain-link gate | Tequesta | -1279.7 -608.5 2.2 | `prop_am_gate_fencechainlink_06a` |
| `0xB493B77F` | Tequesta: chain-link gate | Tequesta | -1282.3 -603.0 2.2 | `prop_am_gate_fencechainlink_06a` |
| `0x012697CB` | Tequesta: door | Tequesta | -943.2 -1251.1 4.0 | `prop_am_door_snb_01a_r` |
| `0x054BD6BC` | Tequesta: door | Tequesta | -941.7 -1246.9 4.0 | `prop_am_door_snb_01a_r` |
| `0x141CAC09` | Tequesta: door | Tequesta | -1442.8 -1353.4 3.0 | `prop_am_door_comind_06a_l` |
| `0x1970C85F` | Tequesta: door | Tequesta | -943.9 -1252.9 4.0 | `prop_am_door_snb_01a_l` |
| `0x1C0E0F9D` | Tequesta: door | Tequesta | -866.5 -1568.1 120.5 | `prop_am_door_comind_10a_l` |
| `0x2CD8E574` | Tequesta: door | Tequesta | -1085.3 -943.1 2.3 | `prop_am_door_dn_14_01a_l` |
| `0x3A828CA2` | Tequesta: door | Tequesta | -967.3 -1215.9 8.7 | `prop_am_door_snb_01a_l` |
| `0x4860285D` | Tequesta: door | Tequesta | -969.1 -1215.2 8.7 | `prop_am_door_snb_01a_r` |
| `0x4AAFE6A3` | Tequesta: door | Tequesta | -1092.6 -881.8 1.7 | `prop_am_door_comind_06a_r` |
| `0x58818246` | Tequesta: door | Tequesta | -1107.0 -875.8 1.7 | `prop_am_door_comind_06a_r` |
| `0x6A018DF5` | Tequesta: door | Tequesta | -979.4 -1243.0 44.6 | `prop_am_door_comind_09a_l` |
| `0x6C63554F` | Tequesta: door | Tequesta | -872.4 -808.0 105.4 | `prop_am_door_comind_05a_r` |
| `0x6F22AF88` | Tequesta: door | Tequesta | -1116.7 -880.2 1.7 | `prop_am_door_comind_06a_r` |
| `0x8D8AAED6` | Tequesta: door | Tequesta | -929.1 -1076.7 1.6 | `prop_am_door_comind_01a_l` |
| `0x9C7E8523` | Tequesta: door | Tequesta | -943.2 -1250.9 4.0 | `prop_am_door_snb_01a_l` |
| `0x9ED54245` | Tequesta: door | Tequesta | -1274.5 -581.7 2.6 | `prop_am_door_comind_01a_r` |
| `0xAD34407F` | Tequesta: door | Tequesta | -1147.5 -1294.0 2.8 | `prop_am_door_comind_10a_l` |
| `0xB5C680D0` | Tequesta: door | Tequesta | -941.6 -1246.7 4.0 | `prop_am_door_snb_01a_l` |
| `0xC7629A91` | Tequesta: door | Tequesta | -1084.4 -940.9 2.3 | `prop_am_door_dn_14_01a_r` |
| `0xCC15AD6E` | Tequesta: door | Tequesta | -941.0 -1244.8 4.0 | `prop_am_door_snb_01a_r` |
| `0xCDDAF33C` | Tequesta: door | Tequesta | -867.7 -1566.6 120.5 | `prop_am_door_comind_10a_r` |
| `0xCEC6F6D7` | Tequesta: door | Tequesta | -1437.9 -1347.2 3.0 | `prop_am_door_comind_06a_l` |
| `0xD5D437F7` | Tequesta: door | Tequesta | -1211.5 -1207.5 2.0 | `prop_am_door_comind_06a_r` |
| `0xD66E92F3` | Tequesta: door | Tequesta | -1146.8 -1292.1 2.8 | `prop_am_door_comind_10a_r` |
| `0xDD930A10` | Tequesta: door | Tequesta | -1440.4 -1336.6 3.3 | `prop_am_door_comind_02a_l` |
| `0xE7711B07` | Tequesta: door | Tequesta | -942.5 -1249.0 4.0 | `prop_am_door_snb_01a_r` |
| `0xF44DE1A8` | Tequesta: door | Tequesta | -1046.1 -1332.7 3.2 | `prop_am_door_comind_01a_l` |
| `0xF9E2BFEA` | Tequesta: door | Tequesta | -942.4 -1248.8 4.0 | `prop_am_door_snb_01a_l` |
| `0x213AB7D5` | Tequesta: door, commercial | Tequesta | -730.2 -1478.9 1.6 | `prop_am_door_com_06d_r` |
| `0x3AC0DFD0` | Tequesta: door, commercial | Tequesta | -861.8 -1538.4 7.5 | `prop_am_door_com_04a_l` |
| `0x4539F4C2` | Tequesta: door, commercial | Tequesta | -863.4 -1539.7 7.5 | `prop_am_door_com_04a_r` |
| `0x5803EC0A` | Tequesta: door, commercial | Tequesta | -857.6 -814.6 3.3 | `prop_am_door_com_06c_l` |
| `0x7A8CC36F` | Tequesta: door, commercial | Tequesta | -857.4 -1534.7 7.5 | `prop_am_door_com_04a_l` |
| `0x9726C5ED` | Tequesta: door, commercial | Tequesta | -984.5 -1257.5 8.7 | `prop_am_door_com_06d_l` |
| `0xA404ECFC` | Tequesta: door, commercial | Tequesta | -1076.0 -1301.8 2.8 | `prop_am_door_com_23b_l` |
| `0xA4EB6176` | Tequesta: door, commercial | Tequesta | -982.6 -1258.1 8.7 | `prop_am_door_com_06d_r` |
| `0xA5B519BF` | Tequesta: door, commercial | Tequesta | -858.9 -1536.0 7.5 | `prop_am_door_com_04a_r` |
| `0xBD10EE1A` | Tequesta: door, commercial | Tequesta | -1077.4 -1305.7 2.8 | `prop_am_door_com_23b_r` |
| `0xEDA1003F` | Tequesta: door, commercial | Tequesta | -1076.7 -1303.7 2.8 | `prop_am_door_com_23b_r` |
| `0xF23F5876` | Tequesta: door, commercial | Tequesta | -1076.7 -1303.8 2.8 | `prop_am_door_com_23b_l` |
| `0x0108BDA2` | Tequesta: door, fast food | Tequesta | -1211.9 -1227.6 2.0 | `prop_am_door_fastfood_02a_l` |
| `0x192DF787` | Tequesta: door, fast food | Tequesta | -1201.2 -1219.0 2.0 | `prop_am_door_fastfood_02a_r` |
| `0x8AF35179` | Tequesta: door, fast food | Tequesta | -1210.1 -1226.7 2.0 | `prop_am_door_fastfood_02a_r` |
| `0xFAE23AF0` | Tequesta: door, fast food | Tequesta | -1200.3 -1220.8 2.0 | `prop_am_door_fastfood_02a_l` |
| `0x4EB45A8F` | Tequesta: door, gas station | Tequesta | -1106.9 -887.7 1.7 | `prop_am_door_gasstation_01a_r` |
| `0xD3EEE502` | Tequesta: door, gas station | Tequesta | -1108.7 -887.0 1.7 | `prop_am_door_gasstation_01a_l` |
| `0x36F46049` | Tequesta: door, house | Tequesta | -1105.5 -971.3 5.1 | `prop_am_door_res_07a_l` |
| `0x5E985081` | Tequesta: door, house | Tequesta | -1347.5 -736.5 2.7 | `prop_am_door_res_01a_r` |
| `0x63C29435` | Tequesta: door, house | Tequesta | -1354.9 -729.9 2.7 | `prop_am_door_res_01a_r` |
| `0xCA84C3F6` | Tequesta: door, house | Tequesta | -1352.3 -740.2 2.7 | `prop_am_door_res_01a_l` |
| `0xCFEF0CEB` | Tequesta: door, house | Tequesta | -1132.4 -970.2 4.3 | `prop_am_door_res_07a_r` |
| `0x238A4B6D` | Tequesta: door, metal bars | Tequesta | -1518.4 -704.9 2.8 | `prop_am_door_metalbars_01a_r` |
| `0xDBBB64F0` | Tequesta: door, metal bars | Tequesta | -1454.2 -1305.8 5.5 | `prop_am_door_metalbars_01a_l` |
| `0xEB015806` | Tequesta: door, metal bars | Tequesta | -1523.6 -698.5 2.8 | `prop_am_door_metalbars_01a_r` |
| `0x96EC4D79` | Tequesta: door, trailer, truck | Tequesta | -1505.0 -738.8 3.1 | `prop_am_door_trailer_truck_01a_r` |
| `0xA51AE9D6` | Tequesta: door, trailer, truck | Tequesta | -1502.7 -743.2 3.1 | `prop_am_door_trailer_truck_01a_r` |
| `0x4F9FECA1` | Tequesta: gate, wire fence | Tequesta | -1294.9 -569.2 2.2 | `prop_am_gate_fencewire_01c` |
| `0xB9D7411E` | Tequesta: gate, wire fence | Tequesta | -1298.4 -561.6 2.2 | `prop_am_gate_fencewire_01c` |
| `0x2AEF6592` | Tequesta Retreat: door | Tequesta Retreat | -13.6 -953.4 198.3 | `prop_am_door_comind_01a_l` |
| `0x332F060C` | Tequesta Retreat: door | Tequesta Retreat | -521.2 -724.2 1.8 | `prop_am_door_comind_07a_l` |
| `0xA90C1FAD` | Tequesta Retreat: door | Tequesta Retreat | -13.6 -953.4 198.3 | `prop_am_door_comind_01a_l` |
| `0x1CE9D54C` | Tequesta Retreat: door, commercial | Tequesta Retreat | -27.0 -942.5 8.6 | `prop_am_door_com_06d_r` |
| `0x5007BB8F` | Tequesta Retreat: door, commercial | Tequesta Retreat | -27.6 -940.6 8.6 | `prop_am_door_com_06d_l` |
| `0x83CE20CB` | Tequesta Retreat: door, commercial | Tequesta Retreat | -28.3 -938.3 8.6 | `prop_am_door_com_06d_l` |
| `0xFF171757` | Tequesta Retreat: door, commercial | Tequesta Retreat | -27.7 -940.2 8.6 | `prop_am_door_com_06d_r` |
| `0x38DF02A6` | Tequesta Retreat: penthouse, door | Tequesta Retreat | -12.5 -953.5 193.3 | `mint_bk04_penthouse_door_01e` |
| `0xC06E9C0B` | Tequesta Retreat: penthouse, door | Tequesta Retreat | -12.5 -953.5 188.3 | `mint_bk04_penthouse_door_01e` |
| `0xCEBC38A6` | Tequesta Retreat: penthouse, door | Tequesta Retreat | -14.2 -958.1 188.3 | `mint_bk04_penthouse_door_01e` |
| `0x2EE219DA` | Three Toe Lake: door | Three Toe Lake | -4402.2 -242.9 12.1 | `prop_am_door_comind_07a_l` |
| `0x85214657` | Three Toe Lake: door | Three Toe Lake | -4403.5 -244.5 12.1 | `prop_am_door_comind_07a_r` |
| `0x15FAC5B0` | Tola Bay: door | Tola Bay | -5705.8 -1639.0 4.4 | `prop_am_door_secrethatch_01a_r` |
| `0x8B012FB7` | Tola Bay: door | Tola Bay | -5710.3 -1634.3 4.4 | `prop_am_door_secrethatch_01a_l` |
| `0xE3D0FFD5` | Tortoise Lake: door | Tortoise Lake | -6660.0 820.4 2.2 | `prop_am_door_ky35_01a_r` |
| `0x0F332D70` | Tortoise Lake: door, haunted house | Tortoise Lake | -6618.6 494.5 10.8 | `prop_am_door_comind_haunted_r` |
| `0x4BB3A648` | Tortoise Lake: door, haunted house | Tortoise Lake | -6620.2 494.6 10.8 | `prop_am_door_comind_haunted_l` |
| `0x0F1A6339` | Tortoise Lake: door, house | Tortoise Lake | -6640.8 75.8 8.5 | `prop_am_door_res_01a_l` |
| `0x1A50AC18` | Tortoise Lake: door, house | Tortoise Lake | -6639.1 812.5 3.0 | `prop_am_door_res_13a_l` |
| `0x9038A74D` | Tortoise Lake: door, house | Tortoise Lake | -6528.9 11.5 7.2 | `prop_am_door_res_01a_r` |
| `0x927C69FF` | Tortoise Lake: door, house | Tortoise Lake | -6540.2 6.4 7.2 | `prop_am_door_res_01a_r` |
| `0x95066853` | Tortoise Lake: door, house | Tortoise Lake | -6629.1 78.1 8.5 | `prop_am_door_res_03b_r` |
| `0xA27ECBD9` | Tortoise Lake: door, house | Tortoise Lake | -6527.7 7.8 7.2 | `prop_am_door_res_03b_r` |
| `0xA693449F` | Tortoise Lake: door, house | Tortoise Lake | -6640.7 812.4 3.0 | `prop_am_door_res_13a_r` |
| `0xA73F0CC4` | Tortoise Lake: door, house | Tortoise Lake | -6628.5 74.3 8.5 | `prop_am_door_res_02a_r` |
| `0xB1692118` | Tortoise Lake: door, house | Tortoise Lake | -6629.6 69.6 8.5 | `prop_am_door_res_02a_l` |
| `0xB4576F8A` | Tortoise Lake: door, house | Tortoise Lake | -6527.1 2.9 7.2 | `prop_am_door_res_03b_r` |
| `0xCE308742` | Tortoise Lake: door, house | Tortoise Lake | -6640.2 804.0 3.0 | `prop_am_door_res_01a_l` |
| `0xFFD06A88` | VCIA: chain-link gate | VCIA | -1878.0 -995.3 3.6 | `prop_am_gate_fencechainlink_04a` |
| `0x283D5735` | VCIA: door | VCIA | -2348.8 -823.1 4.3 | `prop_am_door_comind_07a_r` |
| `0xB5D9726B` | VCIA: door | VCIA | -2348.8 -821.1 4.3 | `prop_am_door_comind_07a_l` |
| `0xD2F668FE` | VCIA: door | VCIA | -1862.4 -983.4 15.7 | `prop_am_door_comind_01a_r` |
| `0xE2C6ABF6` | VCIA: door | VCIA | -1866.6 -983.1 3.8 | `prop_am_door_comind_01a_r` |
| `0x790FF9DE` | VCIA: door, commercial | VCIA | -1864.4 -984.8 3.8 | `prop_am_door_com_01a_l` |
| `0x7974FA2C` | VCIA: door, commercial | VCIA | -1864.4 -986.8 3.8 | `prop_am_door_com_01a_r` |
| `0x9C0C5342` | VCIA: door, commercial | VCIA | -1859.7 -981.5 3.8 | `prop_am_door_com_01a_r` |
| `0xEC59F3D8` | VCIA: door, commercial | VCIA | -1857.7 -981.5 3.8 | `prop_am_door_com_01a_l` |
| `0x908522E5` | VCIA: roller door, 6 × 4 m | VCIA | -2348.8 -832.4 4.0 | `prop_am_door_roller_02a_6mx4mxm5` |
| `0x0501CABE` | Vespucci Island: door, 1.1 m | Vespucci Island | 497.2 1209.1 5.9 | `mint_door_41a_1m1_fo_b` |
| `0x74DAFAE5` | Vespucci Island: door, 1.1 m | Vespucci Island | 491.8 1214.8 9.9 | `mint_door_41a_1m1_fo_b` |
| `0xC1837DE5` | Vespucci Island: door, 1.1 m | Vespucci Island | 482.6 1208.9 9.9 | `mint_door_41a_1m1_fo_b` |
| `0x58720CED` | Vespucci Island: door, commercial | Vespucci Island | 485.8 1206.5 1.9 | `prop_am_door_com_01a_l` |
| `0x89065EBC` | Vespucci Island: door, commercial | Vespucci Island | 495.8 1215.2 1.9 | `prop_am_door_com_17b_r` |
| `0x939B73E6` | Vespucci Island: door, commercial | Vespucci Island | 496.3 1213.3 1.9 | `prop_am_door_com_17b_l` |
| `0xA311A233` | Vespucci Island: door, commercial | Vespucci Island | 485.3 1208.4 1.9 | `prop_am_door_com_01a_r` |
| `0x0955A054` | Vespucci Island: gate, house | Vespucci Island | 510.5 1219.5 1.3 | `prop_am_gate_res_42d` |
| `0x6E1EE17B` | Vespucci Island: gate, house | Vespucci Island | 508.4 1225.9 1.4 | `prop_am_gate_res_42c` |
| `0x3B260F64` | Vice Beach: barrier, bridge | Vice Beach | 1274.1 1476.1 7.9 | `prop_am_barrier_bridge_01a_r` |
| `0x6B349265` | Vice Beach: barrier, bridge | Vice Beach | 1211.4 1437.9 8.0 | `prop_am_barrier_bridge_01a_r` |
| `0x014B48F3` | Vice Beach: door | Vice Beach | 1787.9 1146.7 3.1 | `prop_am_door_comind_02a_l` |
| `0x2B3351D6` | Vice Beach: door, commercial | Vice Beach | 1508.3 1352.3 2.4 | `prop_am_door_com_01a_r` |
| `0x3760DEB9` | Vice Beach: door, commercial | Vice Beach | 1509.5 1342.0 2.4 | `prop_am_door_com_01a_r` |
| `0x88FC0D6A` | Vice Beach: door, commercial | Vice Beach | 1508.5 1350.4 2.4 | `prop_am_door_com_01a_l` |
| `0xCF620EB9` | Vice Beach: door, commercial | Vice Beach | 1509.7 1340.0 2.4 | `prop_am_door_com_01a_l` |
| `0x33A7D832` | Vice Beach: door, glass | Vice Beach | 1498.6 1327.9 42.2 | `prop_am_door_glass_01a_r` |
| `0x4FA6F8AE` | Vice Beach: door, glass | Vice Beach | 1469.7 1352.4 42.2 | `prop_am_door_glass_01a_l` |
| `0x5683867B` | Vice Beach: door, glass | Vice Beach | 1471.6 1352.7 42.2 | `prop_am_door_glass_01a_r` |
| `0x5A5CA5B7` | Vice Beach: door, glass | Vice Beach | 1498.4 1329.8 42.2 | `prop_am_door_glass_01a_l` |
| `0x0A285BE8` | Vice Beach: door, house | Vice Beach | 1484.3 1165.3 6.1 | `prop_am_door_res_01a_r` |
| `0x50D14D33` | Vice Beach: door, house | Vice Beach | 1364.4 1383.1 11.3 | `prop_am_door_res_03a_l` |
| `0x964FD837` | Vice Beach: door, house | Vice Beach | 1364.3 1385.1 11.3 | `prop_am_door_res_03a_r` |
| `0xB78AC2D7` | Vice Beach: door, house | Vice Beach | 1501.4 1170.7 3.1 | `prop_am_door_res_04a_l` |
| `0x0778E79D` | Vinewood Beach: door | Vinewood Beach | 595.1 3684.5 1.3 | `prop_am_door_dn_14_01b_l` |
| `0xA9D2C051` | Vinewood Beach: door | Vinewood Beach | 581.9 3705.1 1.3 | `prop_am_door_dn_14_01b_r` |
| `0x38A9232C` | Vinewood Beach: door, villa | Vinewood Beach | 655.8 3790.5 5.3 | `prop_am_door_ws_villa_01_r` |
| `0x42BD84A7` | Vinewood Beach: door, villa | Vinewood Beach | 654.9 3791.9 5.3 | `prop_am_door_ws_villa_01_l` |
| `0x371D1538` | Vinewood Beach: gate, house | Vinewood Beach | 598.4 3758.5 3.0 | `prop_am_gate_res_21b_l` |
| `0x63FFA5ED` | Vinewood Beach: gate, house | Vinewood Beach | 600.5 3755.1 3.0 | `prop_am_gate_res_21b_r` |
| `0x32026CB3` | Waning Sands: door | Waning Sands | -766.3 4376.5 19.1 | `prop_am_door_comind_10a_l` |
| `0x9D5D422F` | Waning Sands: door, house | Waning Sands | 178.4 4868.9 3.7 | `prop_am_door_res_02a_r` |
| `0xE7779387` | Waning Sands: gate | Waning Sands | -796.6 4522.8 20.5 | `prop_am_gate_swing_02a` |
| `0x76810B77` | Waning Sands: gate, wire fence | Waning Sands | -851.4 3971.5 28.0 | `prop_am_gate_fencewire_01a` |
| `0xA4BF67F3` | Waning Sands: gate, wire fence | Waning Sands | -843.3 3971.8 27.7 | `prop_am_gate_fencewire_01a` |
| `0x9FF984FE` | Washington Beach: door | Washington Beach | 1934.0 1710.0 4.6 | `prop_am_door_comind_01a_l` |
| `0xB21BA942` | Washington Beach: door | Washington Beach | 1933.5 1716.0 4.6 | `prop_am_door_comind_01a_l` |
| `0x1D62807E` | Washington Island: door | Washington Island | 1496.5 2654.1 130.1 | `prop_am_door_ss09_01a_r` |
| `0x18560E8F` | Washington Island: door, commercial | Washington Island | 1537.5 2087.0 5.4 | `prop_am_door_com_03b_r` |
| `0x7ED15B84` | Washington Island: door, commercial | Washington Island | 1539.2 2088.0 5.4 | `prop_am_door_com_03b_l` |
| `0x370D4ECF` | Watson Bay: chain-link gate | Watson Bay | -4485.7 -3717.8 2.4 | `prop_am_gate_fencechainlink_06a` |
| `0xC162E37C` | Watson Bay: chain-link gate | Watson Bay | -4479.6 -3718.1 2.4 | `prop_am_gate_fencechainlink_06a` |
| `0x00049788` | Watson Bay: door | Watson Bay | -5207.6 -2939.1 1.8 | `prop_am_door_comind_10a_l` |
| `0x0AEE271F` | Watson Bay: door | Watson Bay | -5253.1 -3018.2 2.3 | `prop_am_door_comind_04a_r` |
| `0x0EBCEFAF` | Watson Bay: door | Watson Bay | -4450.1 -3748.0 9.3 | `prop_am_door_comind_04a_l` |
| `0x20E5F5C4` | Watson Bay: door | Watson Bay | -5273.0 -3014.9 2.3 | `prop_am_door_comind_06a_r` |
| `0x2643A847` | Watson Bay: door | Watson Bay | -5390.3 -3107.0 7.0 | `prop_am_door_comind_10b_l` |
| `0x37AC14F7` | Watson Bay: door | Watson Bay | -4448.3 -3742.3 9.3 | `prop_am_door_comind_04a_l` |
| `0x7149C122` | Watson Bay: door | Watson Bay | -5060.5 -3286.9 2.2 | `prop_am_door_comind_02a_r` |
| `0x7AE40D31` | Watson Bay: door | Watson Bay | -5206.0 -2938.0 1.8 | `prop_am_door_comind_10a_r` |
| `0x80637D08` | Watson Bay: door | Watson Bay | -4765.3 -3131.9 6.0 | `prop_am_door_ky35_01a_l` |
| `0xA8E8CC2F` | Watson Bay: door | Watson Bay | -5387.1 -3118.1 2.9 | `prop_am_door_comind_10b_l` |
| `0xA9606365` | Watson Bay: door | Watson Bay | -5399.2 -3118.3 3.1 | `prop_am_door_comind_10b_l` |
| `0xAE7C54CE` | Watson Bay: door | Watson Bay | -5368.1 -3128.7 3.2 | `prop_am_door_comind_02a_l` |
| `0xB69369B6` | Watson Bay: door | Watson Bay | -4776.7 -3323.8 2.1 | `prop_am_door_tw4_26_01a_r` |
| `0xCE2F3B00` | Watson Bay: door | Watson Bay | -5358.6 -3121.5 3.2 | `prop_am_door_comind_02a_r` |
| `0xD6B1E15D` | Watson Bay: door | Watson Bay | -5242.6 -3031.3 2.3 | `prop_am_door_comind_06a_r` |
| `0xF23B9870` | Watson Bay: door | Watson Bay | -5276.5 -3004.3 2.3 | `prop_am_door_comind_04a_r` |
| `0x4082EF26` | Watson Bay: door, house | Watson Bay | -5275.0 -2961.6 1.8 | `prop_am_door_res_01a_l` |
| `0xCB6E5DC3` | Watson Bay: door, house | Watson Bay | -4579.9 -2938.2 5.2 | `prop_am_door_res_01a_l` |
| `0x4E6A5DE9` | Watson Bay: garage door, frame, 3.5 × 3 m | Watson Bay | -4793.4 -3323.1 1.4 | `prop_am_door_gar_03a_3m5x3mx4m5_frame` |
| `0xF9A99BE7` | Watson Bay: gate, fence, wire | Watson Bay | -5158.2 -3169.7 2.4 | `prop_am_gate_fence_wire_03a_r` |
| `0x3FFE94CB` | Watson Bay: gate, wire fence | Watson Bay | -5198.8 -2974.1 2.1 | `prop_am_gate_fencewire_01a` |
| `0x89A2CB33` | Watson Bay: gate, wire fence | Watson Bay | -5154.2 -3174.6 2.5 | `prop_am_gate_fencewire_01c` |
| `0xF2F2E107` | Watson Bay: gate, wire fence | Watson Bay | -5190.9 -2975.7 2.1 | `prop_am_gate_fencewire_01a` |
| `0x0D7B22E2` | Waxman Island: chain-link gate | Waxman Island | 947.8 -304.2 4.0 | `prop_am_gate_fencechainlink_06b` |
| `0x1AD77AF1` | Waxman Island: chain-link gate | Waxman Island | 111.6 292.1 1.9 | `prop_am_gate_fencechainlink_04a` |
| `0x1D7E826C` | Waxman Island: chain-link gate | Waxman Island | 855.6 -263.8 3.9 | `prop_am_gate_fencechainlink_06a` |
| `0x435A4E33` | Waxman Island: chain-link gate | Waxman Island | 857.8 -258.1 3.9 | `prop_am_gate_fencechainlink_06a` |
| `0x7C7500D0` | Waxman Island: chain-link gate | Waxman Island | 955.6 -295.1 4.0 | `prop_am_gate_fencechainlink_06b` |
| `0xA70BAC57` | Waxman Island: chain-link gate | Waxman Island | 968.5 -306.3 4.1 | `prop_am_gate_fencechainlink_01d` |
| `0xB27042EC` | Waxman Island: chain-link gate | Waxman Island | 961.1 -315.4 4.1 | `prop_am_gate_fencechainlink_01d` |
| `0x35F24671` | Waxman Island: door | Waxman Island | 333.5 -470.5 -28.7 | `prop_am_door_comind_01a_l` |
| `0x488D3AF4` | Waxman Island: door | Waxman Island | 1083.6 -30.5 10.0 | `prop_am_door_comind_01a_l` |
| `0x71B52C2E` | Waxman Island: door | Waxman Island | 236.0 -347.6 4.0 | `prop_am_door_nm01_01a_l` |
| `0x97ADB604` | Waxman Island: door | Waxman Island | 121.6 354.8 6.1 | `prop_am_door_comind_01a_r` |
| `0x9FFBE7DD` | Waxman Island: door | Waxman Island | 1110.9 -38.1 4.0 | `prop_am_door_comind_10a_r` |
| `0xAB6C7A53` | Waxman Island: door | Waxman Island | 1090.2 -0.3 4.0 | `prop_am_door_comind_05a_l` |
| `0xCAB3BD48` | Waxman Island: door | Waxman Island | 1111.8 -39.9 4.0 | `prop_am_door_comind_10a_l` |
| `0xD13B154B` | Waxman Island: door | Waxman Island | 439.2 190.4 1.5 | `prop_am_door_comind_02a_l` |
| `0xF0E87F3C` | Waxman Island: door | Waxman Island | 1113.1 60.4 4.5 | `prop_am_door_comind_12a_l` |
| `0x020F899A` | Waxman Island: door, commercial | Waxman Island | 1088.7 -48.7 4.0 | `prop_am_door_com_02a_l` |
| `0xCC331DDE` | Waxman Island: door, commercial | Waxman Island | 1089.6 -50.5 4.0 | `prop_am_door_com_02a_r` |
| `0xB2E8D47E` | Wetman Bay: door, house | Wetman Bay | -4509.8 -4430.9 3.2 | `prop_am_door_res_16a_r` |
| `0xEEAD90E2` | Wetman Bay: door, house | Wetman Bay | -4163.6 -4377.5 0.9 | `prop_am_door_res_07a_r` |
| `0xFF1687AD` | Wetman Bay: door, house | Wetman Bay | -4481.1 -4436.0 1.4 | `prop_am_door_res_16a_l` |

## Garage doors and shutters

| Door | What it is | Near | Place | Model |
|---|---|---|---|---|
| `0x4CCBA728` | Ambrosia: garage door, 3 × 2.7 m | Ambrosia | -2646.0 4354.6 22.2 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x8A99EF23` | Ambrosia: garage door, 3 × 2.7 m | Ambrosia | -2575.2 4098.5 22.2 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xCCDFA901` | Ambrosia: garage door, 3 × 2.7 m | Ambrosia | -3185.1 3754.6 23.9 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xA87DC5FD` | Ambrosia: garage door, 6 × 2.6 m | Ambrosia | -2583.5 4232.4 22.2 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0xAA4829D9` | Ambrosia: garage door, 6 × 2.6 m | Ambrosia | -2693.4 4323.2 22.2 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0x932F6AC6` | Ambrosia: roller door, 3 × 3 m | Ambrosia | -2328.2 3805.9 24.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0xCBF25C4B` | Ambrosia: roller door, 3 × 3 m | Ambrosia | -2308.6 3810.8 24.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0x2C869114` | Ambrosia: roller door, 3 × 3.5 m | Ambrosia | -2893.3 3722.3 17.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x0049C051` | Ambrosia: roller door, 3.5 × 3 m | Ambrosia | -2774.4 4063.6 22.7 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xA87D9A4B` | Ambrosia: roller door, 3.5 × 3 m | Ambrosia | -3224.9 4242.8 27.4 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x4CE6D808` | Ambrosia: roller door, 3.5 × 3.5 m | Ambrosia | -2919.6 4216.1 22.6 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xF3381B06` | Ambrosia: roller door, 3.5 × 3.5 m | Ambrosia | -2932.8 4209.3 22.6 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x622CFC60` | Ambrosia: roller door, 4.5 × 4 m | Ambrosia | -2900.4 3711.2 17.1 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x8BAE6D8F` | Ambrosia: roller door, 4.5 × 4 m | Ambrosia | -3014.8 3959.6 21.2 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xAF249432` | Ambrosia: roller door, 4.5 × 4 m | Ambrosia | -2965.2 3386.0 14.7 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xBD6330AF` | Ambrosia: roller door, 4.5 × 4 m | Ambrosia | -2971.1 3386.6 14.7 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x060A61D3` | Ambrosia: roller door, 5 × 3.5 m | Ambrosia | -2755.0 4345.5 22.2 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x552EAB6E` | Ambrosia: roller door, 5 × 3.5 m | Ambrosia | -2681.2 4032.7 23.5 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x098CDF73` | Ambrosia: roller door, 5 × 4 m | Ambrosia | -2704.1 4012.3 23.2 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0xA5D0EC6E` | Balsero: roller door, 3 × 2.7 m | Balsero | -1980.2 838.4 2.2 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0x9C2B459C` | Balsero: roller door, 3.5 × 3 m | Balsero | -1970.6 754.3 2.2 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xB86E4299` | Balsero: roller door, 3.5 × 3 m | Balsero | -2593.2 1382.0 8.6 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xD5ED047E` | Balsero: roller door, 3.5 × 3 m | Balsero | -2626.9 839.2 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x79F4EC7C` | Balsero: roller door, 3.5 × 4 m | Balsero | -2316.5 671.3 2.3 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0xA77E18EE` | Balsero: roller door, 3.5 × 4 m | Balsero | -2335.9 693.0 3.3 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0xBA8F5004` | Balsero: roller door, 3.5 × 4 m | Balsero | -2638.2 855.4 2.5 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0xC555F85B` | Balsero: roller door, 4 × 4 m | Balsero | -2355.6 768.2 2.5 | `prop_am_door_roller_08a_4mx4mxm5` |
| `0x086292A7` | Belville: garage door, 6 × 2.6 m | Belville | -1435.2 2988.1 14.2 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0x27C6BE60` | Belville: roller door, 3 × 3.5 m | Belville | -1023.9 2922.6 11.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x4D449F6B` | Belville: roller door, 3 × 3.5 m | Belville | -1015.3 2923.8 11.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x8EED9D1B` | Belville: roller door, 3 × 3.5 m | Belville | -1010.9 2924.5 11.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x6EE97461` | Belville: roller door, 3.5 × 3 m | Belville | -1039.2 2966.7 12.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x325EB6D7` | Belville: roller door, 3.5 × 3.5 m | Belville | -996.2 2966.5 11.1 | `prop_am_door_roller_03a_3m5x3m5xm5` |
| `0xD14D74B6` | Belville: roller door, 3.5 × 3.5 m | Belville | -992.0 2967.1 11.1 | `prop_am_door_roller_03a_3m5x3m5xm5` |
| `0x5F1779C3` | Belville: roller door, 5 × 3.5 m | Belville | -1709.2 2633.7 12.8 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x30275234` | Belville: roller door, 5 × 4 m | Belville | -1183.4 3735.9 34.5 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0x5CDE2DDB` | Belville: roller door, 5 × 4 m | Belville | -1202.5 3735.9 34.5 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xC507FF8D` | Belville: roller door, 5 × 4 m | Belville | -1189.9 3735.9 34.5 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0x829C9DD8` | Paper Boys: roller door, 3 × 3.5 m | Belville | -994.8 2957.0 11.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0xD6C8292A` | Paper Boys: roller door, 3.5 × 3 m | Belville | -1032.4 2939.8 11.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x45BBF42C` | Bluegrass: roller door, 4.5 × 4 m | Bluegrass | -3527.9 -2004.5 2.9 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x0B96D776` | Bobcat Key: roller door, 3 × 3 m | Bobcat Key | -5908.6 -2436.9 1.7 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0x02F67031` | Bobcat Key: roller door, 5 × 4 m | Bobcat Key | -5939.7 -2415.1 1.6 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xC7433333` | Bobcat Key: roller door, 5 × 4 m | Bobcat Key | -6006.0 -2434.1 1.3 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xB882BE8C` | Boone Speedway: roller door, 5 × 3.5 m | Boone Speedway | -2962.2 -3442.2 8.0 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x66B643D4` | Breakwater Quarry: roller door, 3.5 × 4 m | Breakwater Quarry | -3758.2 -992.8 2.9 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0x294ACB59` | Buckskin Swamp: roller door, 3.5 × 3 m | Buckskin Swamp | -3565.0 845.0 2.7 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xD4B41D21` | Capri: garage door, 3 × 2.7 m | Capri | -6750.7 36.7 9.8 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xF2FB8BC3` | Capri: roller door, 5 × 3.5 m | Capri | -6836.1 16.7 8.1 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x8BFCDF38` | Casanova Island: garage door, 6 × 2.6 m | Casanova Island | 763.2 1379.5 2.4 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0x2FA4F16F` | Catalan Bay: roller door, 3.5 × 3 m | Catalan Bay | 1283.4 -575.8 4.3 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xBFDFF156` | Waste Water Plant: door | Catalan Bay | 487.1 -1255.4 -2.0 | `prop_am_door_flushingchamber_01a` |
| `0x9A3C7BB7` | Catalan Key: garage door, 6 × 2.6 m | Catalan Key | -449.3 -2741.6 2.9 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0x1B11953A` | Corsair Key: roller door, 4.5 × 3 m | Corsair Key | 2069.0 -6592.7 150.1 | `prop_am_door_roller_4m5x3mxm5` |
| `0x8EDACD40` | Crosstown: roller door, 3 × 2.7 m | Crosstown | -606.3 1053.7 2.3 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xC2F73634` | Crosstown: roller door, 3 × 2.7 m | Crosstown | -734.2 946.3 2.2 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0x0EA041C6` | Crosstown: roller door, 3.5 × 3 m | Crosstown | -844.3 1121.1 2.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x0EB560FE` | Crosstown: roller door, 3.5 × 3 m | Crosstown | -619.5 739.8 2.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xA80BD5E8` | Crosstown: roller door, 3.5 × 3 m | Crosstown | -840.6 1129.9 2.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xE3A1CF0E` | Crosstown: roller door, 3.5 × 3 m | Crosstown | -698.2 1145.6 2.2 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xE4DE8D45` | Crosstown: roller door, 3.5 × 3 m | Crosstown | -615.3 739.8 2.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x0F7DB52A` | Crosstown: roller door, 3.5 × 3.5 m | Crosstown | -911.1 908.0 3.5 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x2C146E57` | Crosstown: roller door, 3.5 × 3.5 m | Crosstown | -916.5 877.5 3.5 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x7731F558` | Crosstown: roller door, 3.5 × 3.5 m | Crosstown | -596.4 654.4 1.9 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xBA510AD2` | Crosstown: roller door, 3.5 × 3.5 m | Crosstown | -914.7 885.0 3.5 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xE16349B5` | Crosstown: roller door, 3.5 × 3.5 m | Crosstown | -592.2 654.4 1.9 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x1835BDF5` | Crosstown: roller door, 4.5 × 4 m | Crosstown | -800.1 886.6 2.1 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x2C7EE687` | Crosstown: roller door, 4.5 × 4 m | Crosstown | -792.5 877.3 2.1 | `prop_am_door_roller_03a_4m5x4mxm5` |
| `0x12CD4D77` | Crosstown: roller door, 5 × 3.5 m | Crosstown | -1013.0 1175.8 4.2 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xBA5473FF` | Crosstown: roller door, 5 × 3.5 m | Crosstown | -874.0 963.6 2.0 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xC4B50C53` | Crosstown: roller door, 5 × 3.5 m | Crosstown | -814.6 797.5 2.5 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xF2FDE8E4` | Crosstown: roller door, 5 × 3.5 m | Crosstown | -814.6 775.4 2.5 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x200801F1` | Decor District: roller door, 3 × 2.7 m | Decor District | -375.5 2248.9 2.1 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xF4BDAB5D` | Decor District: roller door, 3 × 3.5 m | Decor District | -398.3 2257.8 2.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x11426466` | Decor District: roller door, 3.5 × 3.5 m | Decor District | -391.4 2240.3 2.1 | `prop_am_door_roller_03a_3m5x3m5xm5` |
| `0x45AC5898` | Decor District: roller door, 4 × 4 m | Decor District | -200.7 2036.9 2.1 | `prop_am_door_roller_08a_4mx4mxm5` |
| `0x285AD81A` | Downtown: roller door, 3.5 × 3.5 m | Downtown | -620.6 -289.9 2.5 | `prop_am_door_roller_03a_3m5x3m5xm5` |
| `0xEDBA4939` | Downtown: roller door, 4.5 × 4 m | Downtown | -598.8 -97.4 1.9 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x8CA79F9C` | Downtown: roller door, 5 × 3.5 m | Downtown | -632.0 -253.6 2.0 | `prop_am_door_roller_07a_5mx3m5xm5_pns` |
| `0xD11D459E` | Downtown: roller door, 5 × 3.5 m | Downtown | -717.7 -135.3 2.0 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x5385C8B8` | Draper Island: roller door, 4 × 4 m | Draper Island | -7666.9 4674.0 5.0 | `prop_am_door_roller_08a_4mx4mxm5` |
| `0xBDCC1ECF` | Draper Island: roller door, 4 × 4 m | Draper Island | -7661.1 4674.0 5.1 | `prop_am_door_roller_08a_4mx4mxm5` |
| `0xBB57F1EE` | Emerald River: roller door, 3.5 × 3 m | Emerald River | -4713.7 1871.1 10.6 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x0BC6E2DF` | Emerald River: roller door, 5 × 4 m | Emerald River | -4725.1 1859.8 10.6 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0x8BD162F6` | Emerald River: roller door, 5 × 4 m | Emerald River | -4725.1 1853.8 10.6 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xC5760E82` | Emerald Springs: roller door, 3.5 × 3 m | Emerald Springs | -3385.5 2818.6 11.7 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x2C727315` | Frogswater: roller door, 5 × 4 m | Frogswater | -4721.2 4163.0 41.7 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0x3C28D083` | Gambit Bay: garage door, 3 × 2.7 m | Gambit Bay | -1932.9 -5449.9 2.3 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x483C0974` | Gambit Bay: garage door, 3 × 2.7 m | Gambit Bay | -2000.9 -5533.4 2.7 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x4D03405B` | Gambit Bay: garage door, 3 × 2.7 m | Gambit Bay | -2239.4 -5388.6 2.1 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x45DC1DAC` | Gambit Bay: roller door, 2 × 2.7 m | Gambit Bay | -2257.6 -5554.2 2.6 | `prop_am_door_roller_02a_2mx2m7xm5` |
| `0x70606D8E` | Gellhorn: door, industrial, 4.5 × 5 m | Gellhorn | -6446.5 2598.1 16.7 | `prop_am_door_ind_01a_4m5x5mx5m5` |
| `0xDBC67CBA` | Gellhorn: door, industrial, 4.5 × 5 m | Gellhorn | -6423.0 2604.4 16.7 | `prop_am_door_ind_01a_4m5x5mx5m5` |
| `0x2C6D018A` | Gellhorn: garage door, 3 × 2.7 m | Gellhorn | -6416.9 2722.4 8.4 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x215F7FEA` | Gellhorn: roller door, 3.5 × 3.5 m | Gellhorn | -6406.5 2787.7 9.2 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x2ABB187C` | Gellhorn Raceway: roller door, 3 × 3.5 m | Gellhorn Raceway | -7552.7 2019.7 1.8 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x57D8F2EB` | Gellhorn Raceway: roller door, 3 × 3.5 m | Gellhorn Raceway | -7549.7 2017.2 1.8 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0xCB1C7400` | Grayson: door, industrial, 3.5 × 3 m | Grayson | -5518.3 6948.8 4.0 | `prop_am_door_ind_01a_3m5x3mx3m` |
| `0x454FE5DC` | Grayson: garage door, 3.5 × 3 m | Grayson | -5071.2 7062.6 30.7 | `prop_am_door_gar_03a_3m5x3mx4m5` |
| `0xCE61C4FC` | Grayson: roller door, 5 × 3.5 m | Grayson | -5746.2 6639.2 13.6 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x63C1C307` | Hamlet: garage door, 3 × 2.7 m | Hamlet | -2814.9 -3331.2 3.4 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xC417CC46` | Hamlet: roller door, 3 × 3 m | Hamlet | -2948.6 -2659.7 8.1 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0x8249BFF2` | Hamlet: roller door, 3 × 3.5 m | Hamlet | -2633.6 -3470.0 9.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x8EA9E984` | Hamlet: roller door, 3.5 × 3 m | Hamlet | -2634.1 -3451.3 9.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xEFF840D0` | Hamlet: roller door, 3.5 × 3 m | Hamlet | -2625.8 -3355.0 8.2 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x995F6A8D` | Hamlet: roller door, 4 × 4 m | Hamlet | -2490.8 -3411.2 8.9 | `prop_am_door_roller_08a_4mx4mxm5` |
| `0x83AD91DB` | Hamlet: roller door, 5 × 3.5 m | Hamlet | -2349.4 -3426.4 8.2 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x12EC2E81` | Hamlet: roller door, 5 × 4 m | Hamlet | -2675.1 -3543.2 8.2 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xEFD80F8E` | Hyde Island: roller door, 3.5 × 4 m | Hyde Island | -2792.9 8820.2 -0.6 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0xD1B395AC` | Key Lento: garage door, 3 × 2.7 m | Key Lento | -2769.4 -6497.1 2.9 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xF3BD6ED6` | Key Lento: roller door, 2 × 2.7 m | Key Lento | -2315.0 -5729.9 3.0 | `prop_am_door_roller_02a_2mx2m7xm5` |
| `0x2298C491` | Key Lento: roller door, 4.5 × 4 m | Key Lento | -3089.3 -6606.4 2.4 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xC4F3FECC` | Key Lento: roller door, 4.5 × 4 m | Key Lento | -2099.4 -5687.0 4.1 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xB9B8055D` | Key Lento: roller door, 5 × 3.5 m | Key Lento | -2326.7 -5702.2 2.8 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x76AB0793` | Key Lento: roller door, 5 × 4 m | Key Lento | -2485.2 -6041.4 4.0 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0xDA78923B` | La Perle: door, industrial, 5 × 3.5 m | La Perle | -978.3 1382.2 3.5 | `prop_am_door_ind_01a_5mx3m5x4m` |
| `0x319B8C52` | La Perle: roller door, 2 × 2.7 m | La Perle | -1066.7 1258.6 4.2 | `prop_am_door_roller_01a_2mx2m7xm5` |
| `0x0AECE34E` | La Perle: roller door, 3 × 2.7 m | La Perle | -656.2 1349.3 1.6 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xA29C1DFC` | La Perle: roller door, 3 × 3.5 m | La Perle | -1055.4 1613.1 3.6 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x06BEF44F` | La Perle: roller door, 3.5 × 3 m | La Perle | -1010.5 1255.7 3.8 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x57818221` | La Perle: roller door, 3.5 × 3 m | La Perle | -985.4 1345.1 3.6 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xD6B0C538` | La Perle: roller door, 3.5 × 3.5 m | La Perle | -993.3 1541.8 3.6 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xFCE04735` | La Perle: roller door, 4.5 × 4 m | La Perle | -653.6 1337.0 1.6 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x7E5F2E6A` | La Perle: roller door, 5 × 3.5 m | La Perle | -670.7 1385.5 2.1 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x07C222E2` | Lake Leonida: roller door, 3 × 3.5 m | Lake Leonida | -1516.6 4475.7 20.9 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x172A457C` | Lake Leonida: roller door, 5 × 4 m | Lake Leonida | -1850.5 5654.3 27.0 | `prop_am_door_roller_02a_5mx4mxm5_willie` |
| `0x956156C9` | Lake Tallaloko: roller door, 10 × 6.5 m | Lake Tallaloko | -1170.5 7636.9 3.0 | `prop_am_door_roller_02a_10mx6m5xm5` |
| `0x5CB700AD` | Leaf Links: garage door, 7 × 3 m | Leaf Links | 361.6 2697.4 3.0 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x2F0D9F10` | Leith River: garage door, 3 × 2.7 m | Leith River | -72.8 3597.0 2.7 | `prop_am_door_gar_03b_3mx2m7x4m5` |
| `0x391ECDE9` | Leith River: garage door, 3 × 2.7 m | Leith River | 102.5 3567.5 2.7 | `prop_am_door_gar_03b_3mx2m7x4m5` |
| `0x7D0A95D9` | Leith River: garage door, 3 × 2.7 m | Leith River | -22.5 3511.6 2.7 | `prop_am_door_gar_03b_3mx2m7x4m5` |
| `0x9D002AEB` | Leith River: roller door, 5 × 4 m | Leith River | 312.5 3756.9 1.5 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0xA1423E5F` | Leonida State Prison: door, industrial, 3.5 × 3 m | Leonida State Prison | -5588.9 1086.6 53.7 | `prop_am_door_ind_01a_3m5x3mx3m` |
| `0x2FFBC16F` | Little Cuba: roller door, 3 × 3.5 m | Little Cuba | -1355.7 -182.7 2.3 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x5CD01E33` | Little Cuba: roller door, 3 × 3.5 m | Little Cuba | -1411.3 183.3 1.6 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x00DA5910` | Little Cuba: roller door, 3.5 × 3 m | Little Cuba | -1344.9 -178.8 2.3 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x0AFB929A` | Little Cuba: roller door, 3.5 × 3 m | Little Cuba | -1297.9 453.9 1.4 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x4FBFAA9E` | Little Cuba: roller door, 3.5 × 3 m | Little Cuba | -1237.6 80.3 0.1 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x28DAF934` | Little Cuba: roller door, 3.5 × 3.5 m | Little Cuba | -1230.7 88.1 0.1 | `prop_am_door_roller_04a_3m5x3m5xm5` |
| `0x8F42272B` | Little Cuba: roller door, 3.5 × 3.5 m | Little Cuba | -1230.5 -396.4 2.3 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x4679A72D` | Little Cuba: roller door, 4.5 × 4 m | Little Cuba | -1357.4 -194.9 2.3 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x61102113` | Little Cuba: roller door, 4.5 × 4 m | Little Cuba | -1152.4 -134.6 0.9 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x724E5F22` | Little Cuba: roller door, 4.5 × 4 m | Little Cuba | -1157.8 -93.9 0.9 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xB53AB338` | Little Cuba: roller door, 4.5 × 4 m | Little Cuba | -1147.1 -134.6 0.9 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xF5F9785C` | Little Cuba: roller door, 4.5 × 4 m | Little Cuba | -1157.8 -134.6 0.9 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xD706D6C2` | Little Cuba: roller door, 5 × 3.5 m | Little Cuba | -1364.9 -378.1 2.7 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `mint_door_shutter_ss10_pay1b_01a` | Payday Loans Store: door, shutter | Little Cuba | -1295.2 447.9 6.4 | `mint_door_shutter_ss10_pay1b_01a` |
| `0x89519D56` | MacAlister Gold Mine: garage door, 3.5 × 3 m | MacAlister Gold Mine | -4541.8 7527.6 2.9 | `prop_am_door_gar_03a_3m5x3mx4m5` |
| `0xC5E05611` | Millport: garage door, 6 × 2.6 m | Millport | -1700.2 5923.5 51.0 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0xEBEBC51C` | Millport: roller door, 4 × 4 m | Millport | -777.4 6481.3 4.9 | `prop_am_door_roller_08a_4mx4mxm5` |
| `0xA15D4593` | Millport: roller door, 5 × 3.5 m | Millport | -1086.2 6522.3 27.8 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x8CEBC58D` | Moreau: roller door, 4.5 × 4 m | Moreau | -3499.3 7598.9 72.2 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x8ACDC7C5` | Moreau River: garage door, 3 × 2.7 m | Moreau River | -2637.9 7538.5 61.9 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xA2CC36B3` | Nehrling River: roller door, 5 × 3.5 m | Nehrling River | -6303.4 -666.5 6.6 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x751BBE1B` | Wyman's Auto Salvage: roller door, Wyman, 3 × 3.5 m | Nehrling River | -5970.6 -177.1 2.1 | `prop_am_door_roller_02a_3mx3m5xm5_wyman` |
| `0xC32B58AA` | Ocean Beach: roller door, 2 × 2.7 m | Ocean Beach | 1815.0 1049.3 3.1 | `prop_am_door_roller_02a_2mx2m7xm5` |
| `0x69BC3431` | Ocean Beach: roller door, 3.5 × 3 m | Ocean Beach | 1652.5 398.4 2.3 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x7D324F16` | Ocean Beach: roller door, 3.5 × 3 m | Ocean Beach | 1766.0 430.2 2.4 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xA1D4095E` | Ocean Beach: roller door, 3.5 × 3 m | Ocean Beach | 1353.3 561.3 3.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xEFB106B3` | Ocean Beach: roller door, 3.5 × 3 m | Ocean Beach | 1345.2 505.6 3.3 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xF43AE48D` | Ocean Beach: roller door, 3.5 × 3.5 m | Ocean Beach | 1608.2 33.7 2.2 | `prop_am_door_roller_03a_3m5x3m5xm5` |
| `0xDC525816` | Ocean Beach: roller door, 3.5 × 4 m | Ocean Beach | 1800.2 609.0 2.1 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0x55805FD0` | Ocean Beach: roller door, 5 × 3.5 m | Ocean Beach | 1826.5 917.1 3.0 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xAB3B27F5` | Ocean Beach: roller door, 5 × 3.5 m | Ocean Beach | 1825.3 1020.6 2.9 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xAD3E0FC4` | Ocean Beach: roller door, 5 × 3.5 m | Ocean Beach | 1654.6 439.7 2.0 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xBB01AB4B` | Ocean Beach: roller door, 5 × 3.5 m | Ocean Beach | 1656.2 446.8 2.0 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xCABFFCDF` | Ocean Beach: roller door, 5 × 3.5 m | Ocean Beach | 1951.1 862.2 3.2 | `prop_am_door_roller_07a_5mx3m5xm5` |
| `0xC5D61460` | Ocean Beach: roller door, 5 × 4 m | Ocean Beach | 1770.7 450.5 2.3 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0x6277A93B` | Panos Plaza: roller door, 8.35 × 4 m | Panos Plaza | -265.3 699.3 1.8 | `prop_am_door_roller_02a_8m35x4mxm5` |
| `0x9B6EFB40` | Peacock Bay: roller door, 5 × 4 m | Peacock Bay | -1572.1 -1631.7 2.6 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0x366E7525` | Peacock Estates: garage door, 3 × 2.7 m | Peacock Estates | -1506.5 -2506.2 2.9 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xC4AB11A0` | Peacock Estates: garage door, 3 × 2.7 m | Peacock Estates | -1503.0 -2507.8 2.9 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xDA003C4A` | Peacock Estates: garage door, 3 × 2.7 m | Peacock Estates | -1498.8 -2489.9 3.0 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xE83AD8BF` | Peacock Estates: garage door, 3 × 2.7 m | Peacock Estates | -1495.3 -2491.6 3.0 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x57CBC51B` | Peacock Estates: garage door, 6 × 3 m | Peacock Estates | -1106.7 -2775.0 2.0 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0x70CF772E` | Peacock Estates: garage door, 6 × 3 m | Peacock Estates | -1102.6 -2780.2 2.0 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0xA5B7A821` | Peacock Estates: garage door, 6 × 3 m | Peacock Estates | -1053.9 -2677.4 2.1 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0xB7F24C9E` | Peacock Estates: garage door, 6 × 3 m | Peacock Estates | -1047.4 -2675.7 2.1 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0x7B173D6D` | Peacock Estates: garage door, 7 × 3 m | Peacock Estates | -1069.6 -2655.5 2.8 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x49F306EC` | Peacock Estates: roller door, 5 × 4 m | Peacock Estates | -1839.4 -2891.7 3.9 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xFE3DEF7F` | Peacock Estates: roller door, 5 × 4 m | Peacock Estates | -1826.7 -2889.7 3.9 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xAE913C3D` | Pelican River: roller door, 5 × 3.5 m | Pelican River | -3988.7 -3005.9 3.9 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xCD611784` | Pelican Valley: roller door, 3.5 × 4 m | Pelican Valley | -4002.5 -4134.9 -0.8 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0x00CDB819` | Penmarch Isle: roller door, 5 × 3.5 m | Penmarch Isle | 942.5 2180.8 1.6 | `prop_am_door_roller_07a_5mx3m5xm5` |
| `0x077DEDAB` | Penmarch Isle: roller door, 5 × 3.5 m | Penmarch Isle | 946.9 2166.8 1.6 | `prop_am_door_roller_07a_5mx3m5xm5` |
| `0xAF3E8BAD` | Port Gellhorn: door, industrial, 3.5 × 3 m | Port Gellhorn | -6422.7 4353.5 10.2 | `prop_am_door_ind_01a_3m5x3mx3m` |
| `0xC7F21B71` | Port Gellhorn: door, industrial, 3.5 × 3 m | Port Gellhorn | -6292.5 4497.9 10.2 | `prop_am_door_ind_01a_3m5x3mx3m` |
| `0xB60049C1` | Port Gellhorn: door, industrial, 5 × 3.5 m | Port Gellhorn | -6488.0 3561.9 4.3 | `prop_am_door_ind_01a_5mx3m5x4m` |
| `0xEC8FA71F` | Port Gellhorn: garage door, 3 × 2.7 m | Port Gellhorn | -6851.6 3774.7 2.6 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xF74580D5` | Port Gellhorn: garage door, 3 × 2.7 m | Port Gellhorn | -6345.2 4374.1 11.1 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x85E72093` | Port Gellhorn: roller door, 3 × 4 m | Port Gellhorn | -6419.6 3320.1 3.9 | `prop_am_door_roller_02a_3mx4mxm5` |
| `0x75151053` | Port Gellhorn: roller door, 3.5 × 3 m | Port Gellhorn | -6445.1 3062.2 4.8 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xA29490CB` | Port Gellhorn: roller door, 3.5 × 3 m | Port Gellhorn | -6482.0 3104.1 3.0 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x8304D1B5` | Port Gellhorn: roller door, 3.5 × 3.5 m | Port Gellhorn | -6404.4 3865.0 16.7 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x9896FCD9` | Port Gellhorn: roller door, 3.5 × 3.5 m | Port Gellhorn | -6404.4 3860.8 16.7 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x3B567B61` | Port Gellhorn: roller door, 4.5 × 4 m | Port Gellhorn | -6443.2 3284.5 3.6 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xF1429524` | Port Gellhorn: roller door, 4.5 × 4 m | Port Gellhorn | -6305.4 4225.7 22.8 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x07E5E627` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6581.8 3905.5 6.6 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x5C59CF1D` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6246.7 4371.8 19.1 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x84EAD138` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6455.9 3256.5 3.7 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x8BF5A490` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6254.3 4350.7 19.1 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xD8044A69` | Port Gellhorn: roller door, 5 × 3.5 m | Port Gellhorn | -6626.5 3654.8 4.3 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x8AC52CBD` | Port Gellhorn: roller door, 7 × 8.5 m | Port Gellhorn | -6568.4 4348.7 -1.1 | `prop_am_door_roller_10a_7mx8m5xm5` |
| `0x334DB8B3` | Port Gellhorn: roller door, 7.5 × 5.5 m | Port Gellhorn | -6543.3 4326.9 2.1 | `prop_am_door_roller_09a_7m5x5m5xm5` |
| `0x172ED7D4` | Rockridge: roller door, 3 × 2.7 m | Rockridge | -1247.9 991.0 5.1 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xCF51C498` | Rockridge: roller door, 3 × 2.7 m | Rockridge | -1060.6 1138.8 4.5 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xFD0D93B5` | Rockridge: roller door, 3 × 2.7 m | Rockridge | -1060.6 1138.8 4.5 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0x99C218A8` | Rockridge: roller door, 3 × 3 m | Rockridge | -1536.8 604.0 3.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0xA8043AB9` | Rockridge: roller door, 3 × 3 m | Rockridge | -1543.9 612.2 3.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0xAB79BC17` | Rockridge: roller door, 3 × 3 m | Rockridge | -1541.0 601.6 3.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0xB657D1D3` | Rockridge: roller door, 3 × 3 m | Rockridge | -1545.2 599.2 3.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0xD1080CC4` | Rockridge: roller door, 3 × 3 m | Rockridge | -1548.1 609.8 3.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0xEDB5C61F` | Rockridge: roller door, 3 × 3 m | Rockridge | -1539.8 614.6 3.4 | `prop_am_door_roller_02a_3mx3mxm5` |
| `0x36FD361D` | Rockridge: roller door, 3.5 × 3 m | Rockridge | -1624.8 1418.3 2.9 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x5BF076DF` | Rockridge: roller door, 3.5 × 3 m | Rockridge | -1386.5 831.2 2.7 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xCDBD9F0D` | Rockridge: roller door, 3.5 × 3 m | Rockridge | -1302.7 1251.1 3.2 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xEA002669` | Rockridge: roller door, 3.5 × 3 m | Rockridge | -1183.7 1189.5 3.9 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xF69A05EA` | Rockridge: roller door, 3.5 × 3 m | Rockridge | -1189.3 683.2 2.9 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x10811AC5` | Rockridge: roller door, 3.5 × 4 m | Rockridge | -1181.7 1229.3 4.2 | `prop_am_door_roller_02a_3m5x4mxm5` |
| `0x31F1B2DB` | Rockridge: roller door, 4.5 × 4 m | Rockridge | -1138.4 758.4 4.4 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xB857582A` | Rockridge: roller door, 4.5 × 4 m | Rockridge | -1511.3 731.2 3.2 | `prop_am_door_roller_02b_4m5x4mxm5` |
| `0xCB5D2D44` | Rockridge: roller door, 4.5 × 4 m | Rockridge | -1271.3 1209.4 3.4 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xA9C6C081` | Rockridge: roller door, 5 × 3.5 m | Rockridge | -1134.4 1209.1 4.3 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0xCA0E8978` | Rockridge: roller door, 5 × 3.5 m | Rockridge | -1157.8 1241.1 4.2 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xA6048816` | Salton: door, industrial, 5 × 3.5 m | Salton | -1610.7 385.5 2.3 | `prop_am_door_ind_01a_5mx3m5x4m` |
| `0x2E1CD136` | Salton: roller door, 3 × 2.7 m | Salton | -1678.8 -11.1 2.3 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0x22DB1179` | Salton: roller door, 3 × 3.5 m | Salton | -1779.1 459.4 3.5 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x082F6974` | Salton: roller door, 3.5 × 3 m | Salton | -1778.0 478.4 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xB59536EB` | Salton: roller door, 3.5 × 3.5 m | Salton | -1759.2 455.7 3.5 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xC49CA7FF` | Salton: roller door, 3.5 × 3.5 m | Salton | -2023.0 322.8 2.5 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xC2299DD2` | Salton: roller door, 4.5 × 4 m | Salton | -2248.0 296.0 2.5 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xC12D8395` | Salton: roller door, 5 × 3.5 m | Salton | -1820.5 442.5 2.5 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xC6267DE8` | Salton: roller door, 5 × 3.5 m | Salton | -2017.8 315.2 2.5 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0xD2447B1F` | Salton: roller door, 5 × 3.5 m | Salton | -1828.3 358.3 2.4 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x5F1269E9` | Shoeless Keys: garage door, 3 × 2.7 m | Shoeless Keys | -1868.2 -5337.2 2.5 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x7010BA03` | Shoeless Keys: roller door, 3.5 × 3 m | Shoeless Keys | -1984.8 -5328.6 5.2 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xB5CCC7D5` | Southside: roller door, 2 × 2.7 m | Southside | -1728.6 -1816.4 5.0 | `prop_am_door_roller_02a_2mx2m7xm5` |
| `0xB5DD06DA` | Southside: roller door, 3.5 × 3.5 m | Southside | -2062.7 -2107.6 4.0 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0xB45A66DE` | Southside: roller door, 5 × 3.5 m | Southside | -1698.5 -1832.7 5.1 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x7B813F2E` | Southside: roller door, 5 × 4 m | Southside | -1733.8 -1805.2 5.0 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0x7C1AF7CF` | Southside: roller door, 5 × 4 m | Southside | -1727.3 -1796.3 5.0 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xD274F8F0` | Southwind: roller door, 5 × 3.5 m | Southwind | -6427.6 -6280.7 1.6 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0xD4AA850B` | Starfish Island: garage door, 6 × 2.6 m | Starfish Island | 957.4 646.8 2.0 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0x1193429B` | Starfish Island: garage door, 6 × 3 m | Starfish Island | 597.4 468.1 2.1 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0x3A49D5B8` | Starfish Island: garage door, 6 × 3 m | Starfish Island | 814.0 428.3 3.0 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0x3CFF197A` | Starfish Island: garage door, 6 × 3 m | Starfish Island | 603.0 464.6 2.1 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0xB075F3EA` | Starfish Island: garage door, 6 × 3 m | Starfish Island | 810.4 433.8 3.0 | `prop_am_door_gar_03a_6mx3mx4m5` |
| `0x676CA511` | Starfish Island: garage door, 7 × 3 m | Starfish Island | 615.1 394.8 3.8 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x6F76A620` | Starfish Island: garage door, 7 × 3 m | Starfish Island | 753.5 567.3 3.2 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x75DF41F6` | Starfish Island: garage door, 7 × 3 m | Starfish Island | 605.1 389.2 3.8 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x9C1170A3` | Starfish Island: garage door, 7 × 3 m | Starfish Island | 607.3 374.5 3.8 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x2F1C0D44` | Sound4Sound: roller door, 10 × 4 m | Stockyard | -401.6 1926.3 2.4 | `prop_am_door_roller_02a_10mx4mxm5` |
| `0x80872E13` | Sound4Sound: roller door, 5 × 4 m | Stockyard | -391.1 1923.3 2.4 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xCDCA71AB` | Stockyard: garage door, 4.5 × 4 m | Stockyard | -391.1 1693.0 2.2 | `prop_am_door_gar_05c_4m5x4mx4m7` |
| `0x91AFCC5F` | Stockyard: roller door, 3 × 2.7 m | Stockyard | -61.0 1936.0 2.9 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xCB149050` | Stockyard: roller door, 3 × 2.7 m | Stockyard | -421.5 2110.6 2.1 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xD9345B8F` | Stockyard: roller door, 3.5 × 3 m | Stockyard | -231.6 2025.5 2.0 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x8889B03B` | Stockyard: roller door, 4.5 × 4 m | Stockyard | -380.0 1929.3 2.4 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xDCBD6503` | Stockyard: roller door, 4.5 × 4 m | Stockyard | -252.4 1947.9 2.8 | `prop_am_door_roller_02a_4m5x4mxm5_cbl` |
| `0xE24A9571` | Stockyard: roller door, 4.5 × 4 m | Stockyard | -416.3 1923.3 2.4 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x6C372692` | Stockyard: roller door, 5 × 3.5 m | Stockyard | -345.4 1706.2 2.0 | `prop_am_door_roller_02a_5mx3m5xm5_kmk` |
| `0xC657DAD6` | Stockyard: roller door, 5 × 3.5 m | Stockyard | -341.8 1712.5 2.0 | `prop_am_door_roller_02a_5mx3m5xm5_msg` |
| `0x17384A46` | Stockyard: roller door, 5 × 4 m | Stockyard | -443.7 1744.9 2.1 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0xB958FE21` | Tequesta: roller door, 3 × 2.7 m | Tequesta | -947.5 -930.6 2.1 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0xC3A98FC1` | Tequesta: roller door, 3 × 2.7 m | Tequesta | -1383.1 -1090.4 2.5 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0x7529924C` | Tequesta: roller door, 3 × 3.5 m | Tequesta | -1430.2 -1349.7 3.0 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x876436C1` | Tequesta: roller door, 3 × 3.5 m | Tequesta | -1433.9 -1348.4 3.0 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x0C85B8A7` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1278.0 -573.7 2.6 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x1375DBD3` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1322.9 -901.9 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x20AEF645` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1344.7 -894.0 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x4A02C8EC` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1336.1 -897.1 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x583CE560` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1340.4 -895.5 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x599916A6` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1401.3 -1293.8 2.0 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xA5BF7F53` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1166.2 -660.8 2.3 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xA5DC809E` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1331.6 -898.7 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xD0EC7326` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1098.5 -890.7 1.7 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xD79B641B` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1327.3 -900.3 2.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0xDB2755E3` | Tequesta: roller door, 3.5 × 3 m | Tequesta | -1276.3 -577.5 2.6 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x23B8A3CB` | Tequesta: roller door, 5 × 3.5 m | Tequesta | -1406.9 -698.4 2.2 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x834EFBA6` | Tequesta: roller door, 5 × 3.5 m | Tequesta | -1410.9 -1281.5 2.1 | `prop_am_door_roller_07a_5mx3m5xm5` |
| `0x088048C3` | Tequesta: roller door, 5 × 4 m | Tequesta | -959.3 -1215.2 -2.1 | `prop_am_door_roller_02a_5mx4mxm5` |
| `0xE5E89E59` | Sky Garage: roller door, 4.5 × 3 m | Tequesta Retreat | -3.1 -959.3 163.3 | `prop_am_door_roller_4m5x3mxm5` |
| `0x5561B74A` | Tequesta Retreat: roller door, 6 × 3 m | Tequesta Retreat | 5.2 -982.0 4.3 | `prop_am_door_roller_01a_6mx3mxm5` |
| `0x5F07620A` | Tequesta Retreat: roller door, 6 × 3 m | Tequesta Retreat | 0.3 -1003.3 4.3 | `prop_am_door_roller_01a_6mx3mxm5` |
| `0x29C5254F` | Three Toe Lake: roller door, 3 × 3.5 m | Three Toe Lake | -4390.0 -249.4 12.1 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x1EDF8F84` | Three Toe Lake: roller door, 4.5 × 4 m | Three Toe Lake | -4398.4 -259.5 12.1 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xC21C43AC` | Three Toe Lake: roller door, 5 × 4 m | Three Toe Lake | -4204.2 -262.0 11.0 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0xF9713E45` | Tortoise Lake: garage door, 3 × 2.7 m | Tortoise Lake | -6642.4 81.6 8.5 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xFFCBE71F` | Tortoise Lake: garage door, 3 × 2.7 m | Tortoise Lake | -6542.6 12.9 7.2 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xBE77A4EA` | Tortoise Lake: garage door, 3.5 × 3 m | Tortoise Lake | -6657.0 826.2 2.2 | `prop_am_door_gar_03a_3m5x3mx4m5` |
| `0x468C8ED2` | VCIA: roller door, 3.5 × 3 m | VCIA | -2139.2 -1028.4 4.0 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x1E4B6D7A` | VCIA: roller door, 5 × 3.5 m | VCIA | -2350.2 -713.5 4.0 | `prop_am_door_roller_07a_5mx3m5xm5` |
| `0xA331C6DC` | VCIA: roller door, 5 × 3.5 m | VCIA | -2350.2 -721.9 4.0 | `prop_am_door_roller_07a_5mx3m5xm5` |
| `0x3E3D5BFC` | Vice Beach: garage door, 3 × 2.7 m | Vice Beach | 1557.0 1193.1 3.5 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x4CE32E2F` | Vinewood Beach: garage door, 7 × 3 m | Vinewood Beach | 637.4 3790.7 4.4 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x6B4E9DB6` | Vinewood Beach: garage door, 7 × 3 m | Vinewood Beach | 602.7 3766.7 3.0 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x8AEA06AF` | Vinewood Beach: garage door, 7 × 3 m | Vinewood Beach | 613.1 3776.8 3.0 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0xA1859251` | Vinewood Beach: garage door, 7 × 3 m | Vinewood Beach | 609.8 3755.2 3.0 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0xE0D06B4B` | Vinewood Beach: garage door, 7 × 3 m | Vinewood Beach | 647.1 3775.2 4.4 | `prop_am_door_gar_03a_7mx3mx3m6` |
| `0x837389E0` | Waning Sands: garage door, 6 × 2.6 m | Waning Sands | 182.2 4872.3 3.7 | `prop_am_door_gar_03a_6mx2m6x4m5` |
| `0x28A12B9E` | Washington Beach: roller door, 8.35 × 4 m | Washington Beach | 1950.8 1745.3 -2.3 | `prop_am_door_roller_02a_8m35x4mxm5` |
| `0x4437B8E2` | Washington Island: roller door, 5 × 3.5 m | Washington Island | 1510.7 2053.3 4.6 | `prop_am_door_roller_02a_5mx3m5xm5` |
| `0x76B48726` | Washington Island: roller door, 5 × 3.5 m | Washington Island | 1483.7 2146.6 4.4 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0x1CE3DC75` | Watson Bay: garage door, 3 × 2.7 m | Watson Bay | -4761.7 -3138.1 2.2 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xA103751A` | Watson Bay: garage door, 3 × 2.7 m | Watson Bay | -4561.1 -2939.5 1.7 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xA3ACB6D6` | Watson Bay: garage door, 3 × 2.7 m | Watson Bay | -4712.9 -3002.8 2.4 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0xB71C9878` | Watson Bay: garage door, 3 × 2.7 m | Watson Bay | -4584.7 -2936.7 1.5 | `prop_am_door_gar_03a_3mx2m7x4m5` |
| `0x2FDD53BE` | Watson Bay: roller door, 10 × 6.5 m | Watson Bay | -5216.7 -2913.3 1.8 | `prop_am_door_roller_02a_10mx6m5xm5` |
| `0x7976D12D` | Watson Bay: roller door, 3 × 2.7 m | Watson Bay | -5378.8 -3107.5 2.4 | `prop_am_door_roller_02a_3mx2m7xm5` |
| `0x4D3B75D3` | Watson Bay: roller door, 3 × 3.5 m | Watson Bay | -5248.2 -3036.6 2.3 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x5B2E4D31` | Watson Bay: roller door, 3 × 3.5 m | Watson Bay | -5274.2 -3021.9 2.3 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0xFC777299` | Watson Bay: roller door, 3 × 3.5 m | Watson Bay | -5354.4 -3126.9 3.2 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0x001BAE4C` | Watson Bay: roller door, 3 × 4 m | Watson Bay | -5364.0 -3134.2 3.2 | `prop_am_door_roller_02a_3mx4mxm5` |
| `0x267D2857` | Watson Bay: roller door, 3 × 4 m | Watson Bay | -5258.0 -3030.5 2.3 | `prop_am_door_roller_02a_3mx4mxm5` |
| `0xF50427D9` | Watson Bay: roller door, 3.5 × 3.5 m | Watson Bay | -5351.7 -3135.4 3.2 | `prop_am_door_roller_02a_3m5x3m5xm5` |
| `0x8F99DB0E` | Watson Bay: roller door, 5 × 4 m | Watson Bay | -4980.2 -3442.5 2.0 | `prop_am_door_roller_02a_5mx4mxm5_pns` |
| `0xBBB20E88` | Waxman Island: roller door, 3 × 3.5 m | Waxman Island | 1097.2 -15.6 4.0 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0xC989AA37` | Waxman Island: roller door, 3 × 3.5 m | Waxman Island | 1093.1 -5.2 4.0 | `prop_am_door_roller_02a_3mx3m5xm5` |
| `0xD573C76C` | Waxman Island: roller door, 3.5 × 3 m | Waxman Island | 437.8 204.8 1.5 | `prop_am_door_roller_02a_3m5x3mxm5` |
| `0x0F5535CD` | Waxman Island: roller door, 4.5 × 4 m | Waxman Island | 1077.2 -20.3 4.0 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x83D43C66` | Waxman Island: roller door, 4.5 × 4 m | Waxman Island | 381.3 -386.6 4.0 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0x94C75CEC` | Waxman Island: roller door, 4.5 × 4 m | Waxman Island | 233.3 -346.9 4.0 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xEE7C104C` | Waxman Island: roller door, 4.5 × 4 m | Waxman Island | 239.7 -348.6 4.0 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xF691A17B` | Waxman Island: roller door, 4.5 × 4 m | Waxman Island | 387.7 -388.3 4.0 | `prop_am_door_roller_02a_4m5x4mxm5` |
| `0xF778BA79` | Waxman Island: roller door, 5 × 3.5 m | Waxman Island | 129.9 290.6 2.0 | `prop_am_door_roller_02a_5mx3m5xm5_pns` |
| `0xF9FE69DA` | Wild Hog Point: roller door, 10 × 6.5 m | Wild Hog Point | -6635.8 3013.8 3.2 | `prop_am_door_roller_02a_10mx6m5xm5` |

## Sliding doors and gates

| Door | What it is | Near | Place | Model |
|---|---|---|---|---|
| `0xDDB65378` | Ambrosia: door, Jason | Ambrosia | -3158.4 4047.7 26.0 | `prop_am_door_jason_slidingrear_01a` |
| `0x133F22D6` | Ambrosia: gate | Ambrosia | -2764.2 4072.4 22.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x2239343E` | Ambrosia: gate | Ambrosia | -3026.3 3931.2 20.8 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x493FB80C` | Ambrosia: gate | Ambrosia | -2783.9 4083.5 22.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x98A0A744` | Ambrosia: gate | Ambrosia | -3027.0 3984.3 21.1 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x0082FA46` | Ambrosia: gate, security | Ambrosia | -2892.6 4297.2 22.6 | `prop_am_gate_security_04a` |
| `0x24B13A4F` | Balsero: door, Jason | Balsero | -2671.3 586.9 3.0 | `prop_am_door_jason_slidingrear_01a` |
| `0x62F34D4E` | Balsero: gate | Balsero | -2643.2 882.5 2.5 | `prop_am_gate_tw2_20_01a` |
| `0x70835843` | Balsero: gate, security | Balsero | -2354.5 679.5 2.3 | `prop_am_gate_security_04a` |
| `0x91E6D683` | Bayside: door, house, sliding | Bayside | -467.8 1244.6 7.1 | `prop_am_door_res_sliding_02a_r` |
| `0x179E0C5A` | VC Heights Apts: sliding door | Bayside | -473.6 1232.1 7.1 | `mint_door_sliding_01a` |
| `0xC87D0583` | VC Heights Apts: sliding door | Bayside | -475.2 1233.1 7.1 | `mint_door_sliding_01a` |
| `0x8C845251` | Big Pine: gate | Big Pine | -5416.8 -1064.9 37.6 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x1881AB01` | Breakwater Quarry: gate, prison | Breakwater Quarry | -3746.5 -1001.5 2.7 | `prop_am_gate_prison_01a` |
| `0x3BE5B016` | Casanova Island: gate, house | Casanova Island | 765.3 1363.5 1.1 | `prop_am_gate_res_21a` |
| `0x0636C98A` | Catalan Bay: chain-link gate | Catalan Bay | 655.7 -829.3 4.1 | `prop_am_gate_fencechainlink_01a` |
| `0xBE6839EE` | Catalan Bay: chain-link gate | Catalan Bay | 644.2 -826.0 4.1 | `prop_am_gate_fencechainlink_01a` |
| `0xE59FECFB` | Big House Storage: door, house, sliding | Crosstown | -612.9 737.7 2.1 | `prop_am_door_res_sliding_01a_l` |
| `0xAF26498F` | Crosstown: gate, security | Crosstown | -744.2 715.8 2.1 | `prop_am_gate_security_04a` |
| `0xBBD862F3` | Crosstown: gate, security | Crosstown | -774.9 715.3 1.8 | `prop_am_gate_security_04a` |
| `0xC9B07EA7` | Crosstown: gate, security | Crosstown | -814.0 824.1 2.3 | `prop_am_gate_security_04a` |
| `0x1BB8652B` | Downtown: door, commercial, sliding | Downtown | -843.5 89.1 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0x563493A4` | Downtown: door, commercial, sliding | Downtown | -843.5 93.5 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0x62D430C2` | Downtown: door, commercial, sliding | Downtown | -843.5 87.5 11.0 | `prop_am_door_com_sliding_01a_l` |
| `0x63DD239B` | Downtown: door, commercial, sliding | Downtown | -860.4 67.3 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0x89704099` | Downtown: door, commercial, sliding | Downtown | -843.5 86.5 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0x9272AC7F` | Downtown: door, commercial, sliding | Downtown | -843.5 97.2 11.0 | `prop_am_door_com_sliding_01a_r` |
| `0xB96EDA17` | Downtown: door, commercial, sliding | Downtown | -843.5 96.1 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0xBC6DC3E9` | Downtown: door, commercial, sliding | Downtown | -851.2 67.3 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0xC1FC0B95` | Downtown: door, commercial, sliding | Downtown | -843.5 94.6 11.0 | `prop_am_door_com_sliding_01a_l` |
| `0xEE87B8F2` | Downtown: door, commercial, sliding | Downtown | -863.0 67.3 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0xF1F8AEFE` | Downtown: door, commercial, sliding | Downtown | -853.8 67.3 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0xF56C55F8` | Downtown: door, commercial, sliding | Downtown | -843.5 90.1 11.0 | `prop_am_door_com_sliding_01a_r` |
| `0xB6877963` | House: door, house, sliding | Downtown | -685.6 -123.2 98.7 | `prop_am_door_res_sliding_02a_l` |
| `0xB85C3677` | House: door, house, sliding | Downtown | -685.6 -125.2 98.7 | `prop_am_door_res_sliding_02a_r` |
| `0x5DBC3AEA` | Emerald Springs: fence, rail, gate | Emerald Springs | -3050.1 3049.3 5.7 | `prop_am_fence_rail_gate_02a` |
| `0x8BF99764` | Emerald Springs: fence, rail, gate | Emerald Springs | -3062.9 3053.2 5.7 | `prop_am_fence_rail_gate_02a` |
| `0x03898191` | Flamingo Island: chain-link gate | Flamingo Island | 1116.3 3129.8 3.7 | `prop_am_gate_fencechainlink_01a` |
| `0x093DF5A9` | Frogswater: gate | Frogswater | -4720.3 4124.6 43.8 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x3827539F` | Frogswater: gate | Frogswater | -4751.8 4139.4 42.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0xB93C50C3` | Frogswater: gate | Frogswater | -4696.3 4181.2 39.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0xF3E4C617` | Frogswater: gate | Frogswater | -4719.1 4184.7 40.2 | `prop_am_gate_tw2_pi_01a_nc` |
| `prop_am_door_jason_slidingrear_01a` | Gambit Bay: door, Jason | Gambit Bay | -2352.1 -5524.5 6.0 | `prop_am_door_jason_slidingrear_01a` |
| `0x08E867AE` | Gloriana Key: gate | Gloriana Key | 549.9 -1443.0 3.3 | `prop_am_gate_tw2_20_01a_nc` |
| `0x09CAF78C` | Gloriana Key: gate | Gloriana Key | 550.5 -1457.0 3.3 | `prop_am_gate_tw2_20_01a_nc` |
| `0x18BFFD35` | Gloriana Key: gate | Gloriana Key | 836.2 -1336.0 3.3 | `prop_am_gate_tw2_20_01a_nc` |
| `0x70F19009` | Gloriana Key: gate | Gloriana Key | 848.2 -1335.0 3.3 | `prop_am_gate_tw2_20_01a_nc` |
| `0xBA1E98C1` | Gloriana Key: gate | Gloriana Key | 822.6 -1356.1 3.6 | `prop_am_gate_tw2_20_01a_nc` |
| `0x65EE2BA9` | Grassrivers: gate | Grassrivers | -4956.0 -2609.0 1.6 | `prop_am_gate_tw2_pi_01a_nc` |
| `0xC231DCA9` | Grassrivers: gate | Grassrivers | -4924.5 -2550.9 1.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x004543A9` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2791.2 -2922.5 11.4 | `prop_am_door_prison_sliding_01b` |
| `0x77D3B2B8` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2754.0 -2920.2 11.4 | `prop_am_door_prison_sliding_01a` |
| `0x7838B068` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2754.1 -2922.5 11.4 | `prop_am_door_prison_sliding_01b` |
| `0x8A0BD41E` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2759.5 -2922.5 11.4 | `prop_am_door_prison_sliding_01a` |
| `0x9C4C788F` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2766.8 -2922.5 11.4 | `prop_am_door_prison_sliding_01a` |
| `0xA25187C3` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2778.9 -2917.1 11.4 | `prop_am_door_prison_sliding_02b` |
| `0xAE1A1C2A` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2760.7 -2920.2 11.4 | `prop_am_door_prison_sliding_01a` |
| `0xAF14D0CD` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2778.9 -2910.7 11.4 | `prop_am_door_prison_sliding_02b` |
| `0xC5DE4EDC` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2770.0 -2921.4 11.4 | `prop_am_door_prison_sliding_02b` |
| `0xD408EB31` | Dept. Of Corrections: door, prison, sliding | Hamlet | -2780.8 -2921.4 11.4 | `prop_am_door_prison_sliding_02b` |
| `0x3980EBEC` | Hamlet Police Dept.: door, prison, sliding | Hamlet | -2684.9 -3524.4 9.4 | `prop_am_door_prison_sliding_02b` |
| `0xBB146F15` | Hamlet Police Dept.: door, prison, sliding | Hamlet | -2685.2 -3527.2 9.4 | `prop_am_door_prison_sliding_02b` |
| `0xC5B9045E` | Hamlet Police Dept.: door, prison, sliding | Hamlet | -2684.5 -3521.5 9.4 | `prop_am_door_prison_sliding_02b` |
| `0xD3FBA0E3` | Hamlet Police Dept.: door, prison, sliding | Hamlet | -2684.2 -3518.7 9.4 | `prop_am_door_prison_sliding_02b` |
| `0xA84938F6` | Hamlet: gate | Hamlet | -2502.2 -3331.5 9.1 | `prop_am_gate_mopautoparts_01a` |
| `0xECD93B7D` | Hamlet: gate | Hamlet | -2515.1 -3408.0 8.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0xF8547B77` | Hamlet: gate | Hamlet | -2668.7 -3587.7 7.4 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x5479B786` | Hamlet: gate, prison | Hamlet | -2694.2 -2944.3 11.0 | `prop_am_gate_prison_01a` |
| `0x6D46EC99` | Hamlet: gate, prison | Hamlet | -2694.2 -2950.4 11.0 | `prop_am_gate_prison_01a` |
| `0x7BA4B682` | Hamlet: gate, prison | Hamlet | -2708.2 -2928.6 11.1 | `prop_am_gate_prison_03a` |
| `0xEB9E5277` | Hamlet: gate, prison | Hamlet | -2708.3 -2950.7 11.1 | `prop_am_gate_prison_03a` |
| `0x18792EC5` | Key Lento: gate, house | Key Lento | -2466.5 -5829.9 3.7 | `prop_am_gate_res_42a` |
| `0x55FD12AA` | La Perle: gate | La Perle | -1002.0 1283.5 3.7 | `prop_am_gate_compound_02a` |
| `0x25994AC3` | La Perle: gate, house | La Perle | -858.2 1450.0 2.6 | `prop_am_gate_res_51a` |
| `0x432285B5` | La Perle: gate, house | La Perle | -852.8 1454.5 2.6 | `prop_am_gate_res_51a` |
| `0xB22C7FF6` | La Perle: gate, house | La Perle | -874.3 1436.1 2.6 | `prop_am_gate_res_51a` |
| `0xB5F2877E` | La Perle: gate, house | La Perle | -869.0 1440.7 2.6 | `prop_am_gate_res_51a` |
| `0xC7BF8AA1` | Lake Leonida: gate, security, electrified | Lake Leonida | -2453.0 5427.9 33.6 | `prop_am_gate_security_electrified_01a` |
| `0xBC7DE8D6` | Lake Tallaloko: gate | Lake Tallaloko | -1448.9 7183.1 32.7 | `prop_am_gate_tw2_pi_01a_nc` |
| `0x6583CB05` | Leaf Links: gate, house | Leaf Links | 708.5 2276.5 3.8 | `prop_am_gate_res_48c` |
| `0x242A9E9D` | Leith River: chain-link gate | Leith River | -59.1 4271.1 3.3 | `prop_am_gate_fencechainlink_01a` |
| `0x7B0ED6D1` | Euroform Automotive: sliding door, mod shop | Little Cuba | -1163.8 -125.0 0.9 | `prop_am_door_sliding_modshop_01a_r` |
| `0xFF81AFEC` | Euroform Automotive: sliding door, mod shop | Little Cuba | -1163.8 -129.2 0.9 | `prop_am_door_sliding_modshop_01a_l` |
| `0x0BE97BB5` | Little Cuba: door, commercial, sliding | Little Cuba | -913.4 85.6 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0x11CF5C2F` | Little Cuba: door, commercial, sliding | Little Cuba | -913.4 91.9 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0x73E64B69` | Little Cuba: door, commercial, sliding | Little Cuba | -913.4 83.0 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0xEB4F0F2F` | Little Cuba: door, commercial, sliding | Little Cuba | -913.4 94.5 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0x1263683B` | Little Cuba: gate | Little Cuba | -1378.7 183.7 1.4 | `prop_am_gate_heavy_tw10_01a` |
| `0x2E7D24ED` | Little Cuba: gate | Little Cuba | -1135.8 368.5 2.0 | `prop_am_gate_dn_06_01b` |
| `0xB10724DF` | Ocean Beach: door, commercial, sliding | Ocean Beach | 1626.9 322.0 2.3 | `prop_am_door_com_sliding_01a_r` |
| `0xE6961000` | Ocean Beach: door, commercial, sliding | Ocean Beach | 1629.4 321.3 2.3 | `prop_am_door_com_sliding_01a_l` |
| `0x2F7BCFCA` | Ocean Beach: door, house, sliding | Ocean Beach | 2043.5 1139.3 26.8 | `prop_am_door_res_sliding_02a_r` |
| `0x30C3B5DE` | Ocean Beach: fence, rail, gate | Ocean Beach | 1627.0 564.2 2.0 | `prop_am_fence_rail_gate_02a` |
| `0x3834C880` | Ocean Beach: fence, rail, gate | Ocean Beach | 1662.2 569.3 2.2 | `prop_am_fence_rail_gate_02a` |
| `0x0B6C2817` | Raul's Houseboat: door, bathroom | Ocean Beach | 1304.8 -48.1 1.3 | `prop_am_door_int_hsb_bathroom_01a` |
| `0x27F7797B` | Raul's Houseboat: door, bathroom | Ocean Beach | 1307.3 -54.7 1.3 | `prop_am_door_int_hsb_bathroom_01a` |
| `0xA8AFF243` | Raul's Houseboat: door, bathroom | Ocean Beach | 1306.4 -46.3 1.3 | `prop_am_door_int_hsb_bathroom_01a` |
| `0xB7ED2A81` | Raul's Houseboat: door, bathroom | Ocean Beach | 1308.5 -52.0 1.3 | `prop_am_door_int_hsb_bathroom_01a` |
| `0xA8FE4EC1` | Oldby Island: door, house, sliding | Oldby Island | 2014.1 1597.5 24.8 | `prop_am_door_res_sliding_03a_r` |
| `0xAEECE1A7` | Oldby Island: door, house, sliding | Oldby Island | 2000.4 1598.4 24.8 | `prop_am_door_res_sliding_03a_r` |
| `0xEE069A98` | Oldby Island: door, house, sliding | Oldby Island | 2002.4 1597.5 24.8 | `prop_am_door_res_sliding_03a_l` |
| `0xFE3827AC` | Oldby Island: door, house, sliding | Oldby Island | 2014.1 1591.9 24.8 | `prop_am_door_res_sliding_03a_l` |
| `0xA84E477D` | Oldby Island: sliding door | Oldby Island | 1926.0 1573.4 72.1 | `prop_am_door_sliding_10a` |
| `0x4C5A9851` | Y Hotel: door, hot | Oldby Island | 1998.3 1589.0 24.8 | `prop_am_door_nb15b_hot_01a` |
| `0x0347A31B` | Panos Plaza: gate | Panos Plaza | 120.1 375.6 1.9 | `prop_am_gate_heavy_tw10_01a` |
| `0x2D2CB124` | Peacock Estates: fence, rail, gate | Peacock Estates | -1072.3 -2689.7 2.2 | `prop_am_fence_rail_gate_02a` |
| `0x7BB655DC` | Penmarch Isle: door, commercial, sliding | Penmarch Isle | 1025.0 2078.6 2.0 | `prop_am_door_com_sliding_01a_l` |
| `0xC965F136` | Penmarch Isle: door, commercial, sliding | Penmarch Isle | 1027.6 2079.0 2.0 | `prop_am_door_com_sliding_01a_r` |
| `0xAA327B10` | Port Gellhorn: door, Jason | Port Gellhorn | -6952.0 3683.9 3.1 | `prop_am_door_jason_slidingrear_01a` |
| `0x1D2A984B` | Port Gellhorn: gate | Port Gellhorn | -6518.0 4267.2 5.9 | `prop_am_gate_heavy_tw10_01a` |
| `0xB1581259` | Port Gellhorn: gate | Port Gellhorn | -6516.8 3570.2 4.3 | `prop_am_gate_heavy_tw10_01a` |
| `0xE7736D14` | Port Gellhorn: gate | Port Gellhorn | -6582.3 4241.4 2.1 | `prop_am_gate_heavy_tw10_01a` |
| `0xF52E5005` | Port Gellhorn: gate | Port Gellhorn | -6486.9 3578.3 4.8 | `prop_am_gate_tw2_pi_01a_nc` |
| `0xDA136853` | Rockridge: fence, rail, gate | Rockridge | -1430.2 834.8 2.0 | `prop_am_fence_rail_gate_02a` |
| `0xF8CB1C26` | Rockridge: fence, rail, gate | Rockridge | -1250.2 1213.3 4.1 | `prop_am_fence_rail_gate_02a_nc` |
| `0x27F2EB4A` | Rockridge: gate | Rockridge | -1158.9 1209.6 4.0 | `prop_am_gate_tw2_20_01a` |
| `0x582B187D` | Rockridge: gate | Rockridge | -1542.6 644.3 2.6 | `prop_am_gate_tw2_20_01a_nc` |
| `0xBB4748D2` | Rockridge: gate | Rockridge | -1568.0 605.8 2.7 | `prop_am_gate_tw2_20_01a_nc` |
| `0xFBF1F170` | Rockridge: gate | Rockridge | -1514.5 541.1 2.5 | `prop_am_gate_heavy_tw10_01a` |
| `0xB155C9E3` | Rockridge: gate, military | Rockridge | -1539.1 818.7 2.8 | `prop_am_gate_military_01a` |
| `0x7037C346` | Salton: gate, fence, rail | Salton | -1806.5 476.5 2.3 | `prop_am_gate_fence_rail_01a` |
| `0x61BD1466` | Shoeless Keys: door, Jason | Shoeless Keys | -1867.8 -5347.0 6.8 | `prop_am_door_jason_slidingrear_01a` |
| `0x86285D34` | Shoeless Keys: door, Jason | Shoeless Keys | -1864.1 -5345.2 6.8 | `prop_am_door_jason_slidingrear_01a` |
| `0x6768DCFC` | Starfish Island: door, house, sliding | Starfish Island | 588.4 389.8 7.8 | `prop_am_door_res_sliding_01a_l` |
| `0xE4875717` | Starfish Island: door, house, sliding | Starfish Island | 587.2 392.0 7.8 | `prop_am_door_res_sliding_01a_l` |
| `0x0146F96B` | Starfish Island: gate, house | Starfish Island | 633.7 397.4 4.5 | `prop_am_gate_res_31a` |
| `0x2260D6A0` | Stockyard: fence, rail, gate | Stockyard | -421.5 1902.1 2.4 | `prop_am_fence_rail_gate_02a_nc` |
| `0x2B97913A` | Stockyard: fence, rail, gate | Stockyard | -379.5 1911.4 2.5 | `prop_am_fence_rail_gate_02a_nc` |
| `0xEC4F3956` | Stockyard: fence, rail, gate | Stockyard | -434.1 1916.7 2.5 | `prop_am_fence_rail_gate_02a_nc` |
| `0xE9426B43` | Stockyard: gate, sliding | Stockyard | -398.8 1713.2 2.0 | `prop_am_gate_nm_05b_sliding_01a` |
| `0xAE8176AA` | Tequesta: fence, rail, gate | Tequesta | -1454.2 -1344.1 2.4 | `prop_am_fence_rail_gate_02a_nc` |
| `0xEAFE1460` | Tequesta: fence, rail, gate | Tequesta | -1413.5 -1348.9 2.2 | `prop_am_fence_rail_gate_02a_nc` |
| `0x14CE67C3` | Tequesta: gate | Tequesta | -1793.6 -1004.6 3.5 | `prop_am_gate_lrgchainlink_01a` |
| `0x38DBA603` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | -1.2 -948.5 193.5 | `mint_bk04_penthouse_sliding_door_02` |
| `0x78DCF018` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | 3.9 -955.5 193.5 | `mint_bk04_penthouse_sliding_door_01` |
| `0x81B837A7` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | 0.7 -948.7 193.5 | `mint_bk04_penthouse_sliding_door_02` |
| `0x81E35627` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | 2.2 -946.6 183.3 | `mint_bk04_penthouse_sliding_door_02` |
| `0x9EE03992` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | -17.0 -955.5 183.3 | `mint_bk04_penthouse_sliding_door_01` |
| `0xA19FC85F` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | -7.8 -963.4 193.5 | `mint_bk04_penthouse_sliding_door_01` |
| `0xEBC7A9F6` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | 4.1 -946.9 183.3 | `mint_bk04_penthouse_sliding_door_02` |
| `0xED755947` | Pegassi Residences: penthouse, sliding, door | Tequesta Retreat | 4.2 -953.1 193.5 | `mint_bk04_penthouse_sliding_door_01` |
| `0x040B80D9` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | 1.1 -960.3 163.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0x225ABD77` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | -17.0 -955.5 163.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0x51041ACD` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | 6.6 -959.7 167.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0x78466E91` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | 0.0 -942.3 167.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0xC3327F28` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | -17.0 -955.5 167.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0xCC2E9664` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | -2.4 -942.0 167.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0xDEF980E7` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | -4.4 -958.2 167.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0xF7583154` | Sky Garage: penthouse, sliding, door | Tequesta Retreat | -2.0 -958.5 167.4 | `mint_bk04_penthouse_sliding_door_01` |
| `0x1FCB356D` | Tequesta Retreat: penthouse, sliding, door | Tequesta Retreat | -2.0 -958.5 167.4 | `prop_am_bk04_penthouse_sliding_door_01` |
| `0x94A49F22` | Tequesta Retreat: penthouse, sliding, door | Tequesta Retreat | -4.4 -958.2 167.4 | `prop_am_bk04_penthouse_sliding_door_01` |
| `0x1709566D` | VCIA Central Terminal: door, 1 m | VCIA | -2376.0 -771.1 10.0 | `mint_door_46a_1m_xx_l` |
| `0xF2B08DBC` | VCIA Central Terminal: door, 1 m | VCIA | -2376.0 -773.1 10.0 | `mint_door_46a_1m_xx_r` |
| `0x31964996` | VCIA Central Terminal: vault door | VCIA | -2364.4 -770.3 -2.8 | `mint_door_vault_03b_r` |
| `0x5FF82655` | VCIA Central Terminal: vault door | VCIA | -2364.4 -773.9 -2.8 | `mint_door_vault_03b_l` |
| `0x9E3D79A5` | VCIA Central Terminal: vault door | VCIA | -2390.9 -773.9 -2.8 | `mint_door_vault_03b_l` |
| `0xCC5055C6` | VCIA Central Terminal: vault door | VCIA | -2390.9 -770.3 -2.8 | `mint_door_vault_03b_r` |
| `0x03075C90` | VCIA: door, commercial, sliding | VCIA | -2702.9 -73.0 3.4 | `prop_am_door_com_sliding_01a_r` |
| `0x041C5EBE` | VCIA: door, commercial, sliding | VCIA | -2701.0 -71.3 3.4 | `prop_am_door_com_sliding_01a_l` |
| `0x61119581` | VCIA: door, commercial, sliding | VCIA | -2690.9 -84.3 3.4 | `prop_am_door_com_sliding_01a_r` |
| `0x64BC1CBA` | VCIA: door, commercial, sliding | VCIA | -2692.8 -86.0 3.4 | `prop_am_door_com_sliding_01a_l` |
| `0xC46D719B` | VCIA: fence, rail, gate | VCIA | -2713.1 -84.4 3.3 | `prop_am_fence_rail_gate_02a` |
| `0x1AE40EFA` | VCIA: gate | VCIA | -1885.6 -995.3 3.5 | `prop_am_gate_lrgchainlink_01a` |
| `0x753A6B7E` | Vespucci Island: gate, house | Vespucci Island | 621.2 1124.4 1.3 | `prop_am_gate_res_42a` |
| `0x7EAD0362` | First Pointe: sliding door | Vice Beach | 1359.2 1378.6 11.3 | `mint_door_sliding_01a` |
| `0xCFA48325` | First Pointe: sliding door | Vice Beach | 1356.6 1378.5 11.3 | `mint_door_sliding_01a` |
| `0xF71EDC22` | First Pointe: sliding door | Vice Beach | 1356.1 1379.9 11.3 | `mint_door_sliding_01a` |
| `0x31CF99E3` | Waning Sands: gate | Waning Sands | -883.0 3972.7 28.3 | `prop_am_gate_tw2_20_01a` |
| `0xD9F1098B` | Washington Beach: gate, house | Washington Beach | 1809.8 1774.0 3.6 | `prop_am_gate_res_27a` |
| `0x0C5E921F` | Watson Bay: fence, rail, gate | Watson Bay | -4555.0 -2961.6 3.0 | `prop_am_fence_rail_gate_02a_nc` |
| `0x055F1191` | Watson Bay: gate | Watson Bay | -5432.9 -3089.3 2.0 | `prop_am_gate_tw2_pi_01a_nc` |
| `0xBDE81855` | Waxman Island: gate | Waxman Island | 132.6 335.8 2.2 | `prop_am_gate_heavy_tw10_01a` |

## Barriers

| Door | What it is | Near | Place | Model |
|---|---|---|---|---|
| `0x5567A373` | Abismo Key: barrier, mechanical | Abismo Key | -4354.7 -7142.5 2.3 | `prop_am_barrier_mechanical_03b` |
| `0xAAE9B7D8` | Abismo Key: barrier, mechanical | Abismo Key | -4358.8 -7150.9 2.3 | `prop_am_barrier_mechanical_03c` |
| `0x1088B806` | Ambrosia: barrier, mechanical | Ambrosia | -2657.5 3663.9 18.3 | `prop_am_barrier_mechanical_04a` |
| `0x3AA825F1` | Ambrosia: barrier, mechanical | Ambrosia | -2847.3 4622.8 23.0 | `prop_am_barrier_mechanical_03a` |
| `0x8D2F3151` | Ambrosia: barrier, mechanical | Ambrosia | -2658.9 3652.9 18.4 | `prop_am_barrier_mechanical_03a` |
| `0x2C0AE96F` | Balsero: barrier, mechanical | Balsero | -2658.5 859.7 2.4 | `prop_am_barrier_mechanical_03a` |
| `0x51D334FF` | Balsero: barrier, mechanical | Balsero | -2618.6 799.7 2.4 | `prop_am_barrier_mechanical_03a` |
| `0xDD206854` | Bluegrass: barrier, mechanical | Bluegrass | -2294.3 -1766.4 6.1 | `prop_am_barrier_mechanical_04a` |
| `0x60DF6512` | Bobcat Key: barrier, mechanical | Bobcat Key | -5948.7 -2430.8 1.7 | `prop_am_barrier_mechanical_03c` |
| `0x2EAAA64F` | Breakwater Quarry: barrier, mechanical | Breakwater Quarry | -3422.7 -1245.6 7.4 | `prop_am_barrier_mechanical_01b` |
| `0xCB78F7B3` | Breakwater Quarry: barrier, mechanical | Breakwater Quarry | -3433.9 -1248.2 7.4 | `prop_am_barrier_mechanical_03b` |
| `0xADF766D2` | Catalan Bay: barrier, mechanical | Catalan Bay | 815.7 -668.5 4.4 | `prop_am_barrier_mechanical_03a` |
| `0x9B6AACD0` | Catalan Island: barrier, mechanical | Catalan Island | 64.7 1183.0 1.8 | `prop_am_barrier_mechanical_03a` |
| `0xEDDCE12E` | Catalan Island: barrier, mechanical | Catalan Island | 68.0 1185.3 1.9 | `prop_am_barrier_mechanical_03a` |
| `0x318D5EA3` | Draper Island: barrier, mechanical | Draper Island | -7641.8 4765.2 5.1 | `prop_am_barrier_mechanical_03a` |
| `0x8AB490F0` | Draper Island: barrier, mechanical | Draper Island | -7599.2 4713.4 5.1 | `prop_am_barrier_mechanical_03a` |
| `0xA1FABF7C` | Draper Island: barrier, mechanical | Draper Island | -7599.2 4722.0 5.1 | `prop_am_barrier_mechanical_03a` |
| `0xC43B83FD` | Draper Island: barrier, mechanical | Draper Island | -7641.4 4753.0 5.1 | `prop_am_barrier_mechanical_03a` |
| `0xF5F96778` | Draper Island: barrier, mechanical | Draper Island | -7599.2 4730.3 5.0 | `prop_am_barrier_mechanical_03a` |
| `0x2EBBC3CB` | Emerald River: barrier, mechanical | Emerald River | -4756.5 1914.0 10.6 | `prop_am_barrier_mechanical_04a` |
| `0x59099866` | Emerald River: barrier, mechanical | Emerald River | -4762.6 1825.8 9.7 | `prop_am_barrier_mechanical_03a` |
| `0x6C6D3F2D` | Emerald River: barrier, mechanical | Emerald River | -4762.3 1835.6 9.6 | `prop_am_barrier_mechanical_03a` |
| `0x7595517D` | Emerald River: barrier, mechanical | Emerald River | -4761.2 1769.2 8.3 | `prop_am_barrier_mechanical_03a` |
| `0x87CFF5F2` | Emerald River: barrier, mechanical | Emerald River | -4760.7 1778.9 8.4 | `prop_am_barrier_mechanical_03a` |
| `0x095F5ED2` | Hamlet: barrier, mechanical | Hamlet | -2500.5 -3963.7 3.9 | `prop_am_barrier_mechanical_03a` |
| `0x65BBB2D6` | Hamlet: barrier, mechanical | Hamlet | -2493.0 -3964.1 3.9 | `prop_am_barrier_mechanical_03a` |
| `0x35F5DD5A` | La Perle: barrier, mechanical | La Perle | -1515.6 1489.1 2.7 | `prop_am_barrier_mechanical_04a` |
| `0x598508E8` | Lake Tallaloko: barrier, mechanical | Lake Tallaloko | -845.6 7158.1 4.2 | `prop_am_barrier_mechanical_03a` |
| `0x8B4FEC7D` | Lake Tallaloko: barrier, mechanical | Lake Tallaloko | -843.6 7163.8 4.2 | `prop_am_barrier_mechanical_03a` |
| `0xCB54C6C8` | Millport: barrier, mechanical | Millport | -910.2 6826.6 4.1 | `prop_am_barrier_mechanical_03a` |
| `0xDD71EB02` | Millport: barrier, mechanical | Millport | -934.6 6840.9 4.0 | `prop_am_barrier_mechanical_03a` |
| `0x4AEFA510` | Ocean Beach: barrier, mechanical | Ocean Beach | 1347.8 432.7 2.6 | `prop_am_barrier_mechanical_03a` |
| `0x6FCEAE8A` | Ocean Beach: barrier, mechanical | Ocean Beach | 1458.0 446.1 3.1 | `prop_am_barrier_mechanical_01b` |
| `0xEC8D4C02` | Ocean Beach: barrier, mechanical | Ocean Beach | 1662.7 266.3 2.8 | `prop_am_barrier_mechanical_01b` |
| `0x2FA58F90` | Peacock Estates: barrier, mechanical | Peacock Estates | -1241.4 -2306.9 2.7 | `prop_am_barrier_mechanical_03a` |
| `0x440C2119` | Peacock Estates: barrier, mechanical | Peacock Estates | -1785.3 -2786.5 3.8 | `prop_am_barrier_mechanical_04a` |
| `0xEB511445` | Peacock Estates: barrier, mechanical | Peacock Estates | -1239.0 -2303.0 2.6 | `prop_am_barrier_mechanical_03a` |
| `0xF14582CD` | Peacock Estates: barrier, mechanical | Peacock Estates | -1781.7 -2802.1 4.1 | `prop_am_barrier_mechanical_04a` |
| `0x86050A39` | Rockridge: barrier, mechanical | Rockridge | -1605.0 1415.8 2.6 | `prop_am_barrier_mechanical_03c` |
| `0xA55CD59A` | Rockridge: barrier, mechanical | Rockridge | -1681.8 1360.8 2.4 | `prop_am_barrier_mechanical_04a` |
| `0xB6F579A5` | Rockridge: barrier, mechanical | Rockridge | -1754.1 1316.3 3.1 | `prop_am_barrier_mechanical_04a` |
| `0x222E7BC5` | Salton: barrier, mechanical | Salton | -1937.7 -533.0 2.4 | `prop_am_barrier_mechanical_03a` |
| `0x5D910B22` | Salton: barrier, mechanical | Salton | -1898.0 -550.8 2.2 | `prop_am_barrier_mechanical_03b` |
| `0xA4466A6C` | Salton: barrier, mechanical | Salton | -2391.1 -123.5 3.8 | `prop_am_barrier_mechanical_03a` |
| `0xA5A59B46` | Salton: barrier, mechanical | Salton | -1902.4 -552.1 2.2 | `prop_am_barrier_mechanical_03a` |
| `0x457F660E` | Starfish Island: barrier, mechanical | Starfish Island | 658.3 357.2 3.9 | `prop_am_barrier_mechanical_03a` |
| `0xFDE18262` | Starfish Island: barrier, mechanical | Starfish Island | 659.4 363.6 4.0 | `prop_am_barrier_mechanical_03a` |
| `0x2D3ECCE3` | Tequesta: barrier, mechanical | Tequesta | -1749.0 -952.7 2.1 | `prop_am_barrier_mechanical_03a` |
| `0x8E9D90AE` | Tequesta: barrier, mechanical | Tequesta | -1754.7 -950.5 2.1 | `prop_am_barrier_mechanical_03a` |
| `0x8D7691BF` | VCIA: barrier, mechanical | VCIA | -2403.9 -125.1 3.8 | `prop_am_barrier_mechanical_03a` |
| `0xFB0EEC75` | Watson Bay: barrier, mechanical | Watson Bay | -4495.0 -3580.1 1.1 | `prop_am_barrier_mechanical_04a` |
| `0x79915810` | Waxman Island: barrier, mechanical | Waxman Island | 186.8 -305.9 3.9 | `prop_am_barrier_mechanical_04a` |

## Place unknown

| Door | What it is | Near | Place | Model |
|---|---|---|---|---|
| `0x00813A89` | Door |  |  |  |
| `0x0197736E` | Door |  |  |  |
| `0x03EDFD62` | Door |  |  |  |
| `0x0431FDDE` | Door |  |  |  |
| `0x05030FAC` | Door |  |  |  |
| `0x06DDD723` | Door |  |  |  |
| `0x0725CF89` | Door |  |  |  |
| `0x074CC741` | Door |  |  |  |
| `0x0755DF20` | Door |  |  |  |
| `0x0798F45F` | Door |  |  |  |
| `0x0821CD37` | Door |  |  |  |
| `0x08DD6B23` | Door |  |  |  |
| `0x0952F820` | Door |  |  |  |
| `0x0A39136B` | Door |  |  |  |
| `0x0AFB85C4` | Door |  |  |  |
| `0x0B5187B9` | Door |  |  |  |
| `0x0B6E2833` | Door |  |  |  |
| `0x0BD2CC2A` | Door |  |  |  |
| `0x0D324898` | Door |  |  |  |
| `0x0D53720D` | Door |  |  |  |
| `0x0DC36E75` | Door |  |  |  |
| `0x0E010D00` | Door |  |  |  |
| `0x0F13A10F` | Door |  |  |  |
| `0x0FDFC608` | Door |  |  |  |
| `0x12359EAF` | Door |  |  |  |
| `0x140BC644` | Door |  |  |  |
| `0x158E9469` | Door |  |  |  |
| `0x17ED12AC` | Door |  |  |  |
| `0x18649D12` | Door |  |  |  |
| `0x199E7F00` | Door |  |  |  |
| `0x1A94054E` | Door |  |  |  |
| `0x1AE98891` | Door |  |  |  |
| `0x1AEF07B9` | Door |  |  |  |
| `0x1C6EB7D6` | Door |  |  |  |
| `0x1CD9F5C5` | Door |  |  |  |
| `0x1E8680E6` | Door |  |  |  |
| `0x1F179957` | Door |  |  |  |
| `0x1FE0037E` | Door |  |  |  |
| `0x217AEDEA` | Door |  |  |  |
| `0x21AE59AC` | Door |  |  |  |
| `0x225662D9` | Door |  |  |  |
| `0x22F8E52C` | Door |  |  |  |
| `0x23496953` | Door |  |  |  |
| `0x23BE2AA5` | Door |  |  |  |
| `0x23DD3106` | Door |  |  |  |
| `0x244D1912` | Door |  |  |  |
| `0x246E730B` | Door |  |  |  |
| `0x24999821` | Door |  |  |  |
| `0x24A6A68D` | Door |  |  |  |
| `0x2646D7B2` | Door |  |  |  |
| `0x269744B2` | Door |  |  |  |
| `0x277A1D2A` | Door |  |  |  |
| `0x27EA71A5` | Door |  |  |  |
| `0x29CA3A45` | Door |  |  |  |
| `0x2A4C5F66` | Door |  |  |  |
| `0x2ACBD28A` | Door |  |  |  |
| `0x2B1DC2FA` | Door |  |  |  |
| `0x2C29EF96` | Door |  |  |  |
| `0x2C4CF4FF` | Door |  |  |  |
| `0x2C8E619E` | Door |  |  |  |
| `0x2CFD904C` | Door |  |  |  |
| `0x2D4EC911` | Door |  |  |  |
| `0x2D6A2776` | Door |  |  |  |
| `0x2D9141D3` | Door |  |  |  |
| `0x2E2EC63D` | Door |  |  |  |
| `0x2E9A973D` | Door |  |  |  |
| `0x303BB1F9` | Door |  |  |  |
| `0x30FA8C11` | Door |  |  |  |
| `0x31586B49` | Door |  |  |  |
| `0x31DAC820` | Door |  |  |  |
| `0x321DBDCF` | Door |  |  |  |
| `0x326C87A2` | Door |  |  |  |
| `0x3326B344` | Door |  |  |  |
| `0x33D78757` | Door |  |  |  |
| `0x34027329` | Door |  |  |  |
| `0x356EDAFB` | Door |  |  |  |
| `0x35FF8484` | Door |  |  |  |
| `0x36AD8F33` | Door |  |  |  |
| `0x37452810` | Door |  |  |  |
| `0x37485CA5` | Door |  |  |  |
| `0x38740665` | Door |  |  |  |
| `0x397A0D14` | Door |  |  |  |
| `0x39B649D0` | Door |  |  |  |
| `0x39BDB4B8` | Door |  |  |  |
| `0x3A47437C` | Door |  |  |  |
| `0x3AF26F29` | Door |  |  |  |
| `0x3B1B5B59` | Door |  |  |  |
| `0x3C65A208` | Door |  |  |  |
| `0x3C8D7C25` | Door |  |  |  |
| `0x3DAF7A47` | Door |  |  |  |
| `0x3DE8D72E` | Door |  |  |  |
| `0x3F677A57` | Door |  |  |  |
| `0x3F681681` | Door |  |  |  |
| `0x3FB01E9A` | Door |  |  |  |
| `0x3FC1FB0C` | Door |  |  |  |
| `0x3FF86644` | Door |  |  |  |
| `0x40120F22` | Door |  |  |  |
| `0x4049203A` | Door |  |  |  |
| `0x41FD557C` | Door |  |  |  |
| `0x424EF0E6` | Door |  |  |  |
| `0x42EA0AE8` | Door |  |  |  |
| `0x4304C15B` | Door |  |  |  |
| `0x43666D7D` | Door |  |  |  |
| `0x43ECEA3C` | Door |  |  |  |
| `0x45D16433` | Door |  |  |  |
| `0x463298C5` | Door |  |  |  |
| `0x474FD087` | Door |  |  |  |
| `0x479E0C5F` | Door |  |  |  |
| `0x483A3CB2` | Door |  |  |  |
| `0x4849AEEA` | Door |  |  |  |
| `0x48722F31` | Door |  |  |  |
| `0x49B2C32F` | Door |  |  |  |
| `0x4BAD1FDB` | Door |  |  |  |
| `0x4BB8E9BA` | Door |  |  |  |
| `0x4C4141BF` | Door |  |  |  |
| `0x4C49E781` | Door |  |  |  |
| `0x4CDF522B` | Door |  |  |  |
| `0x4F062076` | Door |  |  |  |
| `0x4F3E90C5` | Door |  |  |  |
| `0x4FB51E52` | Door |  |  |  |
| `0x4FC6D76C` | Door |  |  |  |
| `0x4FDDB154` | Door |  |  |  |
| `0x50B76D31` | Door |  |  |  |
| `0x514D7DC2` | Door |  |  |  |
| `0x51C1D851` | Door |  |  |  |
| `0x527578EB` | Door |  |  |  |
| `0x52DF404D` | Door |  |  |  |
| `0x53C2E10B` | Door |  |  |  |
| `0x5419DE71` | Door |  |  |  |
| `0x54544EB2` | Door |  |  |  |
| `0x5476B881` | Door |  |  |  |
| `0x547F9FEC` | Door |  |  |  |
| `0x55C7EA6D` | Door |  |  |  |
| `0x57486ED9` | Door |  |  |  |
| `0x57B53C1A` | Door |  |  |  |
| `0x5A18B72F` | Door |  |  |  |
| `0x5A209A76` | Door |  |  |  |
| `0x5A77D5E4` | Door |  |  |  |
| `0x5A9261EA` | Door |  |  |  |
| `0x5BDC6782` | Door |  |  |  |
| `0x5C309325` | Door |  |  |  |
| `0x5CAEEAB6` | Door |  |  |  |
| `0x5CB87808` | Door |  |  |  |
| `0x5DEA8BFC` | Door |  |  |  |
| `0x5F6F3A8F` | Door |  |  |  |
| `0x600AE525` | Door |  |  |  |
| `0x6087824B` | Door |  |  |  |
| `0x6115E2AB` | Door |  |  |  |
| `0x6137F73D` | Door |  |  |  |
| `0x615AD03E` | Door |  |  |  |
| `0x62B640E6` | Door |  |  |  |
| `0x64060248` | Door |  |  |  |
| `0x64298254` | Door |  |  |  |
| `0x64C6F9D7` | Door |  |  |  |
| `0x64C98E9A` | Door |  |  |  |
| `0x65161591` | Door |  |  |  |
| `0x65F4CA66` | Door |  |  |  |
| `0x66C2FFE3` | Door |  |  |  |
| `0x67F5562B` | Door |  |  |  |
| `0x68DFF233` | Door |  |  |  |
| `0x6935F4E7` | Door |  |  |  |
| `0x6A1C8906` | Door |  |  |  |
| `0x6AF09CAA` | Door |  |  |  |
| `0x6B679383` | Door |  |  |  |
| `0x6C17C47B` | Door |  |  |  |
| `0x6C42553B` | Door |  |  |  |
| `0x6CABF5E6` | Door |  |  |  |
| `0x6DBE817F` | Door |  |  |  |
| `0x6DDE7605` | Door |  |  |  |
| `0x6E2EA326` | Door |  |  |  |
| `0x6E602625` | Door |  |  |  |
| `0x6F2CDC02` | Door |  |  |  |
| `0x6F6F9195` | Door |  |  |  |
| `0x7040C368` | Door |  |  |  |
| `0x7156BE01` | Door |  |  |  |
| `0x71D9E58F` | Door |  |  |  |
| `0x71DD9FB8` | Door |  |  |  |
| `0x7277E776` | Door |  |  |  |
| `0x7429BBCB` | Door |  |  |  |
| `0x74387DED` | Door |  |  |  |
| `0x74DA8A17` | Door |  |  |  |
| `0x75740E96` | Door |  |  |  |
| `0x768C4EDD` | Door |  |  |  |
| `0x77F07C40` | Door |  |  |  |
| `0x783281B0` | Door |  |  |  |
| `0x7A5839F8` | Door |  |  |  |
| `0x7B85E5E8` | Door |  |  |  |
| `0x7BEACCFF` | Door |  |  |  |
| `0x7CDA4C04` | Door |  |  |  |
| `0x7D661115` | Door |  |  |  |
| `0x7DCCD422` | Door |  |  |  |
| `0x7DE98B83` | Door |  |  |  |
| `0x7E341965` | Door |  |  |  |
| `0x7E93357E` | Door |  |  |  |
| `0x7EECA77F` | Door |  |  |  |
| `0x7EF7949F` | Door |  |  |  |
| `0x7F9708FF` | Door |  |  |  |
| `0x7FC7816A` | Door |  |  |  |
| `0x7FF479CC` | Door |  |  |  |
| `0x807547B3` | Door |  |  |  |
| `0x808A3964` | Door |  |  |  |
| `0x81A7F961` | Door |  |  |  |
| `0x81F8E36B` | Door |  |  |  |
| `0x825139BE` | Door |  |  |  |
| `0x8497377B` | Door |  |  |  |
| `0x84B1B7A1` | Door |  |  |  |
| `0x84D3BF88` | Door |  |  |  |
| `0x850392A2` | Door |  |  |  |
| `0x868AF60C` | Door |  |  |  |
| `0x876AA061` | Door |  |  |  |
| `0x87C9CF7F` | Door |  |  |  |
| `0x88267BF7` | Door |  |  |  |
| `0x882A88D9` | Door |  |  |  |
| `0x8B8E273D` | Door |  |  |  |
| `0x8D402451` | Door |  |  |  |
| `0x8DA1CB3E` | Door |  |  |  |
| `0x8EB534AB` | Door |  |  |  |
| `0x8F9FB588` | Door |  |  |  |
| `0x8FAE81BC` | Door |  |  |  |
| `0x9099A8F5` | Door |  |  |  |
| `0x90A86A9F` | Door |  |  |  |
| `0x90D8DA01` | Door |  |  |  |
| `0x914C1451` | Door |  |  |  |
| `0x916D81C4` | Door |  |  |  |
| `0x9195FCAF` | Door |  |  |  |
| `0x92169292` | Door |  |  |  |
| `0x92575E33` | Door |  |  |  |
| `0x92EA65BA` | Door |  |  |  |
| `0x9395A9C1` | Door |  |  |  |
| `0x93CF0139` | Door |  |  |  |
| `0x9540D817` | Door |  |  |  |
| `0x9777E672` | Door |  |  |  |
| `0x97975845` | Door |  |  |  |
| `0x97D71BF9` | Door |  |  |  |
| `0x98468589` | Door |  |  |  |
| `0x9A9A0C98` | Door |  |  |  |
| `0x9B222F77` | Door |  |  |  |
| `0x9B424607` | Door |  |  |  |
| `0x9D2C25D6` | Door |  |  |  |
| `0x9D51F349` | Door |  |  |  |
| `0x9F6D5B82` | Door |  |  |  |
| `0xA166D995` | Door |  |  |  |
| `0xA24F9AEF` | Door |  |  |  |
| `0xA2E84D92` | Door |  |  |  |
| `0xA3A51205` | Door |  |  |  |
| `0xA3E99394` | Door |  |  |  |
| `0xA4DD1D05` | Door |  |  |  |
| `0xA5393E2B` | Door |  |  |  |
| `0xA59A8DC0` | Door |  |  |  |
| `0xA5F91C61` | Door |  |  |  |
| `0xA6161F50` | Door |  |  |  |
| `0xA675A686` | Door |  |  |  |
| `0xA69A3BA9` | Door |  |  |  |
| `0xA71E5E1E` | Door |  |  |  |
| `0xA8CCB387` | Door |  |  |  |
| `0xAA45B1DB` | Door |  |  |  |
| `0xAA51A031` | Door |  |  |  |
| `0xAA8E25ED` | Door |  |  |  |
| `0xAB25ADCE` | Door |  |  |  |
| `0xAB3C1E37` | Door |  |  |  |
| `0xAB6CCF12` | Door |  |  |  |
| `0xABF80585` | Door |  |  |  |
| `0xAC0BBECA` | Door |  |  |  |
| `0xAC51940E` | Door |  |  |  |
| `0xAC64EA52` | Door |  |  |  |
| `0xAC849C0A` | Door |  |  |  |
| `0xACF1B033` | Door |  |  |  |
| `0xAD6EF763` | Door |  |  |  |
| `0xAD990C23` | Door |  |  |  |
| `0xB1676235` | Door |  |  |  |
| `0xB1B03F2C` | Door |  |  |  |
| `0xB28A7F80` | Door |  |  |  |
| `0xB412E208` | Door |  |  |  |
| `0xB45CBBDD` | Door |  |  |  |
| `0xB51A7C32` | Door |  |  |  |
| `0xB5610635` | Door |  |  |  |
| `0xB730716D` | Door |  |  |  |
| `0xB744FD27` | Door |  |  |  |
| `0xB7CEDE12` | Door |  |  |  |
| `0xB7D19F2B` | Door |  |  |  |
| `0xB84BC168` | Door |  |  |  |
| `0xB9186301` | Door |  |  |  |
| `0xB9BD19C4` | Door |  |  |  |
| `0xBA63A94D` | Door |  |  |  |
| `0xBAF76652` | Door |  |  |  |
| `0xBB100050` | Door |  |  |  |
| `0xBB284974` | Door |  |  |  |
| `0xBD0F6464` | Door |  |  |  |
| `0xBD19916C` | Door |  |  |  |
| `0xBD48ABFD` | Door |  |  |  |
| `0xBDA9F38C` | Door |  |  |  |
| `0xBDAF2E97` | Door |  |  |  |
| `0xBFC6ED9A` | Door |  |  |  |
| `0xBFF8EE63` | Door |  |  |  |
| `0xC0FCF8CB` | Door |  |  |  |
| `0xC1C8D5B0` | Door |  |  |  |
| `0xC295F19B` | Door |  |  |  |
| `0xC3522058` | Door |  |  |  |
| `0xC462261D` | Door |  |  |  |
| `0xC5054F12` | Door |  |  |  |
| `0xC5A27C32` | Door |  |  |  |
| `0xC5AFA8F6` | Door |  |  |  |
| `0xC5FA50FA` | Door |  |  |  |
| `0xC7602BA4` | Door |  |  |  |
| `0xC79A1F00` | Door |  |  |  |
| `0xC7C75B4F` | Door |  |  |  |
| `0xC8E264E8` | Door |  |  |  |
| `0xC9330BAC` | Door |  |  |  |
| `0xC9999E02` | Door |  |  |  |
| `0xCA7720DC` | Door |  |  |  |
| `0xCA85429F` | Door |  |  |  |
| `0xCAD1264E` | Door |  |  |  |
| `0xCB465D64` | Door |  |  |  |
| `0xCCD0FFDD` | Door |  |  |  |
| `0xCCF1E1A2` | Door |  |  |  |
| `0xCD9F700E` | Door |  |  |  |
| `0xD0F30898` | Door |  |  |  |
| `0xD30678EF` | Door |  |  |  |
| `0xD3DD18A7` | Door |  |  |  |
| `0xD40860D6` | Door |  |  |  |
| `0xD47F40E8` | Door |  |  |  |
| `0xD4F9230C` | Door |  |  |  |
| `0xD6E43893` | Door |  |  |  |
| `0xD7360CE9` | Door |  |  |  |
| `0xD7E355D3` | Door |  |  |  |
| `0xD8239CCE` | Door |  |  |  |
| `0xD955FE6C` | Door |  |  |  |
| `0xD96EAE63` | Door |  |  |  |
| `0xD98BF9EF` | Door |  |  |  |
| `0xD9BEE112` | Door |  |  |  |
| `0xD9E598F9` | Door |  |  |  |
| `0xDA56BAF0` | Door |  |  |  |
| `0xDA5CEBDF` | Door |  |  |  |
| `0xDB4EB227` | Door |  |  |  |
| `0xDBC905E1` | Door |  |  |  |
| `0xDE0C4B5B` | Door |  |  |  |
| `0xDFA488B1` | Door |  |  |  |
| `0xE02B6306` | Door |  |  |  |
| `0xE0E1A562` | Door |  |  |  |
| `0xE1793ABC` | Door |  |  |  |
| `0xE1D868B2` | Door |  |  |  |
| `0xE321834D` | Door |  |  |  |
| `0xE40151D6` | Door |  |  |  |
| `0xE464654D` | Door |  |  |  |
| `0xE7C218E1` | Door |  |  |  |
| `0xE80C6CBF` | Door |  |  |  |
| `0xE878E0A0` | Door |  |  |  |
| `0xE87F18C3` | Door |  |  |  |
| `0xE8D32FC8` | Door |  |  |  |
| `0xE91F4538` | Door |  |  |  |
| `0xE92CB0BD` | Door |  |  |  |
| `0xE95CCC21` | Door |  |  |  |
| `0xEBDA847C` | Door |  |  |  |
| `0xEC7577CB` | Door |  |  |  |
| `0xECE12586` | Door |  |  |  |
| `0xED23485C` | Door |  |  |  |
| `0xED771700` | Door |  |  |  |
| `0xEFC8F0B3` | Door |  |  |  |
| `0xF04396C2` | Door |  |  |  |
| `0xF0AD3CB8` | Door |  |  |  |
| `0xF15403B7` | Door |  |  |  |
| `0xF1D16D76` | Door |  |  |  |
| `0xF1FA6140` | Door |  |  |  |
| `0xF26D3FB5` | Door |  |  |  |
| `0xF288DE9E` | Door |  |  |  |
| `0xF29BCE80` | Door |  |  |  |
| `0xF483F56A` | Door |  |  |  |
| `0xF4B30FAF` | Door |  |  |  |
| `0xF4EF2B1C` | Door |  |  |  |
| `0xF6641081` | Door |  |  |  |
| `0xF698D219` | Door |  |  |  |
| `0xF6D493DE` | Door |  |  |  |
| `0xF705B078` | Door |  |  |  |
| `0xF8200690` | Door |  |  |  |
| `0xF8665035` | Door |  |  |  |
| `0xF8E76363` | Door |  |  |  |
| `0xF924E35C` | Door |  |  |  |
| `0xF979CC5C` | Door |  |  |  |
| `0xFB4ACC02` | Door |  |  |  |
| `0xFC809399` | Door |  |  |  |
| `0xFDD448CF` | Door |  |  |  |
| `0xFE3C22C1` | Door |  |  |  |
| `0xFF668B7A` | Door |  |  |  |
