# Interiors

The 1,355 interiors of the map, with a point on the floor of each: [GetInteriorAtCoords](natives/INTERIOR/GetInteriorAtCoords.md) wants a point inside, so add a metre to the last number. The game loads an interior when the player comes near, and
[IsInteriorReady](natives/INTERIOR/IsInteriorReady.md) says so. Some stand in several places. "Sets" says how many sets of furniture, walls or things a script can put in: [interior-sets.md](interior-sets.md) has them all. "Layer" is the layer of the map the interior
comes with, to give to [RequestIpl](functions/RequestIpl.md) ([map-layers.md](map-layers.md)); empty, it is always there.

```lua
-- client: the interior where I am
local interior = GetInteriorAtCoords(GetEntityCoords(PlayerPedId()))
if interior ~= 0 then print(IsInteriorReady(interior)) end
```

## Shops and banks

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `DN11_CNV_1_F1A` | 247, convenience store, floor 1 | -896.9 105.7 11.0 | 1 | 4 | 10.3 11.9 3.6 | 3 |  |
| `NM08_CNV_1_GF` | 247, convenience store, ground floor | -422.3 1623.8 3.0 | 1 | 6 | 18.3 25.5 4.6 | 5 |  |
| `SB28B_CNV_1_GF` | 247, convenience store, ground floor | 1801.1 310.7 2.8 | 1 | 7 | 22.6 17.9 4.6 | 4 |  |
| `TW10_04_CNV_1_GF` | 247, convenience store, ground floor | -6361.7 3532.3 5.9 | 1 | 1 | 9.2 8.8 4.7 | 5 |  |
| `TW2_10_CNV_1_GF` | 247, convenience store, ground floor | -2223.0 -3187.8 9.1 | 1 | 7 | 17.2 27.6 5.0 | 5 |  |
| `FH_SHL01_PSY_1_GFA_BESPOKE` | 3rd Eye Psychic, ground floor | -5616.2 6785.5 14.8 | 1 | 3 | 8.7 10.9 2.7 | 1 |  |
| `TW5_06_HAR_1_GF` | A Better You, hair salon, ground floor | -1235.9 2901.8 10.4 | 1 | 3 | 14.7 14.1 4.6 | 2 |  |
| `NB17_BRG_1_GFA_BESPOKE` | A&L Surf Mart, beach goods shop, ground floor | 1942.3 1304.8 3.3 | 1 | 1 | 17.8 13.2 4.8 | 3 |  |
| `SB04_ELC_1_GF` | ACPC, electronics shop, ground floor | 1774.3 904.1 3.2 | 1 | 1 | 5.3 16.5 4.0 | 2 |  |
| `SN16_CLT_1_GF` | Aline's Thrift Store, clothes shop, ground floor | -1011.8 1425.4 3.7 | 1 | 1 | 15.5 11.6 5.7 | 4 |  |
| `DN05B_JWL_2_GFA` | All That Glitters, jeweller, ground floor | -300.5 94.3 2.4 | 1 | 3 | 8.0 12.0 4.6 | 3 |  |
| `INT_CLT_5_GFA` | Alpha Sports, clothes shop, ground floor | -659.4 -282.7 2.0 | 6 | 1 | 14.9 12.5 5.1 | 10 |  |
| `TW3_06_LQR_1_GFA` | Ambrosia Liquors, liquor store, ground floor | -3222.5 4252.8 27.4 | 1 | 7 | 10.4 22.1 5.2 | 1 |  |
| `DS23_HAR_1_GF` | Au Courant, hair salon, ground floor | -1198.4 -1747.7 3.0 | 1 | 1 | 5.1 9.9 4.6 | 1 |  |
| `SB53_ELC_1_GF` | Aural Expert, electronics shop, ground floor | 1572.6 519.7 2.5 | 1 | 1 | 5.3 12.0 3.4 | 2 |  |
| `TW10_05E_PWN_1_GFA` | Avery Pawn, pawn shop, ground floor | -6373.2 3845.0 16.7 | 1 | 4 | 8.9 16.1 4.0 | 5 |  |
| `SB15_JWL_1_GFA_BESPOKE` | Ayoka Jewelers, jeweller, ground floor | 1657.5 1349.3 2.0 | 1 | 3 | 11.8 19.6 6.2 | 5 |  |
| `DN34_BNK_1_BESPOKE` | Bank | -403.0 -500.3 2.6 | 1 | 1 | 42.1 51.8 8.6 | 2 |  |
| `DS17_BNK_1_BESPOKE` | Bank | -1125.2 -1455.7 2.0 | 1 | 6 | 44.1 33.1 10.4 |  |  |
| `TW10_01_CLT_1_GF` | Bargain World, clothes shop, ground floor | -6361.9 2774.5 11.4 | 1 | 2 | 7.7 23.1 4.6 | 6 |  |
| `KY24_HAR_1_GF` | Barnacle Beauties, hair salon, ground floor | -3203.5 -6686.0 2.1 | 1 | 1 | 5.2 9.0 3.6 | 1 |  |
| `TR_ABI02_GUN_1_GF_BESPOKE` | Barrage Gun Supply, gun shop, ground floor | -6416.0 -6343.5 1.7 | 1 | 1 | 15.0 10.5 4.7 | 6 |  |
| `SB14_CLT_1_GFA_BESPOKE` | Beach Please, clothes shop, ground floor | 1570.4 1303.8 2.1 | 1 | 1 | 6.9 8.9 4.6 | 2 |  |
| `TW5_06_ELC_1_GFA_BESPOKE` | Belville Electronics, electronics shop, ground floor | -1311.4 2901.8 10.4 | 1 | 1 | 14.9 10.5 4.6 | 2 |  |
| `SN06_ELC_1_GF` | Best Priced Electrics, electronics shop, ground floor | -932.2 1643.3 4.2 | 1 | 1 | 7.2 10.5 3.7 | 2 |  |
| `SB47_ELC_2_GFA_BESPOKE` | Beta Audio, electronics shop, ground floor | 1788.3 1308.1 2.9 | 1 | 1 | 9.7 16.3 4.8 | 2 |  |
| `TW3_05_GUN_1_GFA` | Biff's Gun Supply, gun shop, ground floor | -3298.2 4242.8 30.6 | 1 | 1 | 8.7 8.7 4.8 | 5 |  |
| `TW2_15_GUN_1_GF` | Big Shots, gun shop, ground floor | -2323.9 -3397.3 8.3 | 1 | 1 | 15.0 17.0 3.6 | 7 |  |
| `KY40_CLT_1_GFA_BESPOKE` | Billie's Gift Shop, clothes shop, ground floor | -2377.2 -5859.2 2.7 | 1 | 1 | 24.8 15.8 3.2 | 4 |  |
| `ID23D_GUN_1_GF` | Black Eagle, gun shop, ground floor | -2578.2 1371.8 7.6 | 1 | 3 | 17.7 17.3 7.6 | 6 |  |
| `SB03_TAT_1_GFA` | Black Spot Tattoo, tattoo parlour, ground floor | 1800.1 977.1 3.0 | 1 | 1 | 5.2 16.5 3.7 | 1 |  |
| `NM01B_JWL_1_GFA` | Blanc & Giroux, jeweller, ground floor | -286.7 2226.8 2.1 | 1 | 9 | 7.8 24.6 8.6 | 3 |  |
| `SN20_CNV_1_GF` | Blessed Market, convenience store, ground floor | -1100.4 1203.8 4.4 | 1 | 3 | 18.8 9.1 5.6 | 3 |  |
| `TW3_13_TAT_1_GFA` | Blood Sugar Tattoo, tattoo parlour, ground floor | -2742.0 4359.8 22.6 | 1 | 1 | 5.2 10.0 4.6 | 1 |  |
| `TW5_06_JWL_1_GFA` | Brilliant Cuts, jeweller, ground floor | -1224.4 2903.2 10.4 | 1 | 2 | 8.1 16.5 3.6 | 3 |  |
| `TW10_02C_JWL_1_GF` | Buck's Pawn Shop, jeweller, ground floor | -6426.2 3058.9 4.8 | 1 | 5 | 23.4 20.4 4.6 | 3 |  |
| `LO_DHL02_CNV_1_GFA_BESPOKE` | Bunch Farms, convenience store, ground floor | -4004.6 5720.8 89.6 | 1 | 1 | 15.0 10.5 6.7 | 1 |  |
| `NB20_JWL_1_GFA_BESPOKE` | Caliber Jewelry, jeweller, ground floor | 1535.8 2082.7 8.6 | 1 | 5 | 17.2 11.8 6.6 |  |  |
| `INT_SHO_3_GFA_BESPOKE` | Callus, shoe shop, ground floor | -210.7 2233.4 2.0 | 5 | 1 | 15.1 14.1 4.8 | 9 |  |
| `TW3_12_CNV_1_GFA` | Cane Grocery, convenience store, ground floor | -2788.6 4371.1 22.3 | 1 | 5 | 8.6 18.6 4.6 | 1 |  |
| `SB03_JWL_1_GFA` | Casa de Empeño, jeweller, ground floor | 1776.5 1019.3 3.6 | 1 | 3 | 6.4 13.6 3.7 | 3 |  |
| `TW10_05E_PAY_1_GFA` | Cash Flow Loans, payday loans, ground floor | -6407.5 3913.9 16.7 | 1 | 5 | 7.8 20.3 3.8 |  |  |
| `NM25_ELC_1_GF` | Cell Phone Zone, electronics shop, ground floor | -733.4 890.8 2.6 | 1 | 1 | 7.1 8.1 3.6 | 2 |  |
| `KY34_GUN_1_GFA` | Chuck's Tackle & Shot, gun shop, ground floor | -2142.8 -5532.0 4.0 | 1 | 1 | 17.7 10.9 4.9 | 7 |  |
| `NM05_HAR_1_GFA` | Clip & Fade, hair salon, ground floor | -290.2 1808.4 2.6 | 1 | 1 | 15.3 10.6 4.1 | 1 |  |
| `SB17_CLT_2_GF` | Coastal Souvenirs, clothes shop, ground floor | 1808.8 512.3 2.6 | 1 | 1 | 5.2 10.0 3.6 | 2 |  |
| `SB49_LQR_1_GF` | Corked Wine Bank, liquor store, ground floor | 1727.6 1015.2 3.8 | 1 | 3 | 6.1 17.0 3.6 | 1 |  |
| `NM02_JWL_2_GF` | Covgari, jeweller, ground floor | -310.9 2307.5 2.6 | 1 | 2 | 5.5 11.0 4.6 | 3 |  |
| `TW3_13_HAR_1_GFA` | Cpt. Starlings Barber, hair salon, ground floor | -2769.7 4337.7 22.2 | 1 | 1 | 6.9 16.5 4.1 | 1 |  |
| `NM25_TAT_1_GFA` | Cross My Heart, tattoo parlour, ground floor | -740.5 939.3 2.1 | 1 | 1 | 9.6 14.1 4.6 | 1 |  |
| `NM19_HAR_1_GFA` | Crosstown Cutz, hair salon, ground floor | -637.3 1194.0 2.0 | 1 | 1 | 7.0 15.1 4.7 | 1 |  |
| `TW10_03_CNV_1_GF` | Dale's Shopwell, convenience store, ground floor | -6331.0 3305.1 4.5 | 1 | 3 | 8.9 13.5 4.6 | 1 |  |
| `SB04_CLT_1_GF` | De'Luge Swimwear, clothes shop, ground floor | 1867.0 856.5 3.5 | 1 | 2 | 7.0 17.5 7.6 | 4 |  |
| `ID20_CNV_1_GFA` | Delgado & Sons, convenience store, ground floor | -1834.9 374.2 2.3 | 1 | 5 | 13.4 16.6 3.8 | 3 |  |
| `SS68_LQR_1_GFA_BESPOKE` | Discount Liquors, liquor store, ground floor | -1987.5 -2160.9 4.0 | 1 | 1 | 8.9 8.7 4.6 | 1 |  |
| `DN25_TAT_1_GF` | Dominion Ink, tattoo parlour, ground floor | -794.6 -296.0 2.1 | 1 | 1 | 7.2 12.4 8.6 | 1 |  |
| `DS23_JWL_1_GF` | Donovan Banks & Co., jeweller, ground floor | -1210.8 -1712.9 2.9 | 1 | 5 | 7.2 18.6 4.6 | 3 |  |
| `SN44_JWL_1_GF` | Dorado Pawn Shop, jeweller, ground floor | -1186.4 695.4 2.9 | 1 | 4 | 7.6 23.5 5.2 | 3 |  |
| `NM24_PWN_1_GF` | Down Town Pawn, pawn shop, ground floor | -777.1 900.9 2.1 | 1 | 5 | 10.6 25.3 3.7 | 3 |  |
| `NM04_CLT_3_GF` | Dr Froogal, clothes shop, ground floor | -382.8 1814.0 2.4 | 1 | 2 | 15.2 13.4 3.8 | 4 |  |
| `SN17_SHO_1_GF` | Drip Drops, shoe shop, ground floor | -1009.0 1489.9 3.5 | 1 | 2 | 5.9 15.9 4.7 | 7 |  |
| `TW5_07_BNK_1_GFA_BESPOKE` | Druthers State Bank, ground floor | -1393.3 2792.0 9.8 | 1 | 12 | 28.1 23.4 9.4 | 12 |  |
| `NM19_LQR_2_GF` | Dutch Courage, liquor store, ground floor | -661.9 1218.1 2.0 | 1 | 3 | 13.8 18.9 4.8 | 3 |  |
| `TW10_01_CNV_1_GF` | Eager Beaver, convenience store, ground floor | -6341.7 2744.6 11.6 | 1 | 5 | 14.9 25.0 4.2 | 1 |  |
| `SB47_ELC_1_GFA` | Easy Electronics, electronics shop, ground floor | 1834.0 1201.7 3.6 | 1 | 1 | 8.9 15.3 4.8 | 2 |  |
| `NM08_ELC_1_GFA` | Electric Boulevard, electronics shop, ground floor | -382.0 1563.2 2.1 | 1 | 5 | 7.5 22.5 4.6 | 6 |  |
| `NM04_TAT_1_GFA` | Electric Fang Tattoo, tattoo parlour, ground floor | -384.9 1833.3 2.2 | 1 | 1 | 7.3 10.5 4.6 | 5 |  |
| `DN25_ELC_1_GF` | Electronick, electronics shop, ground floor | -774.6 -281.4 2.1 | 1 | 1 | 6.2 6.4 4.6 | 2 |  |
| `LO_SLV02_CNV_1_GFA_BESPOKE` | Emerald Springs Store, convenience store, ground floor | -3998.1 2124.0 5.1 | 1 | 1 | 6.6 8.7 3.4 | 2 |  |
| `INT_CLT_4_GFA` | Endzone, clothes shop, ground floor | -170.1 -105.1 2.3 | 4 | 1 | 6.9 12.0 4.7 | 8 |  |
| `DN05_SHO_1_GFA_BESPOKE` | Eris, shoe shop, ground floor | -201.8 394.1 6.6 | 1 | 6 | 40.1 49.5 12.2 | 12 |  |
| `SS60_PWN_1_GF` | Ernesto's Pawn Shop, ground floor | -1658.4 -2077.6 4.1 | 1 | 3 | 9.5 12.0 4.7 | 3 |  |
| `SN27_HAR_1_GF` | Fabiola's Unisex Salon, hair salon, ground floor | -1214.1 1125.8 4.1 | 1 | 1 | 16.7 10.8 4.2 | 2 |  |
| `SS14_JWL_1_GF` | Fast Cash, jeweller, ground floor | -1185.7 226.9 0.6 | 1 | 5 | 7.1 27.6 5.9 | 5 |  |
| `INT_CLT_6_GFA` | Ferruccio Tucci, clothes shop, ground floor | -244.4 2211.8 2.0 | 5 | 1 | 8.8 13.7 4.6 | 5 |  |
| `DN20_BNK_1_BESPOKE` | Fleeca Bank | -725.5 -169.0 2.0 | 1 | 1 | 10.4 19.7 5.5 | 2 |  |
| `DS22_BNK_1_BESPOKE` | Fleeca Bank | -1273.9 -1693.4 3.0 | 1 | 3 | 19.9 18.9 4.8 | 4 |  |
| `SB32_BNK_1_BESPOKE` | Fleeca Bank | 1691.1 57.7 2.4 | 1 | 9 | 49.6 17.8 4.3 | 8 |  |
| `SS29_BNK_1_BESPOKE` | Fleeca Bank | -1724.2 -501.6 3.7 | 1 | 1 | 16.6 25.5 5.2 | 8 |  |
| `DN20_BNK_1_GF` | Fleeca Bank, ground floor | -722.8 -151.0 2.0 | 1 | 9 | 11.5 23.7 4.0 | 3 |  |
| `DS09_BNK_1_GF` | Fleeca Bank, ground floor | -942.0 -1096.1 1.6 | 1 | 12 | 18.4 31.0 4.6 | 7 |  |
| `DS22_BNK_1_GF` | Fleeca Bank, ground floor | -1286.3 -1687.2 3.0 | 1 | 9 | 21.4 16.3 4.0 | 3 |  |
| `KY44_BNK_1_GFA_BESPOKE` | Fleeca Bank, ground floor | -2692.6 -6144.8 3.9 | 1 | 4 | 11.6 16.6 4.6 | 6 |  |
| `NB23_BNK_1_GF` | Fleeca Bank, ground floor | 1509.1 1825.0 4.9 | 1 | 11 | 19.0 35.2 4.8 | 9 |  |
| `SB17_BNK_1_GF` | Fleeca Bank, ground floor | 1797.9 513.1 2.5 | 1 | 4 | 6.8 14.4 4.1 | 3 |  |
| `SS29_BNK_1_GF` | Fleeca Bank, ground floor | -1737.6 -497.8 3.7 | 1 | 10 | 23.6 19.1 4.0 | 7 |  |
| `KY40_SHO_2_GFA_BESPOKE` | Flip Flop House, shoe shop, ground floor | -2422.1 -5894.7 2.1 | 1 | 1 | 8.7 15.0 4.6 | 4 |  |
| `TW3_10_JWL_1_GFA` | Florence & Co, jeweller, ground floor | -2783.2 4566.6 22.8 | 1 | 1 | 9.4 14.5 3.7 | 3 |  |
| `NB_LEL02_MAL_1_GFA_BESPOKE` | Food Court, shopping centre, ground floor | -188.2 3995.4 5.6 | 1 | 3 | 42.6 47.8 17.9 | 38 |  |
| `TW10_05_TAT_1_GF` | Freedom Tattoo, tattoo parlour, ground floor | -6399.3 3630.7 7.5 | 1 | 1 | 6.5 7.6 2.8 | 1 |  |
| `SB17_HAR_1_GFA` | Gabriel Wexler, hair salon, ground floor | 1835.2 603.3 3.1 | 1 | 3 | 6.9 21.9 8.3 | 4 |  |
| `TW10_05E_ELC_1_GFA` | Game Horde, electronics shop, ground floor | -6368.0 3879.7 16.7 | 1 | 1 | 5.1 10.0 3.6 | 2 |  |
| `TW10_09B_GUN_1_GFA_BESPOKE` | Gellhorn Outfitters, gun shop, ground floor | -6745.4 4034.6 2.8 | 1 | 1 | 15.3 9.5 3.6 | 7 |  |
| `TW4_19_BNK_1_GFA_BESPOKE` | Gibson Brothers Bank, ground floor | -6935.3 278.6 13.3 | 1 | 10 | 10.0 26.2 9.7 | 7 |  |
| `SB15_CLT_1_GF` | Gifts A GoGo, clothes shop, ground floor | 1688.3 1249.9 3.0 | 1 | 1 | 5.2 9.9 3.7 | 2 |  |
| `ID24_GUN_1_GFA_BESPOKE` | Griffin Range, gun shop, ground floor | -2320.8 1246.0 5.2 | 1 | 1 | 14.7 6.7 5.0 | 5 |  |
| `TW7_19_GUN_1_GF` | Guns Aplenty!, gun shop, ground floor | -4836.2 -3368.3 2.2 | 1 | 1 | 5.1 7.6 4.7 | 5 |  |
| `TW4_25_HAR_1_GF` | Hair By Clair, hair salon, ground floor | -6942.2 174.7 13.3 | 1 | 3 | 12.9 21.0 4.7 | 2 |  |
| `TW2_24_PWN_1_GFA` | Hamlet Pawn Shop, ground floor | -2546.2 -3623.8 8.3 | 1 | 1 | 7.3 7.5 3.8 | 3 |  |
| `TW2_21_CLT_1_GFA` | Hamlet Thrift, clothes shop, ground floor | -2612.8 -3591.5 8.2 | 1 | 1 | 8.2 16.1 4.7 | 4 |  |
| `TW2_05_GUN_1_GF` | Hamlet Traders, gun shop, ground floor | -2573.6 -3050.7 10.2 | 1 | 1 | 5.2 6.1 4.6 | 2 |  |
| `SS10_TAT_1_GFA` | Hyper Ink, tattoo parlour, ground floor | -1362.1 407.0 1.3 | 1 | 4 | 9.4 19.5 4.6 | 1 |  |
| `DN21_JWL_1_GF` | ICEGEM, jeweller, ground floor | -621.9 -168.8 2.5 | 1 | 6 | 16.3 32.6 4.6 | 3 |  |
| `SN27_TAT_1_GF` | Inkomplete Tattoo, tattoo parlour, ground floor | -1184.7 1120.4 4.4 | 1 | 5 | 11.3 26.5 4.7 | 1 |  |
| `NM05_GUN_1_GF` | Iron & Oak, gun shop, ground floor | -266.5 1833.9 2.6 | 1 | 1 | 24.9 23.1 5.5 | 5 |  |
| `KY32B_CHA_1_GFA_BESPOKE` | Island Dreams, fishing charter, ground floor | -2005.6 -5708.3 1.2 | 1 | 4 | 13.7 7.4 3.8 | 7 |  |
| `ID17_GUN_1_GF` | Jackson Firearms, gun shop, ground floor | -1719.3 423.8 3.0 | 1 | 1 | 17.6 15.1 3.7 | 5 |  |
| `TW7_08_CNV_1_GF` | Jim's Mini Mart, convenience store, ground floor | -5143.2 -3188.8 2.5 | 1 | 3 | 12.0 12.2 4.3 | 1 |  |
| `SS67_JWL_1_GF` | Joyeria Empeños, jeweller, ground floor | -1763.7 -2215.7 4.3 | 1 | 3 | 10.3 14.2 4.7 | 4 |  |
| `KY33_CLT_1_GFA` | Key Lento Kahuna, clothes shop, ground floor | -2168.2 -5764.8 3.9 | 1 | 1 | 18.0 12.8 4.6 | 5 |  |
| `KY46_CNV_1_GF` | Key Lento Mini-Mart, convenience store, ground floor | -2804.7 -6301.0 3.4 | 1 | 4 | 24.0 17.0 4.6 | 4 |  |
| `NB_LEL02_JWL_4_GFA_BESPOKE` | Kowalski, jeweller, ground floor | -202.2 4067.1 5.6 | 1 | 4 | 9.7 22.8 4.6 | 3 |  |
| `TW2_23_HAR_1_GFA` | Kurt's Barber Shop, hair salon, ground floor | -2571.6 -3550.3 8.3 | 1 | 1 | 7.2 10.5 3.6 | 1 |  |
| `TW7_16_HAR_1_GF` | L. S. Hair & Beauty, hair salon, ground floor | -4949.3 -3352.6 2.8 | 1 | 1 | 8.8 8.9 4.7 | 1 |  |
| `SB03_LAU_1_GFA` | Lagoon, laundrette, ground floor | 1839.2 1054.2 4.1 | 1 | 1 | 4.2 7.5 4.0 |  |  |
| `SB47_CLT_3_GFA_BESPOKE` | Larry's Lagoon, clothes shop, ground floor | 1834.1 1302.8 3.1 | 1 | 1 | 22.9 19.7 5.5 | 4 |  |
| `TW2_14_TAT_1_GFA` | Layin' Ink, tattoo parlour, ground floor | -2555.0 -3441.9 8.5 | 1 | 1 | 5.2 12.5 4.6 | 1 |  |
| `SB27_JWL_2_F1A` | Legendary Jewelry, jeweller, floor 1 | 1563.7 228.9 8.0 | 1 | 3 | 5.3 12.3 3.7 | 3 |  |
| `KY24_CLT_1_GFA_BESPOKE` | Leroy's, clothes shop, ground floor | -3167.9 -6659.6 2.3 | 1 | 1 | 9.1 8.7 4.6 | 2 |  |
| `SS33_LQR_1_GFA` | Liquor Store, ground floor | -1300.2 -403.2 2.3 | 1 | 1 | 5.5 6.1 3.7 | 1 |  |
| `SS21_CLT_1_GFA` | Little Cuba Souvenirs, clothes shop, ground floor | -1217.3 17.6 0.1 | 1 | 1 | 8.9 8.7 4.6 | 2 |  |
| `DN27_BNK_1_BESPOKE` | Lombank | -592.7 -299.4 2.4 | 1 | 2 | 19.4 26.2 5.2 | 10 |  |
| `SB31_BNK_1_BESPOKE` | Lombank | 1639.8 33.4 2.2 | 1 | 1 | 27.5 18.5 6.1 | 9 |  |
| `DS17_BNK_1_F2` | Lombank, floor 2 | -1111.3 -1457.3 84.5 | 1 | 3 | 8.6 11.0 10.0 |  |  |
| `DN27_BNK_1_GF` | Lombank, ground floor | -614.7 -290.0 2.4 | 1 | 10 | 17.3 28.5 4.3 | 4 |  |
| `DS26_BNK_1_GF` | Lombank, ground floor | -1323.6 -1797.1 3.0 | 1 | 5 | 13.9 18.2 5.0 | 6 |  |
| `INT_BNK_1_GFA_BESPOKE` | Lombank, ground floor | -358.6 1612.6 1.9 | 2 | 4 | 19.8 21.4 5.8 | 19 |  |
| `SB31_BNK_1_GF` | Lombank, ground floor | 1614.0 34.1 2.0 | 1 | 12 | 28.1 23.0 5.9 | 8 |  |
| `SB47_BNK_1_GF` | Lombank, ground floor | 1752.0 1306.9 2.9 | 1 | 8 | 31.7 22.1 4.2 | 14 |  |
| `MA_MAR05_CLT_1_GFA_BESPOKE` | Lost Mines Souvenirs, clothes shop, ground floor | -6257.1 -696.1 6.8 | 1 | 1 | 14.9 12.4 2.9 | 5 |  |
| `INT_CLT_2_GFA` | MID, clothes shop, ground floor | 1636.3 229.6 14.0 | 2 | 1 | 14.7 16.9 5.2 | 7 |  |
| `SB47_CLT_1_GFA_BESPOKE` | MID, clothes shop, ground floor | 1784.3 1363.0 3.0 | 1 | 1 | 31.0 24.1 6.6 | 6 |  |
| `NB57_JWL_1_GF` | Marshal's, jeweller, ground floor | 1957.9 1346.4 3.3 | 1 | 2 | 5.6 15.0 4.6 | 3 |  |
| `SS21_GUN_1_GFA` | Martez Empeños, gun shop, ground floor | -1217.8 130.5 0.1 | 1 | 1 | 5.6 10.5 3.8 | 5 |  |
| `KY50_ACC_1_GFA_BESPOKE` | Moonstone Boutique, accessories shop, ground floor | -2953.4 -6370.3 2.1 | 1 | 2 | 9.9 10.5 4.7 | 6 |  |
| `NM21_LAU_1_GFA` | New Avalon Apts, laundrette, ground floor | -653.7 1117.7 2.2 | 1 | 1 | 4.2 7.5 4.0 |  |  |
| `KY44_CLT_1_GF` | Nifty Threads, clothes shop, ground floor | -2682.7 -6111.7 3.7 | 1 | 1 | 7.0 15.0 3.6 | 4 |  |
| `INT_CLT_7_GFA` | Nola, clothes shop, ground floor | -1309.4 -1641.4 7.2 | 5 | 1 | 7.0 13.0 4.6 | 14 |  |
| `SB21_LQR_1_GF` | Ocean Beach Liquor, liquor store, ground floor | 1677.2 392.0 2.3 | 1 | 6 | 9.0 34.2 5.0 | 3 |  |
| `KY23_LQR_1_GF` | One Stop Liquor, liquor store, ground floor | -3097.8 -6515.8 3.4 | 1 | 2 | 5.6 15.4 4.6 | 1 |  |
| `SB47_LQR_1_GFA` | One Stop Liquor, liquor store, ground floor | 1776.8 1388.8 3.0 | 1 | 1 | 8.9 12.7 4.8 | 1 |  |
| `NM01B_HAR_1_GFA` | Onyx Salon, hair salon, ground floor | -169.9 2185.5 2.2 | 1 | 1 | 8.8 8.7 3.9 | 2 |  |
| `NB15B_HAR_1_GF` | Oomph!, hair salon, ground floor | 1905.6 1617.7 4.5 | 1 | 1 | 9.0 14.3 4.6 | 2 |  |
| `SN20_LQR_1_GF` | Palmis Liquor, liquor store, ground floor | -1070.2 1265.5 4.2 | 1 | 3 | 11.6 14.0 3.7 | 3 |  |
| `NM36_GUN_1_GF` | Pawn & Gun, gun shop, ground floor | -758.3 652.8 2.1 | 1 | 1 | 5.2 6.0 4.6 |  |  |
| `TW10_04B_GUN_1_GF` | Pawn & Gun, gun shop, ground floor | -6346.8 3364.8 4.9 | 1 | 1 | 15.0 10.6 4.8 | 5 |  |
| `SS31_PWN_1_GF` | Pawn City, pawn shop, ground floor | -1453.2 -590.1 2.2 | 1 | 5 | 12.4 25.3 4.7 | 4 |  |
| `SN08_JWL_1_GF` | Pawn Stash, jeweller, ground floor | -622.3 1661.3 2.2 | 1 | 3 | 8.0 9.0 4.6 | 3 |  |
| `SS10_PAY_1_F1A_BESPOKE` | Payday Loans Store, floor 1 | -1296.7 448.1 5.4 | 1 | 3 | 18.6 12.0 4.3 | 2 |  |
| `SN29_PAY_1_GF` | Payday Loans Store, ground floor | -1160.6 1007.5 5.8 | 1 | 3 | 6.5 11.4 4.6 | 1 |  |
| `SS10_PAY_1_GFA` | Payday Loans Store, ground floor | -1291.4 449.0 1.4 | 1 | 5 | 14.1 11.8 7.0 |  |  |
| `SS60_PAY_1_GFA` | Payday Loans Store, ground floor | -1658.2 -2045.5 4.0 | 1 | 6 | 15.8 8.7 4.6 |  |  |
| `TW2_09_PAY_1_GFA` | Payday Loans Store, ground floor | -2230.1 -3262.3 9.4 | 1 | 4 | 9.1 14.4 4.7 |  |  |
| `DN05B_JWL_1_GFA` | Peacock, jeweller, ground floor | -300.8 171.5 2.4 | 1 | 3 | 7.9 11.2 4.6 | 3 |  |
| `TW10_03_HAR_1_GF` | Pearl Hair Salon, ground floor | -6329.3 3282.1 4.5 | 1 | 3 | 9.4 14.4 3.8 | 5 |  |
| `SS72_GUN_1_GF` | Phil's Ammu-Nation, gun shop, ground floor | -1794.3 -2458.4 4.0 | 1 | 1 | 15.0 30.6 7.3 | 8 |  |
| `DS09_JWL_1_F1A` | Plush, jeweller, floor 1 | -918.6 -1042.7 6.7 | 1 | 1 | 6.1 10.2 4.6 | 3 |  |
| `INT_SHO_1_GFA_BESPOKE` | Podium Sports, shoe shop, ground floor | -325.9 117.3 7.4 | 2 | 1 | 6.9 15.1 4.6 | 4 |  |
| `INT_SHO_2_GFA_BESPOKE` | Podium Sports, shoe shop, ground floor | 1459.0 1287.4 2.2 | 4 | 1 | 14.8 11.1 4.6 | 8 |  |
| `TW7_18_CNV_1_GF` | Poppers Convenience, convenience store, ground floor | -4929.9 -3428.4 2.1 | 1 | 4 | 19.5 10.8 4.8 | 3 |  |
| `SB15_GUN_1_GF` | Prestige Firearms, gun shop, ground floor | 1674.7 1370.3 2.5 | 1 | 2 | 15.4 18.6 6.6 | 5 |  |
| `KY49_PSY_1_GFA_BESPOKE` | Psychic Fortune Teller, ground floor | -2954.5 -6517.1 3.4 | 1 | 2 | 5.9 12.4 3.8 |  |  |
| `TW2_24_PAY_1_GF` | Quick Buck Loans, payday loans, ground floor | -2548.3 -3641.7 8.3 | 1 | 2 | 6.4 10.5 3.9 | 1 |  |
| `SN08_PAY_1_GF` | Quick Buck, payday loans, ground floor | -621.1 1636.1 2.2 | 1 | 3 | 7.5 10.0 4.6 |  |  |
| `DN25_CNV_1_GF` | Quick Picks Mini Mart, convenience store, ground floor | -793.9 -278.0 2.1 | 1 | 3 | 7.3 11.1 4.6 | 1 |  |
| `DN09_GUN_1_GF` | Quickscope, gun shop, ground floor | -655.3 216.8 2.6 | 1 | 1 | 14.9 12.3 4.6 | 5 |  |
| `FH_SHL04_GUN_1_GFA_BESPOKE` | R. Willis Jr. Supplies, gun shop, ground floor | -3162.5 6957.9 138.7 | 1 | 1 | 12.0 8.8 6.2 | 5 |  |
| `TW2_06_CNV_1_GF` | Ramon's Groceries, convenience store, ground floor | -2589.4 -3289.1 8.6 | 1 | 3 | 15.0 14.4 5.7 | 3 |  |
| `MA_MAR05_GUN_1_GFA` | Richardson Hunting, gun shop, ground floor | -5566.5 -1448.4 39.5 | 1 | 1 | 7.1 10.8 4.0 | 5 |  |
| `DN20_JWL_1_GF` | Richardson Jewelry, jeweller, ground floor | -690.4 -99.7 2.0 | 1 | 3 | 7.6 30.8 4.6 | 3 |  |
| `SN37_CNV_1_GF` | Rico's Convenience Store, ground floor | -1288.9 797.9 4.5 | 1 | 4 | 20.6 9.7 4.6 | 3 |  |
| `TW2_12_CNV_1_GFA_BESPOKE` | Righto Cash & Carry, convenience store, ground floor | -2754.2 -3356.7 3.5 | 1 | 5 | 14.9 24.9 4.7 | 2 |  |
| `SB11_JWL_1_GF` | Rococo Rich, jeweller, ground floor | 1766.8 665.1 3.3 | 1 | 3 | 12.1 19.7 3.7 | 3 |  |
| `LO_SHC01_GUN_1_GFA` | Rodgers Ranch, gun shop, ground floor | -5967.9 4544.6 9.7 | 1 | 1 | 12.0 9.3 4.5 | 5 |  |
| `NM02_JWL_1_GF` | Roval Jewelry, jeweller, ground floor | -334.5 2263.2 2.0 | 1 | 4 | 9.7 22.7 4.6 | 3 |  |
| `SN37_HAR_1_GF` | Salon Belle, hair salon, ground floor | -1306.6 810.9 5.5 | 1 | 1 | 5.3 6.0 3.3 | 2 |  |
| `SS24_HAR_1_GFA` | Salon Pérez, hair salon, ground floor | -1053.5 149.5 2.2 | 1 | 1 | 5.1 9.9 3.6 | 1 |  |
| `TW2_14_HAR_1_GF` | Sara's Unisex Salon, hair salon, ground floor | -2562.0 -3403.5 8.7 | 1 | 1 | 9.0 8.8 3.8 | 2 |  |
| `TW10_05B_CLT_1_GF` | Sarena's Bargain Store, clothes shop, ground floor | -6536.1 3608.6 4.0 | 1 | 1 | 18.1 13.0 4.6 | 3 |  |
| `DN34_BNK_1_RT2` | ShoreFront HQ, bank, roof | -409.7 -499.2 147.3 | 1 | 1 | 5.7 13.6 4.0 |  |  |
| `SB47_BNK_2_BESPOKE` | ShoreFront, bank | 1779.0 1154.2 3.1 | 1 | 4 | 24.7 20.1 4.9 | 5 |  |
| `SB27_BNK_1_F1A` | ShoreFront, bank, floor 1 | 1622.4 237.0 8.0 | 1 | 2 | 5.9 12.5 3.7 | 2 |  |
| `DN25_BNK_1_GF` | ShoreFront, bank, ground floor | -766.5 -226.9 2.1 | 1 | 2 | 5.4 12.5 4.8 | 1 |  |
| `SB47_BNK_2_GF` | ShoreFront, bank, ground floor | 1780.4 1165.7 3.1 | 1 | 10 | 22.6 24.9 4.1 | 7 |  |
| `SN36_BNK_1_GF` | ShoreFront, bank, ground floor | -1356.7 808.4 3.7 | 1 | 6 | 18.7 12.0 4.2 | 5 |  |
| `TW3_12_BNK_1_GFA` | ShoreFront, bank, ground floor | -2765.1 4378.4 22.3 | 1 | 2 | 6.8 13.2 4.6 | 1 |  |
| `TW7_12_BNK_1_GF` | ShoreFront, bank, ground floor | -5057.5 -3277.0 2.2 | 1 | 9 | 14.8 12.8 4.6 | 6 |  |
| `DN11_ELC_1_GF` | Simply Sound, electronics shop, ground floor | -857.4 104.2 2.0 | 1 | 2 | 8.9 13.4 3.6 | 2 |  |
| `DS13_BNK_1_BESPOKE` | Sinfrontera Bank | -965.0 -1240.8 4.6 | 1 | 23 | 40.7 46.0 13.3 | 30 |  |
| `DS13_BNK_1_GF` | Sinfrontera Bank, ground floor | -962.9 -1225.6 -2.1 | 1 | 28 | 34.7 50.8 49.9 | 19 |  |
| `DS13_BNK_1_RFA` | Sinfrontera Bank, roof | -978.5 -1237.7 44.6 | 1 | 1 | 7.0 11.1 4.1 |  |  |
| `NM02_RET_1_GFA_BESPOKE` | Sipster, shop, ground floor | -321.6 2284.1 2.1 | 1 | 5 | 23.1 18.5 3.3 |  |  |
| `SB27_MAL_1_BESPOKE` | Sixth & Harper, shopping centre | 1601.4 230.6 1.8 | 1 | 12 | 85.6 129.9 27.9 | 37 |  |
| `NB_LEL02_JWL_3_GFA_BESPOKE` | Skala, jeweller, ground floor | -132.3 3971.7 5.6 | 1 | 6 | 16.6 27.6 5.0 | 3 |  |
| `INT_CLT_3_GFA` | Slinger, clothes shop, ground floor | -761.7 -283.8 2.1 | 6 | 1 | 5.3 7.4 4.6 | 7 |  |
| `NM05_CLT_1_GFA_BESPOKE` | Stock 305, clothes shop, ground floor | -343.5 1773.7 2.0 | 1 | 1 | 12.3 12.0 4.9 | 4 |  |
| `DN15B_CLT_1_GF` | Suburban, clothes shop, ground floor | -546.1 -37.5 2.1 | 1 | 1 | 15.0 11.3 4.8 | 4 |  |
| `SS11B_ELC_1_GFA` | Super Friki Inc., electronics shop, ground floor | -1249.7 283.4 -0.0 | 1 | 1 | 5.6 17.3 3.6 | 2 |  |
| `LO_SPL06_GUN_1_GFA_BESPOKE` | Tactical Outlet Guns, gun shop, ground floor | -2016.0 2817.2 22.3 | 1 | 1 | 15.0 9.4 3.6 | 5 |  |
| `DS02_ELC_1_GFA` | Tech Point, electronics shop, ground floor | -688.8 -832.5 2.3 | 1 | 1 | 14.9 10.5 4.6 | 2 |  |
| `SB13_ELC_1_GFA_BESPOKE` | Tech Point, electronics shop, ground floor | 1449.8 1322.2 2.0 | 1 | 1 | 15.0 10.6 5.0 | 2 |  |
| `DN05B_CLT_10_GFA` | Telegraphe, clothes shop, ground floor | -322.2 156.0 7.4 | 1 | 3 | 8.4 11.4 4.6 | 2 |  |
| `DS11_GUN_1_GFA` | Tequesta Guns, gun shop, ground floor | -1178.7 -1194.7 2.1 | 1 | 1 | 9.0 8.4 4.6 | 5 |  |
| `KY34_TAT_1_GFA` | The Inked Mermaid, tattoo parlour, ground floor | -2122.9 -5478.2 4.1 | 1 | 6 | 8.1 25.7 4.7 | 1 |  |
| `KY24_JWL_1_GFA` | The Siren's Chest, jeweller, ground floor | -3174.4 -6665.4 2.3 | 1 | 1 | 7.5 11.2 4.4 | 3 |  |
| `INT_CLT_1_GFA` | This / That, clothes shop, ground floor | -233.0 2314.3 2.2 | 4 | 1 | 14.7 16.7 4.6 | 8 |  |
| `KY42_LQR_1_GFA` | Three Sheets Liquor, liquor store, ground floor | -2476.4 -5972.1 3.4 | 1 | 4 | 13.6 17.5 4.2 | 4 |  |
| `TW7_19_JWL_1_GFA` | Timeless Peculiars, jeweller, ground floor | -4875.4 -3422.3 2.5 | 1 | 5 | 8.7 14.2 4.1 | 3 |  |
| `NB_NRB01_CNV_1_GFA_BESPOKE` | Trotman's, convenience store, ground floor | -1124.1 6476.2 30.5 | 1 | 3 | 9.1 18.0 3.5 | 3 |  |
| `LO_ORC01_CNV_1_GFA_BESPOKE` | Tucker's Citrus Farms, convenience store, ground floor | -3762.2 2952.7 29.1 | 1 | 1 | 17.7 18.4 6.8 | 2 |  |
| `SN15_TAT_1_GF` | Twa Ponya Tattoo, tattoo parlour, ground floor | -1058.8 1395.2 3.7 | 1 | 3 | 5.7 14.9 3.7 | 1 |  |
| `DS05_LQR_1_GFA` | Uncle Jack's Liquor, liquor store, ground floor | -824.8 -969.2 1.8 | 1 | 1 | 10.1 8.9 4.6 | 1 |  |
| `NM17_LQR_1_GFA` | Uncle Jack's Liquor, liquor store, ground floor | -386.4 1282.3 2.1 | 1 | 4 | 24.6 28.3 3.8 | 1 |  |
| `TW10_05E_LQR_1_GF` | Uncle Jack's Liquor, liquor store, ground floor | -6371.4 3861.2 16.7 | 1 | 7 | 15.8 41.6 5.2 | 4 |  |
| `NM19_CLT_1_GFA_BESPOKE` | Urban Legendz, clothes shop, ground floor | -647.3 1179.6 2.2 | 1 | 1 | 5.7 9.2 4.0 | 6 |  |
| `SN17_CNV_1_GF` | Vetiver Minimarket, convenience store, ground floor | -1007.7 1540.9 3.6 | 1 | 8 | 17.3 19.8 5.1 | 2 |  |
| `SS41_GUN_1_GF` | Vice City Firearms, gun shop, ground floor | -1365.1 -597.1 2.5 | 1 | 1 | 15.3 10.0 3.6 | 5 |  |
| `SN45_GUN_1_GF` | Vice City Gun & Pawn, gun shop, ground floor | -1251.5 641.9 2.2 | 1 | 1 | 9.4 9.0 3.6 | 3 |  |
| `NM19_PWN_1_GF` | Vice City Pawn, pawn shop, ground floor | -669.3 1173.7 2.3 | 1 | 4 | 21.7 9.7 4.6 | 3 |  |
| `DN11_MAL_1_GFA_BESPOKE` | Vice Civic Center, shopping centre, ground floor | -876.0 86.6 2.0 | 1 | 14 | 74.8 64.1 25.8 | 24 |  |
| `TW4_21_JWL_1_GFA` | Victoria Lee Jeweler, jeweller, ground floor | -6836.0 224.7 12.7 | 1 | 5 | 13.1 25.3 5.2 | 3 |  |
| `DN05C_CLT_1_GFA_BESPOKE` | Washed Ashore, clothes shop, ground floor | -210.8 -64.3 2.4 | 1 | 1 | 6.9 7.5 4.6 | 2 |  |
| `SB47_CLT_4_GFA_BESPOKE` | Waves, clothes shop, ground floor | 1838.8 1358.0 3.1 | 1 | 1 | 13.8 18.6 5.5 | 4 |  |
| `INT_SHO_4_GFA_BESPOKE` | We Have Shoes, shoe shop, ground floor | -325.9 243.9 7.4 | 4 | 1 | 7.1 15.1 4.7 | 9 |  |
| `TW10_05E_SHO_1_GFA` | We Have Shoes, shoe shop, ground floor | -6370.5 3890.2 16.7 | 1 | 4 | 9.2 26.5 4.7 | 5 |  |
| `DS27_CNV_1_GFA` | Wells Rosa, convenience store, ground floor | -1266.2 -1771.8 3.0 | 1 | 1 | 7.1 10.5 3.6 | 1 |  |
| `SN27_JWL_1_GF` | White Sand Pawn, jeweller, ground floor | -1165.3 1109.3 4.3 | 1 | 4 | 7.8 20.3 5.0 | 3 |  |
| `KY50_CLT_2_BESPOKE` | Wonder Whale, clothes shop | -2941.1 -6399.3 3.2 | 1 | 1 | 15.9 14.8 5.5 | 5 |  |
| `TW4_30_GUN_1_GFA` | Woodhatch, gun shop, ground floor | -6762.2 -98.5 6.9 | 1 | 1 | 15.6 14.1 4.7 | 5 |  |
| `NM24_CNV_1_GF` | XYZ Market, convenience store, ground floor | -780.8 986.6 2.1 | 1 | 6 | 15.0 19.7 4.0 | 3 |  |
| `SN05_LQR_1_GF` | Zak's Liquor, liquor store, ground floor | -752.7 1783.1 3.5 | 1 | 3 | 12.6 12.1 4.6 | 1 |  |
| `TW2_05_ELC_1_GFA` | Zekes Gadgets, electronics shop, ground floor | -2595.9 -3169.8 8.1 | 1 | 1 | 5.2 6.6 3.6 | 2 |  |
| `SN15_GUN_1_GF` | Zenon's Pawn Shop, gun shop, ground floor | -1125.1 1324.3 4.5 | 1 | 1 | 14.9 10.5 4.0 | 5 |  |
| `SB33_CNV_1_GF` | ¡Superprecios! Market, convenience store, ground floor | 1800.4 43.3 2.5 | 1 | 3 | 12.4 18.6 4.7 | 1 |  |

## Cafés and food

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `INT_FFD_4_GFA_BESPOKE` | Burger Shot Counter, fast food, ground floor | -284.2 171.6 2.4 | 2 | 1 | 5.7 4.7 3.6 | 2 |  |
| `SB28_FFD_1_GF` | Burger Shot, fast food, ground floor | 1720.6 187.6 2.1 | 1 | 5 | 22.0 24.8 10.0 | 7 |  |
| `INT_DEL_10_GFA_BESPOKE` | Café or deli, ground floor | -1249.0 -1613.8 7.1 | 4 | 1 | 8.9 13.6 4.6 | 15 |  |
| `INT_DEL_11_GFA_BESPOKE` | Café or deli, ground floor | -601.3 674.1 2.2 | 3 | 1 | 6.1 6.8 4.6 | 5 |  |
| `INT_DEL_12_GFA_BESPOKE` | Café or deli, ground floor | 1729.0 1052.4 3.8 | 2 | 1 | 5.5 6.8 4.6 | 6 |  |
| `INT_DEL_13_GFA_BESPOKE` | Café or deli, ground floor | 1761.4 746.3 2.1 | 3 | 1 | 7.4 12.3 4.8 | 13 |  |
| `INT_DEL_14_GFA_BESPOKE` | Café or deli, ground floor | -769.1 -564.0 2.2 | 5 | 1 | 7.2 12.0 4.8 | 17 |  |
| `INT_DEL_15_GFA_BESPOKE` | Café or deli, ground floor | -206.6 -93.0 7.3 | 5 | 1 | 6.9 12.1 4.6 | 15 |  |
| `INT_DEL_16_GFA_BESPOKE` | Café or deli, ground floor | -987.8 -1012.2 1.7 | 3 | 1 | 8.7 13.5 4.6 | 9 |  |
| `INT_DEL_17_GFA_BESPOKE` | Café or deli, ground floor | 1704.7 1127.7 3.4 | 2 | 1 | 7.1 12.1 4.6 | 11 |  |
| `INT_DEL_18_GFA_BESPOKE` | Café or deli, ground floor | -1165.0 -1185.4 2.0 | 2 | 1 | 8.8 13.5 4.6 | 8 |  |
| `INT_DEL_19_GFA_BESPOKE` | Café or deli, ground floor | -941.2 1315.3 2.8 | 2 | 1 | 7.0 12.2 4.7 | 8 |  |
| `INT_DEL_1_GFA_BESPOKE` | Café or deli, ground floor | -334.0 231.2 2.4 | 3 | 1 | 5.2 6.1 4.6 | 7 |  |
| `INT_DEL_20_GFA_BESPOKE` | Café or deli, ground floor | 1700.4 1252.4 3.6 | 3 | 1 | 9.2 13.6 5.1 | 11 |  |
| `INT_DEL_21_GFA_BESPOKE` | Café or deli, ground floor | -1218.9 26.2 0.1 | 2 | 1 | 7.6 12.3 4.8 | 9 |  |
| `INT_DEL_26_GFA_BESPOKE` | Café or deli, ground floor | 1932.4 -7046.5 71.1 | 1 | 1 | 15.8 16.5 5.0 |  | `0x10fbfa4114346e18` |
| `INT_DEL_2_GFA_BESPOKE` | Café or deli, ground floor | -721.8 -213.0 2.1 | 2 | 1 | 7.3 12.6 4.6 | 4 |  |
| `INT_DEL_3_GFA_BESPOKE` | Café or deli, ground floor | -897.0 106.1 2.0 | 2 | 1 | 8.7 13.6 4.8 | 7 |  |
| `INT_DEL_4_GFA_BESPOKE` | Café or deli, ground floor | -817.0 -243.3 1.7 | 6 | 1 | 5.3 8.0 4.6 | 20 |  |
| `INT_DEL_5_GFA_BESPOKE` | Café or deli, ground floor | -538.2 -445.9 3.6 | 2 | 1 | 8.7 13.6 4.6 | 8 |  |
| `INT_DEL_6_GFA_BESPOKE` | Café or deli, ground floor | -294.1 163.6 7.3 | 4 | 1 | 7.3 13.2 4.6 | 12 |  |
| `INT_DEL_7_GFA_BESPOKE` | Café or deli, ground floor | -294.3 117.3 7.3 | 6 | 1 | 7.8 12.1 4.8 | 19 |  |
| `INT_DEL_8_GFA_BESPOKE` | Café or deli, ground floor | -900.8 -1091.3 6.7 | 5 | 1 | 5.2 6.0 4.6 | 12 |  |
| `INT_DEL_9_GFA_BESPOKE` | Café or deli, ground floor | -294.0 156.1 7.0 | 6 | 1 | 7.2 12.3 4.6 | 23 |  |
| `DN05B_FFD_1_GFA` | Chacey's Counter, fast food, ground floor | -284.2 282.7 2.4 | 1 | 1 | 5.7 4.7 3.7 | 1 |  |
| `SB27_FFD_2_GFA` | Chacey's Counter, fast food, ground floor | 1589.2 297.6 2.1 | 1 | 1 | 5.7 4.7 3.7 | 1 |  |
| `INT_FFD_3_GFA_BESPOKE` | Chacey's, fast food, ground floor | -2309.5 158.7 2.4 | 2 | 1 | 2.7 3.4 3.1 | 1 |  |
| `SS01_FFD_1_GF` | Chacey's, fast food, ground floor | -2320.1 158.8 2.4 | 1 | 4 | 15.3 18.0 4.7 | 8 |  |
| `SS72_FFD_2_GF` | Chacey's, fast food, ground floor | -1769.9 -2504.3 4.0 | 1 | 4 | 15.3 18.0 4.7 | 9 |  |
| `INT_DEL_23_GFA_BESPOKE` | Chang Thai & Sushi, café or deli, ground floor | -6701.4 -116.6 6.8 | 1 | 1 | 5.9 7.0 3.6 | 1 |  |
| `INT_DEL_25_GFA_BESPOKE` | Chido!, café or deli, ground floor | -263.2 1788.3 2.3 | 2 | 1 | 8.8 13.5 4.7 | 5 |  |
| `INT_FFD_1_GFA_BESPOKE` | Fast food, ground floor | -1328.8 511.7 1.8 | 3 | 1 | 2.7 3.4 3.1 | 1 |  |
| `INT_FFD_2_GFA_BESPOKE` | Fast food, ground floor | -1264.0 -798.4 2.6 | 3 | 1 | 2.7 3.4 3.1 | 1 |  |
| `DS11_FFD_1_GF` | Frank's Waffles, fast food, ground floor | -1210.3 -1216.9 2.0 | 1 | 4 | 14.9 18.2 4.7 | 13 |  |
| `INT_DEL_24_GFA_BESPOKE` | Gator Shack, café or deli, ground floor | -5558.1 -1453.5 39.5 | 1 | 1 | 7.0 12.0 4.6 | 1 |  |
| `TR_SBY01_DEL_1_GFA_BESPOKE` | Grassrivers Center, café or deli, ground floor | -2653.7 -4727.4 1.8 | 1 | 2 | 28.4 12.8 4.7 | 12 | `tr_sby_01_billionaire_pickup_default` |
| `TW10_08E_FFD_1_GFA` | Hank's Waffles, fast food, ground floor | -6190.0 4527.5 13.9 | 1 | 8 | 14.8 28.9 4.6 | 13 |  |
| `DS28_DEL_1_GFA_BESPOKE` | Los Bollos, café or deli, ground floor | -1217.7 -1818.2 3.1 | 1 | 2 | 5.8 11.9 4.5 | 3 |  |
| `DN05B_FFD_3_GFA` | Marbles Counter, fast food, ground floor | -284.2 94.2 2.4 | 1 | 1 | 5.6 4.8 3.6 | 1 |  |
| `KY28_FFD_1_GF` | Marbles, fast food, ground floor | -1995.7 -5337.2 5.2 | 1 | 5 | 16.5 22.8 4.7 | 11 |  |
| `MA_CNW02_FFD_1_GF` | Marbles, fast food, ground floor | -4410.0 241.3 10.1 | 1 | 4 | 14.9 18.1 4.7 | 13 |  |
| `SS43_FFD_1_GF` | Marbles, fast food, ground floor | -1281.2 -808.2 2.6 | 1 | 4 | 15.0 18.7 4.9 | 9 |  |
| `TW3_06_FFD_1_GFA` | Marbles, fast food, ground floor | -3086.5 4306.0 24.0 | 1 | 3 | 14.8 18.2 4.9 | 9 |  |
| `DN05C_FFD_2_GFA` | Peewees Counter, fast food, ground floor | -161.9 -69.0 2.4 | 1 | 1 | 4.7 5.7 3.7 | 1 |  |
| `SN47_FFD_1_GF` | Peewees, fast food, ground floor | -1339.5 528.2 1.8 | 1 | 4 | 14.9 18.0 4.7 | 7 |  |
| `SS72_FFD_1_GF` | Peewees, fast food, ground floor | -1655.9 -2370.0 4.0 | 1 | 4 | 14.9 18.0 4.9 | 10 |  |
| `TW5_05_FFD_1_GF` | Peewees, fast food, ground floor | -1384.0 2881.9 10.1 | 1 | 4 | 14.9 18.1 4.7 | 10 |  |
| `DN05C_FFD_1_GFA` | Pollo Diablo Counter, fast food, ground floor | -217.9 -42.8 2.4 | 1 | 1 | 4.7 5.9 3.6 | 1 |  |
| `NB_LEL01_FFD_1_GFA_BESPOKE` | Pollo Diablo, fast food, ground floor | -626.9 4842.2 23.3 | 1 | 5 | 19.8 18.2 4.7 | 10 |  |
| `NB_TPK05_FFD_1_GFA` | Pollo Diablo, fast food, ground floor | -1397.2 6435.2 38.4 | 1 | 5 | 19.8 18.2 4.7 | 12 |  |
| `SB27_FFD_1_GFA` | Pollo Diablo, fast food, ground floor | 1641.1 276.2 2.1 | 1 | 4 | 17.5 18.9 3.8 | 13 |  |
| `SS30_FFD_1_GF` | Pollo Diablo, fast food, ground floor | -1624.6 -491.3 2.1 | 1 | 5 | 19.6 18.3 4.7 | 12 |  |
| `TW2_08_FFD_1_GF` | Pollo Diablo, fast food, ground floor | -2349.0 -3264.9 9.7 | 1 | 5 | 19.7 18.2 4.7 | 12 |  |
| `SB17_DEL_1_BESPOKE` | Promenade Bistro, café or deli | 1743.3 545.8 3.1 | 1 | 1 | 8.8 7.9 4.7 | 5 |  |
| `INT_DEL_22_GFA_BESPOKE` | Reggie's Soul Food, café or deli, ground floor | -1977.1 -1998.1 4.1 | 1 | 1 | 5.4 6.2 3.8 | 1 |  |
| `SS10_DEL_1_GFA_BESPOKE` | Rosita's Cuban Cafe, café or deli, ground floor | -1290.4 395.4 0.7 | 1 | 2 | 7.0 12.2 4.1 | 3 |  |
| `INT_FFD_5_GFA_BESPOKE` | Taco Bomb, fast food, ground floor | -4253.0 7168.3 64.8 | 4 | 1 | 27.6 13.7 7.3 | 20 |  |
| `TW2_14_DEL_1_GFA_BESPOKE` | Valentín's Cuisine, café or deli, ground floor | -2542.9 -3443.4 8.5 | 1 | 2 | 7.0 12.2 4.6 | 3 |  |

## Nightlife, sport and leisure

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `SB40_BAR_1_F1A_BESPOKE` | Acai Dreams, bar, floor 1 | 1975.7 -327.6 131.0 | 1 | 8 | 31.6 37.3 7.5 | 2 |  |
| `NB24_GYM_2_GFA_BESPOKE` | Ajax Gym, ground floor | 1440.1 1743.6 4.7 | 1 | 15 | 55.8 41.9 19.5 | 14 |  |
| `TW3_09_RAC_1_F1A_BESPOKE` | Ambrosia Raceway Park, race control, floor 1 | -2976.5 4644.0 27.9 | 1 | 5 | 16.7 8.6 4.1 |  |  |
| `TW10_04_STP_1_GFA_BESPOKE` | Delights Cabaret, strip club, ground floor | -6371.7 3575.7 6.7 | 1 | 10 | 25.2 41.3 4.6 | 8 |  |
| `SB01_CLB_1_GFB_BESPOKE` | Doigt d'Or, nightclub, ground floor | 1964.6 1153.0 4.2 | 1 | 7 | 45.4 67.9 9.8 | 3 |  |
| `NM09_GYM_1_GFA` | Dynamix Fitness, gym, ground floor | -357.8 1513.5 2.2 | 1 | 4 | 25.4 16.7 5.0 | 6 |  |
| `NM34_UNQ_1_GFA_BESPOKE` | Galina Opera House, ground floor | -505.8 685.3 2.1 | 1 | 11 | 42.6 75.4 29.6 | 2 |  |
| `NM19_CLB_1_BESPOKE` | Jack of Hearts, nightclub | -683.4 1218.9 2.2 | 1 | 22 | 38.8 45.1 16.8 | 19 |  |
| `NB_NRB01_BAR_1_GFA_BESPOKE` | Jacob's Tavern, bar, ground floor | -1105.4 6488.0 29.6 | 1 | 5 | 9.7 20.3 8.6 | 5 |  |
| `TW10_03_BWL_1_BESPOKE` | Kingpin Bowling, bowling alley | -6389.8 3217.2 3.5 | 1 | 14 | 54.0 40.7 5.9 | 8 |  |
| `INT_CLB_1_GFA_BESPOKE` | Malibu Club, nightclub, ground floor | 1296.9 1605.6 298.5 | 1 | 1 | 250.6 137.6 42.7 |  | `int_clb_1` |
| `DN03B_CLB_1_GFA_BESPOKE` | NINE1NINE, nightclub, ground floor | -680.1 491.6 1.8 | 1 | 9 | 20.5 43.4 9.5 | 4 |  |
| `SB01_CLB_1_GFA_BESPOKE` | Nightclub, ground floor | 2009.9 1169.7 1.1 | 1 | 21 | 62.3 50.2 16.5 | 16 |  |
| `SN02_STU_1_GFA_BESPOKE` | Sound4Sound, recording studio, ground floor | -397.9 1913.9 2.4 | 1 | 5 | 19.7 20.3 6.5 | 5 |  |
| `SS07_STP_1_GFA_BESPOKE` | Strip club, ground floor | -1524.2 223.1 2.1 | 1 | 4 | 23.3 37.4 5.1 |  |  |
| `SB40_BAR_1_GF` | The High Life Hotel, bar, ground floor | 1973.5 -312.8 6.5 | 1 | 4 | 13.4 13.2 9.7 |  |  |
| `SB40_BAR_1_GFA_BESPOKE` | The High Life Hotel, bar, ground floor | 1987.6 -305.2 6.5 | 1 | 1 | 17.9 19.0 5.2 | 1 |  |
| `SB40_BAR_1_GFB_BESPOKE` | The High Life Hotel, bar, ground floor | 1966.6 -292.6 6.3 | 1 | 1 | 18.4 22.3 9.5 | 1 |  |
| `KY27B_BAR_1_GFA_BESPOKE` | The Rusty Anchor, bar, ground floor | -2256.4 -5271.4 3.0 | 1 | 7 | 25.6 20.1 8.2 | 15 |  |
| `LO_LKL04_BAR_1_GFA_BESPOKE` | The Thirsty Wolf, bar, ground floor | -2027.0 3901.9 25.1 | 1 | 6 | 9.9 29.5 4.5 | 5 |  |
| `DN02B_CLB_1_GFA_BESPOKE` | The Vault, nightclub, ground floor | -782.9 469.5 11.3 | 1 | 17 | 44.8 34.5 16.5 | 17 |  |
| `SB21_GYM_1_F1A` | Venus Fitness, gym, floor 1 | 1606.4 415.7 8.0 | 1 | 2 | 9.0 11.5 4.0 |  |  |
| `SB21_GYM_1_F2A` | Venus Fitness, gym, floor 2 | 1606.4 415.7 14.7 | 1 | 2 | 9.0 11.6 4.0 |  |  |
| `SB21_GYM_1_F3A` | Venus Fitness, gym, floor 3 | 1607.1 415.0 22.3 | 1 | 2 | 8.1 10.8 4.0 |  |  |
| `SB21_GYM_1_GFA` | Venus Fitness, gym, ground floor | 1611.7 406.5 2.8 | 1 | 4 | 8.6 19.9 5.0 |  |  |
| `SB21_GYM_1_GFA_BESPOKE` | Venus Fitness, gym, ground floor | 1607.4 379.4 3.8 | 1 | 4 | 21.3 28.9 6.4 | 4 |  |
| `DN32C_GYM_1_GFA` | Zenith, gym, ground floor | -824.5 -552.1 1.9 | 1 | 5 | 29.5 24.2 6.8 | 6 |  |

## Homes and hotels

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `SB45_APT_1_GF` | A. W. Condos, apartment building, ground floor | 1484.9 1181.0 3.0 | 1 | 2 | 11.6 6.4 15.9 |  |  |
| `SS32_APT_1_BESPOKE` | Aguilar Apts, apartment building | -1390.2 -446.8 3.2 | 1 | 2 | 12.1 10.9 6.3 |  |  |
| `SS32_APT_1_F3` | Aguilar Apts, apartment building, floor 3 | -1390.3 -451.4 39.6 | 1 | 4 | 9.3 19.5 6.3 |  |  |
| `SS32_APT_1_GF` | Aguilar Apts, apartment building, ground floor | -1371.8 -479.9 3.1 | 1 | 2 | 2.4 5.1 8.2 |  |  |
| `SS32_APT_1_RT1` | Aguilar Apts, apartment building, roof | -1376.6 -477.1 42.8 | 1 | 3 | 12.0 17.9 4.6 |  |  |
| `NB05_APT_1_BESPOKE` | Aichi, apartment building | 1479.3 2618.3 2.1 | 1 | 3 | 51.0 32.7 16.9 | 2 |  |
| `NB05_APT_1_F1A_BESPOKE` | Aichi, apartment building, floor 1 | 1476.3 2632.8 22.1 | 1 | 5 | 21.4 14.8 4.6 |  |  |
| `NB13B_HOT_1_GFA_BESPOKE` | Albany Hotel, ground floor | 1976.8 1822.5 16.1 | 1 | 22 | 42.6 19.8 4.5 | 20 |  |
| `NB14_APT_1_BESPOKE` | Apartment building | 1841.7 1874.8 4.7 | 1 | 1 | 9.5 13.8 4.6 |  |  |
| `NB15B_APT_1_BESPOKE` | Apartment building | 2016.8 1632.8 3.8 | 1 | 1 | 6.4 10.8 11.1 |  |  |
| `NB22_APT_1_BESPOKE` | Apartment building | 1446.5 1988.0 3.7 | 1 | 2 | 30.9 17.1 5.6 | 1 |  |
| `SB37_APT_1_BESPOKE` | Apartment building | 2014.5 115.0 6.0 | 1 | 1 | 10.2 10.7 4.9 |  |  |
| `DS13_APH_1_F1A_BESPOKE` | Apartment building, floor 1 | -1039.5 -1274.4 40.5 | 1 | 14 | 51.0 33.8 37.9 | 2 |  |
| `NB05_APT_1_F2` | Apartment building, floor 2 | 1488.7 2629.5 125.9 | 1 | 4 | 27.3 41.3 11.7 |  |  |
| `DS09_APT_1_F3` | Apartment building, floor 3 | -1044.4 -1038.4 115.6 | 1 | 3 | 13.0 24.4 10.0 |  |  |
| `SB37_APT_1_F3` | Apartment building, floor 3 | 1999.3 117.7 34.0 | 1 | 2 | 9.4 13.9 6.0 |  |  |
| `DN14_APH_1_F4` | Apartment building, floor 4 | -567.9 137.7 170.6 | 1 | 3 | 33.3 7.1 6.3 |  |  |
| `DN14_APH_2_F4` | Apartment building, floor 4 | -613.7 88.9 170.6 | 1 | 3 | 33.4 7.1 6.5 |  |  |
| `DN15B_APT_1_F4` | Apartment building, floor 4 | -554.0 32.5 103.9 | 1 | 2 | 15.9 13.8 4.8 |  |  |
| `SB07_APT_1_F4` | Apartment building, floor 4 | 1243.2 577.7 76.2 | 1 | 2 | 16.1 25.7 4.0 |  |  |
| `DN15B_APT_1_F5` | Apartment building, floor 5 | -517.6 37.2 104.0 | 1 | 2 | 13.8 9.8 4.8 |  |  |
| `SS37_APT_1_F5` | Apartment building, floor 5 | -1106.3 -315.7 126.4 | 1 | 4 | 36.6 16.7 7.8 |  |  |
| `SB07_APT_1_F6` | Apartment building, floor 6 | 1250.3 580.4 100.1 | 1 | 3 | 14.9 6.4 6.7 |  |  |
| `DN15B_APT_1_GFB_BESPOKE` | Apartment building, ground floor | -512.3 43.4 2.0 | 1 | 1 | 12.7 8.0 3.6 |  |  |
| `DS09_APT_1_GFB_BESPOKE` | Apartment building, ground floor | -959.5 -1037.8 -4.0 | 1 | 1 | 6.9 13.9 4.9 |  |  |
| `NB12_APH_1_GFB_BESPOKE` | Apartment building, ground floor | 1797.3 2188.1 3.8 | 1 | 4 | 20.0 17.5 19.9 |  |  |
| `NB14_APT_1_GF` | Apartment building, ground floor | 1839.8 1860.1 4.1 | 1 | 1 | 15.7 3.9 3.6 |  |  |
| `SB37_APT_1_GF` | Apartment building, ground floor | 2003.1 116.3 6.2 | 1 | 3 | 10.8 12.1 7.6 |  |  |
| `SN22_APT_1_GFA_BESPOKE` | Apartment building, ground floor | -1038.0 1113.4 4.8 | 1 | 2 | 8.0 15.1 4.1 |  |  |
| `SS37_APT_1_GF2` | Apartment building, ground floor | -1076.5 -332.4 2.9 | 1 | 8 | 27.6 39.1 5.4 |  |  |
| `DN28_APT_1_RT1` | Apartment building, roof | -472.6 -241.0 137.6 | 1 | 1 | 4.2 13.1 3.0 |  |  |
| `DS01B_APT_1_RT1` | Apartment building, roof | -873.7 -809.2 105.4 | 1 | 1 | 2.8 3.7 3.2 |  |  |
| `DS13_APH_1_RT1` | Apartment building, roof | -1051.3 -1307.2 137.1 | 1 | 3 | 16.2 14.2 6.2 |  |  |
| `NB09_APT_1_RT1` | Apartment building, roof | 1664.8 2402.8 59.8 | 1 | 2 | 12.0 17.3 4.6 |  |  |
| `NB12_APH_1_RT1` | Apartment building, roof | 1753.8 2161.2 75.3 | 1 | 1 | 8.3 6.2 3.7 |  |  |
| `NB14_APT_1_RTA_BESPOKE` | Apartment building, roof | 1839.4 1863.4 16.7 | 1 | 2 | 6.6 19.5 7.0 |  |  |
| `NB22_APT_1_RT1` | Apartment building, roof | 1439.4 1987.6 26.7 | 1 | 2 | 6.9 9.8 4.2 |  |  |
| `NB23_APT_1_RT1` | Apartment building, roof | 1649.2 1833.3 61.3 | 1 | 3 | 12.9 11.4 5.1 |  |  |
| `NM23_APT_1_RT1` | Apartment building, roof | -473.8 1145.3 167.5 | 1 | 3 | 25.6 13.6 7.5 |  |  |
| `NM33_APH_1_RT1` | Apartment building, roof | -305.8 951.9 163.4 | 1 | 2 | 14.5 16.8 4.7 |  |  |
| `SB25_APH_1_RTA` | Apartment building, roof | 1357.8 257.0 65.9 | 1 | 3 | 10.8 12.9 12.6 |  |  |
| `SB25_APH_2_RTA` | Apartment building, roof | 1315.9 313.9 70.6 | 1 | 2 | 8.3 12.5 8.6 |  |  |
| `SB30_APT_1_RT1` | Apartment building, roof | 1472.9 -40.8 97.2 | 1 | 2 | 10.1 10.0 3.0 |  |  |
| `SB30_APT_1_RT2` | Apartment building, roof | 1500.2 -58.0 73.2 | 1 | 4 | 6.6 10.5 7.0 |  |  |
| `SB30_APT_1_RT3` | Apartment building, roof | 1453.9 -16.5 118.8 | 1 | 3 | 10.7 11.0 3.1 |  |  |
| `SN22_APT_1_RT1_BESPOKE` | Apartment building, roof | -1037.9 1123.8 18.6 | 1 | 1 | 8.3 7.2 7.0 |  |  |
| `DN14_APH_1_F1_BESPOKE` | Arcadia Towers, apartment building, floor 1 | -570.5 125.0 25.0 | 1 | 1 | 13.9 14.4 5.0 |  |  |
| `DN14_APH_2_F1_BESPOKE` | Arcadia Towers, apartment building, floor 1 | -626.4 91.5 25.0 | 1 | 1 | 13.9 14.4 5.0 | 1 |  |
| `DN14_APH_1_GF_BESPOKE` | Arcadia Towers, apartment building, ground floor | -565.8 143.7 2.0 | 1 | 4 | 29.7 37.8 10.0 | 1 |  |
| `DN14_APH_2_GF_BESPOKE` | Arcadia Towers, apartment building, ground floor | -625.9 78.6 2.0 | 1 | 2 | 21.3 19.6 10.0 | 1 |  |
| `NM23_APT_1_F1_BESPOKE` | Archipelago Apts, apartment building, floor 1 | -465.9 1152.0 31.5 | 1 | 1 | 10.8 14.0 4.7 |  |  |
| `NM23_APT_1_GF_BESPOKE` | Archipelago Apts, apartment building, ground floor | -450.4 1152.2 3.7 | 1 | 2 | 38.0 24.7 5.7 | 1 |  |
| `NB18_APT_1_GFA_BESPOKE` | Ardler House, apartment building, ground floor | 1421.9 2103.0 3.6 | 1 | 1 | 9.0 5.2 3.1 | 1 |  |
| `NM17_APH_1_GF` | Bayside Lofts Condos, apartment building, ground floor | -376.3 1336.3 1.9 | 1 | 3 | 19.8 9.7 4.2 |  |  |
| `INT_MOT_3_GFA_BESPOKE` | Big Day Motel, ground floor | -2783.3 4520.1 22.1 | 3 | 2 | 4.2 7.1 3.5 | 8 |  |
| `TW3_10_MOT_1_GFD` | Big Day Motel, ground floor | -2806.1 4510.2 22.9 | 1 | 2 | 4.0 7.1 2.8 | 2 |  |
| `SB46_APT_1_BESPOKE` | Blue Hamlet, apartment building | 1677.1 1128.6 4.9 | 1 | 1 | 12.2 9.0 4.6 | 1 |  |
| `SB46_APT_1_GF` | Blue Hamlet, apartment building, ground floor | 1674.3 1142.1 3.9 | 1 | 3 | 11.1 20.3 12.6 |  |  |
| `SB33_APT_1_F1A_BESPOKE` | Básica Living, apartment building, floor 1 | 1817.3 65.0 10.2 | 1 | 1 | 10.2 10.4 4.1 |  |  |
| `SB33_APT_1_GFA_BESPOKE` | Básica Living, apartment building, ground floor | 1805.1 65.1 3.4 | 1 | 1 | 11.6 17.9 5.0 |  |  |
| `SB33_APT_1_RT1` | Básica Living, apartment building, roof | 1827.9 69.4 29.9 | 1 | 5 | 9.7 15.4 8.1 |  |  |
| `SB23_APT_1_BESPOKE` | Calder House, apartment building | 1848.3 357.4 2.7 | 1 | 1 | 16.7 15.5 4.5 | 1 |  |
| `SB23_APT_1_GF` | Calder House, apartment building, ground floor | 1861.5 363.3 2.7 | 1 | 7 | 19.1 14.5 12.5 |  |  |
| `SB05_APT_1_BESPOKE` | Calique, apartment building | 1913.8 819.3 2.8 | 1 | 2 | 29.3 14.8 4.9 | 1 |  |
| `SB05_APT_1_GF` | Calique, apartment building, ground floor | 1932.8 828.5 3.5 | 1 | 1 | 14.6 13.8 14.3 |  |  |
| `SB05_APT_1_RT1` | Calique, apartment building, roof | 1916.7 822.1 14.5 | 1 | 2 | 10.6 6.8 4.1 |  |  |
| `TW4_03_FOY_1_GFA_BESPOKE` | Capri Country Club, entrance hall, ground floor | -7233.7 161.8 4.5 | 1 | 1 | 12.0 12.0 4.7 | 1 |  |
| `TW5_15_MAN_1_GFA_BESPOKE` | Cecilia's Mansion, ground floor | -1421.7 3365.8 32.6 | 1 | 3 | 22.6 17.6 7.7 | 1 |  |
| `SB01_HOT_1_F1A_BESPOKE` | Doigt d'Or, hotel, floor 1 | 2038.4 1135.0 26.7 | 1 | 3 | 10.0 20.4 4.0 | 7 |  |
| `SB01_HOT_1_GFA` | Doigt d'Or, hotel, ground floor | 1988.4 1138.0 26.8 | 1 | 14 | 14.3 49.5 25.9 |  |  |
| `SB01_HOT_1_GFB_BESPOKE` | Doigt d'Or, hotel, ground floor | 2036.9 1133.9 11.7 | 1 | 1 | 13.3 15.2 8.0 |  |  |
| `DN20_APT_1_GFA_BESPOKE` | Driscoll Tower, apartment building, ground floor | -712.1 -167.5 2.5 | 1 | 2 | 9.8 17.4 4.7 | 1 |  |
| `DN20_APT_1_RT1` | Driscoll Tower, apartment building, roof | -716.3 -146.8 44.3 | 1 | 1 | 14.2 5.9 3.9 |  |  |
| `INT_MOT_4_GFA_BESPOKE` | Easy Inn, motel, ground floor | -6100.9 4371.4 15.4 | 1 | 2 | 7.8 4.4 2.8 | 3 |  |
| `VK05_MAN_1_GFA_BESPOKE` | Elm Row Treatment, mansion, ground floor | -368.8 -2644.5 2.4 | 1 | 12 | 31.3 23.7 8.9 | 2 |  |
| `SB43_APT_2_GFA_BESPOKE` | First Pointe, apartment building, ground floor | 1351.1 1383.5 11.3 | 1 | 5 | 14.6 16.2 4.0 |  |  |
| `SN17_CON_1_F1A` | Flat, floor 1 | -980.5 1493.4 6.5 | 1 | 1 | 6.3 4.9 2.8 | 2 |  |
| `INT_CON_1_GFA` | Flat, ground floor | -736.1 1220.3 5.7 | 52 | 3 | 6.4 7.8 3.0 | 179 |  |
| `INT_CON_2_GFA` | Flat, ground floor | -1416.3 -1956.0 9.8 | 27 | 3 | 6.5 7.8 3.2 | 101 |  |
| `INT_CON_3_GFA_BESPOKE` | Flat, ground floor | -1114.2 -1669.4 3.2 | 32 | 5 | 8.3 7.5 3.2 | 116 |  |
| `INT_CON_4_GFA_BESPOKE` | Flat, ground floor | -241.1 -194.6 250.0 | 1 | 3 | 8.1 7.9 2.7 |  | `0x1ab9dae180c7b8e4` |
| `NM14_CON_1_GFA_BESPOKE` | Flat, ground floor | -696.1 1324.4 4.9 | 2 | 3 | 6.9 10.4 2.9 | 2 |  |
| `SS27_CON_1_GFA_BESPOKE` | Flat, ground floor | -1161.6 -216.6 5.1 | 1 | 3 | 6.0 7.6 2.8 |  |  |
| `TW2_05_CON_1_GFA_BESPOKE` | Flat, ground floor | -2689.5 -3173.3 8.7 | 1 | 1 | 6.4 7.6 2.8 |  |  |
| `TW4_31_HSE_3_GFA` | Fumigation House, ground floor | -6546.6 -42.6 6.9 | 1 | 8 | 21.3 23.1 3.4 |  |  |
| `NM33_APH_1_BESPOKE` | Gemini Tower, apartment building | -321.2 951.4 2.8 | 1 | 2 | 46.7 46.5 46.1 | 2 |  |
| `NM33_APH_1_GF1` | Gemini Tower, apartment building, ground floor | -318.3 971.5 2.6 | 1 | 3 | 16.4 11.4 5.6 |  |  |
| `DS13_APH_1_F2` | Grand Majestic, apartment building, floor 2 | -1050.6 -1301.2 40.5 | 1 | 1 | 29.4 15.8 3.9 |  |  |
| `DS13_APH_1_GF` | Grand Majestic, apartment building, ground floor | -1056.0 -1323.8 2.8 | 1 | 1 | 11.8 24.7 4.2 |  |  |
| `DS13_APH_1_GFA_BESPOKE` | Grand Majestic, apartment building, ground floor | -1062.8 -1308.9 2.8 | 1 | 2 | 32.6 34.6 8.9 | 2 |  |
| `FH_SHL05_MOT_1_BESPOKE` | Grayson Motel | -4216.3 7345.0 38.9 | 1 | 9 | 52.1 23.0 16.1 | 7 |  |
| `SB50_APT_1_BESPOKE` | Harper Apts, apartment building | 1692.8 969.2 3.6 | 1 | 1 | 12.5 10.3 5.0 |  |  |
| `SB50_APT_1_F1` | Harper Apts, apartment building, floor 1 | 1688.9 967.7 3.8 | 1 | 2 | 7.3 12.2 12.6 |  |  |
| `SB50_APT_1_GF` | Harper Apts, apartment building, ground floor | 1698.4 958.1 3.8 | 1 | 2 | 13.4 19.1 4.0 |  |  |
| `SB25_APH_1_BESPOKE` | Harrison Harbor, apartment building | 1351.2 264.5 3.1 | 1 | 1 | 34.8 19.4 7.0 |  |  |
| `SB25_APH_2_BESPOKE` | Harrison Harbor, apartment building | 1315.0 308.1 2.7 | 1 | 1 | 17.8 18.0 7.0 | 2 |  |
| `SB25_APH_1_GF` | Harrison Harbor, apartment building, ground floor | 1357.2 262.6 11.8 | 1 | 1 | 10.2 14.5 3.9 |  |  |
| `SB07_APT_1_BESPOKE` | Haymarket, apartment building | 1256.4 594.5 2.7 | 1 | 3 | 43.9 18.4 4.4 | 3 |  |
| `VI17_APT_1_BESPOKE` | Heathcliff Heights, apartment building | 305.9 1123.9 2.9 | 1 | 1 | 36.1 14.1 6.1 |  |  |
| `VI17_APT_1_RT1` | Heathcliff Heights, apartment building, roof | 289.5 1122.2 61.0 | 1 | 4 | 46.6 3.2 6.5 |  |  |
| `NB13B_APT_1_GF_BESPOKE` | High Tide Hotel, apartment building, ground floor | 1939.4 1870.0 5.1 | 1 | 1 | 27.0 18.4 6.0 | 2 |  |
| `NB13B_APT_1_RT1` | High Tide Hotel, apartment building, roof | 1943.5 1877.4 27.1 | 1 | 2 | 7.5 4.8 4.0 |  |  |
| `MA_MAR05_TRL_1_GFA_BESPOKE` | Hornback Farm, mobile home, ground floor | -5110.7 -1790.8 6.3 | 1 | 1 | 11.5 4.0 2.8 | 1 |  |
| `NB23_APT_1_BESPOKE` | Hotel Sapphire, apartment building | 1671.2 1840.7 1.8 | 1 | 2 | 41.8 46.0 8.1 | 5 |  |
| `NB15B_HOT_1_F2` | Hotel, floor 2 | 1942.8 1584.7 72.0 | 1 | 1 | 11.8 14.8 3.3 |  |  |
| `INT_HOT_1_GFA_BESPOKE` | Hotel, ground floor | -547.2 -520.4 70.2 | 1 | 2 | 40.6 16.8 3.2 |  | `0x4fd0a2cdeddaa444` |
| `INT_HSE_10_GFA` | House, ground floor | -2290.3 -5849.1 5.2 | 6 | 6 | 16.5 8.5 2.9 | 34 |  |
| `INT_HSE_14_GFA_BESPOKE` | House, ground floor | -690.2 -123.1 98.6 | 1 | 9 | 11.7 18.4 3.1 | 2 | `dn_20_int_hse_14` |
| `INT_HSE_15_GFA_BESPOKE` | House, ground floor | 1451.7 -7051.5 53.2 | 1 | 1 | 9.7 13.9 5.2 |  | `0x41cddcaa4f17cd5a` |
| `INT_HSE_16_GFA_BESPOKE` | House, ground floor | 1493.2 -7049.4 53.3 | 1 | 3 | 10.9 9.4 3.4 |  | `0x7848d1f85e298584` |
| `INT_HSE_17_GFA_BESPOKE` | House, ground floor | 1715.3 -7045.3 54.0 | 1 | 5 | 18.7 15.3 6.0 |  | `0xe092a3f4af225fd5` |
| `INT_HSE_1_GFA` | House, ground floor | -853.2 1655.3 5.1 | 10 | 7 | 12.9 10.7 2.8 | 72 |  |
| `INT_HSE_2_GFA` | House, ground floor | -864.5 1643.7 4.8 | 10 | 8 | 13.5 14.6 3.6 | 40 |  |
| `INT_HSE_3_GFA` | House, ground floor | -1625.4 2908.8 15.3 | 4 | 9 | 21.8 15.9 4.1 | 25 |  |
| `INT_HSE_4_GFA` | House, ground floor | -3252.7 4084.1 28.8 | 11 | 5 | 9.6 14.7 3.3 | 67 |  |
| `INT_HSE_5_GFA` | House, ground floor | -2690.6 4301.4 22.2 | 5 | 8 | 17.1 15.8 4.0 | 38 |  |
| `INT_HSE_6_GFA` | House, ground floor | -4922.9 -2987.2 6.6 | 6 | 5 | 15.9 11.7 4.5 | 37 |  |
| `INT_HSE_7_GFA` | House, ground floor | -3251.6 4040.1 27.1 | 5 | 7 | 10.1 18.9 3.8 | 41 |  |
| `INT_HSE_8_GFA` | House, ground floor | -2585.3 4098.4 22.2 | 4 | 9 | 16.2 20.4 3.4 | 41 |  |
| `INT_HSE_9_GFA_BESPOKE` | House, ground floor | -2011.7 7043.1 40.1 | 6 | 7 | 15.5 11.1 7.4 | 10 |  |
| `LO_AFM05_HSE_1_GFA_BESPOKE` | House, ground floor | -5118.0 4264.8 15.2 | 1 | 2 | 8.3 10.8 3.3 | 1 |  |
| `MA_CFM02_HSE_1_GFA_BESPOKE` | House, ground floor | -5617.7 1085.4 53.5 | 1 | 3 | 9.9 12.0 2.9 |  |  |
| `MA_CFM04_HSE_1_GFA` | House, ground floor | -5164.2 466.0 15.2 | 1 | 3 | 9.6 11.6 3.5 |  |  |
| `NB_LEL02B_HSE_1_GFA_BESPOKE` | House, ground floor | -2.5 3507.1 2.7 | 1 | 9 | 26.3 12.5 3.3 |  |  |
| `SS62_HSE_1_GFA_BESPOKE` | House, ground floor | -1867.6 -2068.4 4.8 | 1 | 6 | 13.5 14.4 2.8 | 3 |  |
| `TW2_06_HSE_1_GFA_BESPOKE` | House, ground floor | -2666.4 -3228.9 6.0 | 1 | 5 | 9.6 17.9 3.4 | 2 |  |
| `TW2_11_HSE_1_GFA_BESPOKE` | House, ground floor | -2866.2 -3341.9 6.6 | 1 | 6 | 12.5 18.8 3.5 | 4 |  |
| `TW3_15_HSE_1_GFA` | House, ground floor | -2577.1 4245.0 22.2 | 1 | 6 | 21.3 23.2 3.3 |  |  |
| `TW5_01_HSE_1_GFA` | House, ground floor | -1576.3 2946.5 16.1 | 1 | 7 | 21.3 17.4 3.4 | 1 |  |
| `TW5_02_HSE_2_GFA_BESPOKE` | House, ground floor | -1443.5 2993.9 14.2 | 1 | 9 | 21.8 15.9 4.7 | 5 |  |
| `TW10_08_TRL_1_GFA_BESPOKE` | Illegal Campsite, mobile home, ground floor | -6334.5 4557.3 8.9 | 1 | 3 | 12.1 5.5 4.2 | 2 |  |
| `KY35_HSE_1_GFA_BESPOKE` | Jason's House, ground floor | -2350.4 -5528.7 5.8 | 1 | 2 | 8.5 12.2 4.2 | 48 | `ky_35_playerhouse_interior` |
| `NB12_APH_1_GF` | Jia Luxury Condos, apartment building, ground floor | 1754.5 2171.7 3.8 | 1 | 4 | 56.3 20.6 4.7 | 1 |  |
| `NB12_APH_1_GFA_BESPOKE` | Jia Luxury Condos, apartment building, ground floor | 1744.1 2155.0 3.8 | 1 | 1 | 28.6 28.2 8.4 | 4 |  |
| `SS49_APT_1_F3` | Juliet Terrance Apts, apartment building, floor 3 | -1436.8 -1242.4 46.9 | 1 | 3 | 9.6 15.0 7.4 |  |  |
| `SS49_APT_1_GFA_BESPOKE` | Juliet Terrance Apts, apartment building, ground floor | -1439.1 -1241.8 3.6 | 1 | 2 | 14.9 8.8 4.6 |  |  |
| `SS49_APT_1_GFB_BESPOKE` | Juliet Terrance Apts, apartment building, ground floor | -1443.5 -1200.0 3.9 | 1 | 2 | 14.5 13.3 3.3 |  |  |
| `SS49_APT_1_RT1_BESPOKE` | Juliet Terrance Apts, apartment building, roof | -1446.7 -1200.9 52.2 | 1 | 1 | 3.7 7.5 3.0 |  |  |
| `VK06_HSE_1_GFA_BESPOKE` | Kingfishers Stilt House, ground floor | 77.2 -3040.9 4.7 | 1 | 1 | 14.0 10.0 5.4 | 1 |  |
| `MA_MAR03_TRL_1_GFA_BESPOKE` | Kingfishers Trailer, mobile home, ground floor | -3495.5 -4519.7 2.4 | 1 | 3 | 2.9 11.4 3.0 | 4 |  |
| `SB03_FOY_1_GFA_BESPOKE` | Lagoon, entrance hall, ground floor | 1884.1 1054.0 3.9 | 1 | 1 | 8.3 9.6 4.3 |  |  |
| `DN28_APT_1_F1A_BESPOKE` | Leonida Point, apartment building, floor 1 | -472.3 -238.0 25.1 | 1 | 1 | 12.1 8.1 5.9 |  |  |
| `DN28_APT_1_GFA_BESPOKE` | Leonida Point, apartment building, ground floor | -471.2 -243.2 2.0 | 1 | 1 | 16.2 24.3 12.1 | 2 |  |
| `SB30_APT_1_BESPOKE` | Luxx Apollo Heights, apartment building | 1468.0 -41.8 7.0 | 1 | 4 | 28.4 52.6 15.8 | 1 |  |
| `SB30_APT_1_GF1` | Luxx Apollo Heights, apartment building, ground floor | 1490.5 -55.0 7.0 | 1 | 3 | 11.0 20.9 4.6 |  |  |
| `NB09_APT_1_BESPOKE` | Maison Estaque, apartment building | 1660.8 2396.0 3.1 | 1 | 2 | 23.6 42.6 8.5 |  |  |
| `MA_MAR02_MOT_1_GFA_BESPOKE` | Manatee Motel, ground floor | -3026.9 -4109.6 1.7 | 2 | 2 | 9.0 6.4 3.1 | 8 |  |
| `VI07B_MAN_2_F1A_BESPOKE` | Mansion, floor 1 | 487.3 1211.2 1.9 | 1 | 5 | 20.5 14.8 11.4 | 3 |  |
| `VI08_MAN_1_F1A_BESPOKE` | Mansion, floor 1 | 593.3 394.2 7.8 | 1 | 1 | 12.6 10.9 3.7 |  |  |
| `DS42_MAN_2_GFA_BESPOKE` | Mansion, ground floor | -1033.3 -2676.3 2.6 | 1 | 5 | 15.4 14.2 4.1 | 1 |  |
| `INT_MAN_7_GFA` | Mansion, ground floor | 127.4 5011.8 4.4 | 12 | 3 | 20.5 14.9 11.5 | 100 |  |
| `NB46_MAN_1_GFA_BESPOKE` | Mansion, ground floor | 540.2 2212.9 -0.3 | 1 | 1 | 22.2 13.4 9.1 | 3 |  |
| `VI08_MAN_1_GFA_BESPOKE` | Mansion, ground floor | 584.6 372.0 3.3 | 1 | 11 | 40.0 29.9 12.9 | 2 |  |
| `SB44B_APT_1_BESPOKE` | Maritime Court, apartment building | 1305.3 1252.4 4.2 | 1 | 1 | 7.2 10.6 3.4 |  |  |
| `SB44B_APT_1_RTA` | Maritime Court, apartment building, roof | 1310.7 1255.4 36.1 | 1 | 1 | 3.9 7.0 3.8 |  |  |
| `DN15B_APT_1_GFA_BESPOKE` | Meridian Apts, apartment building, ground floor | -562.2 29.1 2.0 | 1 | 3 | 16.7 15.6 7.3 |  |  |
| `FH_SHL05_TRL_1_BESPOKE` | Mobile home | -4552.8 7515.2 3.6 | 1 | 3 | 11.2 4.1 3.2 | 2 |  |
| `FH_SHL01_TRL_1_GFA_BESPOKE` | Mobile home, ground floor | -5086.0 7070.0 31.5 | 1 | 3 | 11.2 4.1 3.2 | 4 |  |
| `INT_TRL_1_GFA_BESPOKE` | Mobile home, ground floor | -2201.2 7968.1 3.5 | 5 | 3 | 2.8 11.4 2.8 | 14 |  |
| `INT_TRL_2_GFA` | Mobile home, ground floor | -2686.8 419.2 3.1 | 28 | 3 | 11.4 4.3 3.1 | 128 |  |
| `INT_TRL_3_GFA` | Mobile home, ground floor | -2651.3 461.6 3.0 | 7 | 6 | 13.5 10.8 4.3 | 73 |  |
| `INT_TRL_5_GFA_BESPOKE` | Mobile home, ground floor | -2658.4 556.0 3.2 | 26 | 1 | 14.6 4.1 2.9 | 96 |  |
| `INT_TRL_6_GFA_BESPOKE` | Mobile home, ground floor | -6427.5 2719.5 8.6 | 1 | 3 | 12.3 5.5 3.3 | 10 |  |
| `KY44_TRL_1_GFA_BESPOKE` | Mobile home, ground floor | -2685.0 -6051.2 3.0 | 1 | 3 | 2.9 11.4 3.0 |  |  |
| `TW10_05_TRL_1_GFA_BESPOKE` | Mobile home, ground floor | -6435.2 3690.8 9.0 | 1 | 1 | 14.7 4.5 2.9 |  |  |
| `TW3_08_TRL_1_GFA_BESPOKE` | Mobile home, ground floor | -3160.5 4030.4 25.7 | 1 | 2 | 9.5 10.2 3.2 |  |  |
| `SS27_APT_2_GFA_BESPOKE` | Montana Verde Apts, apartment building, ground floor | -1120.2 -188.8 2.7 | 1 | 1 | 5.2 8.4 4.0 |  |  |
| `SS27_APT_2_RT1_BESPOKE` | Montana Verde Apts, apartment building, roof | -1119.9 -192.4 22.5 | 1 | 1 | 6.9 6.4 3.4 |  |  |
| `FH_SHL05_MOT_1_GFB_BESPOKE` | Motel, ground floor | -4165.3 7391.1 19.1 | 1 | 3 | 48.8 48.5 22.5 |  |  |
| `INT_MOT_1_GFA_BESPOKE` | Motel, ground floor | -5147.6 -3121.2 2.7 | 2 | 1 | 10.6 9.1 3.3 | 4 |  |
| `DS01B_APT_1_F1A_BESPOKE` | Neo Paloma Apts, apartment building, floor 1 | -872.8 -810.3 22.2 | 1 | 2 | 19.5 18.3 5.6 | 3 |  |
| `DS01B_APT_1_GFA_BESPOKE` | Neo Paloma Apts, apartment building, ground floor | -866.8 -809.3 3.1 | 1 | 1 | 25.0 19.0 9.1 | 3 |  |
| `SB28B_APT_2_GF` | New Shores Apts, apartment building, ground floor | 1766.7 276.9 2.9 | 1 | 2 | 9.2 12.4 4.0 | 3 |  |
| `SB36_APT_1_BESPOKE` | Ocala Court, apartment building | 1885.7 -115.8 1.8 | 1 | 1 | 7.1 8.8 4.2 | 1 |  |
| `SB36_APT_1_F2` | Ocala Court, apartment building, floor 2 | 1868.3 -111.5 9.8 | 1 | 1 | 6.8 32.9 3.2 |  |  |
| `SB36_APT_1_F3` | Ocala Court, apartment building, floor 3 | 1868.9 -108.8 13.8 | 1 | 2 | 5.3 9.4 3.1 |  |  |
| `SB36_APT_1_GF` | Ocala Court, apartment building, ground floor | 1870.9 -110.4 1.8 | 1 | 4 | 35.7 10.4 11.2 |  |  |
| `SB01C_APT_1_BESPOKE` | Ocean Bay Apts, apartment building | 2054.3 958.2 3.2 | 1 | 3 | 32.4 23.5 5.2 | 1 |  |
| `SB01C_APT_1_F1B` | Ocean Bay Apts, apartment building, floor 1 | 2061.2 967.5 15.6 | 1 | 2 | 11.1 17.2 4.6 |  |  |
| `SB01C_APT_1_F4` | Ocean Bay Apts, apartment building, floor 4 | 2050.8 978.3 50.8 | 1 | 5 | 16.8 12.0 7.0 |  |  |
| `NM08_APT_1_BESPOKE` | Ozius, apartment building | -496.9 1519.5 2.1 | 1 | 1 | 28.2 18.3 6.0 | 1 |  |
| `NM08_APT_1_F2` | Ozius, apartment building, floor 2 | -500.8 1535.4 21.2 | 1 | 1 | 10.3 11.5 3.4 |  |  |
| `NM08_APT_1_F3` | Ozius, apartment building, floor 3 | -511.4 1537.0 34.0 | 1 | 5 | 21.5 12.4 12.0 |  |  |
| `NM08_APT_1_GF` | Ozius, apartment building, ground floor | -492.6 1525.6 2.1 | 1 | 1 | 5.7 6.8 3.0 |  |  |
| `SN42_APT_2_F4` | Parlor Apts, apartment building, floor 4 | -1336.8 705.0 3.7 | 1 | 1 | 12.2 8.1 3.1 | 3 |  |
| `SN42_APT_2_GF` | Parlor Apts, apartment building, ground floor | -1330.2 709.8 3.7 | 1 | 2 | 52.2 4.2 3.2 |  |  |
| `SN42_APT_2_GFA_BESPOKE` | Parlor Apts, apartment building, ground floor | -1324.5 725.3 3.7 | 1 | 3 | 56.5 18.2 4.4 | 1 |  |
| `SN42_APT_2_RT1_BESPOKE` | Parlor Apts, apartment building, roof | -1325.2 727.8 42.7 | 1 | 1 | 13.4 4.4 3.0 |  |  |
| `BK04_APT_1_F1B_BESPOKE` | Pegassi Residences, apartment building, floor 1 | -4.7 -965.5 193.1 | 1 | 12 | 28.2 39.0 15.8 | 3 | `bk_04_int_pent_b` |
| `BK04_APT_1_GFA_BESPOKE` | Pegassi Residences, apartment building, ground floor | -3.7 -943.5 183.2 | 1 | 18 | 31.1 62.0 15.9 | 63 | `bk_04_int_pent_a` |
| `BK04_FOY_1_GFA_BESPOKE` | Pegassi Residences, entrance hall, ground floor | -13.3 -939.0 1.7 | 1 | 9 | 46.0 44.9 37.5 | 6 |  |
| `NM18_HSE_1_GFA_BESPOKE` | Private Residence, house, ground floor | -783.7 1134.4 2.1 | 1 | 1 | 5.3 10.0 2.8 |  |  |
| `INT_HSB_1_GFA_BESPOKE` | Raul's Houseboat, ground floor | -783.8 -1978.5 1.3 | 3 | 6 | 7.6 24.6 2.9 | 6 | `raulshouseboat_01_int` |
| `MA_MAR03_CAB_1_GFA_BESPOKE` | Research Facility, cabin, ground floor | -3956.8 -4097.2 2.1 | 1 | 3 | 8.8 10.8 4.9 | 1 |  |
| `TW2_11_HSE_2_BESPOKE` | Residential House | -2804.5 -3324.3 3.6 | 1 | 3 | 7.3 13.2 3.7 |  |  |
| `KY34_HSE_1_GFA_BESPOKE` | Residential House, ground floor | -2208.7 -5452.0 2.6 | 1 | 6 | 16.5 8.6 2.9 | 2 |  |
| `SS42_HSE_1_GFA_BESPOKE` | Residential House, ground floor | -1352.8 -733.9 2.7 | 1 | 6 | 12.9 10.7 3.0 | 3 |  |
| `TW5_02_HSE_1_GFA_BESPOKE` | Residential House, ground floor | -1414.4 2995.4 13.8 | 1 | 7 | 21.3 17.4 3.4 | 2 |  |
| `NB01D_APT_1_GFA_BESPOKE` | Sands Of Time, apartment building, ground floor | 338.5 4439.4 3.4 | 1 | 7 | 66.4 26.0 8.6 |  |  |
| `NB14_APT_2_BESPOKE` | Seville Tower, apartment building | 1866.2 1678.3 7.0 | 1 | 2 | 15.3 21.4 4.3 | 1 |  |
| `NB14_APT_2_RT1` | Seville Tower, apartment building, roof | 1862.4 1682.7 44.2 | 1 | 4 | 13.7 10.4 9.0 |  |  |
| `SB28B_APT_1_GF` | Shiloh Apts, apartment building, ground floor | 1768.7 213.2 4.4 | 1 | 3 | 12.6 26.7 3.0 |  |  |
| `SB28B_APT_1_RT1` | Shiloh Apts, apartment building, roof | 1768.7 212.1 38.4 | 1 | 5 | 11.5 54.6 11.2 |  |  |
| `SS63_HSE_1_GFA_BESPOKE` | Southside Trap House, ground floor | -1718.3 -2157.5 4.7 | 1 | 5 | 13.0 10.9 3.1 | 2 |  |
| `LO_INT101_MOT_1_GFA_BESPOKE` | Starlet Motel, ground floor | -5329.4 3440.8 65.8 | 1 | 1 | 8.8 8.1 3.4 | 4 |  |
| `LO_INT101_MOT_1_GFB_BESPOKE` | Starlet Motel, ground floor | -5360.8 3467.2 65.8 | 1 | 1 | 5.8 4.6 3.1 |  |  |
| `LO_INT101_MOT_1_GFC_BESPOKE` | Starlet Motel, ground floor | -5345.2 3510.3 65.8 | 1 | 4 | 16.3 9.6 3.4 | 3 |  |
| `LO_INT101_MOT_1_GFD_BESPOKE` | Starlet Motel, ground floor | -5358.5 3503.3 65.8 | 5 | 2 | 9.0 5.9 3.0 | 9 |  |
| `LO_INT101_MOT_1_GFE_BESPOKE` | Starlet Motel, ground floor | -5367.0 3481.6 65.8 | 1 | 2 | 8.9 6.0 3.0 | 14 |  |
| `LO_INT101_MOT_1_GFF_BESPOKE` | Starlet Motel, ground floor | -5369.7 3486.5 65.8 | 8 | 2 | 8.9 5.7 3.0 | 5 |  |
| `SB23_MOT_1_F1_BESPOKE` | Sunlite Motel, floor 1 | 1916.3 419.9 6.2 | 1 | 2 | 5.9 9.0 2.8 |  |  |
| `INT_MOT_2_GFA_BESPOKE` | Sweetbay Inn, motel, ground floor | -6790.4 143.2 14.3 | 3 | 2 | 7.7 4.8 3.2 | 8 |  |
| `NM16_APT_1_GFA_BESPOKE` | VC Heights Apts, apartment building, ground floor | -470.5 1237.4 7.1 | 1 | 15 | 29.8 12.2 28.9 | 22 |  |
| `SS37_APT_1_F1` | Valdemar, apartment building, floor 1 | -1103.0 -336.3 27.9 | 1 | 3 | 8.2 26.0 7.4 |  |  |
| `SS37_APT_1_F1A_BESPOKE` | Valdemar, apartment building, floor 1 | -1111.1 -331.3 27.9 | 1 | 1 | 11.7 10.4 4.5 |  |  |
| `SS37_APT_1_GF` | Valdemar, apartment building, ground floor | -1107.2 -309.9 3.0 | 1 | 4 | 16.9 13.6 4.6 |  |  |
| `SS37_APT_1_GFA_BESPOKE` | Valdemar, apartment building, ground floor | -1115.9 -298.8 3.9 | 1 | 1 | 13.0 15.1 5.0 | 1 |  |
| `DS08_APT_1_GFA_BESPOKE` | Velvet Palm Motel, apartment building, ground floor | -1133.7 -965.6 4.3 | 1 | 2 | 7.7 7.0 3.2 | 8 |  |
| `SN42_APT_1_F2A_BESPOKE` | Venture Apts, apartment building, floor 2 | -1333.9 625.7 26.4 | 1 | 6 | 65.4 15.8 6.8 | 4 |  |
| `SN42_APT_1_F3A_BESPOKE` | Venture Apts, apartment building, floor 3 | -1337.6 633.9 26.4 | 1 | 6 | 36.5 7.9 3.2 | 1 |  |
| `SN42_APT_1_GFA_BESPOKE` | Venture Apts, apartment building, ground floor | -1312.5 650.7 11.4 | 1 | 23 | 65.4 23.3 13.8 | 10 |  |
| `DS09_APT_1_F1` | Vice Seven Condos, apartment building, floor 1 | -1044.5 -1038.9 35.5 | 1 | 4 | 25.1 17.6 3.6 |  |  |
| `DS09_APT_1_F1A_BESPOKE` | Vice Seven Condos, apartment building, floor 1 | -1030.1 -1048.4 35.5 | 1 | 10 | 34.5 86.1 6.2 | 2 |  |
| `DS09_APT_1_GFA_BESPOKE` | Vice Seven Condos, apartment building, ground floor | -1050.5 -1042.5 1.7 | 1 | 1 | 15.9 26.5 5.5 | 2 |  |
| `SS16_APT_1_BESPOKE` | Vista Al Mar Apts, apartment building | -1035.3 259.9 4.0 | 1 | 1 | 17.1 8.0 4.4 |  |  |
| `SS16_APT_1_F4` | Vista Al Mar Apts, apartment building, floor 4 | -1033.5 265.3 43.7 | 1 | 6 | 26.2 12.8 7.4 |  |  |
| `SS16_APT_1_GF` | Vista Al Mar Apts, apartment building, ground floor | -1025.9 259.8 4.0 | 1 | 2 | 7.2 9.6 3.0 |  |  |
| `SN37_CON_1_F1A_BESPOKE` | W. Thacker Manor, flat, floor 1 | -1262.0 836.4 8.9 | 1 | 3 | 8.2 7.7 2.8 |  |  |
| `TW7_30_HSE_2_GFA_BESPOKE` | Watson Bay Safehouse, ground floor | -4578.4 -2931.7 5.2 | 1 | 5 | 14.5 11.7 2.9 | 4 |  |
| `NB15B_HOT_1_F1A_BESPOKE` | Y Hotel, floor 1 | 1975.2 1582.4 24.7 | 1 | 13 | 116.1 28.5 4.7 | 28 |  |
| `NB15B_HOT_1_GFA_BESPOKE` | Y Hotel, ground floor | 1968.5 1581.8 3.6 | 1 | 11 | 108.1 43.3 10.8 | 12 |  |

## Garages and petrol stations

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `LO_ORC02_GAS_1_GFA` | 247 Gas Station, petrol station, ground floor | -3374.1 2817.2 11.7 | 1 | 6 | 15.0 13.5 3.9 | 5 |  |
| `NB_TPK05_GAS_1_GFA_BESPOKE` | 247 Gas Station, petrol station, ground floor | -1429.8 6360.7 40.2 | 1 | 7 | 23.1 11.3 4.7 | 3 |  |
| `FH_SHL05_GAS_1_GF_BESPOKE` | 247, petrol station, ground floor | -4042.4 7175.3 64.8 | 1 | 7 | 23.2 11.2 4.9 | 4 |  |
| `KY28_GAS_1_GF` | 247, petrol station, ground floor | -2000.4 -5352.8 5.2 | 1 | 4 | 15.8 24.0 3.8 | 5 |  |
| `LO_SPL07_GAS_2_GFA_BESPOKE` | 247, petrol station, ground floor | -1795.0 2703.3 17.8 | 1 | 1 | 15.0 6.4 4.7 | 1 |  |
| `MA_CNW02_GAS_1_GF` | 247, petrol station, ground floor | -4485.3 225.9 9.4 | 1 | 7 | 23.2 11.2 4.9 | 5 |  |
| `NB_LEL01_GAS_1_GFA_BESPOKE` | 247, petrol station, ground floor | -306.6 4240.2 4.4 | 1 | 5 | 15.0 15.7 4.6 | 3 |  |
| `LO_INT102_GAS_1_GFA_BESPOKE` | Alpha Gas Station, petrol station, ground floor | -5279.6 3587.3 64.2 | 1 | 2 | 16.1 19.1 4.6 | 8 |  |
| `TW5_12B_GAS_2_GFA_BESPOKE` | Alpha Gas Station, petrol station, ground floor | -798.6 2943.3 7.6 | 1 | 2 | 15.7 18.9 4.6 | 3 |  |
| `TW4_30_MOD_1_BESPOKE` | Capri Classic, custom garage | -6632.1 -130.7 7.0 | 1 | 1 | 16.1 21.2 7.9 | 1 |  |
| `KY24_MOD_1_GFA_BESPOKE` | Coastal Auto Care, custom garage, ground floor | -3087.2 -6612.6 2.4 | 1 | 2 | 16.7 21.9 6.5 | 3 |  |
| `INT_MOD_2_GFA_BESPOKE` | Custom garage, ground floor | -6645.5 3023.1 2.4 | 5 | 1 | 21.0 27.8 11.0 | 16 |  |
| `TW10_01_MOD_1_GFA_BESPOKE` | Dirt Merchants, custom garage, ground floor | -6404.2 2781.9 9.2 | 1 | 2 | 12.8 13.3 5.6 | 4 |  |
| `SN44_GAS_1_GF` | Emilio's Auto Center, petrol station, ground floor | -1098.0 730.7 3.6 | 1 | 6 | 18.6 23.8 5.0 | 3 |  |
| `SS25_MOD_1_BESPOKE` | Euroform Automotive, custom garage | -1154.1 -114.3 0.9 | 1 | 2 | 31.7 40.7 6.1 | 1 |  |
| `SS25_ARP_1_GF` | Farmacia Tu Salud, car repair shop, ground floor | -1212.4 -52.7 1.5 | 1 | 1 | 12.1 8.3 5.9 |  |  |
| `TW4_04D_MOD_1_BESPOKE` | Flying Whale, custom garage | -6573.8 -456.7 -2.0 | 1 | 2 | 21.6 40.2 13.1 | 1 |  |
| `INT_MOD_3_GFA_BESPOKE` | Forbes Marine, custom garage, ground floor | 371.3 3149.4 -0.8 | 1 | 1 | 29.6 31.8 19.5 | 1 |  |
| `INT_GRG_10_GFA_BESPOKE` | Garage, ground floor | 599.6 3764.8 3.0 | 2 | 1 | 7.4 7.2 3.6 | 5 |  |
| `INT_GRG_11_GFA_BESPOKE` | Garage, ground floor | 713.7 3693.4 7.1 | 12 | 1 | 8.0 9.5 3.3 | 27 |  |
| `INT_GRG_12_GFA` | Garage, ground floor | -1237.1 -2606.2 2.3 | 3 | 2 | 10.9 13.8 3.5 | 6 |  |
| `INT_GRG_13_GFA` | Garage, ground floor | 145.4 4980.2 3.5 | 19 | 1 | 8.6 8.7 3.4 | 23 |  |
| `INT_GRG_14_GFA_BESPOKE` | Garage, ground floor | 171.4 2408.5 3.3 | 1 | 1 | 8.0 9.7 3.3 | 3 |  |
| `INT_GRG_15_GFA_BESPOKE` | Garage, ground floor | 610.9 3780.5 2.9 | 3 | 1 | 7.4 8.6 3.6 | 8 |  |
| `INT_GRG_1_GFA_BESPOKE` | Garage, ground floor | -2634.2 7538.8 61.9 | 7 | 1 | 6.0 7.6 4.3 | 10 |  |
| `INT_GRG_2_GFA_BESPOKE` | Garage, ground floor | -5640.5 6766.6 16.2 | 22 | 1 | 6.5 8.5 4.3 | 55 | `0x3434d40de58c4eb2` |
| `INT_GRG_3_GFA_BESPOKE` | Garage, ground floor | 1557.0 1189.5 3.0 | 13 | 1 | 5.1 7.3 3.8 | 24 |  |
| `INT_GRG_4_GFA_BESPOKE` | Garage, ground floor | 962.2 650.3 2.0 | 20 | 1 | 7.1 9.1 3.2 | 42 |  |
| `INT_GRG_5_GFA_BESPOKE` | Garage, ground floor | -4632.9 -3177.0 1.6 | 14 | 1 | 4.8 8.2 3.5 | 34 |  |
| `INT_GRG_6_GFA_BESPOKE` | Garage, ground floor | -1101.1 -2775.1 1.7 | 8 | 1 | 14.9 9.0 4.3 | 28 |  |
| `INT_GRG_7_GFA_BESPOKE` | Garage, ground floor | -435.9 4222.0 3.4 | 23 | 1 | 6.5 12.2 3.8 | 80 |  |
| `INT_GRG_8_GFA_BESPOKE` | Garage, ground floor | -968.2 -2769.0 1.6 | 14 | 1 | 8.3 8.3 3.3 | 37 |  |
| `INT_GRG_9_GFA_BESPOKE` | Garage, ground floor | -1072.3 -2651.0 2.3 | 9 | 1 | 10.5 10.9 3.8 | 38 |  |
| `LO_INT103_GRG_1_GFA_BESPOKE` | Garage, ground floor | -4973.7 2108.2 25.5 | 1 | 1 | 6.3 8.7 4.8 | 1 |  |
| `LO_SHC01_GRG_1_GFA_BESPOKE` | Garage, ground floor | -5637.0 4491.2 16.9 | 1 | 1 | 6.3 8.7 4.7 |  |  |
| `MA_CFM03_GRG_1_GFA_BESPOKE` | Garage, ground floor | -6660.6 823.5 2.2 | 1 | 1 | 5.7 9.3 4.3 |  |  |
| `NB_LEL05_GRG_1_GFA_BESPOKE` | Garage, ground floor | -986.3 5991.0 47.9 | 1 | 1 | 6.0 9.2 4.3 | 1 |  |
| `VI11_GRG_1_GFA_BESPOKE` | Garage, ground floor | 967.3 539.2 2.8 | 1 | 1 | 10.3 6.2 4.0 |  |  |
| `FH_SHL01_GAS_1_GFA_BESPOKE` | Globe Oil + Hucks, petrol station, ground floor | -5756.4 6617.3 13.8 | 1 | 4 | 6.2 15.9 4.3 | 3 |  |
| `TW7_19_GAS_1_GF` | Globe Oil + Randy's, petrol station, ground floor | -4848.3 -3378.1 1.8 | 1 | 8 | 23.6 14.9 8.0 | 3 |  |
| `NM36_GAS_1_GF` | Globe Oil, petrol station, ground floor | -765.2 660.8 2.1 | 1 | 6 | 19.0 11.1 4.0 | 3 |  |
| `TW2_11_GAS_1_GF` | Globe Oil, petrol station, ground floor | -2820.9 -3421.3 3.7 | 1 | 7 | 23.4 11.3 4.7 | 1 |  |
| `SN35_GAS_1_GF` | Hugo's Quick-Mart, petrol station, ground floor | -887.4 890.6 2.5 | 1 | 4 | 6.3 16.0 4.7 | 3 |  |
| `SB31_GAS_1_GF` | LTD Gas Station, petrol station, ground floor | 1611.7 119.2 2.7 | 1 | 6 | 15.1 13.9 4.6 | 1 |  |
| `TW2_05_GAS_1_GF` | LTD Gas Station, petrol station, ground floor | -2584.1 -3050.4 10.2 | 1 | 6 | 18.9 11.3 4.0 | 3 |  |
| `TW4_14_GAS_1_GF` | LTD Gas Station, petrol station, ground floor | -6845.8 541.5 1.7 | 1 | 6 | 18.9 11.5 3.9 | 4 |  |
| `FH_SHL01_MOD_1_GFA_BESPOKE` | Ledford Motorcycles, custom garage, ground floor | -5520.1 6954.6 3.9 | 1 | 1 | 11.0 11.4 4.5 | 1 |  |
| `TW2_03_GAS_1_GF` | Leonida Truck Stop, petrol station, ground floor | -3279.4 -2953.7 7.9 | 1 | 7 | 27.2 13.3 5.4 | 1 |  |
| `ID19_MOD_1_GFA_BESPOKE` | Lowballers Customs, custom garage, ground floor | -2248.2 287.0 2.5 | 1 | 2 | 17.9 28.2 5.4 | 1 |  |
| `SS55_CSR_3_GFA_BESPOKE` | Marlin Motors, car showroom, ground floor | -1645.4 -1735.7 4.4 | 1 | 1 | 20.0 22.3 5.4 |  |  |
| `NB_RNF01_MOD_1_GFA_BESPOKE` | One Eyed Willie's, custom garage, ground floor | -1842.1 5651.2 27.0 | 1 | 1 | 17.9 19.5 7.7 | 1 |  |
| `INT_PNS_1_GFA_BESPOKE` | Paint shop, ground floor | -441.1 1751.1 2.0 | 7 | 1 | 10.5 14.0 5.6 | 7 |  |
| `INT_PNS_2_GFA_BESPOKE` | Paint shop, ground floor | -637.4 -253.0 1.9 | 13 | 1 | 9.1 11.0 4.1 | 11 |  |
| `ID23E_GAS_1_GF` | RON Gas Station, petrol station, ground floor | -2759.0 916.9 3.2 | 1 | 7 | 23.5 11.8 4.7 | 4 |  |
| `ID25_GAS_1_GF` | RON Gas Station, petrol station, ground floor | -2068.1 1148.7 5.6 | 1 | 7 | 23.4 11.1 4.6 | 3 |  |
| `NB25_GAS_1_GF` | RON Gas Station, petrol station, ground floor | 1648.2 1729.4 3.2 | 1 | 4 | 6.1 15.9 4.6 | 3 |  |
| `NM06B_GAS_1_GF` | RON Gas Station, petrol station, ground floor | -69.0 1928.4 2.3 | 1 | 7 | 27.0 13.3 5.3 | 3 |  |
| `SS03_GAS_1_GF` | RON Gas Station, petrol station, ground floor | -1974.3 177.6 2.5 | 1 | 7 | 23.1 11.1 4.7 | 1 |  |
| `SS16_GAS_1_GF` | RON Gas Station, petrol station, ground floor | -1053.1 216.8 2.2 | 1 | 7 | 23.1 11.4 4.8 | 3 |  |
| `SS56_GAS_1_GF` | RON Gas Station, petrol station, ground floor | -1712.7 -1773.3 5.8 | 1 | 7 | 23.2 11.3 4.7 | 2 |  |
| `FH_SHL04_GAS_1_GFA_BESPOKE` | Redshaw's Store, petrol station, ground floor | -3160.3 6972.5 138.8 | 1 | 6 | 18.9 11.3 4.5 | 1 |  |
| `SN35_MOD_2_GFA_BESPOKE` | Rideout Customs, custom garage, ground floor | -870.7 977.7 1.7 | 1 | 2 | 16.7 28.7 5.8 | 1 |  |
| `BK04_SKY_1_GFA_BESPOKE` | Sky Garage, ground floor | -7.6 -929.5 162.8 | 1 | 3 | 49.4 77.6 8.2 | 8 | `bk_04_int_sky_a` |
| `NM11_CSR_1_BESPOKE` | Status Auto Imports, car showroom | -571.7 1471.7 1.9 | 1 | 2 | 64.3 63.7 9.7 | 3 |  |
| `NM03_MOD_1_GFA_BESPOKE` | Stockyard Speedshop, custom garage, ground floor | -247.3 1959.6 2.8 | 1 | 3 | 20.7 24.1 5.6 | 1 |  |
| `SS55_CSR_2_GFA_BESPOKE` | Sunrise Autos, car showroom, ground floor | -1632.7 -1799.1 4.3 | 1 | 1 | 24.6 24.4 11.3 |  |  |
| `SS68_MOD_1_BESPOKE` | Two Wheel Fury Motorsports, custom garage | -2075.1 -2104.7 3.9 | 1 | 4 | 12.7 21.0 5.5 | 1 |  |
| `INT_MOD_1_GFA_BESPOKE` | Versal Marine, custom garage, ground floor | 749.4 -1791.1 -0.1 | 1 | 1 | 29.6 31.8 19.5 | 1 |  |
| `ID21_MOD_1_GFA_BESPOKE` | Vice Auto Customs, custom garage, ground floor | -1607.8 396.1 2.3 | 1 | 4 | 14.8 36.5 5.5 | 1 |  |
| `NM05B_MOD_1_BESPOKE` | Vice Vinyl, custom garage | -398.2 1686.6 2.2 | 1 | 4 | 23.2 44.4 8.7 | 7 |  |
| `TW10_07D_MOD_1_GFA_BESPOKE` | Wasteland Off-Road, custom garage, ground floor | -6298.5 4233.4 22.8 | 1 | 1 | 22.9 20.8 7.1 | 1 |  |
| `LO_RTRK02_MOD_1_GFA_BESPOKE` | Whisler Motorsport, custom garage, ground floor | -6430.0 2605.0 16.7 | 1 | 4 | 27.3 28.3 7.8 | 1 |  |
| `NB02_GAS_1_GF` | Xero Gas + 247, petrol station, ground floor | 939.3 2909.1 5.6 | 1 | 7 | 23.3 11.5 4.7 | 3 |  |
| `NB_LEL02E_GAS_1_BESPOKE` | Xero Gas Station, petrol station | 159.3 4038.2 3.6 | 1 | 7 | 23.1 11.1 4.7 | 1 |  |
| `DS01_GAS_1_GF` | Xero Gas Station, petrol station, ground floor | -1106.6 -884.4 1.7 | 1 | 7 | 23.5 11.3 4.8 | 4 |  |
| `LO_SPL07_GAS_1_GF_BESPOKE` | Xero Gas Station, petrol station, ground floor | -1422.6 2520.9 13.7 | 1 | 7 | 23.3 11.2 4.7 | 3 |  |
| `MA_CFM02_GAS_1_GFA` | Xero Gas Station, petrol station, ground floor | -5313.3 1088.5 56.5 | 1 | 7 | 27.5 16.7 5.3 | 4 |  |
| `MA_MAR04_GAS_1_GFA` | Xero Gas Station, petrol station, ground floor | -4096.4 -2361.4 25.7 | 1 | 7 | 27.1 13.3 5.3 | 3 |  |
| `MA_MAR05_GAS_1_GFA_BESPOKE` | Xero Gas Station, petrol station, ground floor | -6229.2 -783.2 6.8 | 1 | 6 | 15.1 13.5 4.7 | 4 |  |
| `MA_SSF02_GAS_1_GFA_BESPOKE` | Xero Gas Station, petrol station, ground floor | -3635.9 733.0 3.2 | 1 | 7 | 27.1 13.2 5.3 | 3 |  |
| `MA_SSF02_GAS_2_GFA_BESPOKE` | Xero Gas Station, petrol station, ground floor | -3560.0 834.6 2.7 | 1 | 6 | 15.0 13.8 3.9 | 1 |  |
| `NB_NRB01_GAS_1_GFA_BESPOKE` | Xero Gas Station, petrol station, ground floor | -1273.6 6342.0 39.2 | 1 | 7 | 27.5 13.2 5.3 | 3 |  |
| `NM19_GAS_1_GF` | Xero Gas Station, petrol station, ground floor | -702.9 1154.8 2.2 | 1 | 7 | 23.7 11.3 4.7 | 4 |  |
| `SN02_GAS_1_GF` | Xero Gas Station, petrol station, ground floor | -622.1 1918.2 2.1 | 1 | 6 | 14.9 13.6 4.7 | 3 |  |
| `SN28_GAS_1_GF` | Xero Gas Station, petrol station, ground floor | -1289.3 996.3 3.9 | 1 | 7 | 27.1 13.3 5.2 | 3 |  |
| `SS18_GAS_1_GF` | Xero Gas Station, petrol station, ground floor | -1567.4 -90.8 2.4 | 1 | 4 | 6.3 16.0 4.6 | 1 |  |
| `SS63_GAS_1_GFA_BESPOKE` | Xero Gas Station, petrol station, ground floor | -1671.0 -2180.7 4.3 | 1 | 4 | 6.1 16.0 4.6 | 1 |  |
| `TR_ABI02_GAS_1_GF_BESPOKE` | Xero Gas Station, petrol station, ground floor | -6380.2 -6399.0 1.7 | 1 | 8 | 23.6 11.1 4.9 | 1 |  |
| `TW3_14_GAS_1_GFA` | Xero Gas Station, petrol station, ground floor | -2658.8 4157.0 22.8 | 1 | 7 | 23.4 11.3 4.7 | 4 |  |
| `TW4_31_GAS_1_GF` | Xero Gas Station, petrol station, ground floor | -6535.7 -186.2 8.4 | 1 | 7 | 23.3 11.3 4.7 | 1 |  |
| `SS55_CSR_1_GFA_BESPOKE` | Übermacht Dealers, car showroom, ground floor | -1617.1 -1884.5 4.3 | 1 | 1 | 24.4 25.7 9.7 |  |  |

## Public buildings

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `AP02B_TER_1_GFA_BESPOKE` | Autograph Aviation, station or terminal, ground floor | -2696.6 -78.7 3.4 | 1 | 2 | 27.5 29.7 9.6 |  |  |
| `TW2_01_PRN_1_GFA_BESPOKE` | Dept. Of Corrections, prison, ground floor | -2775.4 -2923.7 11.3 | 1 | 22 | 51.9 25.9 5.2 |  |  |
| `PO01D_FIR_1_GFA` | Fire Station 35, ground floor | 543.9 -568.8 4.7 | 1 | 9 | 30.3 20.1 4.0 | 1 |  |
| `PO01D_FIR_1_GFA_BESPOKE` | Fire Station 35, ground floor | 559.2 -566.9 4.6 | 1 | 1 | 11.6 17.5 4.8 |  |  |
| `SN04_FIR_1_BESPOKE` | Fire Station 9 | -788.5 1743.2 4.8 | 1 | 1 | 20.8 29.6 5.9 |  |  |
| `SN04_FIR_1_GF` | Fire Station 9, ground floor | -804.6 1721.8 4.8 | 1 | 6 | 11.7 16.8 3.7 |  |  |
| `NB18_SEC_1_BESPOKE` | Guard Station, security post | 1154.8 2402.2 4.6 | 1 | 2 | 6.0 6.1 2.7 |  |  |
| `TW2_20_POL_1_BESPOKE` | Hamlet Police Dept., police station | -2653.9 -3531.9 9.3 | 1 | 26 | 67.4 28.8 10.6 | 20 |  |
| `SN34_HSP_1_GFC_BESPOKE` | Hospital, ground floor | -1020.2 953.7 3.7 | 1 | 30 | 78.3 72.6 22.1 | 8 |  |
| `LO_PRI01_PRN_2_F1A_BESPOKE` | Leonida State Prison, floor 1 | -4994.9 1801.7 28.9 | 1 | 1 | 4.7 8.4 3.1 |  |  |
| `LO_PRI01_PRN_1_GFA_BESPOKE` | Leonida State Prison, ground floor | -4971.1 1741.4 25.9 | 1 | 1 | 12.6 15.4 3.0 |  |  |
| `LO_PRI01_PRN_2_GFA_BESPOKE` | Leonida State Prison, ground floor | -5023.3 1745.8 29.1 | 1 | 1 | 22.9 38.0 4.4 | 3 |  |
| `LO_PRI01_PRN_3_GFA_BESPOKE` | Leonida State Prison, ground floor | -5135.4 1641.1 24.4 | 1 | 1 | 20.1 15.3 3.8 | 1 |  |
| `INT_GDT_1_BESPOKE` | Leonida State Prison, guard post | -5338.6 1534.5 22.9 | 11 | 1 | 5.4 4.9 18.6 | 3 |  |
| `LO_RTRK01_MIL_1_GFA` | National Coast Guard, military building, ground floor | -7553.4 1942.1 1.8 | 1 | 18 | 36.6 41.4 12.0 | 1 |  |
| `LO_RTRK01_MIL_3_GFA` | Recovery Center, military building, ground floor | -7547.2 2023.0 1.8 | 1 | 3 | 16.7 12.2 4.2 | 1 |  |
| `NB43_HSP_1_GFA_BESPOKE` | St. Vitus Medical, hospital, ground floor | 1033.4 2091.6 -0.8 | 1 | 5 | 48.8 63.1 10.7 | 4 |  |
| `NB44_HSP_1_BESPOKE` | St. Vitus Treatment, hospital | 1189.7 2191.5 1.6 | 1 | 3 | 25.2 35.7 5.0 |  |  |
| `INT_TER_1_GFC_BESPOKE` | Station or terminal, ground floor | -2448.2 -806.6 8.1 | 1 | 16 | 87.7 93.6 11.5 |  |  |
| `INT_TER_2_GFA_BESPOKE` | Station or terminal, ground floor | -2333.5 -825.2 4.0 | 1 | 9 | 30.8 55.0 8.7 |  |  |
| `INT_TER_3_GFD_BESPOKE` | Station or terminal, ground floor | -2254.6 -833.1 19.3 | 1 | 1 | 114.6 114.6 3.5 |  |  |
| `INT_TER_3_GFE_BESPOKE` | Station or terminal, ground floor | -2254.6 -711.1 19.3 | 1 | 1 | 110.1 7.6 3.5 |  |  |
| `PO01_TER_1_GFA_BESPOKE` | Station or terminal, ground floor | 279.5 -331.2 10.7 | 1 | 3 | 248.5 36.2 21.9 | 63 |  |
| `SS17_TER_1_GFA_BESPOKE` | Station or terminal, ground floor | -1532.8 -203.8 18.8 | 1 | 8 | 69.0 104.8 24.3 |  |  |
| `SS17_TER_1_GFB_BESPOKE` | Station or terminal, ground floor | -1570.5 -274.2 17.5 | 1 | 4 | 111.8 66.3 12.6 |  |  |
| `INT_TOI_1_GFA_BESPOKE` | Toilets, ground floor | 440.5 3961.2 3.4 | 42 | 1 | 2.4 2.1 2.8 | 72 |  |
| `INT_TER_3_GFC_BESPOKE` | V. C. Metro Station, station or terminal, ground floor | -2156.4 -772.0 2.9 | 1 | 1 | 65.4 11.0 22.1 |  |  |
| `INT_TER_1_GFA_BESPOKE` | VCIA Central Terminal, station or terminal, ground floor | -2326.0 -772.1 9.3 | 1 | 7 | 26.8 173.6 13.6 |  |  |
| `INT_TER_1_GFB_BESPOKE` | VCIA Central Terminal, station or terminal, ground floor | -2357.3 -744.6 1.8 | 1 | 7 | 88.8 59.5 19.1 |  |  |
| `INT_TER_2_GFB_BESPOKE` | VCIA Central Terminal, station or terminal, ground floor | -2333.8 -787.4 -2.8 | 1 | 13 | 88.1 76.4 11.7 | 3 |  |
| `INT_TER_2_GFC_BESPOKE` | VCIA Central Terminal, station or terminal, ground floor | -2334.0 -715.4 4.0 | 1 | 6 | 33.3 35.6 11.6 |  |  |
| `INT_TER_3_GFA_BESPOKE` | VCIA Central Terminal, station or terminal, ground floor | -2299.7 -772.1 14.6 | 1 | 5 | 49.3 231.8 9.7 |  |  |
| `AP06_TER_1_F1` | VCIA N. Terminal D3, station or terminal, floor 1 | -2390.3 -532.2 47.4 | 1 | 1 | 8.7 2.5 3.0 |  |  |
| `AP06_TER_1_GF` | VCIA N. Terminal D3, station or terminal, ground floor | -2390.4 -534.6 23.3 | 1 | 1 | 8.3 8.9 4.0 |  |  |
| `INT_TER_3_GFB_BESPOKE` | VCIA, station or terminal, ground floor | -2203.4 -772.1 19.3 | 1 | 4 | 32.1 57.0 29.8 |  |  |
| `SN34_HSP_1_GFA_BESPOKE` | Vice City Hospital, ground floor | -1092.9 942.0 4.9 | 1 | 8 | 63.5 50.2 16.1 | 7 |  |
| `SN34_HSP_1_GFB_BESPOKE` | Vice City Hospital, ground floor | -1056.5 921.6 4.9 | 1 | 23 | 97.3 125.0 18.7 | 6 |  |
| `NM29_POL_2_GFA_BESPOKE` | Vice-Dale Police Dept., police station, ground floor | -817.4 798.3 -1.5 | 1 | 6 | 52.2 26.7 30.7 |  |  |
| `TR_SBY01_VIS_1_GFA_BESPOKE` | Visitor centre, ground floor | -2690.7 -4802.3 1.8 | 1 | 1 | 17.4 20.3 8.1 |  |  |

## Offices and industry

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `NB24_OFF_1_F2` | 524 Offices, floor 2 | 1534.8 1763.6 11.8 | 1 | 5 | 20.9 13.7 4.3 |  |  |
| `NB24_OFF_1_GF` | 524 Offices, ground floor | 1539.5 1750.7 3.9 | 1 | 4 | 12.8 9.7 3.8 |  |  |
| `NM06D_OFF_1_GFA` | Alpha Tower, offices, ground floor | -1.1 2358.8 1.9 | 1 | 1 | 3.7 27.0 4.8 |  |  |
| `NM06D_OFF_1_RT1` | Alpha Tower, offices, roof | -2.7 2357.2 36.9 | 1 | 1 | 9.5 3.0 3.1 |  |  |
| `NM30_OFF_1_RT3` | Anglin Courthouse, offices, roof | -702.5 789.0 48.2 | 1 | 1 | 2.8 5.0 3.5 |  |  |
| `SN39_BLB_1_BESPOKE` | Augie's Accounting, small office | -1052.5 760.4 3.8 | 1 | 5 | 12.9 10.4 2.7 | 4 |  |
| `INT_HNG_1_GFA_BESPOKE` | Autograph Aviation, hangar, ground floor | -2488.2 -88.6 3.2 | 2 | 4 | 46.7 39.3 14.3 | 3 |  |
| `KY44_TWR_1_F1A_BESPOKE` | Badger R&D Office, tower, floor 1 | -2647.8 -6030.6 29.9 | 1 | 1 | 5.8 3.9 11.4 |  |  |
| `KY44_TWR_1_GFA_BESPOKE` | Badger R&D Office, tower, ground floor | -2647.8 -6031.0 1.9 | 1 | 1 | 5.0 4.6 18.3 |  |  |
| `INT_BCT_1_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -533.8 -695.1 13.2 | 1 | 2 | 5.2 10.8 7.4 |  |  |
| `INT_BCT_2_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -1405.1 95.5 16.9 | 1 | 1 | 7.4 6.4 2.8 |  |  |
| `INT_BCT_3_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -1876.9 1037.0 12.9 | 1 | 1 | 5.3 5.3 7.9 |  |  |
| `INT_BCT_4_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -787.2 -740.5 11.6 | 1 | 3 | 5.2 5.2 11.6 |  |  |
| `INT_BCT_5_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -1216.4 -255.7 13.8 | 1 | 1 | 6.9 6.6 7.3 |  |  |
| `INT_BCT_6_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -718.5 -1701.0 10.6 | 19 | 2 | 7.1 4.6 5.7 | 22 |  |
| `INT_BCT_8_GFA_BESPOKE` | Bridge Control, drawbridge control cabin, ground floor | -108.8 1063.7 8.3 | 2 | 1 | 6.7 4.2 5.7 | 4 |  |
| `TW10_08D_OFF_1_GFA_BESPOKE` | Brooks Boatworks, offices, ground floor | -6574.7 4296.3 6.2 | 1 | 4 | 9.8 14.9 3.8 | 5 |  |
| `DN19_OFF_1_BESPOKE` | CBA Independent, offices | -853.4 -101.9 2.5 | 1 | 2 | 18.3 23.2 53.8 |  |  |
| `DN19_OFF_1_RT1` | CBA Independent, offices, roof | -848.6 -110.6 52.1 | 1 | 6 | 23.6 17.5 4.3 |  |  |
| `TW2_05_OFF_1_GFA_BESPOKE` | Caminos Associates, offices, ground floor | -2599.7 -3174.7 8.2 | 1 | 2 | 5.1 10.6 4.1 |  |  |
| `FH_SHL07_PLT_1_GFA_BESPOKE` | Carter Mining Co., factory, ground floor | -3896.6 8593.3 -1.1 | 1 | 2 | 24.9 20.1 17.6 | 5 |  |
| `TW5_08_OFF_1_GFA_BESPOKE` | Cellerica Center, offices, ground floor | -1294.2 2698.9 9.9 | 1 | 4 | 24.5 40.2 4.4 | 2 |  |
| `VI13_POT_1_GFA_BESPOKE` | Chatfield Storage, site office, ground floor | 118.7 359.0 6.1 | 1 | 2 | 9.9 4.8 2.8 | 4 |  |
| `DN20_OFF_1_BESPOKE` | Cospace, offices | -757.3 -165.1 2.0 | 1 | 1 | 15.5 27.7 8.4 | 2 |  |
| `DN20_OFF_1_RT1` | Cospace, offices, roof | -761.7 -170.8 49.4 | 1 | 2 | 6.8 8.4 3.7 |  |  |
| `INT_BCT_7_GFA_BESPOKE` | Drawbridge control cabin, ground floor | -2145.2 1016.8 4.6 | 16 | 1 | 5.8 3.7 2.6 | 24 |  |
| `SB13_OFF_1_F1A` | Effluvia, offices, floor 1 | 1471.7 1356.2 42.2 | 1 | 1 | 6.1 7.3 4.3 |  |  |
| `TW2_18_SBS_1_GF` | Electrical substation, ground floor | -2193.7 -3389.7 6.4 | 1 | 1 | 6.1 6.3 3.0 |  |  |
| `VI14_SBS_1_GFA_BESPOKE` | Electrical substation, ground floor | 1114.4 63.6 4.5 | 1 | 2 | 10.4 6.2 3.2 |  |  |
| `MA_SQR08_PLT_1_GFA` | Factory, ground floor | -5398.9 -1125.2 37.4 | 1 | 7 | 245.5 101.6 26.2 | 3 |  |
| `NB_NRB01_PLT_1_GFA_BESPOKE` | Factory, ground floor | -784.7 6488.7 4.9 | 1 | 1 | 13.2 20.7 23.6 |  |  |
| `MA_SQR03_PLT_1_GFA_BESPOKE` | Goliath Global, factory, ground floor | -3753.1 -985.7 2.9 | 1 | 1 | 24.8 18.5 7.8 |  |  |
| `ID23D_ARM_1_GFA_BESPOKE` | Gun workshop, ground floor | -2394.2 1170.8 1.5 | 1 | 2 | 26.9 18.8 7.4 | 2 |  |
| `TR_MARI02_HNG_1_BESPOKE` | H J Edwards Airport, hangar | -5935.2 -2395.3 1.6 | 1 | 2 | 46.1 28.0 11.0 | 1 |  |
| `TR_MARI02_OFF_1_BESPOKE` | H J Edwards Airport, offices | -5918.7 -2440.4 1.7 | 1 | 2 | 30.1 30.8 8.7 |  |  |
| `SN31_LAW_1_BESPOKE` | H. S. Legal Services, law firm | -1491.1 887.9 2.7 | 1 | 1 | 36.6 20.1 6.2 | 2 |  |
| `SN31_LAW_1_F1A` | H. S. Legal Services, law firm, floor 1 | -1483.2 892.3 20.7 | 1 | 2 | 10.8 15.9 9.1 |  |  |
| `TW2_03_OFF_1_GF` | Hamlet Car Wash, offices, ground floor | -3006.8 -3242.7 9.4 | 1 | 1 | 4.8 7.9 3.7 |  |  |
| `AP12C_HNG_1_GFA_BESPOKE` | Hangar Services Vice, ground floor | -1906.1 -349.3 2.4 | 1 | 5 | 35.9 41.1 13.8 |  |  |
| `INT_HNG_2_GFA_BESPOKE` | Hangar, ground floor | -1628.8 3502.1 30.0 | 3 | 1 | 19.3 17.2 5.5 | 16 |  |
| `DN06_OFF_1_BESPOKE` | Harrelson Building, offices | -891.2 312.4 1.9 | 1 | 3 | 35.0 41.6 17.4 | 1 |  |
| `DN06_OFF_1_RT1` | Harrelson Building, offices, roof | -899.2 294.2 41.2 | 1 | 4 | 13.7 16.5 6.1 |  |  |
| `DN06_OFF_1_RT2` | Harrelson Building, offices, roof | -860.0 328.8 41.0 | 1 | 4 | 13.7 16.5 6.1 |  |  |
| `TW3_23_OFF_1_GFA_BESPOKE` | Hog Stars, offices, ground floor | -2780.5 4057.7 22.7 | 1 | 2 | 16.5 14.0 5.4 | 7 |  |
| `DN08_OFF_1_BESPOKE` | Kensinger Tower, offices | -741.3 305.7 2.3 | 1 | 2 | 25.0 27.4 9.3 |  |  |
| `DN08_OFF_1_RT1` | Kensinger Tower, offices, roof | -743.2 311.4 50.4 | 1 | 2 | 8.3 17.9 5.9 |  |  |
| `MA_MAR03_OFF_1_GFA_BESPOKE` | Kingfishers Shack, offices, ground floor | -3465.6 -4472.9 2.3 | 1 | 3 | 8.8 10.8 4.7 | 2 |  |
| `NB43_SBS_1_GF` | LPL Building, electrical substation, ground floor | 1043.8 2264.2 2.3 | 1 | 1 | 4.4 4.8 3.0 |  |  |
| `DN32_SBS_1_GF` | LPL Substation, electrical substation, ground floor | -943.0 -653.2 2.0 | 1 | 2 | 10.2 11.1 4.6 |  |  |
| `ID23_SBS_1_GF` | LPL Substation, electrical substation, ground floor | -2713.5 976.1 2.8 | 1 | 2 | 10.4 9.7 4.6 |  |  |
| `ID23_SBS_2_GF` | LPL Substation, electrical substation, ground floor | -2640.2 989.1 2.9 | 1 | 3 | 10.0 7.1 7.1 |  |  |
| `ID23_SBS_3_GF` | LPL Substation, electrical substation, ground floor | -2629.9 970.7 3.9 | 1 | 4 | 10.5 17.1 4.2 |  |  |
| `INT_SBS_1_GFA` | LPL Substation, electrical substation, ground floor | -6482.1 3472.5 5.2 | 2 | 1 | 9.0 9.4 4.6 | 3 |  |
| `KY32B_SBS_1_GFA` | LPL Substation, electrical substation, ground floor | -2057.8 -5621.7 7.6 | 1 | 3 | 10.1 7.1 8.1 |  |  |
| `NM10_SBS_1_GF` | LPL Substation, electrical substation, ground floor | -597.9 1540.8 2.0 | 1 | 2 | 10.4 6.2 3.2 |  |  |
| `INT_LAB_1_GFA_BESPOKE` | Laboratory, ground floor | -9680.1 3353.0 -30.4 | 5 | 1 | 12.4 4.6 3.7 | 5 |  |
| `INT_LAB_2_GFA_BESPOKE` | Laboratory, ground floor | -5714.4 -1584.3 -18.4 | 2 | 14 | 41.8 89.0 8.1 | 6 |  |
| `NB_TPK06_BRN_1_GFA_BESPOKE` | Land of Plenty Farms, barn, ground floor | -2440.8 6482.7 174.4 | 1 | 1 | 15.6 16.9 7.6 |  |  |
| `DN19_OFF_2_RT1` | Limit Tower, offices, roof | -886.1 -145.0 96.4 | 1 | 1 | 10.6 3.8 4.3 |  |  |
| `DN19_OFF_2_RT2` | Limit Tower, offices, roof | -884.7 -122.8 96.4 | 1 | 1 | 7.7 4.1 4.0 |  |  |
| `DN10_LAW_1_BESPOKE` | Lucretia Law Group, law firm | -543.8 202.5 1.6 | 1 | 4 | 22.4 27.7 16.3 | 4 |  |
| `LO_AFM01_HNG_1_GFA_BESPOKE` | McKittrick Farm, hangar, ground floor | -4041.9 4061.3 37.3 | 1 | 1 | 15.8 23.4 9.0 |  |  |
| `DN28_OFF_1_GFA_BESPOKE` | Megamundo, offices, ground floor | -469.0 -293.2 1.5 | 1 | 2 | 26.8 32.9 6.9 | 4 |  |
| `INT_HNG_3_GFA_BESPOKE` | Mile Zero Air Station, hangar, ground floor | -7193.1 -6932.4 2.9 | 1 | 1 | 67.5 44.1 20.7 |  |  |
| `TR_ABI18_HNG_1_GFA_BESPOKE` | Mile Zero Air Station, hangar, ground floor | -7190.0 -6871.1 2.9 | 1 | 1 | 22.2 25.1 8.0 |  |  |
| `NB_LEL05_OFF_1_GFA_BESPOKE` | Mount Hailes Club, offices, ground floor | -1145.5 5349.9 34.3 | 1 | 4 | 14.8 22.3 4.9 | 3 |  |
| `DN21_OFF_1_BESPOKE` | New Quay Plaza, offices | -470.9 -153.8 1.5 | 1 | 1 | 17.0 29.4 8.0 | 2 |  |
| `DN21_OFF_1_GF` | New Quay Plaza, offices, ground floor | -481.8 -151.5 1.9 | 1 | 13 | 14.5 30.8 9.2 |  |  |
| `DN19_OFF_2_BESPOKE` | Offices | -885.7 -133.9 2.1 | 1 | 1 | 27.7 28.5 13.3 | 1 |  |
| `NM30_OFF_1_BESPOKE` | Offices | -694.9 785.4 2.3 | 1 | 1 | 11.5 29.4 8.9 | 4 |  |
| `INT_OFF_1_F1A_BESPOKE` | Offices, floor 1 | -142.0 3140.3 2.0 | 18 | 1 | 5.7 5.1 4.3 | 56 |  |
| `NM30_OFF_1_F1A` | Offices, floor 1 | -690.4 766.4 7.0 | 1 | 2 | 9.4 22.7 4.1 |  |  |
| `NM30_OFF_1_F1B` | Offices, floor 1 | -706.2 786.4 6.9 | 1 | 1 | 11.7 9.9 3.6 |  |  |
| `TW3_12_OFF_1_F1A_BESPOKE` | Offices, floor 1 | -2786.5 4367.6 25.3 | 1 | 5 | 13.6 22.8 6.3 | 1 |  |
| `NM30_OFF_1_F2A` | Offices, floor 2 | -675.9 764.3 15.0 | 1 | 2 | 5.8 8.1 3.7 |  |  |
| `NM30_OFF_1_F2B` | Offices, floor 2 | -684.6 772.9 15.0 | 1 | 1 | 6.8 2.5 3.7 |  |  |
| `NM30_OFF_1_F2C` | Offices, floor 2 | -699.2 790.8 16.1 | 1 | 1 | 10.9 10.8 3.7 |  |  |
| `DN28_OFF_1_F3A_BESPOKE` | Offices, floor 3 | -471.9 -293.7 76.4 | 1 | 24 | 28.4 34.7 12.7 | 17 |  |
| `DN28_OFF_1_F4A_BESPOKE` | Offices, floor 4 | -471.9 -293.7 96.3 | 1 | 13 | 28.3 34.7 37.5 | 3 |  |
| `INT_OFF_2_GFA_BESPOKE` | Offices, ground floor | -2956.8 -4129.0 1.4 | 3 | 2 | 7.8 4.4 3.4 | 11 |  |
| `INT_OFF_3_GFA_BESPOKE` | Offices, ground floor | -1384.3 617.9 819.6 | 1 | 2 | 34.4 23.3 11.2 |  | `sn_30_president_office` |
| `MA_MAR03_OFF_2_GFA_BESPOKE` | Offices, ground floor | -3984.4 -3517.0 1.7 | 1 | 1 | 6.0 3.5 3.4 |  |  |
| `NM15_OFF_1_GF` | Offices, ground floor | -617.9 1279.2 1.9 | 1 | 2 | 4.2 7.6 3.0 |  |  |
| `NM30_OFF_1_GFA` | Offices, ground floor | -693.4 766.4 2.3 | 1 | 2 | 13.0 28.7 4.7 |  |  |
| `NM30_OFF_1_GFB` | Offices, ground floor | -706.2 786.4 3.3 | 1 | 1 | 11.7 9.9 4.2 |  |  |
| `NM30_OFF_1_GFC` | Offices, ground floor | -683.4 796.9 3.7 | 1 | 1 | 4.4 6.6 15.4 |  |  |
| `TW2_13_OFF_1_GF` | Offices, ground floor | -2674.8 -3476.1 7.0 | 1 | 3 | 18.7 17.4 3.6 | 2 |  |
| `DN21_OFF_1_RT1` | Offices, roof | -473.2 -151.8 87.5 | 1 | 3 | 20.3 24.5 8.7 |  |  |
| `NM30_OFF_1_RT1` | Offices, roof | -697.5 764.3 48.2 | 1 | 1 | 9.1 5.3 3.5 |  |  |
| `NM30_OFF_1_RT2` | Offices, roof | -686.0 775.1 48.2 | 1 | 1 | 3.2 6.4 3.4 |  |  |
| `MA_MAR04_OFF_1_BESPOKE` | Paradise RV Park, offices | -4050.0 -3130.8 6.4 | 1 | 4 | 16.2 8.4 3.3 |  |  |
| `LO_RCY01_REC_1_GFA_BESPOKE` | Recycling centre, ground floor | -2367.9 2674.1 18.4 | 1 | 1 | 131.6 83.9 34.8 |  |  |
| `MA_MAR03_LAB_1_GFA_BESPOKE` | Research Facility, laboratory, ground floor | -3972.7 -4096.3 1.6 | 1 | 1 | 9.5 10.1 4.7 | 1 |  |
| `TW10_08D_POT_1_F1A_BESPOKE` | Site office, floor 1 | -6523.5 4328.4 5.7 | 1 | 1 | 4.4 9.7 2.8 | 5 |  |
| `INT_POT_1_GFA_BESPOKE` | Site office, ground floor | -4759.0 2238.8 14.4 | 12 | 1 | 10.1 4.6 2.8 | 34 |  |
| `INT_POT_2_GFA_BESPOKE` | Site office, ground floor | -1720.6 762.7 3.5 | 15 | 1 | 10.0 4.8 3.3 | 34 |  |
| `SS50_OFF_1_GFA_BESPOKE` | Slator Towing Inc, offices, ground floor | -1438.8 -1334.5 3.3 | 1 | 1 | 4.8 5.3 3.0 | 1 |  |
| `AP14_OFF_1_GFA_BESPOKE` | Transport Security, offices, ground floor | -1857.6 -989.0 3.7 | 1 | 7 | 16.4 25.2 15.3 | 7 |  |
| `SB13_OFF_1_BESPOKE` | Urban Edge, offices | 1500.9 1344.1 2.4 | 1 | 2 | 38.1 30.1 5.2 | 1 |  |
| `VK01_SBS_1_GF` | Waste Water Plant, electrical substation, ground floor | 727.8 -1360.2 3.5 | 1 | 1 | 6.0 5.6 4.0 |  |  |
| `VK01_SBS_2_GF` | Waste Water Plant, electrical substation, ground floor | 530.7 -1399.3 4.6 | 1 | 3 | 6.5 9.3 4.3 |  |  |
| `VK01_SBS_3_GF` | Waste Water Plant, electrical substation, ground floor | 465.0 -1247.3 2.5 | 1 | 3 | 37.1 30.3 18.7 | 1 |  |

## Warehouses and storerooms

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `AP03_LOK_1_GFA` | 2853 VCIA Building, storage unit, ground floor | -1710.8 -1022.3 1.8 | 1 | 1 | 4.7 8.5 3.6 |  |  |
| `TW3_01_WHS_1_GFA` | A. C. Refinery, warehouse, ground floor | -2967.4 3396.4 14.7 | 1 | 1 | 15.2 21.6 6.5 |  |  |
| `TW3_26_WHS_1_GFA` | A. C. Warehouse, ground floor | -2903.1 3719.5 17.1 | 1 | 1 | 23.4 14.1 6.8 |  |  |
| `MA_MAR02_WHS_1_GFA_BESPOKE` | Abandoned Hangar, warehouse, ground floor | -2738.6 -4259.4 1.1 | 1 | 6 | 20.4 27.1 6.6 | 1 |  |
| `FH_SHL07_LOK_1_GFA_BESPOKE` | Abandoned Shed, storage unit, ground floor | -4009.1 8298.0 51.5 | 1 | 1 | 6.3 8.9 5.8 |  |  |
| `TW7_19_STR_1_GFA` | Antiqui-Tease, storeroom, ground floor | -4895.8 -3394.9 2.1 | 1 | 2 | 7.3 9.1 3.8 |  |  |
| `MA_SPS01_WHS_1_GFA_BESPOKE` | Apollo Aggregates, warehouse, ground floor | -1835.0 -2884.5 3.9 | 1 | 3 | 31.9 13.0 9.0 | 3 |  |
| `VK02_WHS_2_GFA` | Aqua Stadium, warehouse, ground floor | 595.2 -1830.8 2.0 | 1 | 2 | 14.2 7.9 4.0 | 2 |  |
| `TW4_26_LOK_1_GFA` | August Lamar, storage unit, ground floor | -6856.6 113.5 10.9 | 1 | 1 | 4.8 7.7 3.1 |  |  |
| `LO_DHL02_WHS_1_GFA_BESPOKE` | Avery Allen & Co., warehouse, ground floor | -4399.0 5583.6 108.4 | 1 | 1 | 13.7 20.3 6.0 |  |  |
| `ID23D_WHS_1_GF` | B. E. Warehouse, ground floor | -2609.9 1377.5 7.5 | 1 | 7 | 34.1 37.8 12.2 |  |  |
| `INT_BRM_1_GFA_BESPOKE` | Back room, ground floor | -1181.4 -1189.9 2.0 | 2 | 1 | 8.8 4.5 3.3 | 8 |  |
| `INT_BRM_2_GFA_BESPOKE` | Back room, ground floor | -762.3 649.5 2.1 | 6 | 1 | 5.4 4.5 3.3 | 17 |  |
| `INT_BRM_3_GFA_BESPOKE` | Back room, ground floor | -648.2 214.9 2.3 | 9 | 2 | 7.9 5.7 3.5 | 23 |  |
| `INT_BAS_1_GFA_BESPOKE` | Basement, ground floor | -3765.8 4216.7 44.4 | 2 | 1 | 11.9 5.2 2.9 | 2 |  |
| `DS23_WHS_1_GFA` | Bayou, warehouse, ground floor | -1199.3 -1716.4 3.0 | 1 | 1 | 4.5 8.0 3.8 |  |  |
| `NM32_STR_1_F2_BESPOKE` | Big House Storage, storeroom, floor 2 | -624.8 722.6 26.0 | 1 | 3 | 24.2 35.1 7.8 |  |  |
| `NM32_STR_1_GF_BESPOKE` | Big House Storage, storeroom, ground floor | -617.2 735.1 2.1 | 1 | 4 | 14.2 13.1 28.0 | 1 |  |
| `KY40_STR_1_GFA` | Billie's Gift Shop, storeroom, ground floor | -2375.0 -5862.0 2.7 | 1 | 1 | 4.8 6.4 3.7 |  |  |
| `TR_MARI02_WHS_2_BESPOKE` | Boat House, warehouse | -6018.2 -2442.3 1.3 | 1 | 1 | 27.8 21.5 9.6 |  |  |
| `DN10_WHS_1_F1A` | Break Inn, warehouse, floor 1 | -479.4 305.4 12.5 | 1 | 1 | 8.0 9.4 4.8 |  |  |
| `DN10_WHS_1_GFA` | Break Inn, warehouse, ground floor | -490.1 310.4 2.8 | 1 | 10 | 51.2 41.3 6.5 |  |  |
| `DN10_WHS_1_RT` | Break Inn, warehouse, roof | -477.4 305.4 47.8 | 1 | 5 | 18.5 11.7 5.1 |  |  |
| `TW7_06_WHS_1_GF` | Breakwater Yard, warehouse, ground floor | -5253.5 -3026.5 2.3 | 1 | 5 | 19.3 43.3 6.6 | 7 |  |
| `SN01C_WHS_1_GF` | Brock's Antiques, warehouse, ground floor | -396.0 2248.9 2.1 | 1 | 4 | 28.4 18.4 4.3 |  |  |
| `TW10_08D_STR_1_GFA_BESPOKE` | Brooks Boatworks, storeroom, ground floor | -6567.2 4283.8 2.2 | 1 | 2 | 14.3 9.6 9.6 | 2 |  |
| `TW10_08D_WHS_2_GFA_BESPOKE` | Brooks Boatworks, warehouse, ground floor | -6559.4 4334.0 -1.1 | 1 | 6 | 33.7 31.2 19.5 | 4 |  |
| `ID12_WHS_1_GF` | Buddy's Auto Scrap, warehouse, ground floor | -2535.8 611.1 2.3 | 1 | 7 | 21.8 22.0 5.6 |  |  |
| `SN30_WHS_1_GF` | C. S. Shipping Co., warehouse, ground floor | -1520.9 728.2 3.2 | 1 | 11 | 25.7 37.6 6.8 |  |  |
| `TW3_14_LOK_1_GFA` | C.H.O. Appliances, storage unit, ground floor | -2631.6 4093.5 23.0 | 1 | 1 | 5.4 7.4 3.7 |  |  |
| `LO_SLV02_STR_1_GFA_BESPOKE` | Camp Moonflower, storeroom, ground floor | -4203.7 1920.0 11.3 | 1 | 1 | 10.2 7.2 3.7 |  |  |
| `NM15_LOK_1_GF` | Cappo Appliances, storage unit, ground floor | -647.0 1305.1 1.7 | 1 | 1 | 12.0 7.1 5.7 |  |  |
| `LO_DHL01_UTL_1_GFA_BESPOKE` | Cell Tower, utility room, ground floor | -5246.8 5576.0 204.1 | 1 | 1 | 4.3 8.3 3.0 | 2 |  |
| `SS35_WHS_2_GF` | Compass Marine, warehouse, ground floor | -1150.5 -588.4 2.3 | 1 | 7 | 24.0 29.2 4.6 |  |  |
| `ID09B_STR_1_GF` | Cooper Shipping, storeroom, ground floor | -1975.7 749.8 2.2 | 1 | 2 | 9.7 13.9 4.3 |  |  |
| `TW3_18_LOK_1_GFA` | Cpt. O'Malley Marina, storage unit, ground floor | -2390.8 3961.6 22.6 | 1 | 1 | 6.2 8.5 3.1 |  |  |
| `TW3_18_WHS_1_GFA` | Cpt. O'Malley Marina, warehouse, ground floor | -2308.4 3924.7 22.6 | 1 | 1 | 12.0 19.7 5.6 |  |  |
| `AP15_WHS_1_GF` | DTH Depot, warehouse, ground floor | -1830.9 -1076.9 3.5 | 1 | 15 | 32.8 56.7 11.0 |  |  |
| `FH_SHL04_UTL_1_GFA_BESPOKE` | Dam, utility room, ground floor | -2886.9 6898.1 118.5 | 1 | 3 | 9.3 6.5 3.9 |  |  |
| `MA_MAR03_UTL_1_GFA_BESPOKE` | Destroyed Warehouse, utility room, ground floor | -3524.3 -4498.6 1.4 | 1 | 1 | 8.2 9.7 4.2 | 2 |  |
| `SS35B_LOK_1_GFA` | Dive Supplies, storage unit, ground floor | -1125.3 -676.3 2.9 | 1 | 2 | 8.6 8.2 3.9 |  |  |
| `SS35B_LOK_3_GFA` | Dive Supplies, storage unit, ground floor | -1143.4 -683.9 2.3 | 1 | 1 | 5.2 8.0 3.7 |  |  |
| `FH_SHL06_STR_1_GFA_BESPOKE` | Dock Coal Co., storeroom, ground floor | -3498.4 7587.5 72.2 | 1 | 1 | 10.6 22.8 7.9 |  |  |
| `NM24_WHS_1_GF` | Dolos Exotic Rental, warehouse, ground floor | -790.5 883.3 2.1 | 1 | 5 | 12.0 31.8 6.5 |  |  |
| `DN20_UTL_1_RT1` | Driscoll Tower, utility room, roof | -717.3 -153.3 52.3 | 1 | 1 | 8.1 30.8 7.2 |  |  |
| `TW2_24_WHS_2_GFA` | Eager Beaver, warehouse, ground floor | -2572.3 -3714.2 7.3 | 1 | 1 | 8.5 21.3 4.1 | 2 |  |
| `SN44_LOK_1_GF` | Edin 99 Dollar Store, storage unit, ground floor | -1191.6 688.1 2.9 | 1 | 1 | 9.1 11.0 4.2 |  |  |
| `SS49_LOK_1_GF` | FUPO Auto Parts, storage unit, ground floor | -1403.4 -1231.2 2.4 | 1 | 1 | 4.7 7.5 4.2 |  |  |
| `LO_SPL05_WHS_1_GFA_BESPOKE` | Farmfix, warehouse, ground floor | -1189.9 3744.7 34.4 | 1 | 2 | 33.0 24.9 10.9 | 8 |  |
| `ID11B_WHS_1_GF` | Frank's Freight, warehouse, ground floor | -1581.0 644.5 3.3 | 1 | 4 | 13.6 14.7 4.4 |  |  |
| `TW10_06_LOK_1_GF` | Gellhorn Drive-In, storage unit, ground floor | -6531.6 3972.1 8.5 | 1 | 2 | 11.5 8.0 4.8 |  |  |
| `NM10_WHS_1_GFA` | Going Spare, warehouse, ground floor | -652.4 1475.8 2.0 | 1 | 8 | 47.9 28.2 5.7 |  |  |
| `MA_SQR03_UTL_1_GFA_BESPOKE` | Goliath Global, utility room, ground floor | -3749.4 -988.4 16.8 | 1 | 1 | 5.6 17.7 13.4 | 4 |  |
| `SS41_LOK_1_GF` | Gran Calidad En Boat Detailing, storage unit, ground floor | -1316.0 -614.9 2.5 | 1 | 1 | 3.7 5.5 3.0 |  |  |
| `LO_INT103_WHS_1_GFA` | Gray Storage, warehouse, ground floor | -4681.7 1843.0 10.6 | 1 | 6 | 63.9 53.7 14.5 |  |  |
| `SS49_LOK_2_GFA` | Grime Fighters, storage unit, ground floor | -1383.8 -1096.3 2.5 | 1 | 1 | 5.0 12.3 3.2 |  |  |
| `TR_MARI02_WHS_1_BESPOKE` | H J Edwards Airport, warehouse | -5901.5 -2460.8 1.7 | 1 | 2 | 15.2 32.5 6.0 |  |  |
| `NB19_LOK_2_GFA` | H. R. Plastic Surgery, storage unit, ground floor | 1503.1 2150.6 4.8 | 1 | 1 | 4.8 7.4 3.7 |  |  |
| `TW2_14_STR_1_GFA` | Hamlet Pharmacy, storeroom, ground floor | -2530.0 -3391.9 8.9 | 1 | 2 | 6.6 9.1 3.9 |  |  |
| `TW2_24_WHS_1_GF` | Hamlet Storage, warehouse, ground floor | -2503.4 -3612.7 6.8 | 1 | 2 | 15.9 22.7 6.7 | 1 |  |
| `NB15_STR_1_GFA_BESPOKE` | Hoopla Construction, storeroom, ground floor | 1959.5 1723.7 -2.4 | 1 | 1 | 69.8 60.6 6.8 |  |  |
| `SN01_WHS_1_GF` | Immaginazione, warehouse, ground floor | -390.5 2128.3 2.1 | 1 | 7 | 25.5 22.6 5.2 | 1 |  |
| `NM03_WHS_2_GFA` | In House, warehouse, ground floor | -232.3 2029.6 2.0 | 1 | 2 | 14.7 9.3 4.1 |  |  |
| `TW3_08_WHS_1_GFA` | Irons Building Supply, warehouse, ground floor | -3023.5 3965.9 21.2 | 1 | 4 | 22.5 17.9 9.3 | 3 |  |
| `LO_LKL04_WHS_1_GFA_BESPOKE` | J. F. Seaplane Base, warehouse, ground floor | -1516.4 4488.7 20.8 | 1 | 2 | 23.3 17.3 7.7 | 1 |  |
| `SN18_WHS_1_GFA_BESPOKE` | Janjak's Garage, warehouse, ground floor | -1268.6 1201.5 3.4 | 1 | 6 | 18.1 16.5 6.3 | 6 |  |
| `KY35_LOK_1_BESPOKE` | Jason's House, storage unit | -2348.5 -5521.2 1.9 | 1 | 1 | 4.0 5.9 3.0 | 3 |  |
| `SS04_WHS_1_GFA_BESPOKE` | Jet Set Photography, warehouse, ground floor | -1672.5 257.4 2.6 | 1 | 1 | 11.8 18.7 6.4 |  |  |
| `ID15_WHS_1_GF` | Juice Loose, warehouse, ground floor | -1998.4 450.0 3.8 | 1 | 6 | 39.3 23.0 5.7 |  |  |
| `TW10_04D_WHS_2_GFA` | June Import & Export, warehouse, ground floor | -6498.9 3559.0 4.2 | 1 | 1 | 12.3 22.7 5.0 | 8 |  |
| `ID19_WHS_1_GF` | Keep Safe Storage, warehouse, ground floor | -2106.4 324.5 2.6 | 1 | 16 | 65.8 41.8 11.1 |  |  |
| `KY37_STR_1_GFA` | Key Lento Canoes & Kayaks, storeroom, ground floor | -2316.4 -5725.4 3.0 | 1 | 3 | 12.2 9.8 3.5 |  |  |
| `KY37_WHS_1_GFA` | Keyline Painters, warehouse, ground floor | -2251.2 -5651.2 3.5 | 1 | 4 | 25.2 15.0 5.2 | 2 |  |
| `FH_SHL06_STR_2_GFA_BESPOKE` | Killtelligence, storeroom, ground floor | -2789.0 7371.9 69.2 | 1 | 1 | 10.0 8.8 4.7 | 11 |  |
| `MA_MAR03_WHS_1_GFA_BESPOKE` | Kingfishers Dock, warehouse, ground floor | -3474.5 -4558.9 1.4 | 1 | 1 | 11.2 5.9 3.1 | 3 |  |
| `MA_MAR03_STR_2_GFA_BESPOKE` | Kingfishers Shack, storeroom, ground floor | -3501.3 -4453.1 1.4 | 1 | 1 | 9.3 9.9 4.6 | 2 |  |
| `TR_MARI03_STR_1_GFA_BESPOKE` | Kingfishers Shack, storeroom, ground floor | -4482.6 -4434.6 1.4 | 1 | 1 | 4.9 3.2 2.9 | 2 |  |
| `TR_MARI03_STR_2_GFA_BESPOKE` | Kingfishers Shack, storeroom, ground floor | -4504.8 -4432.6 3.0 | 1 | 1 | 10.8 6.5 4.3 | 5 |  |
| `NM14_WHS_1_GF` | Kirkwood Distribution, warehouse, ground floor | -662.3 1344.2 1.6 | 1 | 4 | 16.9 46.6 6.3 | 2 |  |
| `SS56_WHS_1_GF` | Krystal Inc Electronics, warehouse, ground floor | -1712.4 -1813.9 5.0 | 1 | 1 | 23.2 44.9 6.1 | 3 |  |
| `SS31_LOK_1_GF` | LIC Office, storage unit, ground floor | -1570.2 -596.7 2.3 | 1 | 6 | 23.4 19.3 5.1 |  |  |
| `SS36_UTL_1_GF` | LPL Building, utility room, ground floor | -1180.2 -315.4 3.1 | 1 | 1 | 6.9 3.6 3.1 |  |  |
| `TW10_04D_WHS_1_GFA` | LPL Building, warehouse, ground floor | -6483.4 3502.6 6.0 | 1 | 1 | 12.1 14.8 5.6 |  |  |
| `SN19_STR_1_GF` | La Perle Coin Laundry, storeroom, ground floor | -1178.9 1183.2 3.9 | 1 | 7 | 16.8 16.3 9.9 |  |  |
| `ID08_WHS_1_GFA` | Leonida Carrier Ltd, warehouse, ground floor | -2317.2 684.6 2.3 | 1 | 7 | 26.1 38.7 7.0 | 2 |  |
| `LO_FTS06_LOK_1_GFA_BESPOKE` | Leonida Customs, storage unit, ground floor | -7664.0 4681.3 5.0 | 1 | 3 | 12.1 16.8 7.0 |  |  |
| `ID21_STR_1_GF` | Levelheaded Co., storeroom, ground floor | -1744.2 338.4 1.7 | 1 | 2 | 7.7 21.9 4.4 |  |  |
| `SB22_LOK_4_GFA` | Lockup, storage unit, ground floor | 1762.3 430.6 2.4 | 1 | 1 | 5.6 7.5 3.6 | 2 |  |
| `SN16_LOK_1_GF` | Lockup, storage unit, ground floor | -985.4 1350.8 3.6 | 1 | 2 | 8.8 8.1 3.7 | 2 |  |
| `TW7_14_LOK_1_GFA` | Marina Building, storage unit, ground floor | -4943.4 -3180.1 1.3 | 1 | 1 | 3.9 6.2 3.1 |  |  |
| `SS32_LOK_1_GFA` | Marvin's Marine, storage unit, ground floor | -1359.6 -518.9 2.8 | 1 | 1 | 5.3 7.6 4.0 |  |  |
| `TW2_15_STR_1_GFA` | McClane Ventilation, storeroom, ground floor | -2343.7 -3426.5 8.2 | 1 | 2 | 7.1 15.7 4.2 | 3 |  |
| `LO_AFM02_WHS_1_GFA_BESPOKE` | McKittrick Farm, warehouse, ground floor | -3954.4 4024.6 45.1 | 1 | 1 | 14.0 20.7 6.4 | 6 |  |
| `VI14_WHS_1_GF` | National Coast Guard, warehouse, ground floor | 1085.3 -13.0 4.0 | 1 | 17 | 67.6 26.9 10.0 | 3 |  |
| `KY33_WHS_1_GF` | New Wave Customs, warehouse, ground floor | -2086.2 -5681.4 4.1 | 1 | 5 | 29.9 16.2 9.5 |  |  |
| `TW2_14_LOK_1_GF` | Nova Auto Repair, storage unit, ground floor | -2486.3 -3378.0 9.2 | 1 | 3 | 11.2 6.4 4.4 | 1 |  |
| `TW10_02C_LOK_1_GF` | Olsen Paper Co., storage unit, ground floor | -6463.1 3102.3 3.5 | 1 | 2 | 8.5 10.7 4.7 |  |  |
| `ID16_WHS_1_GF` | Orlov Logistics, warehouse, ground floor | -1924.4 423.2 2.4 | 1 | 15 | 32.0 29.6 7.7 |  |  |
| `TW7_04_STR_1_GF` | Palmer Fisheries, storeroom, ground floor | -5386.2 -3110.4 2.4 | 1 | 2 | 10.7 22.7 9.3 | 1 |  |
| `TW5_13_WHS_1_GF` | Paper Boys, warehouse, ground floor | -1021.0 2938.2 11.1 | 1 | 14 | 53.0 80.9 11.2 | 2 |  |
| `ID13_WHS_1_GF` | Paradise Taxi, warehouse, ground floor | -2372.1 486.0 2.3 | 1 | 2 | 13.6 16.1 6.1 |  |  |
| `TW7_08_WHS_1_GF` | Paul Fisher & Sons, warehouse, ground floor | -5175.3 -3153.2 2.4 | 1 | 3 | 17.2 33.9 7.4 |  |  |
| `TW4_26_STR_1_GFA_BESPOKE` | Pet Pep Veterinary, storeroom, ground floor | -6834.6 -0.9 8.5 | 1 | 3 | 7.6 10.8 4.4 |  |  |
| `NM35_WHS_1_GFA` | Pizza Pete, warehouse, ground floor | -594.4 660.6 1.9 | 1 | 2 | 13.6 12.6 4.2 |  |  |
| `PO01B_UTL_1_GFA` | Port VC Offices, utility room, ground floor | 292.0 -467.1 5.3 | 1 | 3 | 25.2 9.3 4.6 |  |  |
| `PO01B_UTL_1_RT1` | Port VC Offices, utility room, roof | 307.6 -461.8 26.2 | 1 | 5 | 9.1 14.0 7.0 |  |  |
| `PO01_WHS_1_GF` | Port VC Terminal, warehouse, ground floor | 238.4 -339.4 4.0 | 1 | 9 | 30.5 36.4 6.6 |  |  |
| `PO01_WHS_3_GF` | Port VC Terminal, warehouse, ground floor | 386.7 -379.2 4.0 | 1 | 9 | 22.8 36.5 6.8 |  |  |
| `TW10_11B_WHS_1_GFA` | Powell's Construction, warehouse, ground floor | -6239.2 3467.5 7.7 | 1 | 7 | 29.9 18.1 5.8 | 1 |  |
| `SN16_LOK_2_GF` | Prince Minimarket, storage unit, ground floor | -1007.1 1358.4 3.6 | 1 | 1 | 4.8 11.2 3.7 |  |  |
| `LO_RTRK02_WHS_2_GFA` | Qwick-Fix Autocare, warehouse, ground floor | -6742.3 2499.7 13.5 | 1 | 4 | 19.9 32.2 7.5 |  |  |
| `LO_RTRK02_WHS_1_GFA` | Raceway Garage, warehouse, ground floor | -6780.0 2343.2 17.7 | 1 | 4 | 19.9 32.2 7.5 |  |  |
| `SN36_WHS_1_GF` | Rewind Video, warehouse, ground floor | -1391.3 834.4 2.7 | 1 | 4 | 33.6 11.5 4.0 |  |  |
| `TW3_13_STR_1_GFA` | Rickie's Tires Co., storeroom, ground floor | -2712.4 4371.5 22.7 | 1 | 1 | 4.8 6.8 3.8 |  |  |
| `SS03_WHS_1_GFA` | Ride & Glide, warehouse, ground floor | -1786.1 150.2 2.3 | 1 | 1 | 24.7 25.6 6.6 |  |  |
| `TW7_22_WHS_1_GF` | Royal Bay Marina, warehouse, ground floor | -4575.8 -3259.0 1.8 | 1 | 9 | 32.0 74.6 12.4 |  |  |
| `SN04_LOK_1_GF` | Ruth & Tamar's Market, storage unit, ground floor | -833.5 1716.5 5.5 | 1 | 1 | 8.7 12.1 4.9 |  |  |
| `SS34_WHS_1_GFA` | S. P. Construction, warehouse, ground floor | -1272.8 -573.5 2.6 | 1 | 2 | 12.1 9.8 4.5 |  |  |
| `ID11B_DLV_1_GFA_BESPOKE` | Saber Shipping, shipping depot, ground floor | -1556.1 596.9 3.3 | 1 | 4 | 33.3 17.1 10.7 | 4 |  |
| `MA_CNW06_WHS_1_GFA` | Safe Hands Storage, warehouse, ground floor | -4400.0 -250.9 12.1 | 1 | 2 | 23.1 17.7 6.8 | 1 |  |
| `DN05_WHS_1_GFA_BESPOKE` | Sahara Arena, warehouse, ground floor | -326.0 445.2 0.3 | 1 | 6 | 65.0 19.4 6.9 |  |  |
| `SN22_WHS_1_GF` | Samuel's Carpentry, warehouse, ground floor | -960.8 1138.1 3.5 | 1 | 3 | 12.1 27.3 5.9 |  |  |
| `SS65_WHS_1_GF` | Schlott Construction, warehouse, ground floor | -2016.4 -2035.2 4.2 | 1 | 11 | 32.3 20.7 5.1 |  |  |
| `TW2_13_WHS_1_GF` | Sequoia Theater, warehouse, ground floor | -2630.4 -3457.8 9.1 | 1 | 2 | 9.6 28.7 4.2 |  |  |
| `INT_SHD_1_GFA_BESPOKE` | Shed, ground floor | -4253.5 6544.7 278.2 | 19 | 1 | 3.4 3.0 3.4 | 49 |  |
| `SN03_WHS_1_GF` | Ship Shapes, warehouse, ground floor | -1049.5 1611.1 3.6 | 1 | 6 | 12.4 22.0 8.2 |  |  |
| `VK02_WHS_1_GF` | Ski Surgeon, warehouse, ground floor | 778.8 -1789.6 2.1 | 1 | 3 | 29.7 20.7 6.0 |  |  |
| `SS50_WHS_1_GF` | Slator Towing Inc, warehouse, ground floor | -1433.8 -1353.1 3.0 | 1 | 3 | 12.6 9.0 4.2 | 2 |  |
| `SB11_LOK_3_GFA` | Slice City, storage unit, ground floor | 1787.9 737.4 3.0 | 1 | 1 | 5.8 8.1 4.4 |  |  |
| `SN02_WHS_1_GFA` | Sound4Sound, warehouse, ground floor | -403.7 1926.3 2.4 | 1 | 5 | 20.3 36.6 8.6 | 4 |  |
| `SS50_STR_2_GFA` | Southside Storage, storeroom, ground floor | -1416.6 -1298.7 2.8 | 1 | 1 | 5.3 11.7 4.6 |  |  |
| `SS50_STR_2_GFB` | Southside Storage, storeroom, ground floor | -1402.9 -1298.3 2.0 | 1 | 3 | 5.2 20.8 3.6 | 2 |  |
| `SS50_WHS_2_GFA_BESPOKE` | Southside Storage, warehouse, ground floor | -1412.5 -1286.5 2.1 | 1 | 1 | 15.5 10.7 4.2 | 2 |  |
| `NB43_WHS_1_GFA` | St. Vitus ICU, warehouse, ground floor | 932.5 2162.2 1.6 | 1 | 2 | 8.3 20.7 4.0 |  |  |
| `NB43_WHS_1_GFB` | St. Vitus ICU, warehouse, ground floor | 928.0 2176.1 1.6 | 1 | 2 | 8.3 20.7 4.0 |  |  |
| `NB43_WHS_2_GFA` | St. Vitus Medical, warehouse, ground floor | 1044.6 2165.2 2.8 | 1 | 1 | 13.4 15.6 5.9 |  |  |
| `NB43_WHS_2_GFB` | St. Vitus Medical, warehouse, ground floor | 983.9 2145.1 2.8 | 1 | 1 | 12.3 14.8 5.6 |  |  |
| `KY42_STR_1_GFA` | Steven Construction, storeroom, ground floor | -2484.3 -6013.5 3.6 | 1 | 1 | 8.9 4.8 4.7 |  |  |
| `FH_SHL02_WHS_1_GFA_BESPOKE` | Stone Hills Sawmill, warehouse, ground floor | -4008.5 6860.0 99.8 | 1 | 1 | 29.0 23.9 13.4 | 1 |  |
| `AP11_LOK_1_GFA` | Storage unit, ground floor | -2149.0 -997.1 4.0 | 1 | 1 | 4.4 7.8 3.2 |  |  |
| `AP11_LOK_2_GFA` | Storage unit, ground floor | -2143.0 -1178.5 4.0 | 1 | 1 | 4.2 7.6 3.0 |  |  |
| `DN19_LOK_1_GF` | Storage unit, ground floor | -865.5 -109.3 2.1 | 1 | 1 | 4.6 8.7 4.6 |  |  |
| `DN20_LOK_1_GF` | Storage unit, ground floor | -716.6 -140.5 2.0 | 1 | 1 | 9.1 10.7 4.3 |  |  |
| `DN32_LOK_1_GF` | Storage unit, ground floor | -990.3 -652.3 2.0 | 1 | 1 | 4.9 7.2 3.7 |  |  |
| `DS20_LOK_1_GFA` | Storage unit, ground floor | -1141.2 -1556.9 3.3 | 1 | 1 | 3.5 5.9 3.1 |  |  |
| `DS20_LOK_2_GFA` | Storage unit, ground floor | -1189.0 -1640.9 3.1 | 1 | 1 | 4.4 7.7 3.1 |  |  |
| `INT_LOK_1_GFA_BESPOKE` | Storage unit, ground floor | -917.7 885.7 3.5 | 9 | 1 | 6.2 4.8 4.2 | 23 |  |
| `INT_LOK_2_GFA_BESPOKE` | Storage unit, ground floor | 1919.6 574.3 2.4 | 8 | 1 | 4.5 7.3 3.4 | 20 |  |
| `INT_LOK_3_GFA_BESPOKE` | Storage unit, ground floor | -1825.9 442.1 2.4 | 10 | 2 | 7.1 11.1 4.4 | 22 |  |
| `INT_LOK_4_GFA_BESPOKE` | Storage unit, ground floor | -348.2 1712.0 2.0 | 2 | 2 | 14.5 11.0 4.6 | 3 |  |
| `INT_LOK_5_GFA_BESPOKE` | Storage unit, ground floor | -673.5 1382.3 2.1 | 4 | 1 | 7.0 8.8 4.0 | 4 |  |
| `NM18_LOK_1_GFA_BESPOKE` | Storage unit, ground floor | -843.8 1131.3 2.1 | 1 | 1 | 5.0 7.1 3.8 | 3 |  |
| `NM18_LOK_2_GFA_BESPOKE` | Storage unit, ground floor | -847.5 1122.5 2.1 | 1 | 1 | 4.5 7.1 3.6 |  |  |
| `NM19_LOK_1_GF` | Storage unit, ground floor | -666.0 1172.6 6.1 | 1 | 1 | 4.3 9.2 3.2 |  |  |
| `SB03_LOK_1_GFA` | Storage unit, ground floor | 1811.2 1049.5 3.1 | 1 | 1 | 4.7 7.7 3.6 |  |  |
| `SB41_LOK_1_GFA` | Storage unit, ground floor | 2032.4 -501.6 2.0 | 1 | 1 | 4.6 7.2 3.6 |  |  |
| `SS15_LOK_1_GFA_BESPOKE` | Storage unit, ground floor | -1134.0 389.7 2.3 | 1 | 3 | 12.8 21.9 9.6 | 4 |  |
| `TW10_04C_LOK_1_GFA_BESPOKE` | Storage unit, ground floor | -6424.5 3339.4 3.9 | 1 | 1 | 12.6 40.0 6.8 | 4 |  |
| `TW10_08_LOK_1_GF` | Storage unit, ground floor | -6388.8 4427.1 10.0 | 1 | 1 | 9.5 5.7 4.4 |  |  |
| `TW2_01_LOK_2_GFA_BESPOKE` | Storage unit, ground floor | -2945.1 -2656.5 8.1 | 1 | 1 | 10.7 6.6 4.1 | 1 |  |
| `TW3_22_LOK_1_GFA_BESPOKE` | Store n' Bolt, storage unit, ground floor | -2926.2 4212.7 22.6 | 1 | 1 | 15.0 6.2 4.1 | 2 |  |
| `AP05_STR_1_GFA` | Storeroom, ground floor | -2157.0 -563.5 4.1 | 1 | 1 | 5.0 12.3 4.6 |  |  |
| `AP05_STR_2_GFA` | Storeroom, ground floor | -2066.2 -585.9 4.0 | 1 | 2 | 5.3 15.7 3.7 |  |  |
| `AP05_STR_3_GFA` | Storeroom, ground floor | -2021.4 -588.3 4.0 | 1 | 1 | 5.0 6.8 3.6 |  |  |
| `AP07_STR_1_GFA` | Storeroom, ground floor | -2520.2 -522.5 4.0 | 1 | 1 | 5.2 11.7 4.6 |  |  |
| `AP07_STR_2_GFA` | Storeroom, ground floor | -2463.3 -532.5 4.0 | 1 | 2 | 5.5 15.7 3.6 |  |  |
| `AP08_STR_1_GFA` | Storeroom, ground floor | -2434.1 -783.6 4.1 | 1 | 1 | 5.0 6.8 3.7 |  |  |
| `AP08_STR_2_GFA` | Storeroom, ground floor | -2484.0 -785.9 4.1 | 1 | 1 | 4.8 6.6 4.6 |  |  |
| `AP08_STR_3_GFA` | Storeroom, ground floor | -2577.2 -764.1 4.1 | 1 | 1 | 4.7 6.6 4.6 |  |  |
| `AP11_STR_1_GFA` | Storeroom, ground floor | -2142.3 -1059.6 4.0 | 1 | 1 | 4.7 6.6 4.7 |  |  |
| `AP11_STR_1_GFB` | Storeroom, ground floor | -2158.5 -1098.8 4.1 | 1 | 1 | 4.7 6.6 4.7 |  |  |
| `AP11_STR_2_GFA` | Storeroom, ground floor | -2154.7 -999.1 4.1 | 1 | 1 | 4.7 11.7 4.6 |  |  |
| `AP11_STR_3_GFA` | Storeroom, ground floor | -2144.9 -1028.5 4.0 | 1 | 2 | 5.6 15.7 3.7 |  |  |
| `TW4_20_STR_1_GFA` | Storeroom, ground floor | -6892.2 289.0 12.5 | 1 | 1 | 5.4 7.2 4.6 |  |  |
| `VI13_STR_1_GF` | Storeroom, ground floor | 440.3 197.9 1.5 | 1 | 1 | 7.4 15.2 4.0 |  |  |
| `DS04_LOK_1_GFA` | Sunrise Motel, storage unit, ground floor | -949.2 -936.3 2.1 | 1 | 1 | 4.2 12.0 3.1 |  |  |
| `SN44_LOK_2_GF` | Superior Auto Parts, storage unit, ground floor | -1137.3 735.0 3.8 | 1 | 3 | 8.8 11.5 4.6 |  |  |
| `TW4_10_WHS_1_GFA_BESPOKE` | Temner Technologies, warehouse, ground floor | -6624.0 510.2 10.7 | 1 | 3 | 31.1 38.9 9.9 | 1 |  |
| `SB51_LOK_1_GFA` | The Grain of Truth, storage unit, ground floor | 1348.8 506.1 3.3 | 1 | 1 | 4.5 7.4 3.7 | 2 |  |
| `SB51_WHS_1_GFA` | The Grain of Truth, warehouse, ground floor | 1355.7 552.4 3.5 | 1 | 1 | 9.1 18.2 4.9 |  |  |
| `SB01C_STR_1_GFA` | The Kimberley Hotel, storeroom, ground floor | 1961.1 993.3 2.1 | 1 | 2 | 5.6 15.7 4.0 |  |  |
| `SB01C_STR_2_GFA` | The Kimberley Hotel, storeroom, ground floor | 1965.7 990.5 6.1 | 1 | 1 | 9.5 4.7 3.9 |  |  |
| `ID23C_STR_2_GFA` | Tisha-Wocka Market, storeroom, ground floor | -2795.6 759.9 2.8 | 1 | 1 | 5.6 8.8 3.6 |  |  |
| `AP14_LOK_1_GFA` | Transport Security, storage unit, ground floor | -1857.0 -1011.9 3.7 | 1 | 1 | 6.2 7.6 3.8 |  |  |
| `AP14_LOK_1_GFB` | Transport Security, storage unit, ground floor | -1827.5 -1026.7 3.7 | 1 | 1 | 4.5 7.4 3.6 |  |  |
| `KY51_STR_1_GFA` | Trawls Deep, storeroom, ground floor | -3257.3 -6551.7 1.9 | 1 | 1 | 4.9 11.6 3.7 | 1 |  |
| `DN05_UTL_1_GFA` | Utility room, ground floor | -217.9 450.4 6.3 | 1 | 2 | 25.2 19.2 8.0 |  |  |
| `INT_UTL_1_GFA` | Utility room, ground floor | -6419.0 3748.3 11.6 | 4 | 1 | 7.7 7.7 4.0 | 10 |  |
| `INT_UTL_2_GFA_BESPOKE` | Utility room, ground floor | -4751.6 5970.8 228.0 | 15 | 1 | 6.1 4.5 3.0 | 48 |  |
| `NB_LEL02_UTL_1_GFA` | Utility room, ground floor | -70.4 4067.2 5.6 | 1 | 2 | 13.6 9.3 5.2 |  |  |
| `TW10_07B_UTL_1_GFA` | Utility room, ground floor | -6387.6 4226.5 11.4 | 1 | 2 | 10.4 8.0 3.8 |  |  |
| `SS19_WHS_1_GFA` | V. C. Boat Storage, warehouse, ground floor | -1351.1 -186.9 2.3 | 1 | 1 | 12.2 19.6 5.8 |  |  |
| `AP05_LOK_1_GF` | VCIA Allied Air Hangar, storage unit, ground floor | -2059.9 -482.3 4.0 | 1 | 1 | 4.8 7.4 3.6 |  |  |
| `AP05_WHS_1_GFA` | VCIA N. Terminal, warehouse, ground floor | -2006.7 -555.3 4.0 | 1 | 1 | 10.1 20.4 4.4 |  |  |
| `AP03_LOK_2_GFA` | VCIA, storage unit, ground floor | -1636.5 -1280.4 2.0 | 1 | 1 | 4.6 7.2 3.7 |  |  |
| `AP03_LOK_3_GFA` | VCIA, storage unit, ground floor | -1709.3 -1406.2 1.8 | 1 | 1 | 4.5 7.2 3.7 |  |  |
| `AP12_LOK_1_GFA` | VCIA, storage unit, ground floor | -1922.2 -502.6 2.3 | 1 | 1 | 4.8 7.4 3.8 |  |  |
| `DS37_STR_1_GF` | Vice City Hall, storeroom, ground floor | -942.2 -2182.8 0.6 | 1 | 3 | 12.9 16.7 5.7 |  |  |
| `VK04_LOK_2_GFA` | Vice City Oceanarium, storage unit, ground floor | 10.6 -1751.1 4.4 | 1 | 1 | 5.0 7.6 4.1 |  |  |
| `VK04_STR_1_GFA` | Vice City Oceanarium, storeroom, ground floor | 128.2 -1581.0 3.2 | 1 | 1 | 4.7 6.8 3.7 |  |  |
| `NM03_WHS_1_GFA` | Vice Noveltease, warehouse, ground floor | -194.8 2031.5 2.0 | 1 | 1 | 21.9 12.4 6.2 | 3 |  |
| `ID20_WHS_1_GF` | Vice Print, warehouse, ground floor | -2011.8 326.9 2.5 | 1 | 1 | 23.8 23.0 6.3 |  |  |
| `NB19_LOK_1_GF` | Vice Re:Designed, storage unit, ground floor | 1475.5 2163.2 4.1 | 1 | 1 | 4.1 12.0 3.2 | 1 |  |
| `SS35_WHS_1_GF` | Vice-Dale Water Dept., warehouse, ground floor | -1244.0 -416.5 3.3 | 1 | 12 | 34.1 20.3 12.9 | 3 |  |
| `SN22_WHS_2_GF` | Victor's Autocare, warehouse, ground floor | -1013.0 1180.5 4.2 | 1 | 4 | 13.6 14.0 5.2 |  |  |
| `LO_AFM05_WHS_1_GFA_BESPOKE` | Walker Farm, warehouse, ground floor | -4712.2 4152.4 41.7 | 1 | 1 | 27.7 21.3 8.8 | 3 |  |
| `ID14_WHS_1_GF` | Warehouse, ground floor | -2148.0 431.1 3.7 | 1 | 2 | 12.2 22.1 9.7 |  |  |
| `MA_SFM12_WHS_1_GFA_BESPOKE` | Warehouse, ground floor | -3117.2 -2042.7 1.6 | 1 | 1 | 13.7 20.7 6.6 | 2 |  |
| `MA_SQR05_WHS_1_GFA_BESPOKE` | Warehouse, ground floor | -3536.0 -2011.5 2.9 | 1 | 3 | 19.8 32.0 7.5 | 2 |  |
| `NB_TPK03_WHS_1_GFA_BESPOKE` | Warehouse, ground floor | -1360.2 7117.8 31.2 | 1 | 1 | 13.7 20.8 6.3 | 3 |  |
| `NM02C_WHS_1_GFA` | Warehouse, ground floor | -91.8 2130.1 2.0 | 1 | 6 | 35.1 50.9 25.5 |  |  |
| `SB17_WHS_1_GFA` | Warehouse, ground floor | 1808.1 604.9 2.1 | 1 | 2 | 21.9 11.3 6.3 | 4 |  |
| `TW2_14_WHS_1_GFA_BESPOKE` | Warehouse, ground floor | -2484.2 -3408.2 8.9 | 1 | 2 | 16.7 12.7 6.4 | 6 |  |
| `TW2_19_WHS_1_GFA` | Warehouse, ground floor | -2761.5 -3515.5 4.9 | 1 | 1 | 8.5 13.1 4.1 |  |  |
| `TW7_04_WHS_1_GFA` | Warehouse, ground floor | -5359.6 -3130.0 3.2 | 1 | 1 | 12.6 17.9 6.3 | 3 |  |
| `VK04_WHS_1_GF` | Warehouse, ground floor | 180.0 -1647.9 2.6 | 1 | 8 | 19.8 13.6 4.6 |  |  |
| `LO_INT101_LOK_1_BESPOKE` | Warehouse, storage unit | -5441.9 3595.7 67.0 | 1 | 2 | 18.3 13.8 5.5 | 1 |  |
| `PO02C_LOK_1_GFA` | Warehouse, storage unit, ground floor | 1286.5 -578.7 4.3 | 1 | 1 | 5.4 8.6 3.7 |  |  |
| `PO02E_LOK_1_GFA` | Warehouse, storage unit, ground floor | 1419.4 -686.4 4.1 | 1 | 1 | 4.9 8.7 3.7 |  |  |
| `SB22_LOK_2_GFA` | Warehouse, storage unit, ground floor | 1780.6 469.6 2.5 | 1 | 1 | 5.1 7.4 3.7 |  |  |
| `SB22_LOK_3_GFA` | Warehouse, storage unit, ground floor | 1763.7 389.4 2.0 | 1 | 1 | 5.3 7.6 3.7 |  |  |
| `SN18_LOK_1_GF` | Warehouse, storage unit, ground floor | -1298.5 1251.0 3.2 | 1 | 1 | 5.1 8.7 3.7 |  |  |
| `SS09_LOK_1_GFA` | Warehouse, storage unit, ground floor | -1421.3 182.5 1.6 | 1 | 3 | 11.1 27.0 6.3 | 6 |  |
| `SS35B_LOK_2_GFA` | Warehouse, storage unit, ground floor | -1164.9 -657.3 2.3 | 1 | 1 | 4.7 7.7 3.8 |  |  |
| `SS47_LOK_1_GFA` | Warehouse, storage unit, ground floor | -1546.8 -1076.0 2.4 | 1 | 1 | 5.0 7.8 3.9 |  |  |
| `SS54_LOK_1_GFA` | Warehouse, storage unit, ground floor | -1645.3 -1651.8 6.3 | 1 | 1 | 8.3 7.6 5.4 |  |  |
| `TW10_02C_LOK_2_GF` | Warehouse, storage unit, ground floor | -6483.3 3099.5 3.0 | 1 | 1 | 5.6 10.1 3.4 |  |  |
| `NM04_STR_1_GF` | Warehouse, storeroom, ground floor | -457.9 1793.0 3.2 | 1 | 16 | 33.4 32.4 8.7 | 2 |  |
| `VK01_UTL_3_GF` | Waste Water Plant, utility room, ground floor | 563.4 -1176.1 4.0 | 1 | 4 | 7.0 15.7 7.4 |  |  |
| `VK01_UTL_4_GF` | Waste Water Plant, utility room, ground floor | 558.1 -1198.9 4.4 | 1 | 1 | 5.9 5.6 3.0 |  |  |
| `VK01_UTL_5_GF` | Waste Water Plant, utility room, ground floor | 435.8 -1371.6 4.4 | 1 | 1 | 6.1 4.6 3.2 |  |  |
| `VK01_WHS_1_GFA` | Waste Water Plant, warehouse, ground floor | 423.0 -1381.5 4.0 | 1 | 1 | 9.5 20.7 4.7 |  |  |
| `VK01_WHS_2_GFA` | Waste Water Plant, warehouse, ground floor | 581.8 -1219.9 3.6 | 1 | 1 | 8.3 9.6 4.0 |  |  |
| `ID27_WHS_1_GFA` | Water Control Plant, warehouse, ground floor | -1628.5 1415.6 2.9 | 1 | 5 | 18.5 22.3 5.2 |  |  |
| `SS35B_LOK_4_GFA` | Waterway Coastal, storage unit, ground floor | -1195.9 -724.8 2.3 | 1 | 1 | 6.3 7.7 3.9 |  |  |
| `SS35B_LOK_4_GFB` | Waterway Coastal, storage unit, ground floor | -1176.1 -718.5 2.3 | 1 | 1 | 5.0 8.0 3.7 |  |  |
| `LO_PEN01_UTL_1_GFA` | Wild Hog Airfield, utility room, ground floor | -7244.0 3419.2 5.8 | 1 | 1 | 4.8 5.9 3.0 |  |  |
| `VI13_LOK_1_GFA` | Wildland Zoo, storage unit, ground floor | 375.9 423.3 3.2 | 1 | 1 | 4.6 7.3 3.6 |  |  |
| `SS31_LOK_2_GFA` | Willie's Service Center, storage unit, ground floor | -1429.6 -552.2 2.2 | 1 | 1 | 8.0 7.5 3.6 |  |  |
| `ID18_WHS_1_GF` | Worn Out Warehouse, ground floor | -1624.5 448.7 3.3 | 1 | 2 | 11.9 8.0 4.0 |  |  |
| `MA_CFM06_WHS_1_GFA_BESPOKE` | Wyman's Auto Salvage, warehouse, ground floor | -5978.5 -170.0 2.1 | 1 | 5 | 29.7 16.0 8.4 | 3 |  |
| `SN22_LOK_2_GF` | Ziggy's Auto Shop, storage unit, ground floor | -1010.4 1260.1 3.8 | 1 | 4 | 9.3 14.4 4.3 |  |  |
| `SN22_STR_1_GF` | Ziggy's Auto Shop, storeroom, ground floor | -1019.1 1274.3 3.8 | 1 | 1 | 4.9 11.6 3.7 |  |  |
| `SS24_STR_1_GF` | ¡Bienvenidos!, storeroom, ground floor | -1040.8 155.1 2.2 | 1 | 2 | 9.2 9.6 3.8 |  |  |

## Hideouts and other places

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `MA_MAR02_BKR_2_GFA_BESPOKE` | Abandoned Site, bunker, ground floor | -2647.0 -4165.2 -1.3 | 1 | 3 | 8.5 16.0 8.0 | 2 |  |
| `MA_MAR02_BKR_2_GFB_BESPOKE` | Abandoned Site, bunker, ground floor | -2660.3 -4178.5 -9.5 | 1 | 9 | 48.4 70.2 6.9 |  |  |
| `NB_NRB01_ABD_1_GFA_BESPOKE` | Abandoned building, ground floor | -1118.3 6437.1 31.0 | 1 | 2 | 10.1 17.7 5.4 | 2 |  |
| `TW4_26_FEN_1_GFA_BESPOKE` | Andrews Antiques, fence, ground floor | -6852.6 179.4 18.1 | 1 | 1 | 12.5 21.1 4.2 | 2 |  |
| `INT_ABD_1_GFA_BESPOKE` | Benson Rentals, abandoned building, ground floor | -5705.8 6790.6 6.1 | 1 | 1 | 5.8 9.1 3.6 | 3 |  |
| `KY41_FEN_1_GFA_BESPOKE` | Brian's Marina, fence, ground floor | -2538.4 -5856.7 0.3 | 1 | 2 | 33.3 55.4 15.6 | 9 |  |
| `FH_SDF02_BKR_1_GFA_BESPOKE` | Bunker, ground floor | -1755.3 8535.9 -1.7 | 1 | 3 | 31.9 7.7 11.4 |  |  |
| `NB_RNF01_BKR_1_GFA_BESPOKE` | Bunker, ground floor | -2555.1 5447.2 33.7 | 1 | 5 | 9.5 36.2 6.2 | 29 |  |
| `INT_YHT_2_GFA_BESPOKE` | Calypso Yacht, ground floor | 1278.5 -24.5 2.0 | 1 | 7 | 7.3 29.7 6.7 |  | `raulshouseboat_02_intb` |
| `SS10_ABD_1_GFA_BESPOKE` | Caribbean Cuisine, abandoned building, ground floor | -1359.9 443.1 1.2 | 1 | 1 | 27.3 9.4 4.9 |  |  |
| `SS58_ABD_1_GFA_BESPOKE` | Community Center, abandoned building, ground floor | -1690.4 -1968.7 4.1 | 1 | 1 | 9.0 12.1 4.6 | 5 |  |
| `MA_SSF02_ABD_1_GFA_BESPOKE` | Cougar's Cave, abandoned building, ground floor | -3338.3 860.4 5.9 | 1 | 7 | 20.4 10.7 4.2 |  |  |
| `NM18_FEN_1_GFA_BESPOKE` | Fence, ground floor | -832.0 1091.2 2.1 | 1 | 2 | 6.6 11.5 5.9 | 1 |  |
| `SN11_FEN_1_GFA_BESPOKE` | Fence, ground floor | -812.5 1423.6 6.1 | 1 | 2 | 6.1 7.6 2.8 |  |  |
| `NB15_FEN_1_GFA_BESPOKE` | Hoopla Construction, fence, ground floor | 1935.7 1711.7 4.6 | 1 | 1 | 9.7 4.5 2.9 |  |  |
| `MA_MAR05_BKR_1_GFA_BESPOKE` | IAA Black Site, bunker, ground floor | -5699.1 -1627.5 4.2 | 1 | 12 | 46.4 65.7 10.7 | 2 |  |
| `ID23F_FEN_1_GFA_BESPOKE` | Leonida Auto World, fence, ground floor | -2642.4 844.5 2.5 | 1 | 3 | 20.1 39.5 6.4 | 1 |  |
| `TW2_12_ABD_1_GFA_BESPOKE` | Lisandra's Clothing, abandoned building, ground floor | -2621.4 -3357.6 8.2 | 1 | 2 | 9.5 12.1 4.5 | 1 |  |
| `TW7_02_ABD_1_F1A_BESPOKE` | M. Station Radar Base, abandoned building, floor 1 | -4974.8 -2557.1 6.7 | 1 | 1 | 14.4 7.1 3.1 | 2 |  |
| `TW7_02_ABD_1_GFA_BESPOKE` | M. Station Radar Base, abandoned building, ground floor | -4949.0 -2549.2 1.9 | 1 | 5 | 31.9 20.1 5.5 | 4 |  |
| `TR_ABI18_COR_1_GFA_BESPOKE` | Mile Zero Air Station, interior, ground floor | -7207.2 -7044.8 3.1 | 1 | 2 | 27.8 8.6 3.1 |  |  |
| `INT_YHT_1_GFA_BESPOKE` | Otaria, yacht, ground floor | 356.9 1694.1 1.7 | 1 | 7 | 7.3 29.7 6.7 | 5 | `billionare_fun_calypso_yacht_milo` |
| `NB_WEI01_BKR_1_GFA_BESPOKE` | Presidential Bunker, ground floor | 131.8 5285.4 0.1 | 1 | 6 | 25.6 19.5 5.5 |  |  |
| `NM05B_PLN_1_BESPOKE` | Pronto Art, interior | -334.8 1670.8 2.1 | 1 | 5 | 18.7 34.0 6.7 | 35 |  |
| `INT_BOR_2_GFA_BESPOKE` | Pronto Art, vault door mechanism, ground floor | -333.5 1671.2 -11.8 | 1 | 1 | 33.5 41.5 7.9 | 1 |  |
| `LO_PEN01_ABD_1_GFA_BESPOKE` | Radio Station, abandoned building, ground floor | -7485.2 3257.3 36.0 | 1 | 5 | 20.4 26.6 5.2 | 2 |  |
| `SN04_STH_1_GFA_BESPOKE` | San4San Stash House, ground floor | -784.7 1709.2 4.8 | 1 | 5 | 13.5 14.4 2.9 | 5 |  |
| `INT_SHP_3_F1A` | Ship, floor 1 | 413.8 -309.0 36.8 | 1 | 1 | 8.9 30.9 3.3 |  |  |
| `INT_SHP_3_F1B` | Ship, floor 1 | 253.5 -266.1 36.8 | 1 | 1 | 8.0 27.1 3.3 | 1 |  |
| `INT_SHP_2_GFA` | Ship, ground floor | 4583.3 -3665.8 27.0 | 4 | 6 | 15.0 16.8 5.6 | 5 | `sea_city_01_cship_med_int1` |
| `INT_SHP_2_GFB` | Ship, ground floor | 4585.9 -3668.0 23.8 | 16 | 3 | 15.0 16.7 3.3 | 5 | `sea_city_01_cship_med_int2` |
| `INT_SHP_2_GFC` | Ship, ground floor | 4585.9 -3668.0 7.3 | 8 | 3 | 15.1 16.5 3.3 | 3 | `sea_city_01_cship_med_int10` |
| `INT_SHP_2_GFD` | Ship, ground floor | 4582.5 -3665.1 -4.6 | 4 | 1 | 27.8 21.9 12.0 | 6 | `sea_city_01_cship_med_int11` |
| `INT_SHP_2_GFF` | Ship, ground floor | -6495.6 -4380.9 -6.4 | 12 | 1 | 27.7 16.2 16.5 | 33 | `0x220d8b1c33d62e34` |
| `INT_SHP_2_GFG` | Ship, ground floor | -6486.5 -4365.8 -6.4 | 9 | 1 | 27.7 19.2 16.5 | 31 | `0x47d268a8b269a23b` |
| `INT_SHP_3_GFA` | Ship, ground floor | 413.8 -309.0 9.5 | 1 | 3 | 26.3 30.3 6.3 | 2 |  |
| `INT_SHP_3_GFB` | Ship, ground floor | 251.3 -265.5 9.5 | 1 | 3 | 18.3 30.3 6.3 |  |  |
| `INT_SHP_4_GFA` | Ship, ground floor | 1475.0 -539.4 30.0 | 10 | 1 | 5.6 15.0 3.1 |  |  |
| `INT_BOR_1_GFA_BESPOKE` | Sinfrontera Bank, vault door mechanism, ground floor | -964.0 -1236.0 -30.0 | 1 | 1 | 58.5 59.0 9.6 | 5 | `ds_13_bor_minigame` |
| `TW10_07B_STH_1_GFA_BESPOKE` | Stash House, ground floor | -6358.2 4326.0 12.0 | 1 | 6 | 12.0 14.4 2.7 | 7 |  |
| `INT_DRG_1_GFA_BESPOKE` | Synthetics Lab, drug lab, ground floor | -2677.2 543.4 2.7 | 8 | 3 | 12.3 5.4 3.3 | 11 | `id_12_druglab_intact_int` |
| `INT_DRG_2_GFA_BESPOKE` | Synthetics Lab, drug lab, ground floor | -1109.1 -974.5 5.0 | 14 | 3 | 6.5 7.5 3.1 | 12 | `ds_08_druglab_intact_int` |
| `INT_DRG_3_GFA_BESPOKE` | Synthetics Lab, drug lab, ground floor | -1978.2 836.4 2.0 | 18 | 1 | 4.3 5.7 3.1 | 10 | `id_09c_druglab_intact_int` |
| `SS21_FEN_1_GFA_BESPOKE` | Tropik Haze, fence, ground floor | -1226.4 85.9 0.1 | 1 | 4 | 10.1 18.1 5.2 | 2 |  |
| `INT_UFO_1_GFA_BESPOKE` | UFO, ground floor | -5052.8 -2428.4 146.4 | 1 | 6 | 341.1 99.2 25.5 | 2 | `int_ufo_1` |
| `TW3_28_ABD_1_GFA` | Wash House, abandoned building, ground floor | -2050.7 3797.9 24.9 | 1 | 2 | 5.7 13.5 3.8 |  |  |
| `TW10_03_FEN_1_GFA_BESPOKE` | Watkins Auto Parts, fence, ground floor | -6437.5 3279.1 3.6 | 1 | 1 | 10.3 15.5 6.9 | 2 |  |

## Roof access, stairs and lift shafts

| Name | What it is | Place | Copies | Rooms | Size in metres | Sets | Layer |
|---|---|---|---|---|---|---|---|
| `SB45_APT_1_S1` | A. W. Condos, apartment building, stairs | 1493.8 1162.8 3.0 | 1 | 1 | 7.3 4.9 16.0 |  |  |
| `MA_MAR02_BKR_2_E1_BESPOKE` | Abandoned Site, bunker, lift shaft | -2641.6 -4155.1 -9.6 | 1 | 1 | 4.2 3.8 11.4 |  |  |
| `SS32_APT_1_E1_BESPOKE` | Aguilar Apts, apartment building, lift shaft | -1390.4 -454.4 2.6 | 1 | 1 | 14.6 18.1 40.0 |  |  |
| `SS32_APT_1_E2_BESPOKE` | Aguilar Apts, apartment building, lift shaft | -1377.5 -474.7 2.6 | 1 | 1 | 13.3 10.1 43.1 |  |  |
| `NB05_APT_1_E1_BESPOKE` | Aichi, apartment building, lift shaft | 1491.1 2625.7 1.9 | 1 | 1 | 13.9 13.1 127.1 |  |  |
| `NB13B_RFA_1_RTA` | Albany Hotel, roof access | 1936.7 1785.8 26.4 | 1 | 2 | 13.3 7.2 7.7 |  |  |
| `NB13B_RFA_1_GFA` | Albany Hotel, roof access, ground floor | 1929.4 1776.2 5.3 | 1 | 1 | 8.0 6.6 3.1 |  |  |
| `NB13B_RFA_1_E1_BESPOKE` | Albany Hotel, roof access, lift shaft | 1930.5 1783.6 5.3 | 1 | 1 | 5.6 8.3 25.8 |  |  |
| `NM06D_OFF_1_E1_BESPOKE` | Alpha Tower, offices, lift shaft | 0.4 2355.1 1.8 | 1 | 1 | 4.4 12.5 38.0 |  |  |
| `SB39_RFA_1_GFA` | Annabelle Hotel, roof access, ground floor | 1753.2 -206.7 2.4 | 1 | 3 | 28.4 37.0 4.6 |  |  |
| `SB39_RFA_1_E1_BESPOKE` | Annabelle Hotel, roof access, lift shaft | 1750.0 -191.2 2.4 | 1 | 1 | 6.4 4.1 130.9 |  |  |
| `DN15B_APT_1_E2_BESPOKE` | Apartment building, lift shaft | -511.1 38.8 1.6 | 1 | 1 | 4.0 4.0 105.6 |  |  |
| `DS09_APT_1_E2_BESPOKE` | Apartment building, lift shaft | -971.1 -1033.2 35.1 | 1 | 1 | 18.1 10.0 4.2 |  |  |
| `NB14_APT_1_E1_BESPOKE` | Apartment building, lift shaft | 1843.7 1863.0 4.7 | 1 | 1 | 4.6 5.0 15.0 |  |  |
| `NB22_APT_1_E1_BESPOKE` | Apartment building, lift shaft | 1440.7 1981.0 3.3 | 1 | 1 | 6.9 6.7 26.4 |  |  |
| `DN14_APH_1_E1_BESPOKE` | Arcadia Towers, apartment building, lift shaft | -569.6 119.8 2.0 | 1 | 1 | 7.6 3.6 171.6 |  |  |
| `DN14_APH_1_E2_BESPOKE` | Arcadia Towers, apartment building, lift shaft | -569.6 132.3 2.0 | 1 | 1 | 3.6 7.9 171.6 |  |  |
| `DN14_APH_2_E1_BESPOKE` | Arcadia Towers, apartment building, lift shaft | -630.7 90.6 2.0 | 1 | 1 | 3.6 5.6 171.6 |  |  |
| `DN14_APH_2_E2_BESPOKE` | Arcadia Towers, apartment building, lift shaft | -620.2 90.6 2.0 | 1 | 1 | 3.6 5.8 171.6 |  |  |
| `NM23_APT_1_E1_BESPOKE` | Archipelago Apts, apartment building, lift shaft | -473.6 1150.6 5.3 | 1 | 1 | 5.7 4.3 165.2 |  |  |
| `DS02_RFA_1_BESPOKE` | Aurum Condos, roof access | -671.3 -812.1 2.1 | 1 | 1 | 10.4 16.1 5.2 |  |  |
| `DS02_RFA_1_F1A` | Aurum Condos, roof access, floor 1 | -682.7 -817.8 33.4 | 1 | 2 | 17.2 10.0 4.0 |  |  |
| `DS02_RFA_1_E1_BESPOKE` | Aurum Condos, roof access, lift shaft | -678.8 -816.1 33.4 | 1 | 2 | 20.3 15.3 122.9 |  |  |
| `DN02C_DAT_1_S4` | Badger Data Center, data centre, stairs | -733.1 423.9 2.8 | 1 | 4 | 12.4 11.5 28.0 |  |  |
| `DN33B_RFA_2_E1_BESPOKE` | Bam1 Condos, roof access, lift shaft | -693.5 -592.4 2.3 | 1 | 1 | 5.4 3.8 140.3 |  |  |
| `DN34_BNK_1_E1_BESPOKE` | Bank, lift shaft | -404.7 -501.6 2.9 | 1 | 1 | 5.5 10.6 147.7 |  |  |
| `DS17_BNK_1_E1_BESPOKE` | Bank, lift shaft | -1109.8 -1454.3 2.7 | 1 | 1 | 7.6 7.0 84.8 |  |  |
| `DN26_RFA_2_RTB_BESPOKE` | Banner Hotel & Spa, roof access | -743.3 -416.5 21.5 | 1 | 1 | 8.5 7.3 4.4 | 1 |  |
| `DN26_RFA_2_E1_BESPOKE` | Banner Hotel & Spa, roof access, lift shaft | -767.3 -449.4 2.2 | 1 | 1 | 3.3 3.5 19.1 |  |  |
| `DN26_RFA_2_E2_BESPOKE` | Banner Hotel & Spa, roof access, lift shaft | -736.4 -417.4 21.4 | 1 | 1 | 7.7 8.9 27.0 |  |  |
| `NM17_APH_1_E1_BESPOKE` | Bayside Lofts Condos, apartment building, lift shaft | -374.0 1335.9 1.9 | 1 | 1 | 3.3 3.7 40.2 |  |  |
| `DN10_WHS_1_E1_BESPOKE` | Break Inn, warehouse, lift shaft | -478.2 300.6 2.7 | 1 | 1 | 11.4 10.7 48.1 |  |  |
| `SB33_APT_1_E1_BESPOKE` | Básica Living, apartment building, lift shaft | 1820.0 67.4 3.2 | 1 | 1 | 17.3 18.6 25.7 |  |  |
| `SB05_APT_1_E1_BESPOKE` | Calique, apartment building, lift shaft | 1920.1 823.6 2.9 | 1 | 1 | 3.3 3.5 14.5 |  |  |
| `INT_TST_1_BESPOKE` | Car park stairs | -2175.6 -891.2 3.0 | 10 | 2 | 10.8 6.4 30.1 | 11 |  |
| `INT_TST_3_BESPOKE` | Car park stairs | -2176.1 -609.9 2.0 | 3 | 2 | 10.0 8.6 10.7 | 4 |  |
| `SB38_RFA_1_GFA` | Condatis, roof access, ground floor | 1630.5 -175.3 3.1 | 1 | 1 | 7.0 8.4 3.1 |  |  |
| `SB38_RFA_1_GFB` | Condatis, roof access, ground floor | 1593.2 -173.8 3.2 | 1 | 1 | 7.1 5.6 3.1 |  |  |
| `SB38_RFA_1_E1_BESPOKE` | Condatis, roof access, lift shaft | 1595.5 -178.3 3.2 | 1 | 1 | 3.4 3.6 85.7 |  |  |
| `SB38_RFA_1_E2_BESPOKE` | Condatis, roof access, lift shaft | 1628.4 -181.5 3.0 | 1 | 1 | 3.5 4.0 85.5 |  |  |
| `DN20_OFF_1_E1_BESPOKE` | Cospace, offices, lift shaft | -763.3 -162.0 2.0 | 1 | 1 | 3.7 14.1 50.4 |  |  |
| `DN20_RFA_2_GFA` | Cospace, roof access, ground floor | -761.8 -136.2 1.9 | 1 | 1 | 5.1 12.4 3.1 |  |  |
| `DN20_RFA_2_E1_BESPOKE` | Cospace, roof access, lift shaft | -763.7 -138.4 1.9 | 1 | 1 | 4.2 4.2 51.5 |  |  |
| `DS15B_RFA_1_RTA` | D. B. Condos, roof access | -630.0 -1351.5 56.0 | 1 | 4 | 5.6 12.6 5.8 |  |  |
| `DS15B_RFA_1_GFA` | D. B. Condos, roof access, ground floor | -638.8 -1347.9 1.6 | 1 | 3 | 8.4 14.1 4.2 |  |  |
| `DS15B_RFA_1_E1_BESPOKE` | D. B. Condos, roof access, lift shaft | -633.6 -1357.5 1.9 | 1 | 1 | 7.7 9.2 57.0 |  |  |
| `DS10_RFA_2_RTA_BESPOKE` | Dankworth & Sons, roof access | -785.5 -1084.2 43.4 | 1 | 2 | 12.3 8.1 4.4 |  |  |
| `DS10_RFA_2_GFA_BESPOKE` | Dankworth & Sons, roof access, ground floor | -787.6 -1092.4 2.7 | 1 | 2 | 11.3 6.1 4.4 | 1 |  |
| `DN02C_DAT_1_S1` | Data centre, stairs | -803.5 381.9 2.9 | 1 | 4 | 11.7 15.2 28.0 |  |  |
| `DN20_APT_1_E1_BESPOKE` | Driscoll Tower, apartment building, lift shaft | -719.8 -156.6 2.4 | 1 | 1 | 5.6 17.5 44.9 |  |  |
| `SB13_OFF_1_E1_BESPOKE` | Effluvia, offices, lift shaft | 1468.0 1354.0 2.4 | 1 | 1 | 5.0 10.0 42.9 |  |  |
| `SB49_RFA_1_RTA_BESPOKE` | Emerald, roof access | 1724.5 1052.8 20.4 | 1 | 1 | 10.3 6.1 5.2 |  |  |
| `SB49_RFA_1_GFA_BESPOKE` | Emerald, roof access, ground floor | 1719.3 1059.2 3.9 | 1 | 1 | 14.2 7.2 4.6 | 2 |  |
| `SB49_RFA_1_E1_BESPOKE` | Emerald, roof access, lift shaft | 1721.3 1050.7 3.8 | 1 | 1 | 11.1 10.1 19.5 |  |  |
| `DS16_RFA_2_F6` | Eternity Apts, roof access, floor 6 | -1203.6 -1437.4 31.9 | 1 | 1 | 4.4 14.2 3.0 |  |  |
| `DS16_RFA_2_GFA_BESPOKE` | Eternity Apts, roof access, ground floor | -1199.7 -1431.3 2.8 | 1 | 2 | 25.5 28.5 6.5 | 3 |  |
| `DS16_RFA_2_E1_BESPOKE` | Eternity Apts, roof access, lift shaft | -1204.4 -1427.9 2.7 | 1 | 1 | 14.0 21.1 172.2 |  |  |
| `DS07_RFA_4_RTA` | Fenestra Plaza, roof access | -612.8 -923.3 23.8 | 1 | 2 | 14.1 12.3 4.0 |  |  |
| `DS07_RFA_4_GFA_BESPOKE` | Fenestra Plaza, roof access, ground floor | -619.4 -935.8 4.2 | 1 | 2 | 18.1 27.1 10.0 | 1 |  |
| `DS07_RFA_4_E1_BESPOKE` | Fenestra Plaza, roof access, lift shaft | -624.5 -924.3 4.1 | 1 | 1 | 25.4 25.1 138.7 |  |  |
| `DS07_RFA_4_E2_BESPOKE` | Fenestra Plaza, roof access, lift shaft | -612.9 -928.6 4.1 | 1 | 1 | 26.6 25.6 138.7 |  |  |
| `DS11_RFA_1_RTB` | Fircroft Capital, roof access | -1104.6 -1164.0 34.2 | 1 | 2 | 9.1 9.8 3.4 |  |  |
| `DS11_RFA_1_GFA` | Fircroft Capital, roof access, ground floor | -1115.8 -1155.3 2.0 | 1 | 3 | 9.3 14.3 4.0 |  |  |
| `DS11_RFA_1_GFA_BESPOKE` | Fircroft Capital, roof access, ground floor | -1106.0 -1200.3 3.7 | 1 | 2 | 16.6 21.1 4.7 |  |  |
| `DS11_RFA_1_E1_BESPOKE` | Fircroft Capital, roof access, lift shaft | -1110.5 -1174.6 1.9 | 1 | 1 | 25.8 31.5 93.5 |  |  |
| `DS13_APH_1_E1_BESPOKE` | Grand Majestic, apartment building, lift shaft | -1050.2 -1316.7 2.7 | 1 | 2 | 3.8 11.5 137.4 |  |  |
| `SN31_LAW_1_E1_BESPOKE` | H. S. Legal Services, law firm, lift shaft | -1474.6 884.1 2.7 | 1 | 2 | 15.8 25.1 21.0 |  |  |
| `DN06_OFF_1_E1_BESPOKE` | Harrelson Building, offices, lift shaft | -902.4 291.6 0.8 | 1 | 1 | 13.6 13.6 43.3 |  |  |
| `DN06_OFF_1_E2_BESPOKE` | Harrelson Building, offices, lift shaft | -864.0 327.1 5.8 | 1 | 1 | 18.0 13.8 38.0 |  |  |
| `SB25_APH_1_E1_BESPOKE` | Harrison Harbor, apartment building, lift shaft | 1353.4 260.4 3.0 | 1 | 1 | 7.5 8.5 65.9 |  |  |
| `SB25_APH_1_E2_BESPOKE` | Harrison Harbor, apartment building, lift shaft | 1309.3 312.8 2.6 | 1 | 1 | 9.4 8.4 70.9 |  |  |
| `SB37_APT_1_E2_BESPOKE` | Hathaway Apts, apartment building, lift shaft | 2001.4 122.1 2.0 | 1 | 1 | 6.6 7.2 34.9 |  |  |
| `SB07_APT_1_E1_BESPOKE` | Haymarket, apartment building, lift shaft | 1250.8 575.2 2.6 | 1 | 1 | 5.4 7.4 100.4 |  |  |
| `DN26_RFA_1_GFA_BESPOKE` | Heath, roof access, ground floor | -801.0 -429.3 1.9 | 1 | 1 | 24.4 14.9 8.6 | 2 |  |
| `DN26_RFA_1_E1_BESPOKE` | Heath, roof access, lift shaft | -790.5 -432.4 1.8 | 1 | 1 | 9.9 29.5 152.5 |  |  |
| `VI17_APT_1_E1_BESPOKE` | Heathcliff Heights, apartment building, lift shaft | 320.2 1133.1 2.9 | 1 | 1 | 3.7 4.1 61.0 |  |  |
| `VI17_APT_1_E2_BESPOKE` | Heathcliff Heights, apartment building, lift shaft | 288.9 1124.7 2.9 | 1 | 1 | 3.7 4.1 61.0 |  |  |
| `NB13B_APT_1_E1_BESPOKE` | High Tide Hotel, apartment building, lift shaft | 1947.4 1877.5 5.0 | 1 | 1 | 3.5 3.3 25.1 |  |  |
| `NB23_APT_1_E1_BESPOKE` | Hotel Sapphire, apartment building, lift shaft | 1656.0 1833.9 5.1 | 1 | 1 | 10.5 4.1 59.1 |  |  |
| `SN01B_RFA_1_GFA` | Infinity Tower, roof access, ground floor | -399.9 2195.9 2.2 | 1 | 1 | 8.0 4.8 24.6 |  |  |
| `NB12_APH_1_E1_BESPOKE` | Jia Luxury Condos, apartment building, lift shaft | 1752.8 2158.5 3.7 | 1 | 1 | 5.7 6.6 74.6 |  |  |
| `SS49_APT_1_E1_BESPOKE` | Juliet Terrance Apts, apartment building, lift shaft | -1444.8 -1196.6 3.8 | 1 | 1 | 5.6 9.5 51.4 |  |  |
| `SS49_APT_1_E2_BESPOKE` | Juliet Terrance Apts, apartment building, lift shaft | -1443.2 -1238.7 3.8 | 1 | 1 | 4.1 3.9 46.0 |  |  |
| `SS49_RFA_1_RTA_BESPOKE` | Juliet Terrance Apts, roof access | -1366.9 -1166.3 52.2 | 1 | 1 | 7.0 4.4 3.0 |  |  |
| `SS49_RFA_1_GFA_BESPOKE` | Juliet Terrance Apts, roof access, ground floor | -1369.2 -1164.0 3.9 | 1 | 1 | 13.1 6.3 3.4 |  |  |
| `SS49_RFA_1_E1_BESPOKE` | Juliet Terrance Apts, roof access, lift shaft | -1367.2 -1160.8 3.8 | 1 | 1 | 10.1 6.7 51.4 |  |  |
| `NB13_RFA_1_BESPOKE` | La Villette, roof access | 1881.4 1954.5 5.4 | 1 | 2 | 17.8 21.1 5.6 | 1 |  |
| `NB13_RFA_1_F1A` | La Villette, roof access, floor 1 | 1865.4 1939.9 21.3 | 1 | 2 | 5.7 16.8 4.0 |  |  |
| `NB13_RFA_1_E1_BESPOKE` | La Villette, roof access, lift shaft | 1865.7 1946.6 5.3 | 1 | 1 | 15.4 13.2 104.7 |  |  |
| `DS15C_RFA_1_RTA` | Lado Del Rio Apts, roof access | -731.1 -1473.3 53.4 | 1 | 6 | 16.3 19.3 5.8 |  |  |
| `DS15C_RFA_1_GFA` | Lado Del Rio Apts, roof access, ground floor | -746.1 -1478.8 1.5 | 1 | 3 | 17.9 8.0 4.2 |  |  |
| `DN28_APT_1_E1_BESPOKE` | Leonida Point, apartment building, lift shaft | -477.0 -236.6 1.9 | 1 | 1 | 6.1 12.8 138.7 |  |  |
| `SB30_APT_1_E1_BESPOKE` | Luxx Apollo Heights, apartment building, lift shaft | 1506.6 -62.9 6.9 | 1 | 1 | 5.5 5.5 69.5 |  |  |
| `SB30_APT_1_E2_BESPOKE` | Luxx Apollo Heights, apartment building, lift shaft | 1478.5 -44.3 6.9 | 1 | 1 | 6.7 8.2 93.5 |  |  |
| `SB30_APT_1_E3_BESPOKE` | Luxx Apollo Heights, apartment building, lift shaft | 1461.0 -17.3 6.9 | 1 | 1 | 8.3 5.4 115.2 |  |  |
| `SB30_RFA_1_F1A` | Luxx Artemis Heights, roof access, floor 1 | 1484.1 90.9 21.9 | 1 | 1 | 4.3 15.6 4.6 |  |  |
| `SB30_RFA_1_F1B` | Luxx Artemis Heights, roof access, floor 1 | 1464.4 106.6 21.9 | 1 | 1 | 4.3 15.9 3.6 |  |  |
| `SB30_RFA_1_GFA_BESPOKE` | Luxx Artemis Heights, roof access, ground floor | 1469.3 87.8 7.0 | 1 | 1 | 32.2 31.6 8.2 | 2 |  |
| `SB30_RFA_1_E1_BESPOKE` | Luxx Artemis Heights, roof access, lift shaft | 1486.0 83.6 7.0 | 1 | 1 | 8.1 10.3 104.9 |  |  |
| `SB30_RFA_1_E2_BESPOKE` | Luxx Artemis Heights, roof access, lift shaft | 1460.6 104.8 7.0 | 1 | 1 | 10.5 10.0 131.2 |  |  |
| `NB09_APT_1_E1_BESPOKE` | Maison Estaque, apartment building, lift shaft | 1669.7 2395.9 2.7 | 1 | 1 | 5.5 7.0 59.9 |  |  |
| `SB44B_APT_1_E1_BESPOKE` | Maritime Court, apartment building, lift shaft | 1307.9 1247.8 4.1 | 1 | 1 | 11.9 12.3 34.9 |  |  |
| `DN04_RFA_1_RTB` | Maven, roof access | -504.9 563.7 175.4 | 1 | 1 | 12.8 3.3 3.0 |  |  |
| `DN28_OFF_1_E1_BESPOKE` | Megamundo, offices, lift shaft | -471.1 -289.6 2.4 | 1 | 1 | 14.8 3.7 97.3 | 4 |  |
| `DN15B_APT_1_E1_BESPOKE` | Meridian Apts, apartment building, lift shaft | -555.8 37.0 1.6 | 1 | 2 | 4.0 11.9 105.6 |  |  |
| `DN04C_RFA_1_F1A_BESPOKE` | Nauticus Condos, roof access, floor 1 | -494.0 398.2 45.0 | 1 | 1 | 12.4 5.9 4.0 |  |  |
| `DN04C_RFA_1_GFA_BESPOKE` | Nauticus Condos, roof access, ground floor | -485.0 407.6 3.0 | 1 | 1 | 20.3 11.8 5.7 |  |  |
| `DN04C_RFA_1_E1_BESPOKE` | Nauticus Condos, roof access, lift shaft | -490.2 397.2 3.0 | 1 | 1 | 7.8 6.2 169.4 |  |  |
| `DN04C_RFA_1_E2_BESPOKE` | Nauticus Condos, roof access, lift shaft | -493.8 403.5 3.0 | 1 | 1 | 6.3 6.2 169.4 |  |  |
| `DS01B_APT_1_E1_BESPOKE` | Neo Paloma Apts, apartment building, lift shaft | -870.7 -811.9 3.3 | 1 | 2 | 13.6 9.8 105.1 |  |  |
| `DN21_OFF_1_E1_BESPOKE` | New Quay Plaza, offices, lift shaft | -467.2 -155.6 1.4 | 1 | 1 | 6.7 14.7 89.1 |  |  |
| `SB36_APT_1_S1` | Ocala Court, apartment building, stairs | 1862.1 -108.6 1.8 | 1 | 1 | 4.8 8.3 16.0 |  |  |
| `SB01C_APT_1_E1_BESPOKE` | Ocean Bay Apts, apartment building, lift shaft | 2055.7 980.1 3.1 | 1 | 1 | 18.3 15.0 50.6 |  |  |
| `DN19_OFF_2_E1_BESPOKE` | Offices, lift shaft | -880.3 -144.5 2.0 | 1 | 1 | 10.3 9.4 97.3 |  |  |
| `DN19_OFF_2_E2_BESPOKE` | Offices, lift shaft | -879.4 -123.4 2.0 | 1 | 1 | 10.3 11.1 97.3 |  |  |
| `NM30_OFF_1_E1_BESPOKE` | Offices, lift shaft | -694.9 760.0 2.2 | 1 | 1 | 3.3 3.4 48.9 |  |  |
| `NM30_OFF_1_E2_BESPOKE` | Offices, lift shaft | -676.6 770.7 2.2 | 1 | 1 | 3.4 3.5 15.7 |  |  |
| `NM30_OFF_1_E3_BESPOKE` | Offices, lift shaft | -684.6 778.0 14.9 | 1 | 1 | 3.3 3.4 36.2 |  |  |
| `NM30_OFF_1_E4_BESPOKE` | Offices, lift shaft | -703.3 792.1 3.3 | 1 | 1 | 5.2 6.2 48.1 |  |  |
| `NM08_APT_1_E1_BESPOKE` | Ozius, apartment building, lift shaft | -498.9 1532.6 1.8 | 1 | 1 | 5.0 10.9 35.6 |  |  |
| `DS32_RFA_1_GFA_BESPOKE` | P. B. Luxury Condos, roof access, ground floor | -1369.2 -2161.0 3.8 | 1 | 1 | 10.3 13.5 4.3 |  |  |
| `DS32_RFA_2_GFA_BESPOKE` | P. B. Luxury Condos, roof access, ground floor | -1364.4 -2096.4 3.8 | 1 | 1 | 17.7 24.3 4.3 | 1 |  |
| `DS32_RFA_2_GFB` | P. B. Luxury Condos, roof access, ground floor | -1364.1 -2081.3 2.2 | 1 | 2 | 24.8 15.2 4.8 |  |  |
| `DS32_RFA_3_GFA_BESPOKE` | P. B. Luxury Condos, roof access, ground floor | -1365.8 -2029.0 3.8 | 1 | 1 | 10.3 13.4 4.3 | 1 |  |
| `DS32_RFA_1_E1_BESPOKE` | P. B. Luxury Condos, roof access, lift shaft | -1357.9 -2168.8 3.8 | 1 | 1 | 8.1 13.8 89.3 |  |  |
| `DS32_RFA_2_E2_BESPOKE` | P. B. Luxury Condos, roof access, lift shaft | -1356.8 -2087.5 2.2 | 1 | 1 | 7.7 7.6 89.9 |  |  |
| `DS32_RFA_3_E1_BESPOKE` | P. B. Luxury Condos, roof access, lift shaft | -1364.6 -2021.9 3.8 | 1 | 1 | 12.4 6.8 89.3 |  |  |
| `NM08_RET_1_S1` | Parking Lot, shop, stairs | -436.7 1615.5 3.0 | 1 | 5 | 10.7 8.9 17.6 |  |  |
| `SN42_APT_2_E1` | Parlor Apts, apartment building, lift shaft | -1320.4 731.6 3.7 | 1 | 1 | 10.0 3.3 41.8 |  |  |
| `DS33_RFA_1_GFA_BESPOKE` | Peacock Bay Condos, roof access, ground floor | -1122.5 -2042.5 5.9 | 1 | 1 | 10.3 16.2 4.7 | 1 |  |
| `DS33_RFA_2_GFA_BESPOKE` | Peacock Bay Condos, roof access, ground floor | -1161.8 -1996.0 5.9 | 1 | 1 | 10.8 15.6 4.8 | 1 |  |
| `DS33_RFA_1_E1_BESPOKE` | Peacock Bay Condos, roof access, lift shaft | -1129.7 -2050.9 5.8 | 1 | 1 | 18.1 12.6 85.9 |  |  |
| `DS33_RFA_2_E1_BESPOKE` | Peacock Bay Condos, roof access, lift shaft | -1160.1 -1981.7 5.8 | 1 | 1 | 9.9 17.8 84.9 |  |  |
| `BK04_APT_1_S1_BESPOKE` | Pegassi Residences, apartment building, stairs | -16.4 -951.9 162.6 | 2 | 1 | 10.0 12.1 42.0 | 5 | `bk_04_int_stairs_a` |
| `BK04_RFA_1_F1A_BESPOKE` | Pegassi Residences, roof access, floor 1 | 60.0 -1061.3 20.6 | 1 | 1 | 14.4 32.8 5.0 | 1 |  |
| `BK04_RFA_1_GFA_BESPOKE` | Pegassi Residences, roof access, ground floor | 59.8 -1061.1 12.7 | 1 | 1 | 14.4 32.8 5.0 | 1 |  |
| `BK04_RFA_1_E1_BESPOKE` | Pegassi Residences, roof access, lift shaft | 74.9 -1059.8 12.6 | 1 | 1 | 11.0 6.7 10.9 |  |  |
| `DS15_RFA_1_GFA` | Penny Haus, roof access, ground floor | -749.8 -1262.7 4.3 | 1 | 2 | 23.9 9.3 25.3 |  |  |
| `DS15_RFA_1_E1_BESPOKE` | Penny Haus, roof access, lift shaft | -759.4 -1259.0 4.2 | 1 | 1 | 6.9 3.5 91.4 |  |  |
| `DN30_RFA_1_GFA` | Piker Financial Center, roof access, ground floor | -506.6 -459.3 3.6 | 1 | 2 | 11.9 9.1 4.0 |  |  |
| `DN30_RFA_1_E1_BESPOKE` | Piker Financial Center, roof access, lift shaft | -497.8 -460.3 3.6 | 1 | 1 | 7.4 8.7 243.1 |  |  |
| `PO01B_UTL_1_E1_BESPOKE` | Port VC Offices, utility room, lift shaft | 306.8 -457.5 5.3 | 1 | 1 | 8.5 4.9 23.9 |  |  |
| `DN33_RFA_1_GFA_BESPOKE` | Rico Huxley Hotels, roof access, ground floor | -563.0 -575.5 2.1 | 1 | 1 | 32.8 14.9 6.3 | 4 |  |
| `DN33_RFA_1_E1_BESPOKE` | Rico Huxley Hotels, roof access, lift shaft | -569.0 -569.8 2.1 | 1 | 1 | 18.2 19.6 183.2 |  |  |
| `AP04_RFA_2_RTA` | Roof access | -2212.4 -772.1 29.7 | 1 | 3 | 12.4 14.5 7.6 |  |  |
| `DN11_RFA_1_RTA` | Roof access | -883.5 72.2 147.3 | 1 | 2 | 5.2 15.3 7.7 |  |  |
| `DN20_RFA_1_RT1` | Roof access | -688.4 -137.4 40.3 | 1 | 3 | 6.8 9.4 7.0 |  |  |
| `DN20_RFA_2_RTA` | Roof access | -759.7 -138.7 50.4 | 1 | 1 | 4.0 3.7 3.8 |  |  |
| `DN26_RFA_1_RTA` | Roof access | -775.6 -397.2 30.5 | 1 | 2 | 11.9 6.1 4.1 |  |  |
| `DN26_RFA_1_RTB` | Roof access | -800.7 -432.3 151.3 | 1 | 3 | 14.3 13.5 6.2 |  |  |
| `DN26_RFA_2_RTA` | Roof access | -741.8 -416.1 45.5 | 1 | 1 | 3.7 7.7 4.7 |  |  |
| `DN30_RFA_1_RTA` | Roof access | -495.0 -465.6 243.7 | 1 | 2 | 9.0 14.3 4.0 |  |  |
| `DN33B_RFA_2_RTA` | Roof access | -690.2 -590.6 139.6 | 1 | 1 | 7.7 4.5 3.0 |  |  |
| `DN33_RFA_1_RTA` | Roof access | -570.7 -568.2 54.1 | 1 | 1 | 46.3 36.7 3.6 |  |  |
| `DN33_RFA_1_RTA_BESPOKE` | Roof access | -569.2 -568.0 182.2 | 1 | 1 | 9.9 4.0 4.0 |  |  |
| `DS02_RFA_1_RTA` | Roof access | -680.5 -816.8 122.0 | 1 | 3 | 18.5 14.7 9.4 |  |  |
| `DS02_RFA_1_RTB` | Roof access | -612.5 -778.4 122.0 | 1 | 7 | 26.1 15.9 9.3 |  |  |
| `DS06_RFA_1_RTA` | Roof access | -743.9 -960.2 158.5 | 1 | 2 | 7.7 11.6 7.0 |  |  |
| `DS07_RFA_1_RTA` | Roof access | -465.0 -799.5 163.4 | 1 | 1 | 2.9 6.8 3.0 |  |  |
| `DS07_RFA_2_RTA` | Roof access | -429.1 -791.4 180.5 | 1 | 1 | 6.5 9.2 4.1 |  |  |
| `DS07_RFA_2_RTB` | Roof access | -420.4 -789.3 42.5 | 1 | 4 | 15.7 13.0 4.0 |  |  |
| `DS07_RFA_3_RTA` | Roof access | -513.4 -788.0 156.9 | 1 | 1 | 17.6 8.6 4.5 |  |  |
| `DS07_RFA_4_RTB` | Roof access | -627.9 -930.6 139.8 | 1 | 1 | 6.6 9.3 4.0 |  |  |
| `DS07_RFA_5_RTA` | Roof access | -457.4 -864.4 177.8 | 1 | 1 | 6.5 16.2 5.0 |  |  |
| `DS07_RFA_5_RTB` | Roof access | -446.7 -875.7 42.5 | 1 | 2 | 10.1 10.9 4.0 |  |  |
| `DS10_RFA_1_RTA` | Roof access | -820.7 -1127.1 155.0 | 1 | 1 | 3.9 10.7 4.6 |  |  |
| `DS11_RFA_1_RTA` | Roof access | -1105.4 -1169.6 92.5 | 1 | 3 | 9.6 9.1 9.8 |  |  |
| `DS11_RFA_1_RTC` | Roof access | -1108.3 -1182.2 92.5 | 1 | 1 | 7.0 11.8 3.7 |  |  |
| `DS15_RFA_1_RTA` | Roof access | -745.0 -1259.7 92.7 | 1 | 3 | 25.8 8.8 5.7 |  |  |
| `DS16_RFA_2_RTA` | Roof access | -1212.0 -1438.8 147.9 | 1 | 1 | 16.9 13.4 3.0 |  |  |
| `DS16_RFA_2_RTB` | Roof access | -1201.2 -1437.4 171.9 | 1 | 1 | 5.4 6.8 4.0 |  |  |
| `DS16_RFA_2_RTC` | Roof access | -1201.2 -1437.4 163.9 | 1 | 1 | 5.5 6.8 4.2 |  |  |
| `DS18_RFA_1_RTA` | Roof access | -862.4 -1562.7 116.5 | 1 | 3 | 4.9 28.1 10.0 |  |  |
| `DS32_RFA_1_RTA` | Roof access | -1362.9 -2176.0 89.8 | 1 | 1 | 12.7 8.2 3.0 |  |  |
| `DS32_RFA_2_RTA` | Roof access | -1359.3 -2098.6 88.8 | 1 | 2 | 16.1 6.4 4.0 |  |  |
| `DS32_RFA_3_RTA` | Roof access | -1356.1 -2023.2 89.8 | 1 | 2 | 14.8 7.4 3.0 |  |  |
| `DS33_RFA_1_RTA` | Roof access | -1135.3 -2048.3 88.8 | 1 | 1 | 3.1 7.8 4.0 |  |  |
| `DS33_RFA_2_RTA` | Roof access | -1159.3 -1981.1 87.7 | 1 | 1 | 8.5 11.7 4.0 |  |  |
| `NB09_RFA_1_RTA` | Roof access | 1631.2 2504.1 190.4 | 1 | 1 | 6.9 4.5 3.0 |  |  |
| `NB11_RFA_1_RTA` | Roof access | 1700.4 2284.6 73.1 | 1 | 1 | 2.5 6.0 4.0 |  |  |
| `NB13_RFA_1_RTA` | Roof access | 1874.4 1948.2 106.7 | 1 | 2 | 12.7 7.9 4.0 |  |  |
| `NB57_RFA_1` | Roof access | 1979.1 1360.7 43.2 | 1 | 2 | 16.8 7.2 7.0 |  |  |
| `NM23_RFA_1_RTB` | Roof access | -428.3 1038.2 131.8 | 1 | 1 | 3.5 4.7 4.7 |  |  |
| `NM23_RFA_1_RTC` | Roof access | -389.6 1055.3 150.7 | 1 | 4 | 25.5 18.0 8.1 |  |  |
| `NM33_RFA_1_RTA_BESPOKE` | Roof access | -348.7 826.3 140.8 | 1 | 1 | 11.2 2.4 4.0 |  |  |
| `SB30_RFA_1_RT1` | Roof access | 1485.8 85.5 108.8 | 1 | 1 | 3.5 7.7 3.6 |  |  |
| `SB30_RFA_1_RT2` | Roof access | 1461.0 104.0 135.2 | 1 | 1 | 4.3 7.9 4.2 |  |  |
| `SB38_RFA_1_RTA` | Roof access | 1623.2 -175.8 85.6 | 1 | 2 | 13.7 14.0 3.2 |  |  |
| `SB38_RFA_1_RTB` | Roof access | 1599.7 -173.5 85.6 | 1 | 1 | 7.2 18.2 3.7 | 1 |  |
| `SB39_RFA_1_RTA` | Roof access | 1755.2 -204.1 130.3 | 1 | 10 | 40.0 40.5 11.9 |  |  |
| `SB44_RFA_1_RTA_BESPOKE` | Roof access | 1304.7 815.2 51.4 | 1 | 3 | 29.7 21.7 4.6 |  |  |
| `SB44_RFA_2_RTA_BESPOKE` | Roof access | 1237.3 948.6 51.4 | 1 | 3 | 31.2 21.0 4.6 |  |  |
| `DN04_RFA_1_F1B` | Roof access, floor 1 | -518.9 565.7 35.4 | 1 | 2 | 9.5 9.6 3.1 |  |  |
| `NB09_RFA_1_F1A_BESPOKE` | Roof access, floor 1 | 1643.8 2510.3 15.6 | 1 | 1 | 7.5 11.5 3.5 |  |  |
| `NM33_RFA_1_F1A_BESPOKE` | Roof access, floor 1 | -352.6 829.1 21.9 | 1 | 1 | 18.0 18.4 5.1 |  |  |
| `DN04C_RFA_1_F2A_BESPOKE` | Roof access, floor 2 | -494.2 399.6 169.4 | 1 | 1 | 6.7 6.5 3.2 |  |  |
| `DN04_RFA_1_GFA_BESPOKE` | Roof access, ground floor | -510.0 550.9 3.1 | 1 | 1 | 8.9 11.6 5.6 | 1 |  |
| `DN20_RFA_1_GFA` | Roof access, ground floor | -690.5 -137.7 2.4 | 1 | 2 | 7.6 8.7 3.0 |  |  |
| `DN26_RFA_1_GFA` | Roof access, ground floor | -771.7 -400.7 3.0 | 1 | 2 | 5.4 12.9 3.1 |  |  |
| `DN33B_RFA_2_GFA` | Roof access, ground floor | -698.4 -588.6 2.3 | 1 | 1 | 5.1 14.0 3.6 |  |  |
| `DS06_RFA_1_GFA_BESPOKE` | Roof access, ground floor | -752.0 -970.1 3.1 | 1 | 1 | 17.6 18.2 8.0 |  |  |
| `DS07_RFA_2_GFA` | Roof access, ground floor | -424.8 -786.7 1.9 | 1 | 1 | 13.2 4.8 3.1 |  |  |
| `DS07_RFA_5_GFA_BESPOKE` | Roof access, ground floor | -455.6 -871.7 4.7 | 1 | 1 | 16.3 18.0 8.2 | 1 |  |
| `DS13_RFA_1_GFB` | Roof access, ground floor | -1011.8 -1330.6 1.5 | 1 | 4 | 10.6 6.6 52.9 |  |  |
| `NB09_RFA_1_GFA_BESPOKE` | Roof access, ground floor | 1638.0 2525.9 9.8 | 1 | 1 | 19.5 43.9 4.9 | 2 |  |
| `NB57_RFA_1_GFA_BESPOKE` | Roof access, ground floor | 1981.3 1359.5 3.3 | 1 | 3 | 15.6 16.7 7.4 | 1 |  |
| `NM33_RFA_1_GFA_BESPOKE` | Roof access, ground floor | -354.1 851.3 2.8 | 1 | 1 | 28.9 41.5 6.7 | 4 |  |
| `SB44B_RFA_1_GFA` | Roof access, ground floor | 1363.8 1257.4 2.4 | 1 | 1 | 4.9 8.0 27.8 |  |  |
| `SB44_RFA_1_GFA_BESPOKE` | Roof access, ground floor | 1299.6 804.6 7.4 | 1 | 2 | 28.7 49.9 5.7 | 3 |  |
| `SB44_RFA_2_GFA_BESPOKE` | Roof access, ground floor | 1227.8 950.4 7.4 | 1 | 2 | 43.9 39.8 5.7 |  |  |
| `DN04_RFA_1_E1_BESPOKE` | Roof access, lift shaft | -505.8 560.0 2.9 | 1 | 1 | 22.4 14.1 175.5 |  |  |
| `DN20_RFA_1_E1_BESPOKE` | Roof access, lift shaft | -694.4 -136.3 2.3 | 1 | 1 | 4.2 4.0 41.0 |  |  |
| `DN26_RFA_1_E2_BESPOKE` | Roof access, lift shaft | -776.4 -398.0 2.9 | 1 | 1 | 7.0 8.6 30.5 |  |  |
| `DS02_RFA_1_E2_BESPOKE` | Roof access, lift shaft | -606.1 -781.9 2.0 | 1 | 1 | 14.3 8.1 122.9 |  |  |
| `DS06_RFA_1_E1_BESPOKE` | Roof access, lift shaft | -740.9 -969.6 3.0 | 1 | 1 | 4.0 13.6 158.5 |  |  |
| `DS07_RFA_2_E1_BESPOKE` | Roof access, lift shaft | -422.9 -791.8 1.8 | 1 | 1 | 9.5 8.1 181.6 |  |  |
| `DS07_RFA_5_E1_BESPOKE` | Roof access, lift shaft | -457.7 -876.5 4.6 | 1 | 1 | 15.4 13.5 176.1 |  |  |
| `NB09_RFA_1_E1_BESPOKE` | Roof access, lift shaft | 1638.9 2502.9 9.8 | 1 | 1 | 20.1 6.0 183.5 |  |  |
| `NB57_RFA_1_E1_BESPOKE` | Roof access, lift shaft | 1983.7 1366.1 3.3 | 1 | 1 | 7.1 9.2 42.9 |  |  |
| `NB57_RFA_1_E2_BESPOKE` | Roof access, lift shaft | 1974.9 1367.6 3.3 | 1 | 1 | 7.1 9.2 42.9 |  |  |
| `NM33_RFA_1_E1_BESPOKE` | Roof access, lift shaft | -346.6 830.0 2.7 | 1 | 1 | 16.2 19.5 141.0 |  |  |
| `SB44_RFA_1_E1_BESPOKE` | Roof access, lift shaft | 1304.3 816.5 7.2 | 1 | 1 | 20.2 21.8 47.1 |  |  |
| `SB44_RFA_2_E1_BESPOKE` | Roof access, lift shaft | 1237.7 946.9 7.2 | 1 | 1 | 19.0 21.4 47.1 |  |  |
| `DS10_RFA_1_BESPOKE` | Sahara, roof access | -799.8 -1127.7 2.5 | 1 | 1 | 31.9 23.2 8.9 | 2 |  |
| `DS10_RFA_1_E1_BESPOKE` | Sahara, roof access, lift shaft | -814.5 -1125.6 2.6 | 1 | 1 | 22.6 19.9 155.4 |  |  |
| `DN25_RFA_1_RTA` | Shady Grove Mall, roof access | -777.2 -267.8 2.1 | 1 | 6 | 33.5 18.9 11.2 |  |  |
| `DN25_RFA_2_RTA` | Shady Grove Mall, roof access | -776.7 -226.4 6.1 | 1 | 5 | 17.8 15.6 11.2 |  |  |
| `SB28B_APT_1_E1_BESPOKE` | Shiloh Apts, apartment building, lift shaft | 1765.1 217.5 4.3 | 1 | 1 | 3.4 3.3 37.0 |  |  |
| `SB28B_APT_1_E2_BESPOKE` | Shiloh Apts, apartment building, lift shaft | 1765.1 202.5 4.3 | 1 | 1 | 3.4 3.3 37.0 |  |  |
| `INT_SHP_3_E1_BESPOKE` | Ship, lift shaft | 256.7 -266.9 9.5 | 1 | 1 | 6.8 8.3 30.2 |  |  |
| `INT_SHP_3_E2_BESPOKE` | Ship, lift shaft | 413.7 -309.1 9.3 | 1 | 1 | 14.8 8.3 30.4 |  |  |
| `NM23_RFA_1_RTD` | Shore Club, roof access | -391.8 1062.3 29.7 | 1 | 1 | 5.1 13.2 3.5 |  |  |
| `NM23_RFA_1_GFA` | Shore Club, roof access, ground floor | -433.4 1056.3 2.2 | 1 | 1 | 9.8 9.3 4.1 |  |  |
| `NM23_RFA_1_GFB` | Shore Club, roof access, ground floor | -425.2 1038.4 2.5 | 1 | 2 | 10.6 12.3 3.4 |  |  |
| `NM23_RFA_1_GFC` | Shore Club, roof access, ground floor | -395.1 1054.3 2.2 | 1 | 2 | 10.6 10.5 3.4 |  |  |
| `NM23_RFA_1_E1_BESPOKE` | Shore Club, roof access, lift shaft | -432.1 1037.1 2.4 | 1 | 1 | 3.6 3.9 132.3 |  |  |
| `NM23_RFA_1_E2_BESPOKE` | Shore Club, roof access, lift shaft | -432.0 1055.9 2.2 | 1 | 1 | 6.7 8.3 31.5 |  |  |
| `NM23_RFA_1_E3_BESPOKE` | Shore Club, roof access, lift shaft | -393.0 1054.9 2.1 | 1 | 1 | 18.9 9.1 151.6 |  |  |
| `DS15B_RFA_2_RTA` | South Shore Tower, roof access | -658.1 -1305.1 53.5 | 1 | 3 | 13.5 38.6 9.8 |  |  |
| `DS15B_RFA_2_E1_BESPOKE` | South Shore Tower, roof access, lift shaft | -676.4 -1311.6 1.4 | 1 | 1 | 10.8 14.4 55.1 |  |  |
| `SS21_RFA_1_GFA` | Spire Theatre, roof access, ground floor | -1260.8 76.1 0.1 | 1 | 10 | 17.9 32.1 8.0 | 1 |  |
| `NB43_RFA_1_RTA_BESPOKE` | St. Vitus Medical, roof access | 1037.8 2122.3 36.0 | 1 | 1 | 8.3 25.0 7.3 |  |  |
| `SS17_TER_1_GFA_E1_BESPOKE` | Station or terminal, lift shaft | -1553.7 -208.2 2.6 | 1 | 1 | 9.5 4.0 19.0 |  |  |
| `SS17_TER_1_GFA_E2_BESPOKE` | Station or terminal, lift shaft | -1540.5 -225.5 2.7 | 1 | 1 | 9.5 3.3 11.0 |  |  |
| `AP06_TER_1_S1` | Station or terminal, stairs | -2242.0 -574.2 4.0 | 1 | 1 | 5.6 8.7 22.7 |  |  |
| `AP06_TER_1_S3` | Station or terminal, stairs | -2322.5 -648.0 4.2 | 1 | 4 | 12.6 25.5 22.6 |  |  |
| `AP08_TER_1_S2` | Station or terminal, stairs | -2596.8 -834.8 4.3 | 1 | 1 | 8.9 8.2 16.6 |  |  |
| `AP08_TER_1_S3` | Station or terminal, stairs | -2616.8 -877.6 4.3 | 1 | 1 | 8.9 8.1 16.6 |  |  |
| `AP08_TER_1_S4` | Station or terminal, stairs | -2616.8 -797.8 4.3 | 1 | 1 | 8.9 7.9 16.6 |  |  |
| `AP10_TER_1_S1` | Station or terminal, stairs | -2350.9 -988.8 4.0 | 1 | 2 | 12.9 10.1 20.6 |  |  |
| `DS07_RFA_3_RTB` | Tequesta Tides, roof access | -508.3 -806.4 42.6 | 1 | 2 | 14.6 11.6 4.1 |  |  |
| `DS07_RFA_1_GFA` | Tequesta Tides, roof access, ground floor | -468.5 -792.5 1.9 | 1 | 1 | 3.0 9.8 3.0 |  |  |
| `DS07_RFA_3_GFA_BESPOKE` | Tequesta Tides, roof access, ground floor | -507.7 -795.7 3.2 | 1 | 1 | 16.6 18.0 6.8 | 1 |  |
| `DS07_RFA_1_E1_BESPOKE` | Tequesta Tides, roof access, lift shaft | -464.1 -797.9 1.8 | 1 | 1 | 9.6 7.3 164.6 |  |  |
| `DS07_RFA_3_E1_BESPOKE` | Tequesta Tides, roof access, lift shaft | -503.8 -797.5 3.1 | 1 | 1 | 16.5 12.7 156.8 |  |  |
| `DS18_RFA_1_GFA_BESPOKE` | The Borough Condos, roof access, ground floor | -853.6 -1541.2 7.5 | 1 | 2 | 21.0 17.0 9.0 |  |  |
| `DS18_RFA_1_E1_BESPOKE` | The Borough Condos, roof access, lift shaft | -852.4 -1553.6 7.4 | 1 | 1 | 17.8 12.3 112.9 |  |  |
| `SB40_BAR_1_E1_BESPOKE` | The High Life Hotel, bar, lift shaft | 1970.7 -311.8 6.4 | 1 | 1 | 16.5 6.9 127.5 |  |  |
| `TR_ABI18_TUN_1_BESPOKE` | Tunnel | -7220.7 -6929.1 -1.9 | 1 | 1 | 9.2 26.0 4.8 |  |  |
| `LO_INT103_TUN_1_GFA_BESPOKE` | Tunnel, ground floor | -4974.6 2101.5 15.1 | 1 | 1 | 6.5 17.1 10.5 |  |  |
| `LO_INT103_TUN_1_GFB_BESPOKE` | Tunnel, ground floor | -4975.0 2069.1 15.0 | 1 | 1 | 6.0 48.5 5.3 |  |  |
| `LO_INT103_TUN_1_GFC_BESPOKE` | Tunnel, ground floor | -4975.0 2021.0 14.5 | 1 | 1 | 5.5 48.4 5.8 |  |  |
| `INT_TST_2_BESPOKE` | VCIA Manatee Parking, car park stairs | -2098.4 -703.9 3.0 | 2 | 2 | 12.8 6.6 29.4 | 3 |  |
| `AP06_TER_1_E1_BESPOKE` | VCIA N. Terminal D3, station or terminal, lift shaft | -2390.7 -534.8 23.2 | 1 | 1 | 3.3 3.9 27.1 |  |  |
| `AP06_TER_1_S2` | VCIA N. Terminal D3, station or terminal, stairs | -2380.3 -515.1 4.0 | 1 | 1 | 5.6 9.4 22.6 |  |  |
| `AP07_TER_1_S1` | VCIA N. Terminal D6, station or terminal, stairs | -2494.0 -515.1 4.0 | 1 | 1 | 5.6 9.4 22.8 |  |  |
| `AP07_TER_1_S2` | VCIA N. Terminal D6, station or terminal, stairs | -2485.3 -539.6 4.0 | 1 | 1 | 5.6 9.1 22.8 |  |  |
| `SN42_APT_1_E1_BESPOKE` | Venture Apts, apartment building, lift shaft | -1311.3 646.1 2.4 | 1 | 1 | 6.8 3.4 27.0 |  |  |
| `SN42_APT_1_S1` | Venture Apts, apartment building, stairs | -1350.8 616.6 2.5 | 1 | 1 | 10.1 7.4 32.0 |  |  |
| `SN42_APT_1_S2` | Venture Apts, apartment building, stairs | -1303.4 661.1 2.5 | 1 | 1 | 10.4 7.5 32.0 |  |  |
| `SN42_APT_1_S3` | Venture Apts, apartment building, stairs | -1316.6 652.0 2.5 | 1 | 1 | 5.2 7.5 27.1 |  |  |
| `SB21_GYM_1_E1_BESPOKE` | Venus Fitness, gym, lift shaft | 1607.4 405.9 2.7 | 1 | 1 | 3.4 3.4 22.5 |  |  |
| `DS16_RFA_1_GFA_BESPOKE` | Vice City Police Department, roof access, ground floor | -1250.9 -1418.1 4.7 | 1 | 5 | 14.2 13.0 21.5 |  |  |
| `DN11_RFA_1_GFA_BESPOKE` | Vice Civic Center, roof access, ground floor | -894.9 63.0 2.0 | 1 | 1 | 22.7 24.0 7.0 | 2 |  |
| `DN11_RFA_1_E1_BESPOKE` | Vice Civic Center, roof access, lift shaft | -886.3 64.2 1.9 | 1 | 1 | 10.6 11.2 150.0 |  |  |
| `DS09_APT_1_E1_BESPOKE` | Vice Seven Condos, apartment building, lift shaft | -1042.4 -1038.4 1.5 | 1 | 2 | 10.0 8.7 117.0 |  |  |
| `SS16_APT_1_E1_BESPOKE` | Vista Al Mar Apts, apartment building, lift shaft | -1027.6 264.5 3.4 | 1 | 1 | 7.2 7.8 43.8 |  |  |
| `NB11_RFA_1_GFA_BESPOKE` | Wash Haus, roof access, ground floor | 1694.5 2275.1 8.1 | 1 | 3 | 24.3 11.7 5.4 | 2 |  |
| `NB11_RFA_1_E1_BESPOKE` | Wash Haus, roof access, lift shaft | 1701.1 2282.7 7.9 | 1 | 1 | 3.7 13.1 68.1 |  |  |
| `NB15B_HOT_1_E1_BESPOKE` | Y Hotel, lift shaft | 1949.5 1586.4 3.5 | 1 | 2 | 11.5 7.2 71.5 |  |  |
| `NB15B_HOT_1_E2` | Y Hotel, lift shaft | 1984.2 1588.6 3.5 | 1 | 1 | 3.5 3.4 24.0 |  |  |
| `NB15B_HOT_1_E3` | Y Hotel, lift shaft | 1902.0 1583.9 4.4 | 1 | 1 | 6.6 6.3 23.1 |  |  |
