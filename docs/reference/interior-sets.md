# What goes in an interior

The same flat can be lived in, empty, being painted or full of boxes: the 5,111 sets of 685 interiors, by the name or the number that [ActivateInteriorEntitySet](natives/INTERIOR/ActivateInteriorEntitySet.md) takes. The sets with the most
objects come first. A set does not take the place of another: take the old one away with [DeactivateInteriorEntitySet](natives/INTERIOR/DeactivateInteriorEntitySet.md). Some are the walls and the floor themselves. [interiors.md](interiors.md) says where each interior is.

```lua
-- client: the flat with its furniture becomes a flat being painted (go there first: the game loads it when the player comes near)
local interior = GetInteriorAtCoords(vector3(-1114.2, -1669.4, 4.4))
if interior ~= 0 and IsInteriorReady(interior) then
    DeactivateInteriorEntitySet(interior, 0xA87A0C72) -- what it has when the game starts
    ActivateInteriorEntitySet(interior, 0xA5C5366C) -- dust sheets and pots of paint
end
```

## 247 Gas Station, petrol station, ground floor: `LO_ORC02_GAS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |
| `0x17D04B4B` | Bin, masks · Stand, glass · Tank top, casual, on a hanger | 6 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `lo_orc02_gas_1_gfa_com_drugs` | Drugs | 4 |  |
| `lo_orc02_gas_1_gfa_com_cash` | Cash | 3 |  |

## 247 Gas Station, petrol station, ground floor: `NB_TPK05_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 19 | yes |
| `0x17D04B4B` | Bin, masks · Stand, glass · T-shirt, round neck, on a hanger | 6 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## 247, convenience store, floor 1: `DN11_CNV_1_F1A`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 13 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `0x17D04B4B` | T-shirt, round neck, on a hanger | 3 | yes |

## 247, convenience store, ground floor: `NM08_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC4349EC6` | Juice, row · Juice, jug, Tucker's · Juice, carton, Juice Loose | 118 |  |
| `0xF2C592A7` | Doors · Row of groceries, 2 m · Milk | 21 | yes |
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks · T-shirt, round neck, on a hanger | 3 | yes |

## 247, convenience store, ground floor: `SB28B_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 23 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks · Tank top, casual, on a hanger | 4 | yes |
| `0x6FF2A270` | Notepad | 1 |  |

## 247, convenience store, ground floor: `TW10_04_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 7 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks · Till | 3 | yes |
| `0x6363DFC6` | Tank top, casual, on a hanger | 2 | yes |
| `0x2EF74352` | Tank top, casual, on a hanger | 1 | yes |

## 247, convenience store, ground floor: `TW2_10_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 7 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks | 2 | yes |
| `0x2EF74352` | Tank top, casual, on a hanger | 2 | yes |
| `0x6363DFC6` | Tank top, casual, on a hanger | 1 | yes |

## 247, petrol station, ground floor: `FH_SHL05_GAS_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |
| `0x9DC310B7` | Bath, cabinet · Toolbox · Bag, commercial, first aid kit | 6 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks · Tank top, casual, on a hanger | 4 | yes |

## 247, petrol station, ground floor: `KY28_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 7 |  |
| `0x17D04B4B` | Stand, glass · Tank top, casual, on a hanger, gas | 3 | yes |
| `0x2EF74352` | Nothing to see | 0 | yes |
| `0x6363DFC6` | Nothing to see | 0 | yes |

## 247, petrol station, ground floor: `LO_SPL07_GAS_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 19 | yes |

## 247, petrol station, ground floor: `MA_CNW02_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 7 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks | 2 | yes |
| `0x2EF74352` | Tank top, casual, on a hanger | 2 | yes |
| `0x6363DFC6` | Tank top, casual, on a hanger | 1 | yes |

## 247, petrol station, ground floor: `NB_LEL01_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## 3rd Eye Psychic, ground floor: `FH_SHL01_PSY_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x13028E33` | Crystal, ball · Pyramid · Tissues, box | 6 | yes |

## A Better You, hair salon, ground floor: `TW5_06_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 5 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## A&L Surf Mart, beach goods shop, ground floor: `NB17_BRG_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Flip-flops, rack · Stand, glass · Tank top, casual, on a hanger, souvenir | 9 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 9 |  |
| `grocery_interactive` | Food and drinks to buy | 7 | yes |

## ACPC, electronics shop, ground floor: `SB04_ELC_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 12 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Abandoned Hangar, warehouse, ground floor: `MA_MAR02_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x567B0F83` | Ammo box, assault rifle | 5 |  |

## Abandoned Site, bunker, ground floor: `MA_MAR02_BKR_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA012894` | Bunker | 1 |  |
| `0xDE822CA8` | Keypad | 1 | yes |

## Abandoned building, ground floor: `NB_NRB01_ABD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0C4DBE77` | Rubbish, cardboard · Moonshine still · Fruit and vegetables, sugar | 169 | yes |
| `0x9FFEAD9A` | Rubbish, scrap pile · Tarp · Table, kitchen | 64 |  |

## Acai Dreams, bar, floor 1: `SB40_BAR_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cb_blindsclosed` | Blinds, closed | 1 |  |
| `cb_blindsopen` | Blinds, open | 1 | yes |

## Aichi, apartment building: `NB05_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Ajax Gym, ground floor: `NB24_GYM_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x18C21305` | Fluorescent work light · High-bay light · Ceiling light | 27 |  |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `0x2EF74352` | T-shirt, on a hanger · T-shirt, on a hanger, gym | 4 | yes |
| `0x6363DFC6` | T-shirt, cropped, on a hanger · T-shirt, cropped, on a hanger, gym | 4 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `0x17D04B4B` | T-shirt, round neck, on a hanger · T-shirt, round neck, on a hanger, gym | 2 | yes |
| `0x2AC39E10` | Lobby, curtain, cloth | 1 |  |
| `0xEDE86D2E` | Lobby, curtain, closed | 1 | yes |
| `0x16A7A159` | Nothing to see | 0 |  |
| `0x2EAFA86F` | Nothing to see | 0 |  |
| `0x3B4C43CF` | Nothing to see | 0 | yes |
| `0x6EAB7A25` | Nothing to see | 0 |  |
| `0x7C644810` | Nothing to see | 0 |  |
| `0xF7EB3337` | Nothing to see | 0 |  |

## Albany Hotel, ground floor: `NB13B_HOT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `roleplay` | Role play | 220 |  |
| `0x053BB424` | Tray, wood · Tissues, box · Vodka, bottle | 192 |  |
| `nb13b_hot_1_trashed` | Wrecked | 153 | yes |
| `0x580B0A57` | Pillow · Champagne, Blêuter'd, ice bucket · Shoes, shoe, simple | 144 |  |
| `nb13b_hot_1_party` | Party | 131 |  |
| `0x81319EB2` | Bed · Cloth · Modern chair | 120 |  |
| `0x87C0E9C2` | Phone, desk · Cup, paper · Radio, alarm | 98 |  |
| `0x62EC2019` | Beer, Pindayho, pack · Plate · Beer, Pindayho, open bottle | 64 |  |
| `dominatrix` | Dominatrix | 64 |  |
| `0xCC01098A` | Bed, horror, flat · Modern chair · Floor lamp | 51 |  |
| `0xDF2BB8F1` | Bed · Cloth · Bedroom, base | 51 | yes |
| `massage` | Massage | 49 |  |
| `nb13b_hot_1_clean` | Clean | 48 |  |
| `0xC48929D9` | Modern chair · Side table · Phone, desk | 24 | yes |
| `0x78FD6BE9` | Stool | 11 |  |
| `0x5E6503A2` | Pillow · Details | 9 | yes |
| `0x87D77149` | Curtains, closed | 8 |  |
| `0xF14AFAA2` | Cloth | 8 | yes |
| `0x637EF002` | Bedroom, base · Mattress | 2 |  |
| `0x1F4D5D4E` | Double bed | 1 |  |

## Aline's Thrift Store, clothes shop, ground floor: `SN16_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Jacket, trucker cap, on a hanger · T-shirt, sports, American football, on a hanger · Bin, masks | 96 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 74 |  |
| `0x6363DFC6` | T-shirt, round neck, on a hanger · Rug · Trousers, jeans, mix, on a hanger | 34 | yes |
| `0x2EF74352` | Shirt, casual, mix, on a hanger · Trousers, jeans, mix, on a hanger · T-shirt, round neck, on a hanger | 27 | yes |

## All That Glitters, jeweller, ground floor: `DN05B_JWL_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 74 | yes |
| `retail_display_partial` | Display cases, half empty | 30 |  |
| `retail_display_robbed` | Display cases, robbed | 5 |  |

## Alpha Gas Station, petrol station, ground floor: `LO_INT102_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0DA6FB81` | Fridge · Crisp, shelf · Shelf, groceries, 1 m | 36 |  |
| `grocery_interactive` | Food and drinks to buy | 22 | yes |
| `0x24433F97` | Shelf, groceries, 1 m · Bread, row · Cereal box, row | 12 | yes |
| `0xFD6399F6` | Fridge · Shelf, fruit · Groceries, protein, bars, row | 10 |  |
| `0x2EF74352` | Cardboard box · Hat, bucket | 6 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `0x17D04B4B` | Shirt, casual, on a hanger · T-shirt, round neck, on a hanger | 4 | yes |
| `0x2E283378` | T-shirt, round neck, on a hanger | 1 |  |

## Alpha Gas Station, petrol station, ground floor: `TW5_12B_GAS_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 22 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Alpha Sports, clothes shop, ground floor: `INT_CLT_5_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 73 |  |
| `0x6363DFC6` | Sweatshirt, round neck, on a hanger · Hoodie, pullover, on a hanger · Hoodie, pullover, cropped, on a hanger | 72 | yes |
| `0x2EF74352` | Sweatshirt, on a hanger · Track trousers, on a hanger · T-shirt, round neck, on a hanger | 62 | yes |
| `0x17D04B4B` | Cap · Shoes, shoe · Shoes, trainer | 61 | yes |
| `0x27A47665` | Brand sign, sports · Shopfront · Sign, sport | 10 | in some copies |
| `0xEF88E49A` | Brand sign, sports · Shopfront · Sign, sport | 10 | in some copies |
| `0x2AEA8BB2` | Brand sign, sports · Shopfront, shopping mall · Sign, exit | 5 | in some copies |
| `shop_front_sb39` | Shop front, district SB 39 | 5 | in some copies |
| `0x84F9B927` | Brand sign, sports · Shopfront · Sign, exit | 5 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Ambrosia Liquors, liquor store, ground floor: `TW3_06_LQR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |

## Andrews Antiques, fence, ground floor: `TW4_26_FEN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x57ADCED2` | Modern chair · Side table, small · Side table | 9 |  |
| `0x04EA0B24` | Modern chair · Side table, small · Side table | 8 | yes |

## Apartment building: `NB22_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Apartment building, floor 1: `DS13_APH_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x981BABCB` | Nothing to see | 0 |  |
| `0x9FE29559` | Nothing to see | 0 |  |

## Apollo Aggregates, warehouse, ground floor: `MA_SPS01_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_ma_sps01_whs1b_shootout` | After a shootout | 19 |  |
| `0x0DE45072` | Blood | 3 |  |
| `ma_sps01_whs_1_gfa_cash` | Cash | 2 |  |

## Aqua Stadium, warehouse, ground floor: `VK02_WHS_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDA5EF9DF` | Bag, commercial, first aid kit | 1 |  |
| `vk02_whs_2_com_drugs` | Drugs | 1 |  |

## Arcadia Towers, apartment building, floor 1: `DN14_APH_2_F1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Arcadia Towers, apartment building, ground floor: `DN14_APH_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Arcadia Towers, apartment building, ground floor: `DN14_APH_2_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Archipelago Apts, apartment building, ground floor: `NM23_APT_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Ardler House, apartment building, ground floor: `NB18_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nb18_apt_1_sign` | Sign | 1 |  |

## Au Courant, hair salon, ground floor: `DS23_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 3 | yes |

## Augie's Accounting, small office: `SN39_BLB_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xEF82BB20` | Bin bag · Waiting room chair · Paper shredder | 27 |  |
| `sn39_blb_1_default` | As usual | 11 | yes |
| `0x26587A79` | Waiting room chair · Folder · Notebook | 5 | yes |
| `sn39_blb_1_igm` | Diplomas, business · Picture frame | 3 |  |

## Aural Expert, electronics shop, ground floor: `SB53_ELC_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 9 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 4 |  |

## Autograph Aviation, hangar, ground floor: `INT_HNG_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x40EF95A0` | Lift · Trailer, stairs · Metal shelf | 213 | in some copies |
| `0x60EF0077` | Lift · Metal shelf · Drawer | 130 | in some copies |
| `0xFF01F2B8` | Crane | 1 | yes |

## Avery Pawn, pawn shop, ground floor: `TW10_05E_PWN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 115 | yes |
| `retail_display_partial` | Display cases, half empty | 22 |  |
| `retail_display_robbed` | Display cases, robbed | 2 |  |
| `0x037F1994` | Medical, box | 1 | yes |
| `tw10_05e_pwn_1_gfa_com_cash` | Cash | 1 | yes |

## Ayoka Jewelers, jeweller, ground floor: `SB15_JWL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 216 | yes |
| `retail_display_partial` | Display cases, half empty | 87 |  |
| `retail_display_robbed` | Display cases, robbed | 7 |  |
| `sb15_jwl_1_ceiling` | Ceiling | 4 | yes |
| `sb15_jwl_1_ceiling_damaged` | Ceiling, damaged | 4 |  |

## Back room, ground floor: `INT_BRM_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_brm_1_gun_2` | Weapon 2 | 93 | in some copies |
| `set_int_brm_1_gun_1` | Weapon 1 | 81 | in some copies |
| `0xA579BBA6` | Door, 1.1 m · Gate, folding · Door frame, 1.1 m | 12 | yes |
| `set_int_brm_1_branding_henshaw` | Henshaw election posters | 5 | in some copies |
| `0x5C54750B` | Paint · Floor, carpet · Paint, bare walls | 3 | yes |
| `0x1E6FD7EC` | Bag, commercial, first aid kit · Ammo box, pistol | 2 | in some copies |
| `0x65368325` | Marks, set · Decal, wall | 2 | in some copies |
| `set_int_brm_1_shell_tint` | Walls and floor, colour to choose | 2 |  |

## Back room, ground floor: `INT_BRM_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_brm_2_gun_off_2` | Weapon, removed 2 | 76 | in some copies |
| `set_int_brm_2_gun_off_1` | Weapon, removed 1 | 67 | in some copies |
| `set_int_brm_2_office_1` | Office 1 | 50 | yes |
| `set_int_brm_2_cardboard` | Cardboard | 12 | in some copies |
| `0xD9EF6740` | Hammer · Crisps, bag · Wallet | 5 | in some copies |
| `set_int_brm_2_base` | Base furnishing | 4 | yes |
| `0xA8129461` | Sign, safety, gun · Gun · Calendar, weapons | 4 | in some copies |
| `set_int_brm_2_myways` | My Ways posters and road signs | 3 | in some copies |
| `0x48B8C3C4` | Brand sign · Gun · Calendar, hunting | 3 | in some copies |
| `0x2CE265A2` | Wall · Details | 2 | yes |
| `0xB0F75234` | Bag, commercial, first aid kit · Cash, commercial, envelope | 2 | in some copies |
| `0x13F8A390` | Lockbox | 1 | in some copies |
| `set_int_brm_2_floor_2` | Floor 2 | 1 | in some copies |
| `set_int_brm_2_floor_1` | Floor 1 | 1 | in some copies |
| `sn45_branding` | Brand signs, district SN | 1 | in some copies |
| `set_int_brm_2_fracking` | Damage from gas drilling | 1 | in some copies |
| `0xC1825528` | Brand sign, gun | 1 | in some copies |

## Back room, ground floor: `INT_BRM_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_brm_3_str_gun_1` | Weapon in the storeroom 1 | 135 | in some copies |
| `0x417C3F16` | Storage, shelf · Metal shelf · Drawer | 134 | in some copies |
| `set_int_brm_3_str_gun_2` | Weapon in the storeroom 2 | 124 | in some copies |
| `set_int_brm_3_off_gun_1` | Weapon in the office 1 | 98 | in some copies |
| `set_int_brm_3_off_gun_2` | Weapon in the office 2 | 89 | in some copies |
| `0xF089CE33` | Storage, shelf · Printer · Filing cabinet | 52 | in some copies |
| `set_int_brm_3_office_1` | Office 1 | 21 | in some copies |
| `set_int_brm_3_base` | Base furnishing | 18 | yes |
| `0x451B94B6` | Poster, comic · Puzzle piece, alligator · Calendar, weapons | 5 | in some copies |
| `set_int_brm_3_cardboard_1` | Cardboard 1 | 5 | in some copies |
| `0x0555823A` | Back room, MyWays · Book to read, Hollow Earth · Corridor, MyWays | 4 | in some copies |
| `0x76D633AF` | Wall · Back room · Corridor | 4 | yes |
| `0xA281248F` | Puzzle piece, alligator · Picture frame | 4 | in some copies |
| `0x5846C47B` | Bag, commercial, first aid kit · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0x87D2240F` | Bag, commercial, first aid kit · Ammo box, shotgun · Cigarettes, Redwood | 3 | in some copies |
| `0x951DF0A0` | Fuel can · First aid kit · Ammo box, assault rifle | 3 | in some copies |
| `0x12103488` | Marks | 2 | in some copies |
| `set_int_brm_3_floor_1` | Floor 1 | 2 | in some copies |
| `0x863C4766` | Ammo box · Wallet | 2 | in some copies |
| `set_int_brm_3_floor_3` | Floor 3 | 2 | in some copies |
| `set_int_brm_3_floor_2` | Floor 2 | 2 | in some copies |
| `0x95E20CF5` | Cigarettes, Redwood | 1 | in some copies |
| `0xA423FFEE` | Sticky note | 1 | in some copies |

## Bank: `DN34_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Banner Hotel & Spa, roof access: `DN26_RFA_2_RTB_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Bargain World, clothes shop, ground floor: `TW10_01_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Tops, mix, on a hanger · Stand, glass · Bin, masks | 79 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 75 |  |
| `0x6363DFC6` | Shirt, casual, mix, on a hanger · Tops, mix, on a hanger · Bottoms, mix, on a hanger | 46 | yes |
| `0x2EF74352` | Tops, mix, on a hanger · Shirt, casual, mix, on a hanger · Trousers, jeans, mix, on a hanger | 26 | yes |
| `0x81445D43` | Clothes rail, high stand · Bag, canvas, souvenir · Luggage | 13 |  |
| `0x704F4440` | Side table, small · Vase · VHS tape shelf | 6 | yes |

## Barnacle Beauties, hair salon, ground floor: `KY24_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 2 | yes |

## Barrage Gun Supply, gun shop, ground floor: `TR_ABI02_GUN_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 33 | yes |
| `0x17D04B4B` | Parachute, rack · Gun locker · Gun, on a hanger | 22 | yes |
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 22 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 17 |  |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Basement, ground floor: `INT_BAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x367F884B` | Studio · Paint · Structure | 193 | in some copies |
| `0x2621936B` | Brand sign · Pipes · Double bed | 151 | in some copies |

## Beach Please, clothes shop, ground floor: `SB14_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Bin, masks · T-shirt, round neck, on a hanger, souvenir · Top, round neck, on a hanger, souvenir | 29 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 10 |  |

## Belville Electronics, electronics shop, ground floor: `TW5_06_ELC_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed | 33 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 8 |  |

## Benson Rentals, abandoned building, ground floor: `INT_ABD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_abd_1_office` | Office | 152 | yes |
| `int_abd_1_laundry` | Laundry | 77 |  |
| `0x5288E33E` | Jar · Pills, commercial, bottle | 2 | yes |

## Best Priced Electrics, electronics shop, ground floor: `SN06_ELC_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 4 | yes |

## Beta Audio, electronics shop, ground floor: `SB47_ELC_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 28 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Biff's Gun Supply, gun shop, ground floor: `TW3_05_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Slats, bracket | 35 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Bait, box | 22 | yes |
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 22 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 12 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Big Day Motel, ground floor: `INT_MOT_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_mot_3_b` | Double bed · Bin, paper · Painting, medium | 10 | in some copies |
| `set_int_mot_3_c` | Double bed · Bin · Cardboard box | 10 | in some copies |
| `0xF4907633` | Double bed · Wall, wood · Bin | 9 |  |
| `set_int_mot_3_a` | Double bed · Beach bag · Bin | 7 | in some copies |
| `0x74758EAC` | Table, dinner · Armchair · Desk lamp | 5 | yes |
| `0x8E67610F` | Sofa · Armchair · Coffee table | 4 |  |
| `0x54E53372` | Luggage · Pills, commercial, bottle | 2 | in some copies |
| `n06_w10_054_lod` | Cigarettes, Redwood · Pile of cash, commercial | 2 | in some copies |

## Big Day Motel, ground floor: `TW3_10_MOT_1_GFD`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x580DCD02` | Table lamp, urn · Cocaine, small bags · Playing cards | 8 | yes |
| `0xBD75D6D8` | Table lamp, urn | 1 |  |

## Big House Storage, storeroom, ground floor: `NM32_STR_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse` | Computer mouse | 1 |  |

## Big Shots, gun shop, ground floor: `TW2_15_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 82 | yes |
| `0xFB61630F` | Gun, rack · Counter, gun, display · Rifle, assault rifle | 76 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 28 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 25 |  |
| `0x2219CB9B` | T-shirt, round neck, folded · Mannequin, base · Mannequin | 3 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |
| `set_mission_off` | Outside missions | 1 | yes |

## Billie's Gift Shop, clothes shop, ground floor: `KY40_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 27 |  |
| `0x17D04B4B` | Flip-flops, rack · Stand, glass · Bin, masks | 26 | yes |
| `0x6363DFC6` | Swimming, sport, on a hanger | 5 | yes |
| `0x2EF74352` | Shorts, swimming, on a hanger | 3 | yes |

## Black Eagle, gun shop, ground floor: `ID23D_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Counter, gun, display · Rifle, assault rifle · Shotgun | 142 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 31 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 24 |  |
| `0xB8CF488E` | Rifle, assault rifle · Rifle, sniper rifle · Weapon, bracket | 10 | yes |
| `0x6FF2A270` | Clipboard, Black Eagle | 1 |  |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Black Spot Tattoo, tattoo parlour, ground floor: `SB03_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 4 | yes |

## Blanc & Giroux, jeweller, ground floor: `NM01B_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_partial` | Display cases, half empty | 0 |  |
| `retail_display_full` | Display cases, full | 0 |  |
| `retail_display_robbed` | Display cases, robbed | 0 |  |

## Blessed Market, convenience store, ground floor: `SN20_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Blood Sugar Tattoo, tattoo parlour, ground floor: `TW3_13_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 2 | yes |

## Blue Hamlet, apartment building: `SB46_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Breakwater Yard, warehouse, ground floor: `TW7_06_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0E4569D9` | Curtains, money, drugs · Potted plant, cannabis · Chair, ornate | 105 |  |
| `0xF01ECEDD` | Curtains, jewellery · Potted plant, cannabis · Chair, ornate | 76 |  |
| `0x1BD5F41C` | Curtains · Potted plant, cannabis · Chair, ornate | 40 |  |
| `0x33951B07` | Curtains · Potted plant, cannabis · Chair, ornate | 39 |  |
| `0x595D1C0E` | Curtains · Flag · Potted plant, cannabis | 18 | yes |
| `0xBCCF373B` | Beer, Barracho, pack · Ammo box, assault rifle · Ammo box, shotgun | 11 | yes |
| `0xEA17A5E6` | Pile of cash, commercial · Cigar box, Macizo · Injector pen | 8 | yes |

## Brian's Marina, fence, ground floor: `KY41_FEN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xED3BB214` | Table · Drawer · Gun case | 64 |  |
| `0x85E8C05B` | Seaplane, repair · Supports · Trailer, stairs | 49 |  |
| `set_ky41_fen_1_gfa_penthouse` | Penthouse | 9 |  |
| `0x001D5A05` | Seaplane, repair · Supports · Seaplane, repair, engine | 7 |  |
| `0x303AFBEF` | Seaplane, repair · Supports · Seaplane, repair, engine | 7 |  |
| `0x698090D1` | Seaplane, repair · Seaplane, repair, engine · Pallet box | 7 |  |
| `set_ky41_fen_1_blinds_open` | Blinds, open | 6 | yes |
| `set_ky41_fen_1_blinds_closed` | Blinds, closed | 4 |  |
| `0xD21184B9` | Supports | 1 |  |

## Bridge Control, drawbridge control cabin, ground floor: `INT_BCT_6_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_bct_6_clutter_2` | Clutter 2 | 98 | in some copies |
| `0x9FD6919D` | Cardboard box, flat · Cardboard box · Cardboard box, pile | 86 | in some copies |
| `0x78323A6E` | Electrical box · Rubbish, cardboard, flat · Office desk | 84 | in some copies |
| `0x3689758E` | Office desk · Shelf, trolley · Cabinet, office | 82 | in some copies |
| `set_int_bct_6_clutter_1` | Clutter 1 | 80 | in some copies |
| `set_int_bct_6_clutter_4` | Clutter 4 | 48 | in some copies |
| `set_int_bct_6_clutter_3` | Clutter 3 | 47 | in some copies |
| `0xD2CA9208` | Chair, metal · Cardboard box · Light switch | 14 | in some copies |
| `0x1919E0CB` | Fuel can · Beer, Lavazas, pack · Wallet | 4 | in some copies |
| `0x55E069B3` | Cool box · Bag, commercial, first aid kit · Ammo box, pistol | 4 | in some copies |
| `0x2F90902C` | Toolbox · Ammo box, shotgun · Pile of cash, commercial | 3 | in some copies |
| `0x4845D744` | Oil, lamp · Ammo box · Cigarettes, Redwood | 3 | in some copies |
| `0x5FAF8B0A` | Oil, lamp · Protein bar, EgoChaser · Wallet | 3 | in some copies |
| `0x973B31EE` | Toolbox · Lockbox · Cigarettes, Redwood | 3 | in some copies |
| `0x9760A66D` | Fuel can · Beer, Lavazas, pack · Cigarettes, Redwood | 3 | in some copies |
| `0xB3C5A4CC` | Toolbox · Ammo box · Bar, protein | 3 | in some copies |
| `0x12ED9953` | Ammo box, pistol · Wallet | 2 | in some copies |
| `0x3F95AAC9` | Fuel can · Pile of cash, commercial | 2 | in some copies |
| `0x488A8254` | Hammer · Cigarettes, Redwood | 2 | in some copies |
| `0xE541165B` | Oil, lamp · Wallet | 2 | in some copies |
| `set_int_bct_6_cracks` | Cracks | 2 | in some copies |
| `set_int_bct_6_alarm` | Alarm | 1 | in some copies |

## Bridge Control, drawbridge control cabin, ground floor: `INT_BCT_8_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x16420987` | Life ring · Cardboard box · Food bag | 50 | in some copies |
| `0x40366AC3` | Fuel can · Beer, Logger, pack · Ammo box, sniper rifle | 6 | in some copies |
| `0xB9837FF5` | Gas tank · Ammo box, shotgun · Drugs, commercial, wrapped | 5 | in some copies |
| `0x790BAA43` | Puzzle piece, mermaid | 1 | in some copies |

## Brilliant Cuts, jeweller, ground floor: `TW5_06_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 89 | yes |
| `retail_display_partial` | Display cases, half empty | 31 |  |
| `retail_display_robbed` | Display cases, robbed | 3 |  |

## Brooks Boatworks, offices, ground floor: `TW10_08D_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw10_08d_off_1_com_cash` | Cash | 4 | yes |
| `tw10_08d_off_1_ammo` | Ammunition | 2 | yes |
| `0x596B1DE7` | Pile of cash, commercial | 2 |  |
| `0xBDF9CA15` | Backpack · Tobacco | 2 | yes |
| `0xE9C2A49C` | Pile of cash, commercial · Cash, commercial | 2 |  |

## Brooks Boatworks, storeroom, ground floor: `TW10_08D_STR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x25F6C05E` | Drugs, commercial, wrapped · Cigarettes, Redwood | 4 | yes |
| `tw10_08d_str_1_ammo` | Ammunition | 3 | yes |

## Brooks Boatworks, warehouse, ground floor: `TW10_08D_WHS_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x80E88E80` | Body armour · Shotgun · Ammo box, assault rifle | 14 | yes |
| `0x5393D1BE` | Drugs, commercial, wrapped | 5 |  |
| `tw10_08d_whs_2_com_drugs` | Drugs | 2 | yes |
| `tw10_08d_whs_2_com_cash` | Cash | 2 | yes |

## Buck's Pawn Shop, jeweller, ground floor: `TW10_02C_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 86 | yes |
| `retail_display_partial` | Display cases, half empty | 43 |  |
| `retail_display_robbed` | Display cases, robbed | 17 |  |

## Bunch Farms, convenience store, ground floor: `LO_DHL02_CNV_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |

## Bunker, ground floor: `NB_RNF01_BKR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_nb_rnf01_bkr_1_living_tables_2` | Living room, tables 2 | 35 |  |
| `set_nb_rnf01_bkr_1_living_5` | Living room 5 | 21 |  |
| `set_nb_rnf01_bkr_1_bunker_1` | Bunker 1 | 20 |  |
| `0x31F2389E` | Cocktail, glass · Wine, glass · Wine | 18 |  |
| `set_nb_rnf01_bkr_1_living_6` | Living room 6 | 17 |  |
| `0x96E5B8C5` | Living room, clothing · Tequila, Cazafortunas, box, open · Candy, bowl | 14 |  |
| `set_nb_rnf01_bkr_1_living_tables_3` | Living room, tables 3 | 12 |  |
| `set_nb_rnf01_bkr_1_living_tables_1` | Living room, tables 1 | 8 |  |
| `set_nb_rnf01_bkr_1_living_kitchen_1` | Living room, kitchen 1 | 7 |  |
| `0xBC77CFBD` | Crate, beer, Pißwasser · Canned food, beans | 7 |  |
| `0xF10D48CB` | Tequila, Cazafortunas, bottle · Glass | 6 |  |
| `0x447052D1` | Laptop, briefcase · Rifle, assault rifle · Large | 5 |  |
| `set_nb_rnf01_bkr_1_living_1` | Living room 1 | 4 |  |
| `set_nb_rnf01_bkr_1_living_vent_2` | Living room, ventilation 2 | 4 |  |
| `set_nb_rnf01_bkr_1_living_chairs_1` | Living room, chairs 1 | 3 |  |
| `0x83C15C3B` | Cocktail, glass | 3 |  |
| `0xAE6CA0E2` | Canned food, beans | 3 |  |
| `0x0219D1C6` | Painting, medium · Canvas | 2 |  |
| `0xB68B6806` | Laptop · Computer, mouse | 2 |  |
| `0x1F15B766` | Office chair | 1 |  |
| `set_nb_rnf01_bkr_1_living_chairs_2` | Living room, chairs 2 | 1 |  |
| `0x28A476AA` | Ashtray | 1 |  |
| `0x54C6E030` | Dumbbell | 1 |  |
| `set_nb_rnf01_bkr_1_living_vent_1` | Living room, ventilation 1 | 1 |  |
| `0x92892BC8` | Office chair | 1 |  |
| `0xC5A2B1E5` | Ashtray | 1 |  |
| `set_nb_rnf01_bkr_1_living_3` | Living room 3 | 1 |  |
| `0xEBA30DEA` | Dumbbell | 1 |  |
| `0xF7CD94FD` | Ashtray | 1 |  |

## Burger Shot Counter, fast food, ground floor: `INT_FFD_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD74C33AD` | Bowl, fruit · Protein bar, EgoChaser · Wallet | 4 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Burger Shot, fast food, ground floor: `SB28_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_06` | Things on a table 6 | 12 | yes |
| `set_table_clutter_03` | Things on a table 3 | 7 | yes |
| `set_table_clutter_02` | Things on a table 2 | 6 | yes |
| `set_table_clutter_01` | Things on a table 1 | 6 | yes |
| `set_table_clutter_05` | Things on a table 5 | 5 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_04` | Things on a table 4 | 1 | yes |

## Café or deli, ground floor: `INT_DEL_10_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw4_13_storefront` | Shop front, district TW | 8 | in some copies |
| `prop_tint_01` | Object 1, colour to choose | 8 | yes |
| `ds22_storefront` | Shop front, district DS | 8 | in some copies |
| `tw4_21_storefront` | Shop front, district TW | 6 | in some copies |
| `prop_tint_02` | Object 2, colour to choose | 6 | yes |
| `nm_02_storefront` | Shop front, district NM | 5 | in some copies |
| `0x10448974` | Soda, pack · Crate of vegetables, orange, pile · Broom | 4 | in some copies |
| `prop_tint_07` | Object 7, colour to choose | 4 |  |
| `prop_tint_04` | Object 4, colour to choose | 4 | yes |
| `temp` | For a while | 3 |  |
| `0x72A2F5DA` | Door, 1.1 m · Door frame, 1.1 m | 3 | yes |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |
| `prop_tint_05` | Object 5, colour to choose | 1 | in some copies |
| `prop_tint_06` | Object 6, colour to choose | 1 | in some copies |

## Café or deli, ground floor: `INT_DEL_11_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `shop_front_sb13` | Shop front, district SB 13 | 13 | in some copies |
| `shop_front_nm35` | Shop front, district NM 35 | 12 | in some copies |
| `shop_front_sb49` | Shop front, district SB 49 | 8 | in some copies |
| `mesh_tinting` | Room, colour to choose | 1 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Café or deli, ground floor: `INT_DEL_12_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `shop_front_tw2_05` | Shop front, district TW 2 5 | 10 | in some copies |
| `shop_front_sb49` | Shop front, district SB 49 | 7 | in some copies |
| `0x1D2796A7` | Beer, Barracho, pack · Wallet · Cigarettes, Redwood | 4 | in some copies |
| `0x329A42B8` | Bowl, fruit · Drugs, commercial, wrapped · Cigar box, Macizo | 4 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `mesh_tinting` | Room, colour to choose | 1 | yes |

## Café or deli, ground floor: `INT_DEL_13_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ss24_wall` | Walls, district SS | 27 | in some copies |
| `prop_tinting` | Object, colour to choose | 24 | yes |
| `tw3_06_wall` | Walls, district TW | 23 | in some copies |
| `sb11_wall` | Walls, district SB | 20 | in some copies |
| `0x192FD989` | Stool | 5 | in some copies |
| `table_tinting` | Table, colour to choose | 5 | yes |
| `0xE53F96B7` | Plastic chair | 3 | yes |
| `0xF6E9BA0B` | Plastic chair | 3 | yes |
| `mesh_tinting` | Room, colour to choose | 2 | in some copies |
| `door_tinting` | Door, colour to choose | 2 | yes |
| `0x9A7C812E` | Plastic chair | 2 | yes |
| `0x48482429` | Menu | 1 |  |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_14_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x1AA37EAE` | Shop · Brand sign · Dining table | 70 | in some copies |
| `0x5DF07DC2` | Cardboard box · Pot · Bowl | 29 | in some copies |
| `0xC27D1798` | Brand sign · Dining table · Stool | 21 | in some copies |
| `0x4E242A0E` | Paint · Brand sign · Dining table | 17 | in some copies |
| `0x06A1D4E7` | Brand sign · Skirting board, wood · Dining table | 15 | in some copies |
| `0x357BDF7E` | Shop · Brand sign · Dining table | 12 | in some copies |
| `chairs_tint` | Chairs, colour to choose | 9 | yes |
| `tables_tint` | Tables, colour to choose | 5 | yes |
| `0x2FCA99C2` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `0xF56531F4` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `0x094DC981` | Chair, wood | 3 | yes |
| `0x0C23F436` | Dining table | 3 | yes |
| `mesh_tinting` | Room, colour to choose | 3 | yes |
| `0xC5530E95` | Stool | 3 | yes |
| `0x2029DABF` | Nothing to see | 1 | in some copies |
| `tile_baseboard` | Tiles and skirting | 1 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_15_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x11267F73` | Ice cream, cup | 35 | yes |
| `sb14_dressing` | Furniture and objects, district SB | 31 | in some copies |
| `0x6527A041` | Milk, brand sign · Dining table · Stool | 15 | in some copies |
| `dn05c_wall` | Walls, district DN | 10 | in some copies |
| `0xBEC83F48` | Light switch · Socket, wall | 9 | in some copies |
| `0x1987172B` | Milk, brand sign · Dining table · Stool | 8 | in some copies |
| `0x77E26F7C` | Milk, brand sign · Dining table · Stool | 8 | in some copies |
| `0xFEF1A6CF` | Shopping bag | 8 | in some copies |
| `0x4F49368C` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `0xB277D69E` | Dining table | 3 | in some copies |
| `0x735EF554` | Bench | 2 | in some copies |
| `mesh_tinting` | Room, colour to choose | 1 | in some copies |
| `0x5994C72D` | Mat, entrance | 1 | in some copies |
| `0x92DB3DAB` | Bench | 1 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_16_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ds22_storefront` | Shop front, district DS | 34 | in some copies |
| `0x72A0A7D5` | Shop, front · Milk, brand sign · Sign, mascot, ice cream | 32 | in some copies |
| `0xBAF2852E` | Brand sign · Shop front · Sign, mascot, ice cream | 32 | in some copies |
| `0x1CC7D77B` | TV · Poster, Available Here · Wall art | 13 |  |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `0x33CB9C6A` | Wall light, picture | 2 | in some copies |
| `0x128F5658` | Nothing to see | 0 | yes |
| `0x265460EF` | Nothing to see | 0 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_17_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x2CDA55A8` | Bottle, water · Soda, eCola, bottle · Cans | 72 | in some copies |
| `ss11_wall` | Walls, district SS | 30 | in some copies |
| `0x9EF6CB70` | Cup, paper, stack · Cup, paper | 25 | yes |
| `0x0007CAF9` | Café, Orquídea · Blind · Sign, wet floor | 23 | in some copies |
| `prop_tinting` | Object, colour to choose | 22 | yes |
| `0x065CE75A` | Chair, metal · Stool · Litter | 17 | yes |
| `ds28_wall` | Walls, district DS | 17 |  |
| `0xD06964E3` | Row of groceries, sandwich · Chicken, basket | 5 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `0x193036C2` | Crate, beer, Patriot · Pile of cash, commercial | 2 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_18_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sn44_storefront` | Shop front, district SN | 40 | in some copies |
| `ds11_storefront` | Shop front, district DS | 36 | in some copies |
| `prop_tint_01` | Object 1, colour to choose | 17 | in some copies |
| `prop_tint_02` | Object 2, colour to choose | 14 | in some copies |
| `0x3AA3AFAD` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `0x83EA4239` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_19_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB2C3F7A5` | Fan, desk · Bucket · Cardboard box | 32 | yes |
| `sn16_wall` | Walls, district SN | 19 | in some copies |
| `sn18_wall` | Walls, district SN | 18 | in some copies |
| `prop_tint` | Object, colour to choose | 8 | yes |
| `0xE7550C78` | Chair, wood · Cardboard box, flat · Sign, wet floor | 7 | in some copies |
| `door_tinting` | Door, colour to choose | 4 | yes |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_sb_13` | Shop front · Deli · Table, wood | 18 | in some copies |
| `set_nm_02` | Shop front · Deli · Deli, menu | 18 | in some copies |
| `set_dn_05b` | Shop front · Deli · Table, wood | 16 | in some copies |
| `prop_tint` | Object, colour to choose | 9 | yes |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `0x5A4ED868` | Knife | 1 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_20_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_del_20_ky46_storefront` | Shop front, district KY | 85 | in some copies |
| `int_del_20_sn03_storefront` | Shop front, district SN | 68 | in some copies |
| `int_del_20_sb15_storefront` | Shop front, district SB | 64 | in some copies |
| `chairs_tint` | Chairs, colour to choose | 16 | yes |
| `0x44CB3F38` | Bowl, fruit · Beer, Logger, pack · Bag, commercial, first aid kit | 6 | in some copies |
| `mesh_tinting` | Room, colour to choose | 4 | yes |
| `0xBE593A34` | Door, 1.1 m · Door frame, 1.1 m | 4 | yes |
| `0xBB6B2C13` | Puzzle piece, mermaid | 2 | in some copies |
| `0xF2577515` | Shrimp, photo | 1 | in some copies |
| `int_del_20_grocery_interactive` | Food and drinks to buy | 0 | yes |
| `0xB751548F` | Nothing to see | 0 | in some copies |

## Café or deli, ground floor: `INT_DEL_21_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDE60F0FC` | Dining table · Stool | 25 | yes |
| `temp` | For a while | 23 |  |
| `ss21_wall` | Walls, district SS | 21 | in some copies |
| `tw2_14_wall` | Walls, district TW | 17 | in some copies |
| `door_tinting` | Door, colour to choose | 4 | yes |
| `0x884B76EE` | Brand sign · Wall art | 3 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | in some copies |
| `set_tw2_14_branding` | Brand signs, district TW | 1 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x40BA0574` | Brand sign · Shop front · Table | 101 | in some copies |
| `tw3_12_storefront` | Shop front, district TW | 57 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Café or deli, ground floor: `INT_DEL_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x36388AD2` | Wall art · Picture frame · Chalkboard, bar | 15 |  |
| `0xF429E469` | Wicker chair | 11 | yes |
| `storefront_dn_15b` | Shop front, district DN 15B | 7 | in some copies |
| `table_tinting` | Table, colour to choose | 7 | yes |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `storefront_dn_11` | Shop front 11, district DN | 2 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Café or deli, ground floor: `INT_DEL_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x828C0AA2` | Shop · Café, brand sign · Dining table | 21 | in some copies |
| `0x5862E69A` | Shop · Brand sign · Dining table | 19 | in some copies |
| `shop_front_sb15` | Shop front, district SB 15 | 19 | in some copies |
| `shop_front_ds09` | Shop front, district DS 9 | 19 | in some copies |
| `0x7B9A5D2E` | Shop · Brand sign · Dining table | 17 | in some copies |
| `shop_front_sb39` | Shop front, district SB 39 | 14 | in some copies |
| `0xCF909FE3` | Crisps, display · Dispenser · Coffee machine | 12 | yes |
| `0x243FB752` | Bowl, fruit · Ammo box · Cigarettes, Redwood | 4 | in some copies |
| `0xD94C0B29` | Ammo box, shotgun · Pills, commercial, bottle · Cash, commercial | 4 | in some copies |
| `0xE1648042` | Beer, Logger, pack · Bowl, fruit · Cigar box, Macizo | 4 | in some copies |
| `0x0A7BC400` | Menu, café · Poster, deli · Sign, Restricted Area | 3 |  |
| `0x0C2B6419` | Stool | 2 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `0x527DF0BD` | Stool | 2 | in some copies |
| `0xA4F2F887` | Beer, Lavazas, pack · Cigarettes, Redwood | 2 | in some copies |
| `0xBB803FDD` | Stool | 2 | in some copies |
| `0xD4B2F242` | Stool | 2 | in some copies |
| `0x6931A521` | Deli, cracks | 1 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |
| `0xB6D6A9BC` | Wood | 1 | in some copies |

## Café or deli, ground floor: `INT_DEL_5_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_del5b_chair_tint_1` | Chair 1, colour to choose | 23 | yes |
| `int_del5b_table_tint_1` | Table 1, colour to choose | 9 | yes |
| `lo_slv01_storefront` | Shop front, district LO | 8 | in some copies |
| `dn30_storefront` | Shop front, district DN | 5 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `int_del5b_floor_1` | Floor 1 | 1 | in some copies |
| `int_del5b_floor_2` | Floor 2 | 1 | in some copies |

## Café or deli, ground floor: `INT_DEL_6_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nm28_wall` | Walls, district NM | 15 | in some copies |
| `dn05b_wall` | Walls, district DN | 13 | in some copies |
| `chairs_tint` | Chairs, colour to choose | 12 | yes |
| `tables_tint` | Tables, colour to choose | 6 | yes |
| `0x6CD312CC` | Dining table · Sauce, mustard · Bottle, sauce | 5 | in some copies |
| `nm08_wall` | Walls, district NM | 4 | in some copies |
| `0xC216141C` | Wall shelf | 4 | yes |
| `0xC29B0080` | Door, 1.1 m · Door frame, 1.1 m | 4 | yes |
| `nblel02_wall` | Wall · Brand sign · Mat, entrance | 3 | in some copies |
| `0x00CEFAED` | Stool | 2 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `mesh_tinting` | Room, colour to choose | 1 | yes |

## Café or deli, ground floor: `INT_DEL_7_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x059F62FB` | Track light | 16 | yes |
| `0x7DFB4FF8` | Chair, metal | 12 | yes |
| `nm05_wall` | Walls, district NM | 11 | in some copies |
| `tw5_06_wall` | Walls, district TW | 11 | in some copies |
| `ds13_wall` | Walls, district DS | 11 | in some copies |
| `tw4_26_wall` | Walls, district TW | 10 | in some copies |
| `dn05c_wall` | Walls, district DN | 8 | in some copies |
| `dn05b_wall` | Walls, district DN | 8 | in some copies |
| `0x7029587E` | Table, wood · Pamphlet, Cellerica | 7 | yes |
| `0xD10832E4` | Track light | 7 | yes |
| `0x9AA4C18A` | Mug | 6 | yes |
| `temp` | For a while | 4 |  |
| `0xB8E502B6` | Door, 1.1 m · Door frame, 1.1 m | 4 | yes |
| `0x955CDE45` | Table, wood · Potted plant, succulent · Pamphlet, Cellerica | 3 | yes |
| `0x9A4B05AD` | Chair, metal | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `mesh_tinting` | Room, colour to choose | 1 | in some copies |
| `details_tint` | Details, colour to choose | 1 | yes |
| `0xEC3CC446` | Potted plant, areca palm | 1 | in some copies |

## Café or deli, ground floor: `INT_DEL_8_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `shop_front_sn36` | Shop front, district SN 36 | 34 | in some copies |
| `shop_front_sb39` | Shop front, district SB 39 | 34 | in some copies |
| `shop_front_nm01` | Shop front, district NM 1 | 28 | in some copies |
| `shop_front_sb14` | Shop front, district SB 14 | 28 | in some copies |
| `shop_front_ds09` | Shop front, district DS 9 | 28 | in some copies |
| `0x1A5FB34C` | Menu, coffee · Picture frame · Diplomas, business | 5 |  |
| `0x059B5F64` | Stool | 3 | yes |
| `0x0E2B924F` | Knife, fillet · Cigarettes, Redwood | 2 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `0x564D5EB3` | Crate, beer, Patriot · Pills, commercial, bottle | 2 | in some copies |
| `0xF7BEAF66` | Ammo box · Cigarettes, Redwood | 2 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Café or deli, ground floor: `INT_DEL_9_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x03DAF0F4` | Coffee, tin · Coffee, Bean Machine, pack · Coffee, Bean Machine, pack, used | 64 | in some copies |
| `0xF2E9A9B8` | Ornament · Vase · Horse | 30 | in some copies |
| `chairs_tint` | Chairs, colour to choose | 13 | yes |
| `sb15_wall` | Walls, district SB | 9 | in some copies |
| `tw4_20_wall` | Walls, district TW | 9 | in some copies |
| `0x1A5FB34C` | Menu · Poster, deli · Clock, wall | 8 |  |
| `tables_tint` | Tables, colour to choose | 6 | yes |
| `0xCA924AB9` | Bin · Bread, crate · Cardboard box, fruit | 5 | in some copies |
| `0x066D0D0A` | Wall · Bin · Sign, exit | 4 | in some copies |
| `0x4F49368C` | Door, 1.1 m · Door frame, 1.1 m | 4 | yes |
| `dn05b_wall` | Walls, district DN | 4 | in some copies |
| `dn_28_decal` | Marks, district DN | 3 | in some copies |
| `0xEC8E77FE` | Brand sign · Toy figurine | 3 | in some copies |
| `0xB79EBA9C` | Coffee, brand sign · Photos | 2 | in some copies |
| `0xDDAC18B0` | Candles · Vase | 2 | in some copies |
| `0x0CDE4A1B` | Rug | 1 | yes |
| `0x55262F85` | Ornaments, toy | 1 | in some copies |
| `0x852829FB` | Brand sign | 1 | in some copies |
| `0x987525FE` | Mesh, paint | 1 | in some copies |
| `0xDDFF1B47` | Vice City | 1 | in some copies |
| `branding_elements` | Brand signs, parts | 0 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |
| `0xE0CE6DD6` | Nothing to see | 0 | in some copies |

## Calder House, apartment building: `SB23_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Calique, apartment building: `SB05_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Callus, shoe shop, ground floor: `INT_SHO_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x2EF74352` | Shoes, shoe, simple · Shoes, shoe · Shoes, trainer | 47 | yes |
| `0x359B429A` | Store · Store, display · Sofa | 41 | in some copies |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 37 |  |
| `0x17D04B4B` | Shoes, shoe | 36 | yes |
| `0x6363DFC6` | Shoes, trainer · Shoes, boot · Shoes, sandals | 34 | yes |
| `0x2B5D2E1E` | Store · Store, display · Doctor's bag | 28 | in some copies |
| `0xC13A59E2` | Store · Handbag, commercial · Track light | 20 | in some copies |
| `0xBA1D3B8B` | Antenna, security | 2 | in some copies |
| `0xB69A7845` | Front | 1 | in some copies |

## Cane Grocery, convenience store, ground floor: `TW3_12_CNV_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 6 | yes |

## Capri Classic, custom garage: `TW4_30_MOD_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Capri Country Club, entrance hall, ground floor: `TW4_03_FOY_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |

## Car park stairs: `INT_TST_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x1F41CDC9` | Beer, Logger, pack · Cigarettes, Redwood | 2 | in some copies |
| `0x2218B7AC` | Gas tank · Pile of cash, commercial | 2 | in some copies |
| `0x2C9F7A75` | Luggage · Lockbox | 2 | in some copies |
| `0x47B2331C` | Cool box · Toolbox | 2 | in some copies |
| `0x5889341A` | Golf, bag · Fuel can | 2 | in some copies |
| `0x5FD377FE` | Bag, groceries, empty · Clutch bag | 2 | in some copies |
| `0x7470417F` | First aid kit · Pills, commercial, bottle | 2 | in some copies |
| `0x85CCABD7` | Crate, beer, Barracho · Ammo box | 2 | in some copies |
| `0xBD627C2A` | Beer, Lavazas, pack · Cash, commercial, roll | 2 | in some copies |
| `0xDBCF040C` | Pipe · Wallet | 2 | in some copies |
| `mesh_tinting` | Room, colour to choose | 1 | yes |

## Car park stairs: `INT_TST_3_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9A58CFD6` | Luggage · Toolbox · Cigarettes, Redwood | 3 | in some copies |
| `0xD0DB21F5` | Luggage · Bag, commercial, first aid kit | 2 | in some copies |
| `mesh_tinting` | Room, colour to choose | 1 | yes |
| `0xB77C2A57` | Cigar box, Macizo | 1 | in some copies |

## Carter Mining Co., factory, ground floor: `FH_SHL07_PLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `fh_shl07_plt_1_gfa_cooldown_removal` | Removed for a while after a robbery | 31 |  |
| `0x28785E7F` | Drugs, commercial, cocaine, wrapped | 5 |  |
| `fh_shl07_plt_1_gfa_drugs` | Drugs | 5 |  |
| `0xBD8E6700` | Ammo box, shotgun · Sticky note | 3 |  |
| `fh_shl07_plt_1_gfa_cash` | Cash | 2 |  |

## Casa de Empeño, jeweller, ground floor: `SB03_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 31 | yes |
| `retail_display_partial` | Display cases, half empty | 11 |  |
| `retail_display_robbed` | Display cases, robbed | 2 |  |

## Cecilia's Mansion, ground floor: `TW5_15_MAN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBCB2429E` | Pitcher, water · Glass · Vape box | 4 | yes |

## Cell Phone Zone, electronics shop, ground floor: `NM25_ELC_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 8 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |

## Cell Tower, utility room, ground floor: `LO_DHL01_UTL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_lo_dhl01_utl_1_tidy` | Tidy | 159 | yes |
| `set_lo_dhl01_utl_1_ransacked` | Ransacked | 59 |  |

## Cellerica Center, offices, ground floor: `TW5_08_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x7F2FE38F` | Picture frame · Certificate, frame · Wall, clutter | 7 |  |
| `tw5_08_off_1_cellerica` | Cellerica brand | 1 | yes |

## Chacey's Counter, fast food, ground floor: `DN05B_FFD_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Chacey's Counter, fast food, ground floor: `SB27_FFD_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Chacey's, fast food, ground floor: `INT_FFD_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Chacey's, fast food, ground floor: `SS01_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_02` | Things on a table 2 | 6 | yes |
| `set_table_clutter_01` | Things on a table 1 | 6 | yes |
| `set_table_clutter_06` | Things on a table 6 | 6 | yes |
| `set_table_clutter_05` | Things on a table 5 | 5 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_04` | Things on a table 4 | 2 | yes |
| `set_table_clutter_07` | Things on a table 7 | 1 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |

## Chacey's, fast food, ground floor: `SS72_FFD_2_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_02` | Things on a table 2 | 7 | yes |
| `set_table_clutter_07` | Things on a table 7 | 5 | yes |
| `set_table_clutter_01` | Things on a table 1 | 5 | yes |
| `set_table_clutter_06` | Things on a table 6 | 5 | yes |
| `set_table_clutter_03` | Things on a table 3 | 3 | yes |
| `set_table_clutter_05` | Things on a table 5 | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_08` | Things on a table 8 | 1 | yes |
| `set_table_clutter_04` | Things on a table 4 | 1 | yes |

## Chang Thai & Sushi, café or deli, ground floor: `INT_DEL_23_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Chatfield Storage, site office, ground floor: `VI13_POT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x535E7160` | Pile of cash, commercial | 2 |  |
| `0xECF42D3E` | Ammo box, sniper rifle · Ammo box, pistol | 2 |  |
| `0x7D51826A` | Cigar box, Macizo | 1 |  |
| `0x97F42A40` | Nothing to see | 0 |  |

## Chido!, café or deli, ground floor: `INT_DEL_25_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6E31E26A` | Brand sign · Counter, wood · Shop front | 28 | in some copies |
| `nm05_storefront` | Shop front, district NM | 19 | in some copies |
| `mesh_tinting` | Room, colour to choose | 2 | yes |
| `mesh_tinting_2` | Room 2, colour to choose | 1 |  |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Chuck's Tackle & Shot, gun shop, ground floor: `KY34_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB04EC79C` | Counter, gun, display · Rifle, assault rifle · Shotgun | 109 | yes |
| `0x17D04B4B` | Gun locker · Cap, curved peak, on a hanger, gun · Stand, glass | 56 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 30 |  |
| `0xB8CF488E` | Weapon, bracket · Handgun, small | 6 | yes |
| `0x2EF74352` | Top, round neck, on a hanger, gun · T-shirt, round neck, on a hanger | 3 | yes |
| `0x6363DFC6` | T-shirt, round neck, on a hanger | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Clip & Fade, hair salon, ground floor: `NM05_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 6 | yes |

## Coastal Auto Care, custom garage, ground floor: `KY24_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Stand, glass · T-shirt, round neck, on a hanger · Tank top, casual, on a hanger | 12 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `set_camera_collision` | Limits for the camera | 1 |  |

## Coastal Souvenirs, clothes shop, ground floor: `SB17_CLT_2_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Bin, masks · T-shirt, round neck, on a hanger, souvenir · Top, round neck, on a hanger, souvenir | 27 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 10 |  |

## Community Center, abandoned building, ground floor: `SS58_ABD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ss58_abd_1_com_drugs` | Drugs | 7 | yes |
| `ss58_abd_1_com_cash` | Cash | 6 | yes |
| `0x5E1A711D` | Molotov cocktail · Ammunition · Lockbox | 6 | yes |
| `0xD9B86AD5` | Drugs, commercial, wrapped | 4 |  |
| `ss58_abd_1_ammo` | Ammunition | 1 | yes |

## Corked Wine Bank, liquor store, ground floor: `SB49_LQR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 6 | yes |

## Cospace, offices: `DN20_OFF_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Covgari, jeweller, ground floor: `NM02_JWL_2_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 22 |  |
| `retail_display_partial` | Display cases, half empty | 9 |  |
| `retail_display_robbed` | Display cases, robbed | 4 |  |

## Cpt. Starlings Barber, hair salon, ground floor: `TW3_13_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 4 | yes |

## Cross My Heart, tattoo parlour, ground floor: `NM25_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 4 | yes |

## Crosstown Cutz, hair salon, ground floor: `NM19_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 4 | yes |

## Custom garage, ground floor: `INT_MOD_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `fishing` | Fishing | 582 | in some copies |
| `0xB96D09CA` | Fishing, cable ducts · Fishing · Brand sign | 580 | in some copies |
| `speedboat` | Speedboat | 444 | in some copies |
| `recreational` | Break room | 443 | in some copies |
| `0x9AB81FB6` | Cool box · Cardboard box · Till | 13 | in some copies |
| `0xFE8BE760` | Laptop · Clutter, desk · Lockbox | 10 | in some copies |
| `0x82203B54` | Brand sign, cloth · National flag · Flag, seal | 9 |  |
| `0x7B832C78` | Crate, beer, Patriot · Fuel can · Tobacco | 5 | in some copies |
| `0x5BD67BB8` | Fuel can · Cigarettes, Redwood · Pills, commercial, bottle | 4 | in some copies |
| `0xB05218E9` | Bag, commercial, first aid kit · Crisps, bag · Candy bar, Meteorite | 4 | in some copies |
| `0x721548C7` | Mug, alien | 3 | in some copies |
| `0x51064B0A` | Brand sign, banner · Brand sign | 2 | in some copies |
| `0xA1C4AB25` | Cash, commercial, envelope · Cash, commercial | 2 | in some copies |
| `0x16AF799C` | Puzzle piece, alligator | 1 | in some copies |
| `0x26AB36B3` | Door | 1 | yes |
| `0xABBFC111` | Mask, surgical | 1 | in some copies |

## Dale's Shopwell, convenience store, ground floor: `TW10_03_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 9 | yes |

## Dankworth & Sons, roof access, ground floor: `DS10_RFA_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## De'Luge Swimwear, clothes shop, ground floor: `SB04_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6363DFC6` | Chinos, on a hanger, linen · Dress, mix, on a hanger · Dress, cocktail, on a hanger | 80 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 58 |  |
| `0x2EF74352` | Shirt, casual, mix, on a hanger · Swimming, mix, on a hanger · Shirt, office, on a hanger | 47 | yes |
| `0x17D04B4B` | Display, sunglasses, tray · Display, scarves, tray · Hat, bucket | 24 | yes |

## Delgado & Sons, convenience store, ground floor: `ID20_CNV_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 4 |  |
| `0x17D04B4B` | T-shirt, round neck, on a hanger, ID card · Bin, masks | 2 | yes |

## Delights Cabaret, strip club, ground floor: `TW10_04_STP_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x1986FFF8` | Pool table · Table, wood · Office chair | 132 | yes |
| `0x48C7546D` | Corridor, posters · Pool table · Office chair | 111 |  |
| `0xE79A450D` | Armchair · Chair, metal · Stool | 12 |  |
| `0x23B828F9` | Cloth | 2 | yes |
| `0x368F323F` | Cloth | 2 |  |
| `0x9EFC9952` | Barrier, rope | 2 | yes |
| `0xA607526F` | Nothing to see | 1 | yes |
| `dj_set_1` | DJ equipment 1 | 1 | yes |

## Destroyed Warehouse, utility room, ground floor: `MA_MAR03_UTL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x77948C0B` | Bag, commercial, first aid kit · Ammo box, pistol · Cash, commercial, envelope | 7 | yes |
| `ma_mar03_utl_1_ammo` | Ammunition | 1 |  |

## Dirt Merchants, custom garage, ground floor: `TW10_01_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 8 |  |
| `0x17D04B4B` | Tank top, casual, on a hanger · T-shirt, round neck, on a hanger · Cap | 7 | yes |
| `0x2EF74352` | T-shirt, round neck, on a hanger | 1 | yes |
| `0x6363DFC6` | T-shirt, round neck, on a hanger | 1 | yes |

## Discount Liquors, liquor store, ground floor: `SS68_LQR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 9 | yes |

## Doigt d'Or, hotel, floor 1: `SB01_HOT_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sb01_hot_1_f1a_mess` | Mess | 311 | yes |
| `sb01_hot_1_f1a_cleaned` | Cleaned | 51 |  |
| `sb01_hot_1_f1a_com_cash_high` | Cash, a lot | 16 |  |
| `sb01_hot_1_f1a_com_cash_med` | Cash, average | 11 |  |
| `sb01_hot_1_f1a_com_cash_low` | Cash, a little | 10 | yes |
| `0x312853BA` | Cigarettes, Redwood · Pills, commercial, bottle | 5 | yes |
| `sb01_hot_1_f1a_com_drugs` | Drugs | 5 | yes |

## Doigt d'Or, nightclub, ground floor: `SB01_CLB_1_GFB_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB3FEA5D2` | Modern chair · Coffee table | 5 |  |
| `0xEE241577` | Modern chair · Coffee table | 5 | yes |
| `set_easel` | Easel | 1 |  |

## Dominion Ink, tattoo parlour, ground floor: `DN25_TAT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 2 | yes |

## Donovan Banks & Co., jeweller, ground floor: `DS23_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 31 | yes |
| `retail_display_partial` | Display cases, half empty | 26 |  |
| `retail_display_robbed` | Display cases, robbed | 9 |  |

## Dorado Pawn Shop, jeweller, ground floor: `SN44_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 58 | yes |
| `retail_display_partial` | Display cases, half empty | 18 |  |
| `retail_display_robbed` | Display cases, robbed | 0 |  |

## Down Town Pawn, pawn shop, ground floor: `NM24_PWN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 15 |  |
| `retail_display_partial` | Display cases, half empty | 5 |  |
| `retail_display_robbed` | Display cases, robbed | 1 |  |

## Dr Froogal, clothes shop, ground floor: `NM04_CLT_3_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 73 |  |
| `0x17D04B4B` | Jacket, trucker cap, on a hanger · Jacket, on a hanger · Bin, masks | 56 | yes |
| `0x2EF74352` | Trousers, jeans, mix, on a hanger · Bottoms, mix, on a hanger · Shirt, casual, mix, on a hanger | 37 | yes |
| `0x6363DFC6` | Tops, mix, on a hanger · Trousers, jeans, mix, on a hanger · Shirt, casual, mix, on a hanger | 37 | yes |

## Drawbridge control cabin, ground floor: `INT_BCT_7_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x1F0B4A3F` | Locker · Desk · Water cooler | 43 | in some copies |
| `set_int_bct_7_default_dressing` | Furniture, as usual | 43 | in some copies |
| `0x67234885` | Desk · Locker · Water cooler | 33 | in some copies |
| `set_int_bct_7_dummy` | Empty, for tests | 18 |  |
| `0xD80CFEE5` | Shelf, plastic · Stool · Toilet roll, pack | 18 | in some copies |
| `0x084B194B` | Blinds, right, closed · Blinds, left, closed · Blinds, front, closed | 9 | in some copies |
| `0x4E7C2F32` | Blinds, left, closed · Blinds, front, open · Blinds, right, open | 9 | in some copies |
| `0x7A6148C5` | Blinds, left, closed · Blinds, front, closed · Blinds, front, open | 9 | in some copies |
| `0x7E000BCE` | Blinds, right, closed · Blinds, front, closed · Blinds, left, open | 9 | in some copies |
| `0x988C96EB` | Blinds, left, open · Blinds, front, open · Blinds, right, open | 9 | in some copies |
| `0xA3D1AD75` | Blinds, left, closed · Blinds, right, closed · Blinds, left, open | 9 | in some copies |
| `0xF97FC950` | Blinds, right, closed · Blinds, left, closed · Blinds, left, open | 9 | in some copies |
| `0x6D95777A` | Bed, animal · Litter tray, pet · Groceries, pet food | 6 | in some copies |
| `0x5A4149FD` | Toy, teddy bear · Potted plant, bouquet | 2 | in some copies |
| `0x6A13195D` | Puzzle piece, alligator · Puzzle piece, mermaid | 2 | in some copies |
| `0x220BF330` | Brand sign | 1 | in some copies |
| `0x5738AFEB` | Brand sign | 1 | in some copies |
| `0x5CFE4A3F` | Stickers | 1 | in some copies |
| `0x6BBFD7EF` | Posters | 1 | in some copies |
| `0x70AF9F38` | Hammer | 1 | in some copies |
| `0xB0F6C41C` | Clutch bag | 1 | in some copies |
| `0xD21A1BF1` | Cigarettes, Redwood | 1 | in some copies |
| `0xF600A6F6` | Motion sensor | 1 | in some copies |
| `0xEDE72701` | Nothing to see | 0 |  |

## Drip Drops, shoe shop, ground floor: `SN17_SHO_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | T-shirt, round neck, on a hanger · Hoodie, pullover, on a hanger · Track trousers, on a hanger | 24 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 14 |  |
| `set_sn17_sho_1_cash` | Cash | 11 | yes |
| `0x2EF74352` | Sweatshirt, round neck, on a hanger | 4 | yes |
| `0x6363DFC6` | Hoodie, pullover, cropped, on a hanger | 3 | yes |
| `set_sn17_sho_1_drugs` | Drugs | 2 | yes |
| `0xE011DE82` | Cigarettes, Redwood | 1 | yes |

## Driscoll Tower, apartment building, ground floor: `DN20_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Druthers State Bank, ground floor: `TW5_07_BNK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x611F8D9E` | Flagpole · Horse · Globe | 21 |  |
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `0xB718C737` | Hall | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_009` | Computer mouse 9 | 1 | yes |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |

## Dutch Courage, liquor store, ground floor: `NM19_LQR_2_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 5 | yes |
| `set_nm19_lqr_2_securityscreen_closed` | Security screen, closed | 1 |  |
| `set_nm19_lqr_2_securityscreen_open` | Security screen, open | 1 | yes |

## Dynamix Fitness, gym, ground floor: `NM09_GYM_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 3 |  |
| `0x2EF74352` | T-shirt, on a hanger, gym | 2 | yes |
| `0x6363DFC6` | Tank top, casual, on a hanger, gym | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |
| `0x0AE7ED0F` | Nothing to see | 0 |  |
| `0x5765A04C` | Nothing to see | 0 |  |

## Eager Beaver, convenience store, ground floor: `TW10_01_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 25 | yes |

## Eager Beaver, warehouse, ground floor: `TW2_24_WHS_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw2_24_whs_2_gfa_drugs` | Drugs | 1 | yes |
| `0xAF216111` | Cigarettes, Redwood | 1 | yes |

## Easy Electronics, electronics shop, ground floor: `SB47_ELC_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 14 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |

## Easy Inn, motel, ground floor: `INT_MOT_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_mot_4_gfa_bespoke_messy` | Messy | 22 | yes |
| `int_mot_4_gfa_bespoke_intact` | Intact | 7 |  |
| `0xEF4FA9F1` | Cigarettes, Redwood · Pills, commercial, bottle | 2 | yes |

## Electric Boulevard, electronics shop, ground floor: `NM08_ELC_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 30 | yes |
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 9 | yes |
| `retail_display_robbed` | Display cases, robbed | 7 |  |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `retail_display_partial` | Display cases, half empty | 5 |  |
| `character_pickups` | Things of the characters | 1 | yes |

## Electric Fang Tattoo, tattoo parlour, ground floor: `NM04_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xE659B9DA` | Floor lamp · Track light | 18 |  |
| `0xD3379396` | Floor lamp · Track light | 17 |  |
| `0x7F81A868` | Posters · Track light | 14 | yes |
| `set_interactive_tattoo` | Tattooist's chairs | 4 | yes |
| `set_colour_posters` | Colour posters | 1 |  |

## Electronick, electronics shop, ground floor: `DN25_ELC_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD68DBEF3` | Display, phone · Headphones, boxed · Earbuds | 10 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |

## Elm Row Treatment, mansion, ground floor: `VK05_MAN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `vk05_man_1_office_set` | Office | 83 |  |
| `vk05_man_1_default` | As usual | 28 | yes |

## Emerald Springs Store, convenience store, ground floor: `LO_SLV02_CNV_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 7 | yes |
| `0xBA85A1C5` | Nothing to see | 0 |  |

## Emerald, roof access, ground floor: `SB49_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Emilio's Auto Center, petrol station, ground floor: `SN44_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 10 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Endzone, clothes shop, ground floor: `INT_CLT_4_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Jacket, baseball, on a hanger, flamingos · Jacket, baseball, on a hanger · Track jacket, on a hanger | 46 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 37 |  |
| `0x6363DFC6` | T-shirt, sports, baseball, on a hanger · Tank top, sports, basketball, on a hanger · T-shirt, sports, American football, on a hanger | 35 | yes |
| `0x2EF74352` | T-shirt, sports, American football, on a hanger · T-shirt, sports, baseball, on a hanger · Tank top, sports, basketball, on a hanger | 30 | yes |
| `shop_front_nb_57` | Shop front 57, district NB | 18 | in some copies |
| `shop_front_sb_22` | Shop front 22, district SB | 18 | in some copies |
| `shop_front_dn_05c` | Shop front, district DN 5C | 18 | in some copies |
| `shop_front_sb_27` | Shop front 27, district SB | 18 | in some copies |

## Eris, shoe shop, ground floor: `DN05_SHO_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `entity_set_eris_messy_state` | Eris, untidy | 287 |  |
| `entity_set_eris_event_state` | Eris, during an event | 282 |  |
| `0x17D04B4B` | Track jacket, on a hanger, Eris · Track jacket, on a hanger · T-shirt, sports, baseball, on a hanger | 166 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 131 |  |
| `dj_set_1` | DJ equipment 1 | 65 | yes |
| `0x6363DFC6` | Top, round neck, cropped, on a hanger · Hoodie, pullover, cropped, on a hanger · Tank top, cropped, on a hanger | 36 | yes |
| `0x2EF74352` | Top, round neck, on a hanger · T-shirt, round neck, on a hanger · T-shirt, on a hanger | 32 | yes |
| `entity_set_eris_default_state` | Eris, as usual | 17 | yes |
| `0x42BDAB2B` | Nothing to see | 1 |  |
| `0x4BCC49D5` | Nothing to see | 1 |  |
| `0x679D6BDE` | Developer markers: grey dummies and arrows on the floor | 1 |  |
| `0xE5DA2632` | Forest | 1 | yes |

## Ernesto's Pawn Shop, ground floor: `SS60_PWN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 23 |  |
| `retail_display_partial` | Display cases, half empty | 4 |  |
| `retail_display_robbed` | Display cases, robbed | 2 |  |

## Eternity Apts, roof access, ground floor: `DS16_RFA_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Euroform Automotive, custom garage: `SS25_MOD_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Fabiola's Unisex Salon, hair salon, ground floor: `SN27_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 4 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## Factory, ground floor: `MA_SQR08_PLT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ma_sqr08_plt_1_gfa_drugs` | Drugs | 37 | yes |
| `0x6C74745F` | Molotov cocktail · Body armour · Shotgun | 12 | yes |
| `ma_sqr08_plt_1_gfa_cash` | Cash | 2 |  |

## Farmfix, warehouse, ground floor: `LO_SPL05_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB196C8B1` | Railing, damaged · Tank, damaged · Damaged | 133 |  |
| `0xC0C61383` | Railing · Tank · Work light | 49 | yes |
| `0xA1098804` | Tank, plastic · Brand sign · Stepladder | 13 |  |
| `0x89B2F267` | First aid kit · Molotov cocktail · Ammunition | 11 | yes |
| `0xC4421A18` | Drugs, commercial, meth, wrapped | 8 |  |
| `lo_spl05_whs_1_gfa_bespoke_drugs` | Drugs | 8 | yes |
| `lo_spl05_whs_1_gfa_bespoke_cash` | Cash | 2 | yes |
| `lo_spl05_whs_1_gfa_platform` | Platform | 1 | yes |

## Fast Cash, jeweller, ground floor: `SS14_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 157 | yes |
| `retail_display_partial` | Display cases, half empty | 60 |  |
| `retail_display_robbed` | Display cases, robbed | 10 |  |
| `ss14_jwl_1_ceiling` | Ceiling | 3 | yes |
| `ss14_jwl_1_ceiling_damaged` | Ceiling, damaged | 1 |  |

## Fast food, ground floor: `INT_FFD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Fast food, ground floor: `INT_FFD_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Fence, ground floor: `NM18_FEN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nm18_fen_1_gfa_cash` | Cash | 5 | yes |

## Fenestra Plaza, roof access, ground floor: `DS07_RFA_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Ferruccio Tucci, clothes shop, ground floor: `INT_CLT_6_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6363DFC6` | Chino shorts, on a hanger · Trousers, leggings, on a hanger · Jacket, blazer, on a hanger | 74 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 55 |  |
| `0x2EF74352` | Shirt, office, on a hanger · T-shirt, round neck, on a hanger · Jacket, blazer, on a hanger | 52 | yes |
| `0x17D04B4B` | Display, sunglasses, tray · Watch, display case | 2 | yes |
| `shop_front_a` | Shop front A | 2 | in some copies |

## Fire Station 35, ground floor: `PO01D_FIR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Flat, floor 1: `SN17_CON_1_F1A`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x7C2F0450` | Molotov cocktail · Tobacco · Ammo box, pistol | 4 | yes |
| `sn17_con_1_f1a_com_cash` | Cash | 2 | yes |

## Flat, ground floor: `INT_CON_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_con_1_party_3` | Party 3 | 463 | in some copies |
| `set_int_con_1_party_1` | Party 1 | 421 | in some copies |
| `0x6F376DEC` | Bed, folded · Fridge · Sofa | 407 | in some copies |
| `0x8DA5B907` | Single bed · Fridge · Sofa | 355 | in some copies |
| `set_int_con_1_party_2` | Party 2 | 350 | in some copies |
| `0x5C076F1A` | Carpet, bedroom · Clutter, bedroom, cloth · Bed, folded | 317 | in some copies |
| `set_int_con_1_fastfood_1` | Fast food 1 | 285 | in some copies |
| `0x4E420DF5` | Sofa · Bed, folded · Fridge | 283 | in some copies |
| `set_int_con_1_squatters_1` | Squatters 1 | 280 | in some copies |
| `set_int_con_1_squatters_var_3` | Squatters, variant 3 | 279 | in some copies |
| `0x99569803` | Sofa · Bed, folded · Fridge | 273 | in some copies |
| `0xE79940A5` | Bedroom, low · Clutter, bedroom · Sofa | 262 | in some copies |
| `0xF7F50741` | Living room, brand sign · Double bed, ornate · Sofa | 258 | in some copies |
| `0x7D58C66C` | Double bed · Fridge · Sofa | 252 | in some copies |
| `0xFE2C6DCB` | Bed, folded · Sofa · Fridge | 250 | in some copies |
| `0x3A76E65F` | Bed, folded · Sofa · Fridge | 249 | in some copies |
| `0xE6797829` | Living room, spiritual · Single bed · Spiritual, bedroom | 246 | in some copies |
| `set_int_con_1_plant_decor_1` | Decoration, plants 1 | 240 | in some copies |
| `set_int_con_1_airbnb_1` | Holiday rental 1 | 238 | in some copies |
| `0x805AEA2A` | Bed, folded · Sofa · Fridge | 230 | in some copies |
| `set_int_con_1_residential_low_1` | Home style, poor 1 | 227 | in some copies |
| `0x685CDB11` | Living room, cloth, 0.7 m · Bedroom, low · Sofa | 219 | in some copies |
| `set_int_con_1_couple` | A couple's things | 218 | in some copies |
| `set_int_con_1_damaged_tnt_1` | Damaged 1, colour to choose | 200 | in some copies |
| `set_int_con_1_cleaner_2` | Cleaning materials 2 | 197 | in some copies |
| `0x652DEDB2` | Bed, folded · Fridge · Table | 175 | in some copies |
| `set_int_con_1_crime_1` | Thieves' den 1 | 172 | in some copies |
| `set_int_con_1_residential_med_1` | Home style, average 1 | 166 | in some copies |
| `set_int_con_1_renovation_1` | Works 1 | 129 | in some copies |
| `0x248EABE8` | Beer, Pißwasser, pack · Beer, pack · Food bag | 106 | in some copies |
| `0x8F78AE7D` | Office desk · Cabinet, drawers · Washing machine | 96 | in some copies |
| `0xF89F60FA` | Laundry basket · Wall shelf · Luggage | 96 | in some copies |
| `0xA1BC2D5B` | Bed, folded · Fridge · Armchair | 83 | in some copies |
| `0x0EE88D8C` | Laundry basket · Wall shelf · Luggage | 82 | in some copies |
| `set_int_con_1_cleaner_1` | Cleaning materials 1 | 76 | in some copies |
| `set_int_con_1_commercial_1` | Office style 1 | 73 | in some copies |
| `0x572D771B` | Fridge · Rubbish, cardboard, flat · Charity shop shelving | 67 | in some copies |
| `0x218419BE` | Single bed · Fridge · Sofa | 57 | in some copies |
| `con_1_shl_ceiling_3` | Ceiling 3 | 55 |  |
| `set_int_con_1_clutter_4` | Clutter 4 | 47 | in some copies |
| `0xE9BF3C1C` | TV · Fan, tower · Cushion | 47 | in some copies |
| `0x7D7143A6` | Washing machine · Cooker · Plastic crate | 46 |  |
| `con_1_shl_ceiling_2` | Ceiling 2 | 44 | in some copies |
| `set_int_con_1_party_tnt_2` | Party 2, colour to choose | 36 | in some copies |
| `0x778398AB` | Luggage · Vacuum cleaner · Cardboard box | 33 | in some copies |
| `0x6C6A429E` | Fridge · Table · Rubbish, shelves | 29 | in some copies |
| `set_int_con_1_clutter_5` | Clutter 5 | 26 |  |
| `set_int_con_1_clutter_1` | Clutter 1 | 26 | in some copies |
| `0xA2792137` | Laundry basket · Clutter, bedroom · Cardboard box | 19 | in some copies |
| `set_int_con_1_clutter_2` | Clutter 2 | 18 | in some copies |
| `set_int_con_1_commercial_tnt_1` | Office style 1, colour to choose | 16 | in some copies |
| `0x272119FE` | Oxygen cylinder · Skirt, long, on a hanger · Living room, clutter | 14 | in some copies |
| `set_int_con_1_wear_1` | Worn 1 | 14 | in some copies |
| `set_int_con_1_dog` | Dog's things | 12 | in some copies |
| `0xBE02D84A` | Potted plant, bouquet · Fish · Ornament | 12 |  |
| `0x0597F2A6` | Bag, Jonny · Bag, laptop · Handbag, commercial | 10 | in some copies |
| `0x25707C27` | Picture frame · Picture · Beer, Barracho, pack | 9 | in some copies |
| `0x0FA111EB` | Bowl, fruit · Picture frame · Poster, comic | 8 | in some copies |
| `0x16DB188D` | Beer, Lavazas, pack · Crisps · Ammo box, shotgun | 8 | in some copies |
| `0x749A7C53` | Painting, low · Beer, Lavazas, pack · Calendar, construction site | 8 | in some copies |
| `0x83849C86` | Poster, comic · Bag, commercial, first aid kit · Calendar, construction site | 8 | in some copies |
| `set_int_con_1_damaged_1` | Damaged 1 | 8 | in some copies |
| `0xDDA908F3` | Wall, Leonida, bird, painting · Beer, Logger, pack · Drugs, commercial, meth, wrapped | 8 | in some copies |
| `0x072B26FA` | Puzzle piece, mermaid · Bowl, fruit · Crisps, Flaming-Os | 7 | in some copies |
| `0x6075FD53` | Drugs, commercial, cannabis, wrapped · Crisps, Flaming-Os · Ammo box | 7 | in some copies |
| `0x77E49DA2` | Bowl, fruit · Beer, Barracho, pack · Ammo box, pistol | 7 | in some copies |
| `set_int_con_1_squatters_var_1` | Squatters, variant 1 | 7 | in some copies |
| `0xBAC2CF4F` | Beer, Logger, pack · Bowl, fruit · Crisps, bag | 7 | in some copies |
| `0xBD5B2B11` | Beer, Logger, pack · Clutch bag · Crisps | 7 | in some copies |
| `0xC23562BE` | Bowl, fruit · Beer, Patriot, pack · Crisps | 7 | in some copies |
| `0xDD5B1468` | Living room, graffiti · Toilet, bathroom, cement · Graffiti, bedroom | 7 | in some copies |
| `0x02581DE5` | Ceiling fan with light · Fluorescent work light · Flush light, bowl | 6 | in some copies |
| `0x24731090` | Crisps, bag · Ammo box · Knife | 6 | in some copies |
| `0x2EA972EB` | Picture frame · Drugs, commercial, wrapped · Ammo box | 6 | in some copies |
| `0x319A5C01` | Beer, Logger, pack · Calendar, animal · Ammo box, shotgun | 6 | in some copies |
| `0x46F57139` | Beer, Lavazas, pack · Bowl, fruit · Crisps, bag | 6 | in some copies |
| `0x64B2058C` | Beer, Barracho, pack · Crisps · Drugs, commercial, wrapped | 6 | in some copies |
| `0x70D04F5A` | Beer, Logger, pack · Calendar, construction site · Wallet | 6 | in some copies |
| `0x79EEE013` | Bag, groceries, empty · Crisps, Flaming-Os · Screwdriver | 6 | in some copies |
| `0x9F240ABE` | Beer, Logger, pack · Drugs, commercial, wrapped · Ammo box, pistol | 6 | in some copies |
| `0xAE5FD47B` | Beer, Logger, pack · Bowl, fruit · Crisps | 6 | in some copies |
| `0xB5844C30` | Bowl, fruit · Beer, Barracho, pack · Bag, commercial, first aid kit | 6 | in some copies |
| `0xB943A3BB` | Picture frame · Bowl, fruit · Bag, commercial, first aid kit | 6 | in some copies |
| `0xC5110B53` | Beer, Barracho, pack · Clutch bag · Crisps | 6 | in some copies |
| `0xDFFAA641` | Bag, groceries, empty · Drugs, commercial, wrapped · Screwdriver | 6 | in some copies |
| `0xEE441D45` | Ceiling fan with light · Flush light · Flush light, bowl | 6 | in some copies |
| `0xF10E4AB1` | Ceiling fan with light · Fluorescent work light · Flush light, bowl | 6 | in some copies |
| `0xFF7A4E9C` | Calendar, construction site · Screwdriver · Wallet | 6 | in some copies |
| `0x008B92B5` | Fuel can · Bag, commercial, trauma kit · Wallet | 5 | in some copies |
| `0x019D5F76` | Beer, Barracho, pack · Bag, commercial, first aid kit · Ammo box, pistol | 5 | in some copies |
| `0x11E32240` | Bag, commercial, trauma kit · Crisps, Flaming-Os · Drugs, commercial, wrapped | 5 | in some copies |
| `0x398E0781` | Ceiling fan with light · Flush light, bowl · Socket | 5 | in some copies |
| `0x50824F3A` | Lockbox · Bag, commercial, trauma kit · Wallet | 5 | in some copies |
| `0x5A201AB1` | Fuel can · Bag, commercial, trauma kit · Ammo box, shotgun | 5 | in some copies |
| `0x64707A92` | Fuel can · Bag, commercial, first aid kit · Screwdriver | 5 | in some copies |
| `0x7DF82546` | Bowl, fruit · Bag, commercial, first aid kit · Drugs, commercial, wrapped | 5 | in some copies |
| `0x7EC01974` | Bowl, fruit · Clutch bag · Drugs, commercial, wrapped | 5 | in some copies |
| `0x83BA1724` | Beer, Logger, pack · Drugs, commercial, wrapped · Ammo box | 5 | in some copies |
| `0x9E6C699A` | Beer, Lavazas, pack · Drugs, commercial, wrapped · Cash, commercial, roll | 5 | in some copies |
| `0xA81E274C` | Fuel can · Crowbar · Ammo box, shotgun | 5 | in some copies |
| `0xD040ED06` | Beer, Lavazas, pack · Drugs, commercial, meth, wrapped · Ammo box | 5 | in some copies |
| `0xDAB47134` | Living room, water, damaged · Puddle, bathroom · Bedroom, water, damaged | 5 | in some copies |
| `0xDCE9D41C` | Bag, commercial, first aid kit · Knife, fillet · Wallet | 5 | in some copies |
| `0x35CACA82` | Photo frame, rural · Painting, low · Picture frame | 4 | in some copies |
| `0x369677FA` | Ceiling fan with light · Vanity unit · Flush light, bowl | 4 | in some copies |
| `0x544D4FC4` | Fuel can · Wallet · Cigarettes, Redwood | 4 | in some copies |
| `0x5DC78CD2` | Dog, bed · Dog, bowl · Dog toy | 4 |  |
| `0x6671ACDF` | Picture frame · Painting, low · Wall, Leonida, bird, painting | 4 | in some copies |
| `0x8107B7B7` | Beer, Barracho, pack · Knife, fillet · Wallet | 4 | in some copies |
| `0x8A2BA898` | Crisps, Flaming-Os · Crisps, bag, open · Knife, fillet | 4 | in some copies |
| `0x93681782` | Flush light, bowl · Bulb · Socket | 4 | in some copies |
| `0x9BAC5DD6` | Screwdriver · Wallet · Cigarettes, Redwood | 4 | in some copies |
| `0xA5862125` | Puzzle piece, mermaid · Puzzle piece, alligator · Puzzle piece, alligator, 3 m | 4 | in some copies |
| `set_int_con_1_squatters_var_2` | Squatters, variant 2 | 4 | in some copies |
| `0xDCA8795A` | Flush light, bowl · Bulb · Socket | 4 | in some copies |
| `0xE2DCFD2B` | Ammo box, sniper rifle · Knife · Cigarettes, Redwood | 4 | in some copies |
| `0xED1A7DA2` | Painting, low · Beer, Logger, pack · Wallet | 4 | in some copies |
| `0x0F1FFD2D` | Painting, low · Photo frame | 3 | in some copies |
| `set_int_con_1_tnt_walls_1` | Walls 1, colour to choose | 3 | in some copies |
| `0x21002457` | Drugs, commercial, meth, wrapped · Crisps, Flaming-Os · Candy bar, Meteorite | 3 | in some copies |
| `set_int_con_1_tnt_walls_2` | Walls 2, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_walls_3` | Walls 3, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_ceiling_2` | Ceiling 2, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_walls_4` | Walls 4, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_ceiling_1` | Ceiling 1, colour to choose | 3 | in some copies |
| `int_con_1_lighting_renovation_off` | Lighting of the works, off | 3 | in some copies |
| `set_int_con_1_tnt_floors_2` | Floors 2, colour to choose | 3 | in some copies |
| `set_int_con_1_clutter_3` | Clutter 3 | 3 | in some copies |
| `0x79BED379` | Picture frame | 3 | in some copies |
| `0x8B037602` | Picture frame · Painting, low | 3 | in some copies |
| `set_int_con_1_tnt_floors_5` | Floors 5, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_floors_3` | Floors 3, colour to choose | 3 | in some copies |
| `0x9B60B96C` | Wallet · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `set_int_con_1_tnt_floors_6` | Floors 6, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_floors_4` | Floors 4, colour to choose | 3 | in some copies |
| `set_int_con_1_tnt_floors_1` | Floors 1, colour to choose | 3 | in some copies |
| `0xCD4D5C7A` | Beer, Logger, pack · Wallet · Cigarettes, Redwood | 3 | in some copies |
| `int_con_1_lighting_renovation` | Lighting, during the works | 3 | in some copies |
| `0xE6752CE4` | Picture frame · Wall, Leonida, bird, painting · Calendar, construction site | 3 | in some copies |
| `set_int_con_1_tnt_walls_5` | Walls 5, colour to choose | 3 | in some copies |
| `0xEAF4C290` | Bedroom, damaged · Living room, damaged · Bathroom, damaged | 3 | in some copies |
| `set_int_con_1_tnt_curtain_3` | Curtain 3, colour to choose | 2 | in some copies |
| `set_int_con_1_tnt_curtain_4` | Curtain 4, colour to choose | 2 | in some copies |
| `set_int_con_1_tnt_curtain_2` | Curtain 2, colour to choose | 2 | in some copies |
| `0x5F09C6AB` | Floor lamp, lampshade · Table lamp, lampshade | 2 | in some copies |
| `0x675C2EC4` | Poster, sport · Poster | 2 | in some copies |
| `set_int_con_1_tnt_curtain_1` | Curtain 1, colour to choose | 2 | in some copies |
| `0x71D77912` | Desk lamp | 2 | in some copies |
| `0x7620D41D` | Floor lamp · Wall light, shade | 2 | in some copies |
| `0x88104D2B` | Floor lamp · Wall light, shade | 2 | in some copies |
| `0x937F4F78` | Hammer · Cigarettes, Redwood | 2 | in some copies |
| `0x94B8E458` | Table lamp, urn · Wall light, shade | 2 | in some copies |
| `0x9D5D9AB6` | Painting, low · Clock, wall | 2 | in some copies |
| `0xB0D1C19E` | Wall, Leonida, bird, painting | 2 | in some copies |
| `0xB7B6F765` | Floor lamp, lampshade · Table lamp, lampshade | 2 | in some copies |
| `0xD4078809` | Picture frame | 2 | in some copies |
| `0xF0C4D6E1` | Police marks | 2 | in some copies |
| `0xF3658607` | Wallet · Pills, commercial, bottle | 2 | in some copies |
| `0xFA0B8E4F` | Puzzle piece, alligator | 2 | in some copies |
| `0x020B727E` | Blood, house | 1 | in some copies |
| `0x0BFEBAAD` | TV | 1 | in some copies |
| `0x1524DD33` | Tile, bathroom | 1 | in some copies |
| `0x2384B570` | Blood | 1 | in some copies |
| `0x23DDA6A8` | Painting, low | 1 |  |
| `0x2D97C996` | Blood | 1 | in some copies |
| `set_int_con_1_book_01` | Books 1 | 1 | in some copies |
| `0x4376B9D6` | Tile, bathroom | 1 | in some copies |
| `set_int_con_1_book_03` | Books 3 | 1 | in some copies |
| `set_int_con_1_book_04` | Books 4 | 1 | in some copies |
| `set_int_con_1_tnt_cabinet_1` | Cabinet 1, colour to choose | 1 | in some copies |
| `0x798B5322` | Picture | 1 | in some copies |
| `0x9B93E791` | Living room, mural | 1 | in some copies |
| `set_int_con_1_tnt_cabinet_2` | Cabinet 2, colour to choose | 1 | in some copies |
| `0xB91399CF` | TV | 1 | in some copies |
| `0xC9B1DE2B` | Nail gun | 1 | in some copies |
| `set_int_con_1_tnt_counter_2` | Counter 2, colour to choose | 1 | in some copies |
| `set_int_con_1_tnt_counter_1` | Counter 1, colour to choose | 1 | in some copies |
| `set_int_con_1_book_02` | Books 2 | 1 | in some copies |
| `0xBC14129F` | Nothing to see | 0 | in some copies |

## Flat, ground floor: `INT_CON_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_con_2_hoarder_1` | Hoarder 1 | 252 | in some copies |
| `0xC8462A20` | Kitchen · Drug, cabinet · Fridge | 232 | in some copies |
| `0x3E8B52C9` | Living room, wall · Clutter, bedroom · Living room, clutter | 224 | in some copies |
| `set_int_con_2_party_1` | Party 1 | 189 | in some copies |
| `set_int_con_2_fire_1` | Fire 1 | 174 | in some copies |
| `set_int_con_2_fire_2` | Fire 2 | 166 | in some copies |
| `0xABB113E4` | Homeless camp, bed · Bath · Rubbish, shelves | 162 | in some copies |
| `0x2408E4B6` | Wicker chair · Plastic chair · Curtain, kitchen | 160 | in some copies |
| `set_int_con_2_party_2` | Party 2 | 159 | in some copies |
| `0xBD1808BB` | Living room, ransacked · Rubbish, mattress, single · Bath | 153 | in some copies |
| `0x90F61997` | Cabinet, kitchen · Kitchen · Clutter, bedroom, cloth | 145 | in some copies |
| `0x496B6113` | Puddle · Sofa · Bath | 128 | in some copies |
| `0x28D2D460` | Fridge · Potted plant, succulent, large · Bath | 119 | in some copies |
| `0x54A51B67` | Dog, box · Dog, bed · Guitar, acoustic | 110 | in some copies |
| `0x8AF35DA3` | Kitchen · Single bed · Sofa | 100 | in some copies |
| `0x79B56F3B` | Bath · Shelf, bedroom · Sink, unit | 83 | in some copies |
| `0x8D03BA10` | Ceiling fan with light · Curtain, kitchen · Top, round neck, cropped, on a hanger | 83 | in some copies |
| `0x6B9610C4` | Cat, stand · Bed, animal · T-shirt, cropped, on a hanger | 81 |  |
| `0x671C9D79` | Fridge · Bath · Washing machine | 76 | in some copies |
| `0xABA0FC8B` | Console table · Cooker · Coffee table | 72 | in some copies |
| `0x2C08B1D3` | Toy, teddy bear, large · Plush toy · Box, wood, step | 62 | in some copies |
| `0xB4796D47` | Wardrobe, clutter · Cardboard box · Bottoms, mix, folded | 62 | in some copies |
| `0x8DC02457` | Drawer, plastic · Dream catcher · Wall art | 57 | in some copies |
| `0x984D21AF` | Living room, graffiti · Cardboard box, pile · Stepladder | 57 | in some copies |
| `0x5FC40CF1` | Track trousers, on a hanger · Duffle bag, empty · Track shorts, on a hanger | 52 | in some copies |
| `0x77CC1DE6` | Shelf, plastic · Drawer, plastic · Clutter | 50 | in some copies |
| `set_int_con_2_cleaner_1` | Cleaning materials 1 | 46 | in some copies |
| `set_int_con_2_commercial_couple` | Office style, couple | 45 | in some copies |
| `0x71765ABE` | Luggage · Air conditioner, portable · Bag, canvas, souvenir | 44 | in some copies |
| `set_int_con_2_renovation_1` | Works 1 | 41 | in some copies |
| `set_int_con_2_golf` | Golf | 34 | in some copies |
| `0x68ED4FC3` | Double bed · Sofa · Fridge | 33 | in some copies |
| `0xAAC5C0E9` | Kitchen · Cable, bedroom · Single bed | 29 | in some copies |
| `set_int_con_2_commercial_1` | Office style 1 | 29 | in some copies |
| `0x3F3E555D` | Oxygen cylinder · Living room, cloth, clutter · Cardboard box, medical | 21 | in some copies |
| `set_int_con_2_wear_1` | Worn 1 | 19 | in some copies |
| `0x616EBDEF` | Photo · Lockbox · Bowl, fruit | 8 | in some copies |
| `0x75033385` | Ceiling fan with light · Vanity unit · Flush light, bowl | 8 | in some copies |
| `set_int_con_2_lighting_fire` | Lighting, after the fire | 8 | in some copies |
| `0xF60A6924` | Ceiling fan with light · Vanity unit · Flush light, bowl | 8 | in some copies |
| `set_int_con_2_lighting_renovation` | Lighting, during the works | 7 | in some copies |
| `0x4C803F0C` | Puddle · Tub, plastic, water · Storage, tub | 7 | in some copies |
| `0xC27CB90B` | Lockbox · Beer, Lavazas, pack · Poster, comic | 7 | in some copies |
| `0x2D34C92F` | Bag, groceries, empty · Puzzle piece, mermaid · Beer, Logger, pack | 6 | in some copies |
| `0xCD720C23` | Beer, Logger, pack · Bowl, fruit · Poster | 6 | in some copies |
| `set_int_con_2_tnt_walls_1` | Walls 1, colour to choose | 6 | yes |
| `0x0C4555E9` | Bag, groceries, empty · Crisps, bag · Cigarettes, Redwood | 5 | in some copies |
| `0x1202F76E` | Poster, game · Bowl, fruit · Bar, protein | 5 | in some copies |
| `0x3F93EE49` | Cocaine, small bags · Cocaine, mirror · Drug, bag, empty | 5 | in some copies |
| `0x482C4BCE` | Wall art · Bag, groceries, empty · Golf, sports | 5 | in some copies |
| `0x4A095EC0` | Bag, groceries, empty · Lockbox · Jar | 5 | in some copies |
| `set_int_con_2_tnt_floor_3` | Floor 3, colour to choose | 5 | in some copies |
| `set_int_con_2_tnt_floor_2` | Floor 2, colour to choose | 5 | in some copies |
| `set_int_con_2_tnt_floor_1` | Floor 1, colour to choose | 5 | in some copies |
| `0xC530D451` | Lockbox · Jar · Cigarettes, Redwood | 5 |  |
| `0xD24E02EE` | Floor lamp · Desk lamp · Monitor, LCD | 5 | in some copies |
| `0xDEBD2191` | Beer, Logger, pack · Bowl, fruit · Jar | 5 | in some copies |
| `0x30764696` | Cool box · Drugs, commercial, wrapped · Cigarettes, Redwood | 4 | in some copies |
| `0x3ECE435E` | Toolbox · Ammo box, pistol · Cigarettes, Redwood | 4 | in some copies |
| `0x6678CBE6` | Wallet · Cigarettes, Redwood · Knife | 4 | in some copies |
| `set_int_con_2_tnt_curtain_1` | Curtain 1, colour to choose | 4 | in some copies |
| `0x8433DE37` | Bar, protein · Wallet · Cigarettes, Redwood | 4 | in some copies |
| `0x9C55BED7` | Picture frame · Wall, Leonida, bird, painting | 4 | in some copies |
| `0xAE3F07D5` | Bowl, fruit · Crisps · Wallet | 4 | in some copies |
| `set_int_con_2_tnt_curtain_2` | Curtain 2, colour to choose | 4 | in some copies |
| `0xB683DFBA` | Bowl, fruit · Cigarettes, Redwood · Pills, commercial, bottle | 4 | in some copies |
| `0x03D6E097` | Toolbox · Cigarettes, Redwood · Knife | 3 | in some copies |
| `0x3A58F5A1` | Picture frame · Crisps · Poster | 3 | in some copies |
| `set_int_con_2_tnt_floor_4` | Floor 4, colour to choose | 3 | in some copies |
| `0x7B43D7AB` | Beer, Logger, pack · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0x7E89AFE1` | Beer, Logger, pack · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0x995BF66D` | Nail gun · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0xB0822B00` | Toolbox · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0xBC924C75` | Bowl, fruit · Crisps, Flaming-Os · Knife, fillet | 3 | in some copies |
| `0xC9D53091` | Spanner · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0xCEE2E110` | Table lamp, lampshade · Desk lamp · Wall light, shade | 3 | in some copies |
| `set_int_con_2_curtains_front` | Curtains, front | 3 | in some copies |
| `0xDB1CE190` | First aid kit · Candy bar, Meteorite · Pills, commercial, bottle | 3 | in some copies |
| `set_int_con_2_tnt_curtain_3` | Curtain 3, colour to choose | 3 | in some copies |
| `0xF97A9B7B` | Bag, groceries, empty · Crisps, bag · Pills, commercial, bottle | 3 | in some copies |
| `0x2F1BDCE9` | Puzzle piece, alligator · Puzzle piece, mermaid | 2 |  |
| `set_int_con_2_tnt_cabinet_2` | Cabinet 2, colour to choose | 2 | in some copies |
| `0x3CE17874` | Puzzle piece, mermaid | 2 | in some copies |
| `set_int_con_2_tnt_cabinet_1` | Cabinet 1, colour to choose | 2 | in some copies |
| `set_int_con_2_tnt_floor_5` | Floor 5, colour to choose | 2 | in some copies |
| `0x86443D13` | Floor lamp · Chandelier, close to the ceiling | 2 | in some copies |
| `set_int_con_2_lighting_hoarder` | Lighting, hoarder | 2 | in some copies |
| `0xC77B3A4D` | Necklace · Watch | 2 | in some copies |
| `0x1B4BE490` | Living room, ceiling | 1 | in some copies |
| `set_int_con_2_tnt_counter_2` | Counter 2, colour to choose | 1 | in some copies |
| `0x390C5274` | Book to read | 1 | in some copies |
| `0x5658C94C` | Mug, alien | 1 | in some copies |
| `0x619BAB84` | Container | 1 | in some copies |
| `set_int_con_2_com_cash_2` | Cash 2 | 1 | in some copies |
| `0x775AD702` | Oil, container | 1 | in some copies |
| `set_int_con_2_com_cash_1` | Cash 1 | 1 | in some copies |
| `set_int_con_2_strip` | Strip, bedroom | 1 | in some copies |
| `0xEFAD0571` | Poster | 1 | in some copies |
| `set_int_con_2_tnt_counter_1` | Counter 1, colour to choose | 1 | in some copies |
| `0xF8721356` | Tile, bathroom, wall | 1 | yes |
| `0xE356BBDC` | Nothing to see | 0 | in some copies |

## Flat, ground floor: `INT_CON_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6BB0FCF4` | Living room, brand sign, photo of a cat · Sofa · Cabinet, display | 216 | in some copies |
| `0xD19D28F5` | Living room · Rubbish, sofa · Bed, folded | 210 | in some copies |
| `0xABE04035` | Living room, dirt · Dirt · Dirt, kitchen | 201 | in some copies |
| `0xEF608455` | Living room, cables · Wardrobe, wooden · Side table | 188 | in some copies |
| `0x34721765` | Living room, cables · Double bed · Sofa | 184 | in some copies |
| `0xF306C196` | Double bed · Bed, folded · Sofa | 183 |  |
| `0x4A436384` | Rubbish, plastic chair · Cool box · Crate, beer, Barracho | 178 | in some copies |
| `0x3102D92A` | Living room, cables · Double bed · Sofa | 176 | in some copies |
| `0xD923FA3F` | Double bed · Wardrobe, wooden · Shelf, medical | 165 | in some copies |
| `0x770FD6C4` | Living room, cables · Double bed · Sofa | 161 | in some copies |
| `0xA87A0C72` | Green screen · Fish · Bed, folded | 148 | in some copies |
| `0x5A3159F5` | Armchair · Plastic table · Mattress, double | 146 | in some copies |
| `0x5F221FC5` | Double bed · Sofa · Cabinet, display | 144 | in some copies |
| `0x6D932A23` | Sofa · Cabinet, display · Bird, stuffed animal | 140 | in some copies |
| `0xA167950C` | Double bed, ornate · Single bed · Sofa | 139 | in some copies |
| `0xA640D57B` | Living room, cables · Wardrobe, wooden · Side table | 135 | in some copies |
| `0x70E111E4` | Sofa · Cabinet, display · Potted plant, bouquet | 132 | in some copies |
| `0x050C18BF` | Clutter, boxes · Plastic crate · Clothes horse | 102 | in some copies |
| `0x79574E9C` | Mattress · Wardrobe · Sofa | 72 |  |
| `0xA5C5366C` | Tiles, bathroom · Table, metal · Stepladder | 70 | in some copies |
| `0xDC8F150E` | Mattress · Sofa · Office chair | 65 | in some copies |
| `0x32CA6AB2` | Living room, cables · Sofa · Chest of drawers | 47 | in some copies |
| `0x0AC52431` | Luggage · Beach bag · Backpack | 35 | in some copies |
| `0xA21C69CA` | Scent sticks · Air freshener · Cleaning product, spray | 33 | in some copies |
| `0x3017EED6` | Fluffy cushion · Potted plant, roses · Champagne, Blêuter'd, ice bucket | 32 | in some copies |
| `0x63ED668E` | Potted plant, croton · Clutter, boxes · Table | 32 | in some copies |
| `0x359D90CE` | Scent sticks · Air freshener · Cleaning product, spray | 31 | in some copies |
| `0x32BBA5C0` | Double bed · Single bed · Sofa | 29 | in some copies |
| `0x3FC8F6B6` | Tiles, bathroom · Bathroom, cloth · Walking frame | 28 | in some copies |
| `0x5E375B22` | Shopping bag · Cool box · Broom | 28 | in some copies |
| `0x04488E24` | Dining table · Clutter, boxes · Office chair | 26 | in some copies |
| `0x5EF0D9F6` | Laundry, bag · Mop bucket · Bin bag | 23 | in some copies |
| `0x0D41A016` | Double bed · Dining table · Chest of drawers | 20 | in some copies |
| `0xC2985430` | Living room · Kitchen · Bathroom | 18 | in some copies |
| `0x21308631` | Living room, windows · Windows · Windows, kitchen | 15 |  |
| `0x336EAAAD` | Living room, windows · Windows · Windows, kitchen | 15 | in some copies |
| `0x7CA2BD14` | Living room, windows · Windows · Windows, kitchen | 15 | in some copies |
| `0x4E536076` | Living room, windows · Windows · Windows, kitchen | 14 |  |
| `0x565C4462` | Living room, windows · Windows · Windows, kitchen | 14 | in some copies |
| `0x9213BBD0` | Living room, windows · Windows · Windows, kitchen | 14 | in some copies |
| `0x30A91B5C` | Bong · Cocaine, small bags · Cannabis | 12 | in some copies |
| `0x47C3A731` | Living room, windows · Windows · Windows, kitchen | 12 | in some copies |
| `0x7CB9911C` | Living room, windows · Windows · Windows, kitchen | 12 | in some copies |
| `0xA05F5867` | Living room, windows · Windows · Windows, kitchen | 12 |  |
| `0xBBF6A13F` | Double bed · Single bed · Dining table | 12 | in some copies |
| `0xA11E4D51` | Bin · Towel, pile · Tissues, box | 10 |  |
| `0x917CB419` | Kitchen · Living room, mess · Bathroom | 9 | in some copies |
| `0xDCD8EFA8` | Ceiling fan with light · Hanging lamp, shade · Flush light, bowl | 9 | in some copies |
| `0xE8C26C6C` | Ceiling fan with light · Hanging lamp, shade · Flush light, bowl | 9 | in some copies |
| `0xA19CD042` | Ceiling fan with light · Flush light, bowl · Flush light | 8 | in some copies |
| `0xACC1987C` | Ceiling fan with light · Hanging lamp, drum · Fluorescent work light | 8 | in some copies |
| `0xF23325ED` | Ceiling fan with light · Hanging lamp, drum · Fluorescent work light | 8 | in some copies |
| `0x755E828E` | Lockbox · Jar · Cigar box, Macizo | 7 | in some copies |
| `0xBC4C7C7E` | Toolbox · Bag, groceries, empty · Bag, commercial, first aid kit | 7 | in some copies |
| `0xD65E7BBC` | Bathroom · Air freshener · Sign | 7 | in some copies |
| `0x5767FD91` | Floor lamp, lampshade · Table lamp, urn · Wall light, shade | 6 | in some copies |
| `0x6086AB46` | Floor lamp, lampshade · Table lamp, urn · Wall light, shade | 6 | in some copies |
| `0x733408DB` | Floor lamp, lampshade · Table lamp, urn · Light | 6 | in some copies |
| `0x91760B7C` | Crate, beer, Patriot · Fuel can · Cash, commercial, envelope | 6 | in some copies |
| `0xADC5C28D` | Lockbox · Bag, commercial, first aid kit · Crisps, Flaming-Os | 6 | in some copies |
| `0x0B801204` | Floor · Living room, floor · Floor, kitchen | 5 | in some copies |
| `0x3DF6F6F1` | Living room, floor · Floor · Floor, kitchen | 5 | in some copies |
| `0x452412D7` | Crate, beer, Patriot · Fuel can · Bag, commercial, first aid kit | 5 | in some copies |
| `0x5D41361B` | Flush light, bowl · Bulb · Socket | 5 | in some copies |
| `0x6948CD94` | Floor, kitchen · Floor · Living room, floor | 5 | in some copies |
| `0xA03F0C96` | Bag, groceries, empty · Beer, Lavazas, pack · Jar | 5 | in some copies |
| `0xA764B3A1` | Living room · Walls · Wall, kitchen | 5 | yes |
| `0xC690A34A` | Jar · Bag, commercial, trauma kit · Clutch bag | 5 | in some copies |
| `0xCA49A4E7` | Painting, low · Crisps, bag · Clutch bag | 5 | in some copies |
| `0xE507B5CD` | Jar · Ammo box, pistol · Screwdriver | 5 | in some copies |
| `0xE5F3D63B` | Crisps, bag · Cigar box, Macizo · Knife | 5 | in some copies |
| `0x164CFF30` | Living room · Walls · Walls, kitchen | 4 | in some copies |
| `0x3B5EA8C2` | Safe, small, key lock · Beer, Patriot, pack · Bag, commercial, first aid kit | 4 | in some copies |
| `0x42A13920` | Crate, beer, Pißwasser · Beer, Logger, pack · Injector pen | 4 | in some copies |
| `0x67D02B17` | Fuel can · Beer, Patriot, pack · Crowbar | 4 | in some copies |
| `0xAA778CC6` | Jar · Bag, commercial, first aid kit · Wallet | 4 | in some copies |
| `0xB688ED2A` | Luggage · Crate, beer, Pißwasser · Bag, commercial, first aid kit | 4 | in some copies |
| `0xBB722252` | Luggage · Crate, beer, Patriot · Bag, groceries, empty | 4 | in some copies |
| `0xCE899ED5` | Crate, beer, Logger · Tobacco · Cigar box, Macizo | 4 | in some copies |
| `0xF1836376` | Bag, groceries, empty · Crisps · Wallet | 4 | in some copies |
| `0x04E88D65` | Picture frame · Painting, low | 3 | in some copies |
| `0x15FA2F88` | Wall art · Picture frame | 3 | in some copies |
| `0x19E590DA` | Floor lamp, lampshade · Table lamp, urn · Desk lamp | 3 | in some copies |
| `0x20C6C28B` | Tiles, bathroom · Curtain, bathroom · Bath mat | 3 | in some copies |
| `0x319FE6D3` | Painting, low · Picture frame · Wall art | 3 | in some copies |
| `0x34D80FFE` | Cigar box, Macizo · Pills, commercial, bottle | 3 | in some copies |
| `int_con_3_lighting_renovation` | Lighting, during the works | 3 | in some copies |
| `0x46BC1E43` | Living room, brand sign, Cuba · Drugs, commercial, cannabis, wrapped · Crisps, bag | 3 | in some copies |
| `0x5654355C` | Beer, Barracho, pack · Bag, commercial, first aid kit · Cigarettes, Redwood | 3 | in some copies |
| `0x596A590E` | Floor lamp, lampshade · Table lamp, urn | 3 | in some copies |
| `0x95F0B1CD` | Cigar box, Macizo · Wallet · Pills, commercial, bottle | 3 | in some copies |
| `0xA1EE3DE8` | Puzzle piece, mermaid · Puzzle piece, alligator | 3 | in some copies |
| `0xAA63D85D` | Painting, low · Wall art · Wall, Leonida, bird, painting | 3 | in some copies |
| `0xB3146034` | Puzzle piece, mermaid · Puzzle piece, alligator | 3 | in some copies |
| `int_con_3_lighting_renovation_off` | Lighting of the works, off | 3 | in some copies |
| `0xCDBFE806` | Floor lamp · Table lamp, lampshade | 3 | in some copies |
| `0xF6FE98CF` | Drugs, commercial, cannabis, wrapped · Crisps · Cigarettes, Redwood | 3 | in some copies |
| `0x2113907C` | Lockbox · Cigarettes, Redwood | 2 | in some copies |
| `0x39A8B71F` | Banana · Spray, medical | 2 |  |
| `0x43C2FF60` | Hammer · Cigar box, Macizo | 2 | in some copies |
| `0x7D5CC9B6` | Living room · Graffiti, kitchen | 2 | in some copies |
| `0x80A324AF` | Safe, small, key lock · Pills, commercial, bottle | 2 | in some copies |
| `0xB14FCF3B` | Cigarettes, Redwood · Pills, commercial, bottle | 2 |  |
| `0xEFE9CE58` | Pile of cash, commercial | 2 |  |
| `0xFE2143D1` | Pills, commercial, bottle | 2 |  |
| `0x025F372D` | Kitchen | 1 | yes |
| `0x1E7452FF` | TV | 1 | in some copies |
| `0x3378B9CF` | Pills, commercial, bottle | 1 | in some copies |
| `0x3E51BA78` | Drugs, commercial, cannabis, wrapped | 1 | in some copies |
| `0x40C22CB1` | Bag, commercial, first aid kit | 1 | in some copies |
| `0x75B35A10` | Cupboard, kitchen | 1 | yes |
| `0x9DF796A1` | Drugs, commercial, wrapped | 1 |  |
| `0xBE1F23B4` | TV | 1 | in some copies |
| `0xEA46CE43` | Cash, commercial, envelope | 1 |  |
| `0xF63C8BC9` | Drugs, commercial, cannabis, wrapped | 1 | in some copies |
| `0x457CE3C0` | Nothing to see | 0 |  |

## Flat, ground floor: `NM14_CON_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8AE4A6CA` | Ransacked · Rubbish, mattress · Clothes, bag | 135 | yes |
| `0xBDB00C64` | Rubbish, mattress · Police tape · Rubbish, motel, table | 8 |  |

## Fleeca Bank: `DN20_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |

## Fleeca Bank: `DS22_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0C352939` | Computer, mouse | 1 |  |
| `0xD178B3C1` | Computer, mouse | 1 |  |
| `0xFDBA8C44` | Computer, mouse | 1 |  |
| `0x36AB7E25` | Nothing to see | 0 |  |

## Fleeca Bank: `SB32_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 |  |
| `0xBE6059CC` | Cart, medical | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |

## Fleeca Bank: `SS29_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |

## Fleeca Bank, ground floor: `DN20_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `0x84969650` | Cart, medical | 1 | yes |
| `0xD178B3C1` | Computer, mouse | 1 |  |

## Fleeca Bank, ground floor: `DS09_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_005` | Computer mouse 5 | 1 |  |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 |  |
| `set_mouse_006` | Computer mouse 6 | 1 |  |

## Fleeca Bank, ground floor: `DS22_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `0x84969650` | Cart, medical | 1 | yes |

## Fleeca Bank, ground floor: `KY44_BNK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 0 | yes |
| `set_mouse_002` | Computer mouse 2 | 0 | yes |
| `set_mouse_005` | Computer mouse 5 | 0 | yes |
| `set_mouse_004` | Computer mouse 4 | 0 | yes |
| `0xB2AECD89` | Nothing to see | 0 |  |

## Fleeca Bank, ground floor: `NB23_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nb23_bnk_1_cash` | Cash | 7 | yes |
| `0x0C352939` | Computer, mouse | 1 |  |
| `0x1A7645BB` | Computer, mouse | 1 |  |
| `0x36AB7E25` | Computer, mouse | 1 |  |
| `0x84969650` | Cart, medical | 1 | yes |
| `0xC6191D32` | Computer, mouse | 1 |  |
| `0xD178B3C1` | Computer, mouse | 1 |  |
| `0xD447B98F` | Computer, mouse | 1 |  |
| `0xFDBA8C44` | Computer, mouse | 1 |  |

## Fleeca Bank, ground floor: `SB17_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_sb17_bnk_1_code` | Code written down | 1 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |

## Fleeca Bank, ground floor: `SS29_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |

## Flip Flop House, shoe shop, ground floor: `KY40_SHO_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Stand, glass · Shoes, clogs, on a hanger · Shoes, on a hanger | 79 | yes |
| `0x6363DFC6` | Cap · Shoes, trainer · Shoes, sandals | 43 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 29 |  |
| `0x2EF74352` | Shoes, trainer | 24 | yes |

## Florence & Co, jeweller, ground floor: `TW3_10_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 80 | yes |
| `retail_display_partial` | Display cases, half empty | 4 |  |
| `retail_display_robbed` | Display cases, robbed | 4 |  |

## Flying Whale, custom garage: `TW4_04D_MOD_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Food Court, shopping centre, ground floor: `NB_LEL02_MAL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_28` | Things on a table 28 | 9 | yes |
| `set_table_clutter_10` | Things on a table 10 | 8 | yes |
| `set_table_clutter_26` | Things on a table 26 | 8 | yes |
| `set_table_clutter_21` | Things on a table 21 | 8 | yes |
| `set_table_clutter_07` | Things on a table 7 | 8 | yes |
| `set_table_clutter_23` | Things on a table 23 | 8 | yes |
| `set_table_clutter_02` | Things on a table 2 | 8 | yes |
| `set_table_clutter_06` | Things on a table 6 | 8 | yes |
| `set_table_clutter_13` | Things on a table 13 | 8 | yes |
| `set_table_clutter_31` | Things on a table 31 | 7 | yes |
| `set_table_clutter_25` | Things on a table 25 | 7 | yes |
| `set_table_clutter_35` | Things on a table 35 | 6 | yes |
| `set_table_clutter_14` | Things on a table 14 | 6 | yes |
| `set_table_clutter_19` | Things on a table 19 | 5 | yes |
| `set_table_clutter_01` | Things on a table 1 | 5 | yes |
| `set_table_clutter_11` | Things on a table 11 | 5 | yes |
| `set_table_clutter_37` | Things on a table 37 | 4 | yes |
| `set_table_clutter_09` | Things on a table 9 | 4 | yes |
| `set_table_clutter_12` | Things on a table 12 | 4 | yes |
| `set_table_clutter_34` | Things on a table 34 | 4 | yes |
| `set_table_clutter_17` | Things on a table 17 | 4 | yes |
| `set_table_clutter_05` | Things on a table 5 | 4 | yes |
| `set_table_clutter_36` | Things on a table 36 | 4 | yes |
| `set_table_clutter_30` | Things on a table 30 | 4 | yes |
| `set_table_clutter_16` | Things on a table 16 | 4 | yes |
| `set_table_clutter_20` | Things on a table 20 | 4 | yes |
| `set_table_clutter_32` | Things on a table 32 | 4 | yes |
| `set_table_clutter_03` | Things on a table 3 | 4 | yes |
| `set_table_clutter_18` | Things on a table 18 | 4 | yes |
| `set_table_clutter_27` | Things on a table 27 | 3 | yes |
| `set_table_clutter_22` | Things on a table 22 | 2 | yes |
| `set_table_clutter_33` | Things on a table 33 | 2 | yes |
| `set_table_clutter_08` | Things on a table 8 | 2 | yes |
| `set_table_clutter_04` | Things on a table 4 | 2 | yes |
| `set_table_clutter_24` | Things on a table 24 | 1 | yes |
| `set_table_clutter_29` | Things on a table 29 | 1 | yes |
| `set_table_clutter_15` | Things on a table 15 | 1 | yes |
| `0xF41D69AB` | Nothing to see | 0 | yes |

## Forbes Marine, custom garage, ground floor: `INT_MOD_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8DD34C56` | Nothing to see | 1 |  |

## Frank's Waffles, fast food, ground floor: `DS11_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_02` | Things on a table 2 | 6 | yes |
| `set_table_clutter_09` | Things on a table 9 | 4 | yes |
| `set_table_clutter_12` | Things on a table 12 | 2 | yes |
| `set_table_clutter_05` | Things on a table 5 | 2 | yes |
| `set_table_clutter_08` | Things on a table 8 | 2 | yes |
| `set_table_clutter_04` | Things on a table 4 | 2 | yes |
| `set_table_clutter_10` | Things on a table 10 | 1 | yes |
| `set_table_clutter_07` | Things on a table 7 | 1 | yes |
| `set_table_clutter_01` | Things on a table 1 | 1 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |
| `set_table_clutter_11` | Things on a table 11 | 1 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |
| `set_table_clutter_06` | Things on a table 6 | 0 | yes |

## Freedom Tattoo, tattoo parlour, ground floor: `TW10_05_TAT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 2 | yes |

## Gabriel Wexler, hair salon, ground floor: `SB17_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 4 | yes |
| `0x0B57B403` | Details, office | 1 |  |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |
| `set_sb17_har_1_break` | Broken | 0 | yes |

## Galina Opera House, ground floor: `NM34_UNQ_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Game Horde, electronics shop, ground floor: `TW10_05E_ELC_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 11 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Garage, ground floor: `INT_GRG_10_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cabinet` | Cabinet | 36 | in some copies |
| `default` | As usual | 32 | in some copies |
| `int_grg_10_lighting` | Lighting | 5 | yes |
| `0xB824E37F` | Brand sign · Clock, wall | 2 | in some copies |
| `0xF2E8BA1C` | Brand sign · Clock, wall | 2 | in some copies |

## Garage, ground floor: `INT_GRG_11_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_grg_11_alcohol_1` | Alcohol 1 | 209 | in some copies |
| `set_int_grg_11_clutter_7` | Clutter 7 | 164 | in some copies |
| `set_int_grg_11_clutter_4` | Clutter 4 | 96 | in some copies |
| `set_int_grg_11_studio` | Studio | 70 | in some copies |
| `set_int_grg_11_clutter_5` | Clutter 5 | 66 |  |
| `set_int_grg_11_pool` | Pool | 65 | in some copies |
| `set_int_grg_11_clutter_3` | Clutter 3 | 56 |  |
| `set_int_grg_11_clutter_1` | Clutter 1 | 50 | in some copies |
| `set_int_grg_11_clutter_2` | Clutter 2 | 38 | in some copies |
| `set_int_grg_11_clutter_6` | Clutter 6 | 23 | in some copies |
| `set_int_grg_11_clutter_8` | Clutter 8 | 11 | in some copies |
| `0x5A450C7B` | Beer, Barracho, pack · Crisps, bag · Ammo box, pistol | 6 | in some copies |
| `0x240A9398` | Drugs, commercial, wrapped · Ammo box · Cigar box, Macizo | 5 | in some copies |
| `0x32B7A894` | Safe, small, key lock · Lockbox · Clutch bag | 5 | in some copies |
| `0x3FFFBCD4` | Fuel can · Lockbox · Drugs, commercial, wrapped | 5 | in some copies |
| `0xA7B6533C` | Clutch bag · Drugs, commercial, wrapped · Cigar box, Macizo | 5 | in some copies |
| `set_int_grg_11_lighting_off` | Lighting, off | 4 | in some copies |
| `set_int_grg_11_lighting_on` | Lighting, on | 4 | in some copies |
| `0xE18327D1` | Puzzle piece, alligator · Puzzle piece, flamingo | 3 | in some copies |
| `0xAF39F0E5` | Puzzle piece, mermaid | 2 | in some copies |
| `set_int_grg_11_floor_lino` | Floor, lino | 2 | in some copies |
| `0xE8E5909B` | Book, conspiracy · Mug, alien | 2 | in some copies |
| `set_int_grg_11_floor_concrete` | Floor, concrete | 2 | in some copies |
| `0x1091A454` | Sticker | 1 | in some copies |
| `0x1F0B042F` | Mug, alien | 1 | in some copies |
| `set_int_grg_11_wall_tnt` | Wall, colour to choose | 1 | yes |
| `set_int_grg_11_intercom` | Intercom | 1 | in some copies |

## Garage, ground floor: `INT_GRG_12_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x4DDE1369` | Metal shelf · Storage, shelf · Cool box | 143 | in some copies |
| `0xAB74B73C` | Server · Metal shelf · Office desk | 57 | in some copies |
| `0x5C13E01D` | Clutter, boxes · Table, ornate · Sun lounger | 46 | in some copies |
| `0xF9A70C85` | Golf, bag · Cool box · Lockbox | 8 | in some copies |
| `0x2393C2EB` | Safe, small, key lock · Drugs, commercial, meth, wrapped · Wrench | 7 | in some copies |
| `0x412CAE69` | Megaphone · Cup, travel, Dodo Rising | 2 | in some copies |

## Garage, ground floor: `INT_GRG_13_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_grg_13_furry_hideout` | Hidden den of furries | 155 |  |
| `0x44D525EA` | House · Double bed · Metal shelf, wire | 144 | in some copies |
| `int_grg_13_tw4_04c` | House · Counter · Server | 134 | in some copies |
| `int_grg_13_tw4_02` | House · Metal shelf · Bin | 107 | in some copies |
| `0x0974750B` | House · Pool table · Metal shelf | 90 | in some copies |
| `int_grg_13_tw4_02c` | House · Counter · Shelf, wood | 80 | in some copies |
| `0xC65667E3` | House · Studio · Painting, easel | 79 | in some copies |
| `0x557D6B57` | House · Strip · Metal shelf | 65 | in some copies |
| `0xA894E12E` | House · Counter · Metal shelf | 59 | in some copies |
| `0x570129E1` | House · Counter · Potted plant, bird of paradise, medium | 50 | in some copies |
| `0x654823FD` | House · Metal shelf · Bicycle, signs | 48 | in some copies |
| `0x6F54C99A` | House · Weight, bench · Treadmill, gym | 41 | in some copies |
| `int_grg_13_default` | As usual | 27 | in some copies |
| `0x5D88A08C` | Cabling · Trolley · Display | 25 | in some copies |
| `0x5F59FCBC` | House, pink · Metal shelf · Pink | 25 | in some copies |
| `0xCD4E14B4` | Drawer · Bar · Bar, fridge | 14 | in some copies |
| `0x81ACB313` | Bar · Lobby, bench · Bar, fridge | 11 | in some copies |
| `int_grg_13_lighting_default` | Lighting, as usual | 5 | in some copies |
| `0xB69DF746` | Golf, bag · Gas tank · Hammer | 3 | in some copies |
| `0xBCDD58FC` | Wallet · Cigarettes, Redwood | 2 | in some copies |
| `0xCAA601DF` | Bag, groceries, empty · Cigarettes, Redwood | 2 | in some copies |
| `0x403D16C3` | Gun case | 1 |  |
| `0x93FC5053` | Mug, alien | 1 | in some copies |

## Garage, ground floor: `INT_GRG_14_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_grg_14_clutter_1` | Clutter 1 | 20 | yes |
| `set_int_grg_14_shell_tint` | Walls and floor, colour to choose | 3 | yes |
| `int_grg_14_gfa_lighting_default` | Lighting, as usual | 2 | yes |

## Garage, ground floor: `INT_GRG_15_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xEAE0D8AA` | Wall, brand sign · Stepladder · Wall, slats | 24 | in some copies |
| `default` | As usual | 13 | in some copies |
| `0x1A8A37FC` | Wall, shelving · Door, 1.1 m · Wall, door trim | 11 | in some copies |
| `set_int_grg_15_dog_clutter` | Dog's clutter | 10 |  |
| `int_grg_15_lighting` | Lighting | 4 | yes |
| `int_grg_15_lighting_c` | Lighting C | 3 | in some copies |
| `int_grg_15_lighting_b` | Lighting B | 2 | in some copies |
| `int_grg_15_lighting_a` | Lighting A | 2 | in some copies |

## Garage, ground floor: `INT_GRG_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x71072C0D` | Plates · Storage, shelf · Metal shelf | 184 | in some copies |
| `0xAADAB92D` | Storage, shelf · Metal shelf · Workbench, wood | 150 | in some copies |
| `0xA313DA27` | Shelving, commercial · Cold storage, shelf · Kitchen roll, stack | 120 | in some copies |
| `0x7C6BB054` | Storage, shelf · Wheelbarrow · Workbench, wood | 96 |  |
| `set_int_grg_1_car` | Car | 70 | in some copies |
| `0xF3C69019` | Garage, shelf · Workbench, wood · Crate, container | 65 | in some copies |
| `0x4275C7D4` | Trophy, fish · Fishing, net · Fishing, bucket | 17 | in some copies |
| `0x15A44369` | Workbench, wood · Gun case · Hard case, rifle | 7 | in some copies |
| `set_int_grg_1_car_lighting` | Lighting of the car | 4 | in some copies |
| `0x2E6449AE` | Cardboard box | 2 | in some copies |

## Garage, ground floor: `INT_GRG_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_grg_2_bathsalts` | Bath salts | 374 | in some copies |
| `set_int_grg_2_studio` | Studio | 188 | in some copies |
| `0x664BA9B8` | Metal shelf · Crate, water · Plastic table | 134 | in some copies |
| `set_int_grg_2_pornwatcher` | Alone in front of a screen | 127 | in some copies |
| `0xE4536AED` | Outboard motor, rack · Metal shelf · Workbench, wood | 119 | in some copies |
| `set_int_grg_2_residential` | Home style | 118 | in some copies |
| `set_int_grg_2_car` | Car | 99 | in some copies |
| `0xE49BC095` | Storage, shelf · Workbench, wood · Metal shelf | 78 | in some copies |
| `set_int_grg_2_car_2` | Car 2 | 73 | in some copies |
| `0xAEFE39FF` | Workbench, wood · Metal shelf · Bike, shelf | 63 | in some copies |
| `0xAD729557` | Storage, shelf · Workbench, wood · Metal shelf | 61 | in some copies |
| `set_int_grg_2_abandoned` | Abandoned | 60 | in some copies |
| `set_int_grg_2_myways_b` | My Ways posters and road signs, B | 20 | in some copies |
| `0xEE8A8B3E` | Metal shelf · Crate, water · Plastic table | 19 |  |
| `set_int_grg_2_myways` | My Ways posters and road signs | 9 |  |
| `set_int_grg_2_hollowearth_3` | Hollow Earth believers 3 | 7 | in some copies |
| `int_grg_2_lighting_studio` | Lighting of the studio | 6 | in some copies |
| `0x79CF98B8` | Cables · Desk lamp · Fluorescent work light | 5 | in some copies |
| `0x085D1EF9` | Crate, beer, Logger · Alarm, exterior · Cigar box, Macizo | 4 | in some copies |
| `0x119D2DEE` | Lockbox · Crisps, bag · Ammo box, pistol | 4 | in some copies |
| `0x76505CD4` | Cables · Fluorescent work light · Under-cabinet light | 4 | in some copies |
| `0xAD86FC6C` | Fuel can · Bag, commercial, first aid kit · Bar, protein | 4 | in some copies |
| `0xC252BA65` | Cables · Bulb · Under-cabinet light | 4 | in some copies |
| `0xEF0FA876` | Gas tank · Cool box · Alarm, exterior | 4 | in some copies |
| `0x0CAF90C7` | Crate, beer, Pißwasser · Bag, commercial, first aid kit · Cigarettes, Redwood | 3 | in some copies |
| `0x42D3DF3F` | Ammo box · Wallet · Pills, commercial, bottle | 3 | in some copies |
| `0x611545CD` | Fuel can · Beer, Logger, pack · Cigarettes, Redwood | 3 |  |
| `set_int_grg_2_hollowearth` | Hollow Earth believers | 3 | in some copies |
| `set_int_grg_2_hollowearth_2` | Hollow Earth believers 2 | 3 | in some copies |
| `0x770CD38C` | Cables · Desk lamp · Fluorescent work light | 3 | in some copies |
| `set_int_grg_2_noflusher` | Stock of toilet paper | 3 |  |
| `0xC7C67BDB` | Crate, beer, Pißwasser · Bag, commercial, first aid kit · Cigarettes, Redwood | 3 | in some copies |
| `0xCD3DDED1` | Toolbox · Fuel can · Ammo box, revolver | 3 | in some copies |
| `0xD313F113` | Cash, commercial, envelope · Cigarettes, Redwood · Pills, commercial, bottle | 3 |  |
| `0x1BC4AC12` | Desk lamp · Fluorescent work light | 2 |  |
| `0x42728475` | Golf, bag · Protein bar, EgoChaser | 2 | in some copies |
| `0x65A882FF` | Bag, commercial, first aid kit · Pills, commercial, bottle | 2 | in some copies |
| `0x95B9B78B` | Fuel can · Crisps, Flaming-Os | 2 |  |
| `0xFA5A1D4D` | Barrel, plastic | 2 | in some copies |
| `set_int_grg_2_floor_3` | Floor 3 | 1 | in some copies |
| `set_int_grg_2_fl_shl_01_details` | Details | 1 | in some copies |
| `set_int_grg_2_cobwebs` | Cobwebs | 1 |  |
| `set_int_grg_2_walls_3` | Walls 3 | 1 | in some copies |
| `set_int_grg_2_walls_4` | Walls 4 | 1 |  |
| `set_int_grg_2_lo_afm_02` | Wires | 1 | in some copies |
| `set_int_grg_2_walls_5` | Walls 5 | 1 | in some copies |
| `0x66115153` | Details | 1 | in some copies |
| `set_int_grg_2_walls_2` | Walls 2 | 1 | in some copies |
| `set_int_grg_2_rollerdoor` | Roller door | 1 | in some copies |
| `0xA06EAF03` | Roller door | 1 |  |
| `set_int_grg_2_walls_1` | Walls 1 | 1 | in some copies |
| `set_int_grg_2_floor_2` | Floor 2 | 1 | in some copies |
| `set_int_grg_2_floor_1` | Floor 1 | 1 | in some copies |
| `0xEDF8680F` | Nothing to see | 1 | in some copies |
| `0xFF2B0C16` | Nothing to see | 1 | in some copies |

## Garage, ground floor: `INT_GRG_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_grg_3_j` | Metal shelf · Shelving, commercial · Cold storage, shelf | 202 | in some copies |
| `0x4936AAA7` | Metal shelf, wire · Shelves, wooden · Plastic table | 193 |  |
| `int_grg_3_h` | Cabinet, display · Sun lounger · Chest of drawers | 146 | in some copies |
| `int_grg_3_m` | Shelf, industrial · Cardboard box, pile · Sofa | 146 | in some copies |
| `int_grg_3_l` | Shelf, industrial · Storage, shelf · Metal shelf | 136 | in some copies |
| `circles_of_hell_house` | House of the circles of hell | 120 | in some copies |
| `int_grg_3_i` | Shelf, tarp over goods · Rubbish, fridge · Wardrobe | 109 | in some copies |
| `int_grg_3_k` | Blood · Metal shelf · Fridge | 99 | in some copies |
| `int_grg_3_f` | Kayak, wall · Workbench, wood · Cardboard box, pile | 98 | in some copies |
| `int_grg_3_g` | Wardrobe · Metal shelf · Sofa | 94 | in some copies |
| `int_grg_3_e` | Garage, shelf · Metal shelf · Workbench, wood | 88 | in some copies |
| `0x7A3E2835` | Sofa · Wardrobe · Shelf, storage | 80 | in some copies |
| `int_grg_3_b` | Garage, brand sign · Metal shelf · Workbench, wood | 42 | in some copies |
| `int_grg_3_d` | Workbench, wood · Metal shelf · Fridge | 42 |  |
| `int_grg_3_c` | Fridge · Shelf, plastic · Lawnmower | 38 |  |
| `0x3DF3A3C5` | Cart, shopping · Chair, camping · Homeless camp, bed | 34 |  |
| `int_grg_3_a` | Metal shelf · Fridge · Shelf, plastic | 33 |  |
| `0x6C7F8CB8` | Metal shelf · Bin bag · Cardboard box, flat | 23 | in some copies |
| `0x4022D42B` | Crate, beer, Patriot · Toolbox · Lockbox | 8 | in some copies |
| `0x88249781` | Bag, groceries, empty · Lockbox · Beer, Patriot, pack | 7 | in some copies |
| `0x3E86B41F` | Toolbox · Bag, commercial, first aid kit · Crisps | 4 | in some copies |
| `0x48E3573C` | Beer, Lavazas, pack · Bowl, fruit · Ammo box, pistol | 4 | in some copies |
| `0xA31E7DD3` | Cool box · Bag, commercial, first aid kit · Ammo box, revolver | 4 | in some copies |
| `int_grg_3_cracks` | Cracks | 1 | in some copies |

## Garage, ground floor: `INT_GRG_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_grg_4_off_lvng` | Office and living room | 339 | in some copies |
| `set_int_grg_4_mlm` | Pyramid selling | 175 | in some copies |
| `set_int_grg_4_clutter` | Clutter | 164 | in some copies |
| `0x370F8C0B` | Slats, wall · Shelf, clutter · Shelf, industrial | 158 | in some copies |
| `set_int_grg_4_clutter_2` | Clutter 2 | 134 | in some copies |
| `0x338B8D1E` | Shelf · Metal shelf · Studio, softbox | 104 | in some copies |
| `set_int_grg_4_clutter_3` | Clutter 3 | 91 | in some copies |
| `0x0E4231B6` | Bench · Plastic table · Workbench, wood | 72 | in some copies |
| `set_int_grg_4_tidy` | Tidy | 71 | in some copies |
| `0xAC6BDDEB` | Slats · Sugar · Shelves, tidy | 70 | in some copies |
| `0x1D825CC6` | Clutter · Clutter, boxes · Cardboard box, flat | 58 |  |
| `0xB15874BE` | Shelf, open, house · Shelf, industrial · Worktop, unit | 50 | in some copies |
| `0xD13CEE97` | Vape, Cellerica · Vape box, Cellerica · Drugs, commercial, meth, Cellerica | 36 | in some copies |
| `0xCAC48C62` | Wall · Garage, metal, storage · Shelf, open, house | 33 | in some copies |
| `set_int_grg_4_chair` | Chair | 18 | in some copies |
| `0xC3DE9402` | Clutter, boxes · Cardboard box, pile · Vape box, pallet, Cellerica | 14 | in some copies |
| `temp` | For a while | 10 |  |
| `0x974E8DB5` | Vape, Cellerica · Cellerica | 9 | in some copies |
| `0x9804477D` | Ornament · Election sign, Krever · Mug | 7 | in some copies |
| `0xE2BA5668` | Cap, curved peak · Election sign, Henshaw · Mug, US flag | 7 | in some copies |
| `0x3D7D938D` | Shelf, clutter · Worktop, unit · Under-cabinet light | 5 |  |
| `0x619C73DA` | Desk lamp · Fluorescent work light · Under-cabinet light | 5 | in some copies |
| `set_int_grg_4_empty` | Empty | 5 | in some copies |
| `0x25897454` | Utility light, LED | 4 | in some copies |
| `int_grg_4_lighting_a_off` | Lighting A, off | 4 | in some copies |
| `int_grg_4_lighting_a` | Lighting A | 4 | in some copies |
| `set_int_grg_4_clutter_lights_off` | Desk lamp · Under-cabinet light | 4 | in some copies |
| `0x7B39F55B` | Fluorescent work light | 4 | in some copies |
| `set_int_grg_4_clutter_lights` | Clutter, lights | 4 | in some copies |
| `0x2B77026E` | National flag · Rope hook | 3 | in some copies |
| `0x3292A626` | Fuel can · Crisps, bag · Cigarettes, Redwood | 3 | in some copies |
| `0xB3FA1483` | Brand sign, Krever · National flag · Trim, Ambrosia | 3 | in some copies |
| `0xBCC69277` | Beer, Barracho, pack · Mallet · Cigarettes, Redwood | 3 | in some copies |
| `int_grg_4_lighting_off` | Lighting, off | 2 | in some copies |
| `0xE484E7AF` | House · National flag | 2 | in some copies |
| `int_grg_4_lighting_c` | Lighting C | 2 | in some copies |
| `set_int_grg_4_wall_tnt` | Wall, colour to choose | 1 | in some copies |
| `0x16630002` | Brand sign | 1 | in some copies |
| `set_int_grg_4_ceiling_tnt` | Ceiling, colour to choose | 1 | yes |
| `0x9272506C` | National flag | 1 | in some copies |
| `set_int_grg_4_tire_decal` | Tyre marks | 1 | in some copies |
| `set_int_grg_4_floor_tnt` | Floor, colour to choose | 1 | in some copies |

## Garage, ground floor: `INT_GRG_5_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_grg_5_hoarder` | Hoarder | 123 | in some copies |
| `set_int_grg_5_workshop` | Workshop | 82 | in some copies |
| `0x2301F16D` | Cardboard box · Soda, pack · Cardboard box, pile | 46 | in some copies |
| `int_grg_5_renovation` | Works | 28 | in some copies |
| `int_grg_5_weed` | Cannabis | 28 | in some copies |
| `int_grg_5_c` | Metal shelf · Fridge · Shelf, plastic | 28 | in some copies |
| `int_grg_5_renovation_2` | Works 2 | 26 | in some copies |
| `int_grg_5_lifestyle` | Gardening and barbecue | 26 | in some copies |
| `int_grg_5_d` | Socket, cable · Fridge · Shelf, plastic | 26 | in some copies |
| `int_grg_5_a` | Metal shelf · Fridge · Shelf, plastic | 24 | in some copies |
| `int_grg_5_fishing` | Fishing | 24 | in some copies |
| `int_grg_5_killer` | Killer | 22 | in some copies |
| `int_grg_5_art_storage` | Works of art, stored | 20 | in some copies |
| `int_grg_5_b` | Socket, cable · Cables · Shelf, storage | 19 | in some copies |
| `set_int_grg_5_abandoned` | Abandoned | 12 | in some copies |
| `0x6C6B2547` | Crate, beer, Patriot · Toolbox · Fuel can | 7 | in some copies |
| `0xB7FC9C2B` | Crate, beer, Patriot · Toolbox · First aid kit | 7 | in some copies |
| `0xBB860B29` | Cool box · Toolbox · Oil, lamp | 7 | in some copies |
| `0xA672FE73` | Beach ball, box · Surfboard · Inflatable | 6 | in some copies |
| `0xDDF26C6A` | Bag, commercial, first aid kit · Drugs, commercial, cannabis, wrapped · Ammo box, revolver | 6 | in some copies |
| `0x4FB97B18` | Player bag, rucksack · Toolbox · Oil, lamp | 5 | in some copies |
| `0x82F7F595` | Toolbox · Screwdriver · Cigarettes, Redwood | 5 | in some copies |
| `0xB202FC86` | Toolbox · First aid kit · Spanner | 5 | in some copies |
| `0xEB019A84` | Player bag, rucksack · Crate, beer, Pißwasser · Oil, lamp | 5 | in some copies |
| `0x2E13E9DB` | Toolbox · First aid kit · Cigarettes, Redwood | 4 | in some copies |
| `0x2FA70CCE` | Bag, commercial, first aid kit · Spanner · Wallet | 4 | in some copies |
| `0x5A1561AA` | Ammo box · Cigarettes, Redwood · Pills, commercial, bottle | 4 |  |
| `0x5C372C85` | Cool box · Bag, commercial, first aid kit · Ammo box, shotgun | 3 | in some copies |
| `0xF7146245` | Cool box · Bag, commercial, first aid kit · Ammo box, shotgun | 3 | in some copies |
| `int_grg_5_cracks` | Cracks | 1 | in some copies |
| `set_int_grg_5_wall_tnt` | Wall, colour to choose | 1 | yes |
| `0xA1992DBF` | Cigarettes, Redwood | 1 | in some copies |
| `set_int_grg_5_floor` | Floor | 1 | yes |
| `set_int_grg_5_ceiling_tnt` | Ceiling, colour to choose | 1 | yes |

## Garage, ground floor: `INT_GRG_6_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9F087030` | Scam · Scam, cables · Scam, phone | 587 | in some copies |
| `set_int_grg_6_patrol` | Neighbourhood watch | 154 | in some copies |
| `0x59BE6FE3` | Kayak, wall · Metal shelf, spider · Rack, wood, snake | 100 | in some copies |
| `0xA8A96AC3` | Golf, bag · Door, 1.1 m · Dining table | 76 | in some copies |
| `0x990555F1` | Cables, set · Office desk · Sofa | 74 | in some copies |
| `set_int_grg_6_clutter_mechanic` | Mechanic's clutter | 46 | in some copies |
| `0x3DAC7D88` | Parasol · Door, 1.1 m · Dining table | 42 |  |
| `0xFA61D277` | Studio · Sex robot, B · Studio, softbox | 33 | in some copies |
| `0xC4ED6F5A` | Kayak, wall · Wetsuit, rack · Car jack | 31 | in some copies |
| `0xD1FC8523` | Utility light, LED · Ceiling light, recessed | 27 | in some copies |
| `0xD79E58C6` | Pool table · Studio, softbox · TV | 24 | in some copies |
| `set_int_grg_6_lighting_a` | Lighting A | 15 | in some copies |
| `0xB8176D97` | Potted plant, monstera, large · Potted plant, monstera · Potted plant, snake plant | 14 | in some copies |
| `set_int_grg_6_lighting_b` | Lighting B | 11 | in some copies |
| `0xBD7CDF0B` | Beer, Barracho, pack · Drugs, commercial, wrapped · Ammo box, sniper rifle | 8 | in some copies |
| `set_int_grg_6_lighting_c` | Lighting C | 7 | in some copies |
| `0x3874FAC4` | Cool box · First aid kit · Ammo box, shotgun | 6 | in some copies |
| `0xB4E81000` | Water cooler · Bag, groceries, empty · Beer, Logger, pack | 6 | in some copies |
| `0x3A8E4531` | Bag, commercial, trauma kit · Drugs, commercial, wrapped · Cigarettes, Redwood | 5 | in some copies |
| `0xCDB926CE` | Bowl, fruit · Drugs, commercial, wrapped · Cash, commercial, envelope | 5 | in some copies |
| `0x4B3AAFFE` | Bowl, fruit · Clutch bag · Ammo box | 4 | in some copies |
| `set_int_grg_6_shell_tint` | Walls and floor, colour to choose | 4 | in some copies |
| `0xEC8ECD96` | Puzzle piece, alligator · Puzzle piece, mermaid | 2 | in some copies |
| `0xF892AF90` | Door | 2 | in some copies |
| `set_int_grg_6_storage_tint` | Storage, colour to choose | 1 | in some copies |
| `0xD3BDCB4B` | Golf, sports | 1 |  |
| `set_int_grg_6_bicycle` | Bicycle | 1 | in some copies |
| `0xF929E1E8` | Door | 1 | in some copies |

## Garage, ground floor: `INT_GRG_7_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x52FAF47A` | Scam, cables · Office desk · Partition, office | 198 | in some copies |
| `0x2EBBD8E4` | Shelf, industrial · Shelving, commercial · Cold storage, shelf | 197 | in some copies |
| `0x35FD7BB9` | Board · Metal shelf, wire · Sink, steel | 169 | in some copies |
| `0xACD15EAE` | Workbench, wood · Storage, shelf · Band saw | 85 | in some copies |
| `0x17389CA6` | Rack, wood · Rack, plastic · Workbench, wood | 73 | in some copies |
| `0xEEEA63C9` | Sofa · Clutter, boxes · Fridge | 62 | in some copies |
| `0x6A620ABC` | Potted plant, monstera, large · Curtain · Curtain, cloth | 56 | in some copies |
| `0x5BB9C6A9` | Wine rack · Bar, display, spirits · Beer, stock | 52 | in some copies |
| `0x3D5B1BCC` | Windmill palm, small · Areca palm, young · Cordyline, red | 49 | in some copies |
| `0x4947C036` | Bed, animal · Dog, bed · Bin | 42 | in some copies |
| `0x792F65A9` | Table · Plastic chair · Cardboard box, Big House | 42 | in some copies |
| `0x434088F9` | Potted plant, yucca · Sofa · Console table | 39 | in some copies |
| `0xD6B93BBD` | Potted plant, succulent, large · Office chair · TV | 37 | in some copies |
| `0x5E0B3B2A` | Shelf, bamboo · Cup, travel · Mug | 35 | in some copies |
| `0xD926D35A` | Sofa · Storage · Cardboard box, pile | 35 | in some copies |
| `set_int_grg_7_clutter_2` | Clutter 2 | 32 | in some copies |
| `set_int_grg_7_clutter_3` | Clutter 3 | 32 | in some copies |
| `0x307EAADF` | Blood · Wheelbarrow · Lawnmower | 29 |  |
| `0x51293208` | Lawnmower · National flag · Flower, garden | 28 | in some copies |
| `0x71DABC07` | Studio · Pull-up bar · Gym ball | 28 | in some copies |
| `0x6D9CF640` | Wheelbarrow · Broadleaf plant · Bin | 27 | in some copies |
| `0xAE40BB8E` | Clutter, workshop · Drawer, plastic · Clutter, storage | 26 | in some copies |
| `0xB64D2FD1` | Punching bag · Surfboard · Box, training, foam | 25 | in some copies |
| `set_int_grg_7_clutter_5` | Clutter 5 | 23 | in some copies |
| `set_int_grg_7_clutter_4` | Clutter 4 | 21 | in some copies |
| `0x008C601C` | Drawer, plastic · Step, roller · Mat, large | 20 | in some copies |
| `0x1F489D94` | Plastic crate · Clutter, workshop · Toilet roll, pack | 18 |  |
| `set_int_grg_7_clutter_1` | Clutter 1 | 16 | in some copies |
| `0xAAE9E41F` | Cold storage, shelf · Wine, stock · Wine, row | 14 | in some copies |
| `int_grg_7_lighting_b_1` | Lighting B 1 | 8 | in some copies |
| `0xC1BC3CF8` | Ceiling light | 8 | in some copies |
| `0xFFAB8536` | Safe, small, key lock · Beer, Barracho, pack · Drugs, commercial, wrapped | 8 | in some copies |
| `0x4CD4D469` | Toolbox · Bag, groceries, empty · Bowl, fruit | 7 | in some copies |
| `0xB10E41CC` | Plastic crate · Gas tank · Beer, Logger, pack | 7 | in some copies |
| `0xCCCF8F84` | Cool box · Toolbox · Wrench | 7 | in some copies |
| `int_grg_7_lighting_b_2` | Lighting B 2 | 7 | in some copies |
| `0x6556ACF5` | Wheelbarrow · Nursery pot bag, small · Sandbag | 6 | in some copies |
| `0xE6218D10` | Ceiling light, recessed | 6 | in some copies |
| `0x02A39C35` | Golf, bag · Crate, beer, Logger · Gas tank | 5 | in some copies |
| `0x07CD5F5B` | Water cooler · Drugs, commercial, cannabis, wrapped · Drugs, commercial, wrapped | 5 | in some copies |
| `0x252438CD` | Bag, groceries, empty · Beer, Lavazas, pack · Bowl, fruit | 5 | in some copies |
| `0x384FD71A` | Bag, groceries, empty · Ammo box, assault rifle · Spanner | 5 | in some copies |
| `0xA2E2384A` | Golf, bag · Drugs, commercial, meth, wrapped · Knife | 5 | in some copies |
| `set_int_grg_7_cardboard_3` | Cardboard 3 | 5 | in some copies |
| `set_int_grg_7_cardboard_1` | Cardboard 1 | 4 | in some copies |
| `0x06855997` | Bowl, fruit · Drugs, commercial, wrapped · Ammo box, pistol | 4 |  |
| `0x29508367` | Fuel can · Bag, commercial, first aid kit · Drugs, commercial, cannabis, wrapped | 4 | in some copies |
| `0x30914363` | Rolling scaffold · Paint, tub · Paint roller | 4 |  |
| `int_grg_7_lighting_b_3` | Lighting B 3 | 4 | in some copies |
| `0x58D66D81` | Drugs, commercial, wrapped · Wallet · Injector pen | 4 | in some copies |
| `0x6093D5D1` | Clutch bag · Drugs, commercial, wrapped · Cigar box, Macizo | 4 | in some copies |
| `0x98D5EB72` | Fuel can · Hammer · Ammo box, shotgun | 4 | in some copies |
| `0xA2B81CA4` | Utility light, LED | 4 | in some copies |
| `0xC131E359` | Fuel can · Drugs, commercial, cannabis, wrapped · Drugs, commercial, wrapped | 4 | in some copies |
| `set_int_grg_7_storage_2` | Storage 2 | 3 | in some copies |
| `0x6B228294` | Clutter, toiletries · Luggage · Toilet roll, pack | 3 | in some copies |
| `0xB8621D0E` | Cardboard box, Sahara · Toolbox | 3 | in some copies |
| `0xBE7C0B9B` | Clutter, workshop · Cardboard box, Sahara · Cardboard box | 3 | in some copies |
| `int_grg_7_lighting_c_1` | Lighting C 1 | 3 | in some copies |
| `0xC6A5B995` | Cardboard box · Cardboard box, Sahara | 3 | in some copies |
| `int_grg_7_lighting_a_1` | Lighting A 1 | 3 | in some copies |
| `set_int_grg_7_cardboard_2` | Cardboard 2 | 3 | in some copies |
| `set_int_grg_7_base` | Base furnishing | 2 | yes |
| `0x2C0EBA5E` | Wicker chair | 2 | in some copies |
| `0x52F3B469` | Lockbox · Ammo box | 2 | in some copies |
| `0xBEA055F7` | Paint, bare walls · Paint | 2 | yes |
| `int_grg_7_lighting_a_2` | Lighting A 2 | 2 | in some copies |
| `set_int_grg_7_floor_1` | Floor 1 | 1 | in some copies |
| `set_int_grg_7_boiler_1` | Boiler 1 | 1 | in some copies |
| `set_int_grg_7_floor_3` | Floor 3 | 1 | in some copies |
| `set_int_grg_7_storage_1` | Storage 1 | 1 | in some copies |
| `0x532334E7` | Cardboard box | 1 |  |
| `0x60D0D042` | Paint, tub | 1 | in some copies |
| `0x7311265D` | Nothing to see | 1 | in some copies |
| `set_int_grg_7_decals_1` | Stains and marks 1 | 1 | in some copies |
| `set_int_grg_7_floor_2` | Floor 2 | 1 | in some copies |
| `set_int_grg_7_storage_3` | Storage 3 | 1 | in some copies |
| `0xC547F8F5` | Brand sign, MyWays | 1 | in some copies |
| `set_int_grg_7_decals_3` | Stains and marks 3 | 1 | in some copies |
| `set_int_grg_7_decals_2` | Stains and marks 2 | 1 | in some copies |

## Garage, ground floor: `INT_GRG_8_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8DED6E54` | Server · Office desk · Shelves, office | 353 | in some copies |
| `int_grg_8_music_dressing` | Music | 127 | in some copies |
| `int_grg_8_teen` | Teenager | 120 | in some copies |
| `0xD2ED076D` | Cardboard box, pile · Bench · Wine | 103 |  |
| `int_grg_8_vintage_dressing` | Vintage furniture | 100 | in some copies |
| `0x5716C260` | Metal shelf · Peacock, stuffed animal · Cabinet, display | 84 | in some copies |
| `int_grg_8_yoga` | Yoga | 42 | in some copies |
| `int_grg_8_cat` | Cat | 34 | in some copies |
| `int_grg_8_gym` | Gym | 32 | in some copies |
| `0x81D9C1E4` | Bed, house · Sun lounger · Coffee table | 32 | in some copies |
| `int_grg_8_flamingo_set` | Flamingo | 22 | in some copies |
| `int_grg_8_tw4_01` | Sofa · Trolley · TV | 22 | in some copies |
| `int_grg_8_set_1` | Furnishing 1 | 21 | in some copies |
| `int_grg_8_set_3` | Furnishing 3 | 18 | in some copies |
| `int_grg_8_set_2` | Furnishing 2 | 11 | in some copies |
| `int_grg_8_tiger` | Tiger | 10 | in some copies |
| `0xD0F0304F` | Safe, small, key lock · Crisps, bag · Cigar box, Macizo | 7 | in some copies |
| `0x522AB2C2` | Bag, groceries, empty · Jar · Drugs, commercial, cannabis, wrapped | 6 | in some copies |
| `0xC7A11DB1` | Bag, commercial, first aid kit · Ammo box, assault rifle · Wallet | 5 | in some copies |
| `0xD4E583D2` | Bowl, fruit · Jar · Bar, protein | 5 | in some copies |
| `0x21E73090` | Bag, groceries, empty · Bowl, fruit · Jar | 4 | in some copies |
| `0x41A98684` | Golf, bag · Crisps, bag · Cash, commercial, envelope | 4 | in some copies |
| `0xF9A97DD9` | Toolbox · Bag, commercial, first aid kit · Cash, commercial, roll | 4 | in some copies |
| `0x59B6116E` | Puzzle piece, alligator | 3 | in some copies |
| `0x681478B8` | Bag, commercial, first aid kit · Crisps, Flaming-Os · Cigarettes, Redwood | 3 | in some copies |
| `0xB5B925F8` | Golf, bag · Bag, commercial, first aid kit · Wallet | 3 | in some copies |
| `0xFB017912` | Wall · Cupboards, flamingo · Flamingo | 3 | in some copies |
| `0x1C70CF5B` | Cool box · Cigarettes, Redwood | 2 | in some copies |
| `0x7EF5946B` | Safe, small, key lock · Cigarettes, Redwood | 2 | in some copies |
| `set_int_grg_8_branding_flamingo` | Flamingo sign | 2 | in some copies |
| `int_grg_8_walls` | Walls | 1 | in some copies |
| `int_grg_8_cables` | Cables | 1 | in some copies |
| `int_grg_8_alarm` | Alarm | 1 | in some copies |
| `int_grg_8_trim` | Trims | 1 | in some copies |
| `int_grg_8_decals` | Stains and marks | 1 | in some copies |
| `int_grg_8_cabinets` | Cabinets | 1 | in some copies |
| `0xE87BFFF0` | Megaphone | 1 | in some copies |

## Garage, ground floor: `INT_GRG_9_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_grg_9_furry_hideout` | Hidden den of furries | 206 |  |
| `int_grg_9_art_storage_01` | Works of art, stored 1 | 103 | in some copies |
| `0x804B71F7` | Balloon, display · Table, display, cloth · Storage | 94 | in some copies |
| `0x0A23B862` | Garage, cabinet · Garage · Sofa | 72 | in some copies |
| `int_grg_9_storage_1` | Storage 1 | 71 | in some copies |
| `int_grg_9_set_1` | Furnishing 1 | 69 | in some copies |
| `int_grg_9_storage_2` | Storage 2 | 64 |  |
| `int_grg_9_storage_4` | Storage 4 | 58 | in some copies |
| `0x028DC839` | Garage, cabinet · Sofa · Cupboard, plastic | 57 | in some copies |
| `int_grg_9_storage_3` | Storage 3 | 33 | in some copies |
| `int_grg_9_art_storage_02` | Works of art, stored 2 | 30 | in some copies |
| `0x07EFAA64` | Paintings, wrapped · Door, 1.1 m · Door frame, 1.1 m | 21 | in some copies |
| `int_grg_9_furry_hideout_skirting_r_door` | Hideout, skirting board, door · Plastic crate · Door, 1.1 m | 19 |  |
| `0x18DDA99C` | Cool box · Lockbox · Charging point, house | 5 | in some copies |
| `int_grg_9_furry_hideout_skirting_l_door` | Hideout, skirting board, door · Door, 1.1 m · Door frame, 1.1 m | 5 |  |
| `0x8C194D50` | Cigar box, Macizo | 4 | in some copies |
| `0x8DF15FFA` | Vents · Vent, wall | 4 | in some copies |
| `int_grg_9_fridge_2` | Fridge 2 | 4 | in some copies |
| `0xD9425CD3` | Utility light, LED | 4 | in some copies |
| `0xE054D374` | Cigar box, Macizo | 4 | in some copies |
| `int_grg_9_gym` | Gym | 3 |  |
| `int_grg_9_r_door` | Door · Door, 1.1 m · Door frame, 1.1 m | 3 | in some copies |
| `int_grg_9_l_door` | Door · Door, 1.1 m · Door frame, 1.1 m | 3 | in some copies |
| `int_grg_9_fridge` | Fridge | 2 |  |
| `int_grg_9_skirting_01` | Skirting boards 1 | 1 | in some copies |
| `0x0873628C` | Charging point, house | 1 |  |
| `int_grg_9_alarm` | Alarm | 1 | in some copies |
| `int_grg_9_epoxy_01` | Resin floor 1 | 1 | in some copies |
| `0x18F74C77` | Cap | 1 | in some copies |
| `0x36F56220` | Cap | 1 | in some copies |
| `int_grg_9_skirting_01_capl` | Skirting board | 1 | in some copies |
| `int_grg_9_epoxy_decals` | Resin floor, marks | 1 | yes |
| `int_grg_9_skirting_02` | Skirting boards 2 | 1 | in some copies |
| `0xABE32BCC` | Nothing to see | 1 | in some copies |
| `int_grg_9_vent_exposed` | Vent, bare | 1 | in some copies |
| `0xDDD2A57D` | Garage | 1 |  |
| `0xE396DD95` | Gun case | 1 |  |
| `int_grg_9_skirting_01_capr` | Skirting board | 1 | in some copies |

## Garage, ground floor: `LO_INT103_GRG_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xECF1B89F` | Debris | 5 |  |

## Garage, ground floor: `NB_LEL05_GRG_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC89F1DD3` | Mug, US flag · Coaster, bar | 2 | yes |

## Gator Shack, café or deli, ground floor: `INT_DEL_24_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Gellhorn Outfitters, gun shop, ground floor: `TW10_09B_GUN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Gun shop, wall, target · Rifle, assault rifle · Shotgun | 103 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Till | 51 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 29 |  |
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 16 | yes |
| `0x2EF74352` | T-shirt, round neck, on a hanger | 3 | yes |
| `0x6363DFC6` | T-shirt, round neck, on a hanger | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Gemini Tower, apartment building: `NM33_APH_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Gibson Brothers Bank, ground floor: `TW4_19_BNK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |

## Gifts A GoGo, clothes shop, ground floor: `SB15_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Bin, masks · Stand, glass · T-shirt, round neck, on a hanger, souvenir | 24 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 12 |  |

## Globe Oil + Hucks, petrol station, ground floor: `FH_SHL01_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 7 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Globe Oil + Randy's, petrol station, ground floor: `TW7_19_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Globe Oil, petrol station, ground floor: `NM36_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Globe Oil, petrol station, ground floor: `TW2_11_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |

## Goliath Global, utility room, ground floor: `MA_SQR03_UTL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x5DE0D0AA` | Stepladder · Work light · Cardboard box | 97 |  |
| `set_ma_sqr03_ult1b_default` | Filter, bags · Stepladder · Generator | 11 | yes |
| `0x174C4F14` | Table, metal · Chair, metal · TV | 8 |  |
| `0x7DFF7354` | Table, metal · Chair, metal · TV | 6 |  |

## Grand Majestic, apartment building, ground floor: `DS13_APH_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Grassrivers Center, café or deli, ground floor: `TR_SBY01_DEL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_08` | Things on a table 8 | 7 | yes |
| `set_table_clutter_03` | Things on a table 3 | 7 | yes |
| `set_table_clutter_01` | Things on a table 1 | 6 | yes |
| `set_table_clutter_09` | Things on a table 9 | 5 | yes |
| `0xA1D029DD` | Bag, commercial, first aid kit · Pills, commercial, bottle | 3 |  |
| `set_table_clutter_06` | Things on a table 6 | 3 | yes |
| `set_table_clutter_10` | Things on a table 10 | 2 | yes |
| `set_table_clutter_05` | Things on a table 5 | 2 | yes |
| `set_table_clutter_07` | Things on a table 7 | 2 | yes |
| `set_table_clutter_02` | Things on a table 2 | 2 | yes |
| `set_table_clutter_04` | Things on a table 4 | 1 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Grayson Motel: `FH_SHL05_MOT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAC0278A6` | Laundry, blocked passage · Stepladder · Toolbox | 5 |  |
| `set_rubble` | Rubble | 4 |  |
| `set_intact` | Intact | 3 | yes |
| `0x3560A399` | Door, open · Laundry, hatch | 2 |  |
| `0xD0D2DAC8` | Commercial · Laundry, hatch | 2 |  |
| `0x9B086D04` | Meth, door, hatch | 1 | yes |
| `0xB5AA455E` | Meth, door, hatch | 1 |  |

## Griffin Range, gun shop, ground floor: `ID24_GUN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 61 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Ammunition, row | 21 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 14 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |
| `0xB8CF488E` | Nothing to see | 0 | yes |

## Gun workshop, ground floor: `ID23D_ARM_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `id23d_arm_1_explosion` | Explosion | 29 | yes |
| `id23d_arm_1_clean` | Clean | 18 |  |

## Guns Aplenty!, gun shop, ground floor: `TW7_19_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Shotgun · Rifle, sniper rifle · Slats, bracket | 28 | yes |
| `0xB8CF488E` | Rifle, sniper rifle | 14 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 8 |  |
| `0x17D04B4B` | Gun locker · Display, scarves, tray | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## H J Edwards Airport, hangar: `TR_MARI02_HNG_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xEF5F8DB4` | Nothing to see | 0 |  |

## H. S. Legal Services, law firm: `SN31_LAW_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Hair By Clair, hair salon, ground floor: `TW4_25_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 4 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## Hamlet Pawn Shop, ground floor: `TW2_24_PWN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 38 | yes |
| `retail_display_partial` | Display cases, half empty | 17 |  |
| `retail_display_robbed` | Display cases, robbed | 5 |  |

## Hamlet Police Dept., police station: `TW2_20_POL_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAF721E9A` | Common room, damaged · Desk, wood · Office desk | 367 |  |
| `commonarea_default` | Shared rooms, as usual | 296 | yes |
| `0x5E32CE2B` | Common room, bench · Fire alarm, control · Safety switch box | 96 | yes |
| `armory_damaged` | Armoury, damaged | 81 |  |
| `armory_default` | Armoury, intact | 79 | yes |
| `0xD1D79905` | Sofa · Office desk · Cabinet, display | 74 | yes |
| `0x130EABAA` | Sofa · Office desk · Cabinet, display | 71 |  |
| `0x7D82C795` | Sofa · Cabinet, shop · Cardboard box, pile | 68 |  |
| `0x406A1626` | Generator · Trolley · Locker | 30 |  |
| `0xA5E84E3E` | Generator · Trolley · Locker | 30 | yes |
| `0x8955952E` | Ammunition · Body armour · Gun, stand | 17 | yes |
| `0xE685E87D` | TV · Light panel · Security camera | 13 | yes |
| `0x606CB98E` | Photocopier · Office chair · Bin | 10 |  |
| `0xD64A0771` | Reception, damaged · Office desk · Cabinet, display | 8 |  |
| `sallyportm_damage` | Security door, damaged | 4 |  |
| `0x075147FB` | Photocopier · Bin | 2 | yes |
| `0x7646ABE3` | Photocopier · Bin | 2 |  |
| `0xA31AFA87` | Locker | 2 |  |
| `0xCB70724E` | Locker | 2 | yes |
| `sallyportm_default` | Security door | 1 | yes |

## Hamlet Storage, warehouse, ground floor: `TW2_24_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC7FFD06D` | Blood, 0.7 m | 2 |  |

## Hamlet Thrift, clothes shop, ground floor: `TW2_21_CLT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 63 |  |
| `0x6363DFC6` | T-shirt, cropped, on a hanger · Trousers, jeans, on a hanger · Shirt, casual, on a hanger | 28 | yes |
| `0x17D04B4B` | Tops, mix, on a hanger · Jacket, trucker cap, on a hanger · Display, bracelet, stand | 26 | yes |
| `0x2EF74352` | Tops, mix, on a hanger · Shirt, casual, on a hanger · Shirt, casual, mix, on a hanger | 21 | yes |

## Hamlet Traders, gun shop, ground floor: `TW2_05_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Shotgun, short | 66 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Hangar, ground floor: `INT_HNG_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_hng_2_dressing_03` | Furniture and objects 3 | 68 | in some copies |
| `set_int_hng_2_dressing_02` | Furniture and objects 2 | 49 | in some copies |
| `set_int_hng_2_dressing_01` | Furniture and objects 1 | 30 | in some copies |
| `set_int_hng_2_lighting_off` | Lighting, off | 15 | in some copies |
| `set_int_hng_2_lighting_on` | Lighting, on | 12 | in some copies |
| `hng_2_plug_1` | Socket 1 | 4 | in some copies |
| `0xA64DC53A` | First aid kit · Jar · Spanner | 4 | in some copies |
| `0xCD768B92` | Toolbox · Bag, commercial, first aid kit · Hammer | 4 | in some copies |
| `0xF1D4ECFB` | First aid kit · Beer, Logger, pack · Hammer | 4 | in some copies |
| `hng_2_plug_2` | Socket 2 | 2 | in some copies |
| `set_int_hng_2_floor_2` | Floor 2 | 2 | in some copies |
| `0x5FE07ECF` | Sign, exit | 1 | in some copies |
| `set_int_hng_2_ceiling_1` | Ceiling 1 | 1 | in some copies |
| `set_int_hng_2_floor_1` | Floor 1 | 1 | in some copies |
| `0xD50D84BC` | Sign, exit | 1 | in some copies |
| `set_int_hng_2_ceiling_2` | Ceiling 2 | 1 | in some copies |

## Hank's Waffles, fast food, ground floor: `TW10_08E_FFD_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x753BC770` | Water cooler · First aid kit · Cigarettes, Redwood | 4 | yes |
| `set_table_clutter_09` | Things on a table 9 | 3 | yes |
| `set_table_clutter_08` | Things on a table 8 | 3 | yes |
| `set_table_clutter_07` | Things on a table 7 | 3 | yes |
| `set_table_clutter_02` | Things on a table 2 | 3 | yes |
| `set_table_clutter_05` | Things on a table 5 | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 2 | yes |
| `set_table_clutter_10` | Things on a table 10 | 1 | yes |
| `set_table_clutter_04` | Things on a table 4 | 1 | yes |
| `set_table_clutter_01` | Things on a table 1 | 1 | yes |
| `set_table_clutter_06` | Things on a table 6 | 1 | yes |
| `set_table_clutter_11` | Things on a table 11 | 1 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Harrelson Building, offices: `DN06_OFF_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Harrison Harbor, apartment building: `SB25_APH_2_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Haymarket, apartment building: `SB07_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC37B67C9` | Barrier, no entry · Balloon, display · Vest, safety | 4 |  |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Heath, roof access, ground floor: `DN26_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## High Tide Hotel, apartment building, ground floor: `NB13B_APT_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x3602EA5F` | Luggage · Cigarettes, Redwood · Cash, commercial | 3 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Hog Stars, offices, ground floor: `TW3_23_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw3_23_off_1_com_cash` | Cash | 8 | yes |
| `tw3_23_off_1_com_drugs` | Drugs | 4 | yes |
| `tw3_23_off_1_ammo` | Ammunition | 4 | yes |
| `tw3_23_off_1_com_drugs_low` | Drugs, a little | 1 |  |
| `tw3_23_off_1_com_cash_low` | Cash, a little | 1 |  |
| `0xEAE17A2A` | Cigarettes, Redwood | 1 | yes |
| `0x78FE638A` | Nothing to see | 0 | yes |

## Hornback Farm, mobile home, ground floor: `MA_MAR05_TRL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x5A384603` | Fuel can · Ammo box, shotgun · Pile of cash, commercial | 5 | yes |

## Hospital, ground floor: `SN34_HSP_1_GFC_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xA0231C09` | Clutter · Trolley, medical · Stand | 32 |  |
| `0xACB2249F` | Garage, repair · Lobby, repair · Stepladder | 25 |  |
| `0x3D6672FB` | Bag, commercial, first aid kit · Bag, commercial, trauma kit · Injector pen, box | 24 | yes |
| `0x70ABA7C3` | Trolley, cage · Trolley, flatbed · Truck, sack | 16 |  |
| `set_default_stage` | Usual step | 12 | yes |
| `0xBD021221` | Trolley, medical · Stand · Cart, medical | 7 | yes |
| `0x24381798` | Pills, commercial, bottle | 2 |  |
| `0x8B5C378C` | Garage, police, tape | 1 |  |

## Hotel Sapphire, apartment building: `NB23_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x29359367` | Dining table · Sign, Hollow Earth, book · Chair, wood | 34 |  |
| `0x0F01F921` | Dining table · Chair, wood · Table lamp, lampshade | 19 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## House, ground floor: `INT_HSE_10_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x2AF564E5` | Photos · Kitchen and living room · Metal shelf, wire | 282 |  |
| `int_hse_10_art_studio_1` | Artist's studio 1 | 274 | in some copies |
| `0xC1EA589D` | Kitchen and living room, cannabis · Cannabis · Bathroom, house, cannabis | 170 | in some copies |
| `0xE8C7CD48` | Rack · Garden ornament, flamingo · Laundry basket | 165 |  |
| `int_hse_10_beach_1` | Beach style 1 | 121 | in some copies |
| `0x35F3F391` | Sofa · Potted plant, parlour palm · Fridge | 66 |  |
| `int_hse_10_renovation_1` | Works 1 | 55 | in some copies |
| `0xDFE14EC7` | Clutter, boxes · Cardboard box, pile · Cardboard box, Big House, stack | 42 | in some copies |
| `0xE652AA26` | Kitchen and living room · Sofa · Double bed | 40 | in some copies |
| `0x6F28399C` | Backpack · Beer, Barracho, pack · Bowl, fruit | 11 | in some copies |
| `0x7AA45A39` | Ceiling fan with light · Chandelier, close to the ceiling · Vanity unit | 11 | yes |
| `0x099C32FF` | Backpack · Bowl, fruit · Wallet | 10 | in some copies |
| `0x9091EF7B` | Backpack · Beer, Lavazas, pack · Bowl, fruit | 10 | in some copies |
| `0xEC35C714` | Console table · Shelf, bamboo · Chest of drawers | 9 | in some copies |
| `0x52D7A86E` | Backpack · Toolbox · Beer, Lavazas, pack | 7 | in some copies |
| `0xB4878D8E` | Backpack · Beer, Barracho, pack · Bag, commercial, first aid kit | 7 | in some copies |
| `0xE44B6C15` | Floor lamp, lampshade · Table lamp, urn · Candle, glass, lantern | 7 | in some copies |
| `int_hse_10_tnt_walls_1` | Walls 1, colour to choose | 6 | yes |
| `int_hse_10_tnt_floors_1` | Floors 1, colour to choose | 6 | yes |
| `0x3B96C4C5` | Chest of drawers | 5 | in some copies |
| `0x6954A040` | Dining table · Chair, wood | 5 | in some copies |
| `0x96E6554E` | Work light | 5 | in some copies |
| `0x901F0EE8` | Sofa · Stool | 4 | in some copies |
| `0xA297DBA2` | Bathroom, curtains · Curtains · Bath mat | 4 | in some copies |
| `0xD6D21C4D` | Wicker chair | 4 | in some copies |
| `0x485E5E50` | Cabinet, display · TV, stand · Coffee table | 3 | in some copies |
| `0x9DD5AA55` | Dining table · Vase, bamboo | 2 | in some copies |
| `0xC197F1D9` | Bed · Single bed | 2 | in some copies |
| `int_hse_10_tnt_carpet_1` | Carpet 1, colour to choose | 1 | in some copies |
| `int_hse_10_tnt_carpet_2` | Carpet 2, colour to choose | 1 | in some copies |
| `0x2FBE1B72` | Desk lamp | 1 | in some copies |
| `0x6FF2A270` | Notepad | 1 |  |
| `int_hse_10_tnt_counters_1` | Counters 1, colour to choose | 1 | yes |
| `int_hse_10_tnt_cabinets_1` | Cabinets 1, colour to choose | 1 | yes |

## House, ground floor: `INT_HSE_14_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6A067574` | Skirting board, bedroom · Brand sign, bedroom · Double bed | 111 | yes |
| `0x0C3F9809` | Bedroom · Door, 1.1 m · Door frame, 1.1 m | 7 |  |

## House, ground floor: `INT_HSE_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAFEFBEFD` | Living room, dog, clutter · Cable, living room, beach · Single bed | 356 | in some copies |
| `0x96C9FB79` | Cable, living room, beach · Single bed · Potted plant, bird of paradise, medium | 341 | in some copies |
| `0xAB4C38B5` | Double bed · Single bed · Sofa | 280 | in some copies |
| `set_int_hse_1_family` | Family | 280 |  |
| `0x1FF99070` | Bar, display, spirits · Clutter, bags, hanging · Bin bag | 275 | in some copies |
| `0x5B21780B` | Double bed · Single bed · Sofa | 253 | in some copies |
| `0x635CA98F` | Sofa · Rubbish, mattress, single · Dining table | 234 | in some copies |
| `0x78DE6A37` | Sofa · Table, dinner · Wall shelf | 204 | in some copies |
| `set_int_hse_1_party_mess_1` | After the party 1 | 198 | in some copies |
| `set_int_hse_1_traditional_01` | Traditional style 1 | 152 | in some copies |
| `0xB75825BC` | Living room, clutter · Balloon, display · Broom | 138 | in some copies |
| `0x7797E559` | Double bed · Armchair · Stand | 130 | in some copies |
| `0xA9D5A0EC` | Bar, display, spirits · Rubbish, beer, pack · Spirits, row | 127 | in some copies |
| `set_int_hse_1_robbery_1` | Robbery 1 | 124 |  |
| `0xD991AE64` | Photo, bedroom · Cable, living room, to let · Dining table | 109 | in some copies |
| `0xB7C06033` | Double bed · Armchair · Chest of drawers | 99 | in some copies |
| `0x4B232BB7` | Luggage · Clutter · Fan, tower | 65 | in some copies |
| `0x5FB62A96` | Desk, metal · Chest of drawers · Shelf, unit | 61 | in some copies |
| `set_int_hse_1_shrine` | Shrine | 50 | in some copies |
| `set_int_hse_1_beach_2` | Beach style 2 | 49 | in some copies |
| `set_int_hse_1_beach_1` | Beach style 1 | 42 | in some copies |
| `0x0E08685A` | Wall art · Crisps, Manman · Soda, Médaillon, bottle | 39 | in some copies |
| `0x3C5B8E28` | Double bed · Single bed · Dining table | 37 | in some copies |
| `set_int_hse_1_wear` | Worn | 37 | in some copies |
| `set_int_hse_1_low_1` | Poor version 1 | 36 | in some copies |
| `set_int_hse_1_low_2` | Poor version 2 | 36 | in some copies |
| `0x1BDD7378` | Blood · Blood, house · Tape, police | 18 | in some copies |
| `0x13059ECB` | Cocaine, small bags · Medicine, bottle · Cocaine, spoon | 13 | in some copies |
| `0x17B61B59` | Ceiling fan with light · Chandelier · Floor lamp | 13 | in some copies |
| `0x375BE456` | Ceiling fan with light · Chandelier · Floor lamp | 13 |  |
| `set_int_hse_1_curtain_4` | Curtain 4 | 13 | in some copies |
| `0x139A3B72` | Ceiling fan with light · Chandelier · Vanity unit | 11 | in some copies |
| `0x875ED5A0` | Beer, Lavazas, pack · Bowl, fruit · Crisps, bag | 11 | in some copies |
| `0x3BD9A2DE` | Bowl, fruit · Safe, small, keypad · Bag, commercial, trauma kit | 10 | in some copies |
| `0xA5D816E6` | Beer, Lavazas, pack · Crisps, Flaming-Os · Drugs, commercial, cocaine, wrapped | 10 | in some copies |
| `0x4CD0DEBD` | Toolbox · Bowl, fruit · Bag, commercial, first aid kit | 9 | in some copies |
| `0x56E8027C` | Photo, house · Picture frame · Painting, low | 9 | in some copies |
| `set_int_hse_1_curtain_2` | Curtain 2 | 9 | in some copies |
| `0x80474B60` | Bowl, fruit · Bag, groceries, empty · Drugs, commercial, wrapped | 8 | in some copies |
| `0xE597483B` | Lockbox · Beer, Barracho, pack · Drugs, commercial, cannabis, wrapped | 8 | in some copies |
| `set_int_hse_1_curtain_1` | Curtain 1 | 7 | in some copies |
| `0x124BE102` | Bag, groceries, empty · Beer, Barracho, pack · Bowl, fruit | 7 | in some copies |
| `set_int_hse_1_tnt_walls_1` | Walls 1, colour to choose | 7 | yes |
| `0x70473DEE` | Beer, Barracho, pack · Crisps, Flaming-Os · Knife, fillet | 7 | in some copies |
| `0xA2B117EC` | Floor lamp, lampshade · Table lamp, urn · Wall light, shade | 7 | in some copies |
| `0x4EFE1F6F` | Living room, house, floor, pattern · Floor, house, kitchen, pattern · Hall, house, floor, pattern | 6 | in some copies |
| `set_int_hse_1_tnt_trim_1` | Trims 1, colour to choose | 6 | yes |
| `set_int_hse_1_ceiling_1` | Ceiling 1 | 6 | in some copies |
| `0xC33568EC` | Toolbox · Jar · Wallet | 6 | in some copies |
| `set_int_hse_1_tnt_floor_1` | Floor 1, colour to choose | 6 | in some copies |
| `0xE1D52B77` | Living room, ceiling · Ceiling, kitchen · Ceiling | 6 | in some copies |
| `0x693AA187` | Floor lamp · Table lamp, urn · Candle, glass, lantern | 5 | in some copies |
| `0xD44E4789` | Floor lamp, lampshade · Table lamp, urn · Table lamp, lampshade | 5 | in some copies |
| `0x8796002C` | To let · Hammer · Cigarettes, Redwood | 4 | in some copies |
| `0x9190F369` | Floor lamp · Table lamp, urn | 4 | in some copies |
| `0xEB7896D9` | Book, conspiracy · Mug, alien · Sign, alien | 4 | in some copies |
| `0x2CC3D61C` | Clutter, bedroom | 3 | in some copies |
| `0x2A26082E` | Floor lamp · Table lamp, lampshade | 2 | in some copies |
| `0x64C02733` | Photo, house | 2 | in some copies |
| `set_int_hse_1_curtain_3` | Curtain 3 | 2 | in some copies |
| `0x824C2114` | Puzzle piece, mermaid | 2 | in some copies |
| `set_int_hse_1_hollow` | Hollow Earth believer | 2 | in some copies |
| `0xA3F2ABDE` | Blood, cloth · Tape, police, cloth | 2 |  |
| `0x18E4143E` | Tile, bathroom | 1 | yes |
| `0x2B246376` | Living room | 1 | in some copies |
| `int_hse_1_tv_on` | Television, on | 1 | in some copies |
| `0x66B584C1` | Wall, bathroom | 1 | yes |
| `int_hse_1_tv_off` | Television, off | 1 | in some copies |
| `set_int_hse_1_carpet` | Carpet | 1 | in some copies |
| `set_int_hse_1_toilet` | Toilet | 1 | in some copies |
| `set_int_hse_1_tnt_cabinet_1` | Cabinet 1, colour to choose | 1 | yes |
| `set_int_hse_1_tnt_counter_1` | Counter 1, colour to choose | 1 | yes |

## House, ground floor: `INT_HSE_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x7CA74B58` | Living room, dirty skirting board · Dining room, dirty skirting board · Dirty skirting board, bedroom | 579 | in some copies |
| `0x0A20AD74` | Living room, wall, run-down · Living room, dirty skirting board · Dining room, wall, run-down | 301 | in some copies |
| `0x5DEB276A` | Living room, wall · Living room, dirty skirting board · Dining room, wall | 272 | in some copies |
| `set_int_hse_2_poor_tnt_1` | Poor version 1, colour to choose | 267 | in some copies |
| `0x3F2BFE2A` | Living room, wall · Living room, skirting board · Dining room, wall | 241 | in some copies |
| `0x85948B60` | Living room, dirty skirting board · Living room, gang · Dining room, dirty skirting board | 238 | in some copies |
| `0xB82525C1` | Living room, wall · Living room, skirting board · Dining room, wall | 213 | in some copies |
| `set_int_hse_2_beach_tnt_3` | Beach style 3, colour to choose | 211 | in some copies |
| `set_int_hse_2_guardia` | Home of the Guardia family | 193 | in some copies |
| `0xD6ADE487` | Living room, dirty skirting board · Dining room, dirty skirting board · Dirty skirting board, bedroom | 187 |  |
| `0xFA13D11A` | Living room, skirting board · Dining room, skirting board · Skirting board, bedroom | 133 |  |
| `0xB6CE4A90` | Living room, skirting board · Dining room, skirting board · Skirting board, bedroom | 126 |  |
| `set_int_hse_2_renovation_tnt_1` | Works 1, colour to choose | 125 | in some copies |
| `0x3E3B9913` | Worktop, laundry · Washing machine · Cooker | 50 | in some copies |
| `set_int_hse_2_wall_tnt_1` | Wall 1, colour to choose | 25 | in some copies |
| `0xF0E2A0F9` | Studio, softbox · Ceiling fan with light · Floor lamp, lampshade | 12 | in some copies |
| `0x15BFF420` | Ceiling fan with light · Hanging lamp, shade · Flush light, bowl | 8 | in some copies |
| `0x2D142820` | Beer, Barracho, pack · Bowl, fruit · Bag, commercial, first aid kit | 8 | in some copies |
| `0xC6597EBF` | Ceiling fan with light · Hanging lamp, shade · Flush light, bowl | 8 | in some copies |
| `0xF5A2C4BB` | Minibar · Crate, beer, Barracho · Safe, small, key lock | 7 | in some copies |
| `set_int_hse_2_fracking` | Damage from gas drilling | 6 | in some copies |
| `0x6752B613` | Cardboard box, pile · Bag, commercial, first aid kit · Hammer | 6 | in some copies |
| `0x8E7D2C0D` | Beer, Logger, pack · Bag, commercial, trauma kit · Drugs, commercial, cannabis, wrapped | 6 | in some copies |
| `0x99DB896B` | Golf, bag · Towel, pile · Shelf, glass | 6 | in some copies |
| `0xC38B5A16` | Living room, damaged wood · Damaged wood, kitchen · Damaged wood | 6 | in some copies |
| `0xC3FE5D83` | To let · Luggage · Bowl, fruit | 6 | in some copies |
| `0xD5F4FEE9` | Living room, damaged wood · Damaged wood, kitchen · Damaged wood | 6 | in some copies |
| `0x8CA4C92D` | Bath, cabinet · Crate, beer, Pißwasser · Bag, commercial, first aid kit | 5 | in some copies |
| `0xA92135F0` | Floor lamp, lampshade · Desk lamp · Candle, glass, lantern | 5 | in some copies |
| `0x05205348` | Beer, Lavazas, pack · Poster, comic · Bag, commercial, first aid kit | 4 | in some copies |
| `0x7840C38C` | Work light | 4 | in some copies |
| `int_hse_2_gfa_com_cash` | Cash | 3 | in some copies |
| `0x758F1C5E` | Table lamp, urn · Table lamp, lampshade | 3 | in some copies |
| `0x9DA099A5` | Gas tank · Rubbish, beer, pack · Smartphone | 3 | in some copies |
| `0xA3CD0CF1` | Floor lamp, lampshade · Desk lamp · Table lamp, lampshade | 3 | in some copies |
| `0xBB7383B1` | Crate, beer, Patriot · Cigarettes, Redwood · Cigarettes, Sphynx | 3 | in some copies |
| `0xE8B1278C` | Table lamp, urn | 3 |  |
| `set_int_hse_2_carpet_tnt_1` | Carpet 1, colour to choose | 1 | in some copies |
| `0xF6D0A78A` | Light | 1 | in some copies |
| `0xF7D5DA07` | Nothing to see | 0 |  |

## House, ground floor: `INT_HSE_3_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_hse_3_tw4_12` | Wall, luxury · End · Garage, wall, luxury | 361 | in some copies |
| `0xD302793C` | Counter, kitchen · Cupboard, open · Double bed | 286 | in some copies |
| `0xF30EB770` | Counter, kitchen · Storage, shelf · Fridge | 231 | in some copies |
| `0x37FCC157` | Counter, kitchen · Curtain · Clutter | 230 | in some copies |
| `0xCD9C04D3` | Fridge · Potted plant, succulent, large · Console table | 177 |  |
| `0x41F33FBC` | Counter, kitchen · Cupboard, open · Double bed | 85 | in some copies |
| `0x771A2A09` | Counter, kitchen · Curtain · Double bed | 79 |  |
| `0x8AB666BD` | Clutter, boxes · Dog · Storage, shelf | 68 |  |
| `set_int_hse_3_default_details_1` | Details, as usual 1 | 46 | in some copies |
| `0x8BFD940F` | Vape box, pallet, Cellerica · Vape, Cellerica · Vape box, Cellerica | 45 | in some copies |
| `set_int_hse_3_lighting_default` | Lighting, as usual | 42 | in some copies |
| `0xAB1E8FC2` | Vape, Cellerica · Vape box, Cellerica | 40 | in some copies |
| `0xEB94E33C` | Tray · Cup, stand · Cable | 12 | in some copies |
| `set_int_hse_3_wall_tint_1` | Wall 1, colour to choose | 9 | in some copies |
| `0x433FEF4A` | Potted plant, bird of paradise · Potted plant, peace lily · Potted plant, bouquet | 8 | in some copies |
| `0x90DAA347` | Rug · Carpet runner · Living room, kitchen, grey | 7 | in some copies |
| `0x6C348FF3` | Microwave · Pot · Utensils, holder | 6 | in some copies |
| `0xA33047F2` | Living room, kitchen, rug · Rug · Mat, entrance | 6 | in some copies |
| `0x911F6D42` | Living room, kitchen, carpet, blue · Rug · Carpet | 5 |  |
| `0x11E8EAEA` | Crate, beer, Pißwasser · Jar · Cigar box, Macizo | 4 | in some copies |
| `0x4B17FFDF` | Jar · Cash, commercial, envelope · Cigarettes, Redwood | 4 | in some copies |
| `0x2D05B68C` | Shopping bag · Cushion | 3 | in some copies |
| `0xB8EFD9FA` | Mug, Hollow Earth · Book to read, Hollow Earth | 3 |  |
| `0x2E33EBC5` | Drugs, commercial, mushrooms, wrapped · Drugs, commercial, wrapped | 2 | in some copies |
| `0x3BF711EA` | Nothing to see | 0 | in some copies |

## House, ground floor: `INT_HSE_4_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xE0623A62` | Wall · Skirting board · Party | 540 | in some copies |
| `0x52CD3F11` | Wall · Skirting board · Hall, wall | 407 |  |
| `0x4173DB58` | Wall · Skirting board · Cornice | 406 |  |
| `0xD0993895` | Double bed · Sofa · Cabinet, display | 374 |  |
| `0x995A3957` | Wall · Skirting board · Ceiling, beams | 349 | in some copies |
| `0x878EAA5B` | Wall · Skirting board · Ceiling, beams | 342 | in some copies |
| `0xBF19A1C6` | Wall · Skirting board · Cornice | 276 | in some copies |
| `set_int_hse_4_party_mess_1` | After the party 1 | 265 | in some copies |
| `set_int_hse_4_disgusting_1` | Disgusting 1 | 251 | in some copies |
| `set_int_hse_4_party_mess_2` | After the party 2 | 248 |  |
| `set_int_hse_4_beach_2` | Beach style 2 | 237 | in some copies |
| `0x8D777D0E` | Bed · Double bed · Cabinet, display | 213 | in some copies |
| `set_int_hse_4_swinger_01` | Swingers 1 | 171 |  |
| `0x66AE8FC7` | Wall · Skirting board · Ceiling, beams | 163 |  |
| `0xC8E5CA74` | Coat rack · Plastic table, folding · Drawer, plastic | 161 | in some copies |
| `0xDB5B425F` | Renovation · Hall, renovation · Shelf, tarp over goods | 138 | in some copies |
| `set_int_hse_4_beach_1` | Beach style 1 | 135 | in some copies |
| `set_int_hse_4_renovation_1` | Works 1 | 111 | in some copies |
| `set_int_hse_4_beach_3` | Beach style 3 | 104 | in some copies |
| `set_int_hse_4_dog_1` | Dog's things 1 | 57 |  |
| `0xB753449F` | Coat rack · Chest of drawers · Luggage | 55 | in some copies |
| `0x4F1E8965` | Food box, pizza · Crisps, Manman · Crisps | 23 |  |
| `0x4339AF1F` | Ceiling fan with light · Floor lamp, lampshade · Hanging lamp, shade | 17 | in some copies |
| `0x52908E92` | Ceiling fan with light · Floor lamp, lampshade · Hanging lamp, shade | 17 |  |
| `0xC1AAE1BB` | Ceiling fan with light · Floor lamp, lampshade · Hanging lamp, shade | 17 | in some copies |
| `0x9730F3F0` | National flag · Election sign, Henshaw · Election sign, Krever | 14 |  |
| `0x92C2C1BE` | Dining table · Console table · Coffee table | 12 | in some copies |
| `0xC4F89137` | Bag, groceries, empty · Lockbox · Beer, Barracho, pack | 12 | in some copies |
| `0x59C11F59` | Work light · Ceiling fan with light · Flush light, bowl | 11 | in some copies |
| `0x04F2BC35` | Ceiling fan with light · Fluorescent work light · Flush light, bowl | 10 |  |
| `0x5C64E7C0` | Beer, Logger, pack · Bowl, fruit · Injector pen | 9 |  |
| `0x80BEF27D` | Bag, groceries, empty · Lockbox · Beer, Barracho, pack | 9 | in some copies |
| `0xEE4DCED3` | Golf, bag · Bowl, fruit · Beer, Logger, pack | 9 | in some copies |
| `set_int_hse_4_wall_tint_1` | Wall 1, colour to choose | 8 | in some copies |
| `0xA3CF02EB` | Beer, Barracho, pack · Beer, Logger, pack · Bag, commercial, first aid kit | 8 | in some copies |
| `0x0B5124E0` | Golf, bag · Bath, cabinet · Crate, beer, Patriot | 6 |  |
| `0x5453C4C4` | Bowl, fruit · Beer, Patriot, pack · Hammer | 6 | in some copies |
| `0xD1AB2EAF` | Bowl, fruit · Beer, Logger, pack · Drugs, commercial, wrapped | 6 |  |
| `set_int_hse_4_cracks_var_2` | Cracks, variant 2 | 4 | in some copies |
| `set_int_hse_4_ky_40` | Clutter · Toy · Toy, egg | 4 | in some copies |
| `0x8877AD28` | Sofa · Cushion | 4 | in some copies |
| `set_int_hse_4_cracks_01` | Cracks 1 | 4 | in some copies |
| `set_int_hse_4_hollowearth` | Hollow Earth believers | 3 | in some copies |
| `set_int_hse_4_coving_tint_1` | Coving 1, colour to choose | 3 | in some copies |
| `set_int_hse_4_baseboard_tint_1` | Skirting boards 1, colour to choose | 3 | in some copies |
| `0xBEFA7B86` | Cool box · Hammer · Cigarettes, Redwood | 3 | in some copies |
| `set_int_hse_4_floor_tint_1` | Floor 1, colour to choose | 3 | in some copies |
| `0x29641D86` | Puzzle piece, mermaid | 2 | in some copies |
| `set_int_hse_4_cabinet_tint_1` | Cabinet 1, colour to choose | 2 | in some copies |
| `0x6AD0A14D` | Paint | 2 | in some copies |
| `0xC3D9C24E` | Puzzle piece, alligator · Puzzle piece, mermaid | 2 |  |
| `set_int_hse_4_curtain_tint_1` | Curtain 1, colour to choose | 2 | in some copies |
| `0xE53456BF` | Trophy, fish · Wall art | 2 | in some copies |
| `0x26C60F15` | TV | 1 |  |
| `set_int_hse_4_safe_2` | Safe 2 | 1 | in some copies |
| `set_int_hse_4_safe_1` | Safe 1 | 1 |  |
| `0x42B5D783` | TV | 1 | in some copies |
| `set_int_hse_4_blinds_tint_1` | Blinds 1, colour to choose | 1 |  |
| `0x4B00E3B5` | Details | 1 | in some copies |
| `0x9025EB76` | Brand sign, Henshaw | 1 |  |
| `0x9AA9EB16` | Bathtub | 1 | in some copies |
| `set_int_hse_4_beam_tint_1` | Beams 1, colour to choose | 1 | in some copies |
| `0xB6C44FDE` | Cornice | 1 |  |
| `set_int_hse_4_socket_02` | Socket 2 | 1 | in some copies |
| `set_int_hse_4_pipes_01` | Pipes 1 | 1 |  |
| `0xD48991FF` | Wall | 1 | in some copies |
| `set_int_hse_4_socket_01` | Socket 1 | 1 | in some copies |

## House, ground floor: `INT_HSE_5_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x587F99AB` | Wall · Skirting board · Cables, lamp | 519 | in some copies |
| `0x1B4799A3` | Wall · Skirting board · Cables, lamp | 515 | in some copies |
| `0xCBA84001` | Cables, lamp · Blinds · Curtains | 495 |  |
| `0x004DD273` | Cables, lamp · Gang, frames · Curtains | 440 |  |
| `0x25E91264` | Wall · Skirting board · Cables, lamp | 402 | in some copies |
| `0xC69EE284` | Wall · Skirting board · Virtual reality session | 395 |  |
| `0x6E8EFB75` | Cables, lamp · Blinds · Double bed | 331 |  |
| `int_hse_5_gfa_ie_vrsession` | Virtual reality session | 330 |  |
| `0xE6C5660A` | Shelving · Tubes · Cables | 215 | in some copies |
| `0x2ED7FB35` | Wall · Skirting board · Cables, lamp | 186 |  |
| `0x5A1786DA` | Wall · Skirting board · Cables, lamp | 186 |  |
| `0xCA6E92BB` | Wall · Skirting board · Cables, lamp | 186 |  |
| `set_int_hse_5_renovation_1` | Works 1 | 116 |  |
| `0x217743AC` | Wall · Skirting board · Bedroom | 82 |  |
| `0x7D8D30EC` | Cables, lamp · Single bed · Fridge | 75 |  |
| `set_int_hse_5_tied_up` | Someone tied up | 59 |  |
| `0x361AA8AE` | Floor lamp · Ceiling fan with light · Floor lamp, lampshade | 50 | in some copies |
| `0x70C09753` | Cables, lamp · Double bed · Fridge | 50 | in some copies |
| `0xCA4062EA` | Dining table · Shelf · Coffee table | 39 | in some copies |
| `0x50C40E23` | Ceiling fan with light · Vanity unit · Flush light, bowl | 31 | in some copies |
| `0xA6DE2B54` | Cabinet, display · Sofa · Dining table | 20 |  |
| `0x72B1D102` | Sofa · Console table · Counter | 10 | in some copies |
| `0xF3DBB4B8` | Workbench · Work light · Utility light, LED | 9 | in some copies |
| `int_hse_5_tnt_baseboard_1` | Skirting boards 1, colour to choose | 8 | in some copies |
| `int_hse_5_tnt_walls_1` | Walls 1, colour to choose | 8 | in some copies |
| `0xC9F61D71` | Bowl, fruit · Plate, fruit · Crisps | 8 |  |
| `int_hse_5_tnt_floor_1` | Floor 1, colour to choose | 7 | in some copies |
| `int_hse_5_tnt_blinds_1` | Blinds 1, colour to choose | 6 | in some copies |
| `0x0C53A1DC` | Floor lamp · Floor lamp, lampshade · Table lamp, urn | 5 | in some copies |
| `0x1F426CE6` | Dining table · Chair, wood | 5 |  |
| `0x92A1506B` | Table lamp, lampshade · Ceiling light, recessed | 4 |  |
| `0x003409D3` | Puzzle piece, alligator · Puzzle piece, iguana | 3 | in some copies |
| `0x08E599D7` | Bed · Side table, small · Radio, alarm | 3 |  |
| `int_hse_5_tnt_counter_1` | Counter 1, colour to choose | 3 | in some copies |
| `0xC8F6A2FE` | Double bed · Side table · Side table, small | 3 | in some copies |
| `0x07537682` | Brand sign, Henshaw | 1 |  |
| `int_hse_5_tnt_tiles_1` | Tiles 1, colour to choose | 1 | in some copies |
| `0x868ABA91` | Floor lamp, lampshade | 1 | in some copies |

## House, ground floor: `INT_HSE_6_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x55312372` | Kitchen and living room, cables · Kitchen and living room, party · Hall, party | 656 | in some copies |
| `set_int_hse_6_fishing` | Fishing | 259 | in some copies |
| `set_int_hse_6_patriot` | Patriot | 243 | in some copies |
| `set_int_hse_6_beach_2` | Beach style 2 | 217 |  |
| `set_int_hse_6_beach_1` | Beach style 1 | 214 | in some copies |
| `0x785A885A` | Kitchen and living room, cables · Blood, house · Sofa | 211 | in some copies |
| `set_int_hse_6_party_1` | Party 1 | 197 | in some copies |
| `set_int_hse_6_robbery_1` | Robbery 1 | 117 |  |
| `set_int_hse_6_renovation_1` | Works 1 | 73 | in some copies |
| `0x3D0509C8` | Ceiling fan with light · Floor lamp, lampshade · Hanging lamp, shade | 45 | in some copies |
| `set_int_hse_6_lighting_off` | Lighting, off | 27 | in some copies |
| `0xF7B22195` | Ceiling fan with light · Vanity unit · Flush light, bowl | 25 | in some copies |
| `0xA8942DDB` | Toolbox · Beer, Lavazas, pack · Bowl, fruit | 10 | in some copies |
| `0x492B6FF9` | Bowl, fruit · Bag, commercial, first aid kit · Cash, commercial, roll | 8 |  |
| `0x70D2A0CB` | Chest of drawers · Wall shelf | 8 | in some copies |
| `0xB9F9330B` | Dining table · TV, stand · Chair, wood | 8 | in some copies |
| `0x8085A5D3` | Luggage · Bag, groceries, empty · Clutch bag | 7 | in some copies |
| `0x8DAEA132` | Bench, wood · Chair, wood | 7 | in some copies |
| `0xA438E4AD` | Toolbox · Beer, Lavazas, pack · Hammer | 7 | in some copies |
| `0xFC2E7E30` | Kitchen and living room, cabinet · Shelf, bamboo · Coffee table | 7 | in some copies |
| `set_int_hse_6_tnt_walls_1` | Walls 1, colour to choose | 6 | yes |
| `0x26FBEDAE` | Hanging lamp, shade · Floor lamp, lampshade · Table lamp, urn | 6 | in some copies |
| `0x80436CE3` | Bowl, fruit · Bag, commercial, first aid kit · Clutch bag | 6 | in some copies |
| `set_int_hse_6_lighting_beach_off` | Lighting, beach style, off | 5 | in some copies |
| `set_int_hse_6_coving_1` | Coving 1 | 5 | in some copies |
| `0xCCFAD691` | Puzzle piece, mermaid · Puzzle piece, alligator | 3 | in some copies |
| `0xD78BB4EB` | Sofa · Kitchen and living room, rug | 3 | in some copies |
| `set_int_hse_6_cracks` | Cracks | 3 | in some copies |
| `0x102DCBB5` | Puzzle piece, mermaid | 2 | in some copies |
| `0x4FD89E1E` | Puzzle piece, mermaid | 2 | in some copies |
| `0x62750410` | Double bed, ornate · Single bed | 2 | in some copies |
| `set_int_hse_6_lighting_renovation` | Lighting, during the works | 2 | in some copies |
| `0x82A6511C` | Tiles · Cloth | 2 | yes |
| `0xAC2D9774` | Coffee table · Side table | 2 | in some copies |
| `ky_29_branding` | Brand signs, district KY | 2 | in some copies |
| `set_int_hse_6_tv_on` | Television, on | 1 |  |
| `set_int_hse_6_tv_off` | Television, off | 1 | in some copies |

## House, ground floor: `INT_HSE_7_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x4653D01A` | Scuff marks · Double bed, ornate · Double bed | 735 | in some copies |
| `set_int_hse_7_myways` | My Ways posters and road signs | 268 | in some copies |
| `0xC55BDB78` | Cabinet, display · Cardboard box, pile · Fridge | 226 | in some copies |
| `0x6EF282ED` | Double bed, ornate · Double bed · Table, wood | 214 | in some copies |
| `set_int_hse_7_robbery_1` | Robbery 1 | 99 |  |
| `0x7AEC7842` | Double bed, ornate · Double bed · Wheelchair, broken | 76 |  |
| `0xA7DD6145` | Sofa · Dining table · Rubbish, shelves | 72 | in some copies |
| `0x8251D99E` | Double bed · Table, wood · Console table | 61 | in some copies |
| `0x3E75CB63` | Trolley · Chest of drawers · National flag | 30 |  |
| `set_int_hse_7_tnt_trims` | Trims, colour to choose | 26 | yes |
| `0xC036F2CE` | Drugs, commercial, wrapped · Injector pen · Pills, commercial, bottle | 17 | in some copies |
| `set_int_hse_7_abandoneddogs` | Abandoned, with dogs | 17 | in some copies |
| `0x127EDE01` | Brand sign, Henshaw · Poster, comic · Election sign, Henshaw | 15 | in some copies |
| `0x9DB815A9` | Ceiling fan with light · Ceiling light · Flush light, bowl | 14 | yes |
| `0x94D994CC` | Lockbox · Jar · Bag, commercial, first aid kit | 13 |  |
| `0x580A1278` | Cabinet, display · Fridge · Chest of drawers | 11 | in some copies |
| `0x9C738D79` | Wood · Stool · Ornament | 10 | in some copies |
| `set_int_hse_7_tnt_walls` | Walls, colour to choose | 9 | yes |
| `0x6751329E` | Potted plant, roses · TV · Wall shelf | 8 | in some copies |
| `0xA438B973` | Litter · Weight plate · Hall | 8 | in some copies |
| `0xB9BC04FE` | Double bed · Rubbish, bike · Bin bag | 8 |  |
| `0x1CC7D77B` | Picture frame · Painting, low | 7 |  |
| `0xE45C8488` | Floor lamp, lampshade · Table lamp, urn | 7 | in some copies |
| `set_int_hse_7_curtains` | Curtains | 6 | in some copies |
| `set_int_hse_7_blinds` | Blinds | 6 | in some copies |
| `set_int_hse_7_tnt_floors` | Floors, colour to choose | 6 | yes |
| `0x6B705D76` | Scuff marks · Floor, scuff marks · Hall, scuff marks | 6 | in some copies |
| `0xFDFA0A3F` | Bowl, fruit · Bag, groceries, empty · Jar | 6 | in some copies |
| `0xA485A982` | Floor lamp, lampshade · Table lamp, lampshade | 5 | in some copies |
| `set_int_hse_7_bedroom_aircon` | Bedroom air conditioning | 5 | yes |
| `0x41F43507` | Beer, Barracho, pack · Crisps · Cigarettes, Redwood | 4 | in some copies |
| `0x8D5F7D22` | Sofa · Coffee table | 4 | in some copies |
| `0xA6B1A1F5` | Sofa · Coffee table | 4 | in some copies |
| `int_hse_07_branding_krever` | Brand sign, Krever · Brand sign, Krever, hall · Ornament | 3 | in some copies |
| `0x6E7CDD9B` | Bed, house, brand sign | 3 |  |
| `0x07FBF87A` | Tiles | 2 | yes |
| `0xF313C138` | Floor lamp, lampshade · Table lamp, lampshade | 2 | in some copies |
| `0x4309D2BE` | Nothing to see | 1 |  |
| `set_int_hse_7_kitchen_tile_tnt` | Kitchen tiles, colour to choose | 1 | yes |
| `set_int_hse_7_cabinet_tnt` | Cabinet, colour to choose | 1 | yes |
| `0x321AB8CD` | Nothing to see | 0 |  |

## House, ground floor: `INT_HSE_8_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD711F798` | Wall · Virtual reality session, living room · Virtual reality session | 420 |  |
| `int_hse_8_gfa_ie_vrsession` | Virtual reality session | 338 |  |
| `0xBECA5FFE` | Wall · Cabinet · Hall, wall | 245 |  |
| `0xCABEF2F2` | Wall · Cabinet · Hall, wall | 243 |  |
| `0xCD22B6B2` | Wall · Cabinet · Hall, wall | 243 |  |
| `0xFF6F2227` | Wall · Cabinet · Hall, wall | 243 |  |
| `0x313879CE` | Wall · Cabinet · Blinds | 219 | in some copies |
| `0xD7B8FE4A` | Wall · Wall, clean · Cabinet | 188 | in some copies |
| `0xC9146703` | Wall · Cabinet · Blinds | 185 | in some copies |
| `0x42265CC9` | Wall · Cabinet · Blinds | 147 | in some copies |
| `int_hse_8_tw4_27` | Cabinet · Cable · Double bed | 112 |  |
| `int_hse_8_tied_up` | Someone tied up | 105 |  |
| `int_hse_8_tw4_31` | Cabinet · Potted plant, bird of paradise, medium · Welder, trolley | 73 |  |
| `0x7862AB82` | Cable · Double bed · Sofa | 57 |  |
| `0x314E9D5B` | Sofa · Single bed · Cable | 49 |  |
| `0x2658E113` | Vase, bamboo · National flag · Wall, board | 44 |  |
| `0xE13E28E5` | Cool box, fish · Dinghy, inflatable · Clutter, workshop | 40 |  |
| `0xDB455707` | Cabinet · Wall shelf · Potted plant, bouquet | 39 |  |
| `0xF4B61880` | Ceiling fan with light · Floor lamp · Floor lamp, lampshade | 32 |  |
| `0xEDFF7C7B` | Wall shelf · Heap of cloth · Duffle bag, empty | 21 |  |
| `0xF7BCC39F` | Basket, plastic · Laptop · DVD, row | 19 |  |
| `int_hse_8_wall_tint` | Wall, colour to choose | 18 |  |
| `int_hse_8_door_baseboard_tint` | Door and skirting, colour to choose | 9 |  |
| `int_hse_8_floor_tint` | Floor, colour to choose | 9 |  |
| `0xCF05415A` | Safe, small, key lock · Hammer · Ammo box | 8 |  |
| `0xE71629CD` | Double bed · Table, make-up · Chest of drawers | 6 |  |
| `0x9D62FC9A` | Dining table · Chair, wood | 5 |  |
| `0x62A88CBE` | Bag, commercial, first aid kit · Bar, protein · Wallet | 4 |  |
| `0xB2875500` | Bed · Cable · Chest of drawers | 4 |  |
| `0xBC7D5EB3` | National flag · Ornament · Brand sign | 4 |  |
| `set_int_hse_8_grg_posters` | Garage posters | 4 | in some copies |
| `0x91E83715` | Bag, commercial, first aid kit · Pile of cash, commercial | 3 |  |
| `0x5ED4D79F` | Table lamp, urn | 2 |  |
| `0x65A93CEF` | Desk lamp · Table lamp, lampshade | 2 |  |
| `0xA1871EC4` | Table lamp, lampshade | 2 |  |
| `0xA864C269` | Table lamp, urn | 2 |  |
| `0x0C2B1D0F` | Rug | 1 |  |
| `0x6BCD0B77` | Table lamp, lampshade | 1 |  |
| `0xC17DAC8C` | Safe, small, key lock | 1 |  |
| `int_hse_8_kt_cabinet` | Cabinet | 1 |  |
| `0xCEFBA2B1` | Rug | 1 |  |

## House, ground floor: `INT_HSE_9_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_hse_9_dressing_2` | Furniture and objects 2 | 213 | in some copies |
| `set_int_hse_9_dressing_6` | Furniture and objects 6 | 143 | in some copies |
| `set_int_hse_9_dressing_3` | Furniture and objects 3 | 137 | in some copies |
| `set_int_hse_9_dressing_4` | Furniture and objects 4 | 135 | in some copies |
| `set_int_hse_9_dressing_1` | Furniture and objects 1 | 129 | in some copies |
| `set_int_hse_9_dressing_5` | Furniture and objects 5 | 95 | in some copies |
| `set_int_hse_9_ritual` | Ritual | 46 | in some copies |
| `set_int_hse_9_base` | Base furnishing | 9 | in some copies |
| `0x36388AD2` | Painting, low · Picture frame | 7 |  |
| `set_int_hse_9_toilet_1` | Toilet 1 | 4 | in some copies |

## House, ground floor: `LO_AFM05_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xEB9586E3` | Injector pen | 1 | yes |

## House, ground floor: `SS62_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ss62_hse_default` | Cool box · Fan, desk · Rubbish, glass | 13 | yes |
| `0x73B3E3D1` | Bag, groceries, empty · Drugs, commercial, wrapped · Necklace | 11 | yes |
| `0x4A853D2F` | Gloves, latex · Beer, Barracho, open bottle · Beer, Benedict, open bottle | 4 |  |

## House, ground floor: `TW2_06_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x58B95848` | Building rubble · Building rubble, sparse · Ceiling, house, bullet | 3 |  |
| `0xA587CCC8` | Ceiling, panel | 1 | yes |

## House, ground floor: `TW2_11_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw2_11_hse_1_messy` | Messy | 209 | yes |
| `0x767E761E` | Painting · Cabinet · Bin bag | 111 |  |
| `tw2_11_hse_1_cleaned` | Cleaned | 106 |  |
| `0x23610EC4` | Nothing to see | 0 |  |

## House, ground floor: `TW5_01_HSE_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `default` | As usual | 9 | yes |

## House, ground floor: `TW5_02_HSE_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x42D6652D` | Pile · Vape box, pallet, Cellerica · Table, wood | 173 |  |
| `0x69FB717E` | Potted plant, corn · Bin · Potted plant, bird of paradise, small | 104 |  |
| `0xFBC9905B` | Pile · Vape box, pallet, Cellerica · Table, wood | 91 |  |
| `0x9869A8AB` | Pile · Table, wood · Clutter, boxes | 28 |  |
| `0xEEF24F6F` | Bowl, fruit · Bag, commercial, first aid kit · Knife, vegetable | 3 | yes |

## Hugo's Quick-Mart, petrol station, ground floor: `SN35_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Hyper Ink, tattoo parlour, ground floor: `SS10_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 2 | yes |

## IAA Black Site, bunker, ground floor: `MA_MAR05_BKR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x00ED654F` | Cabinet, office · Rubbish, cardboard · Heap of cloth | 4 | yes |
| `set_ma_mar05_bkr_1_garage` | Garage | 4 |  |

## ICEGEM, jeweller, ground floor: `DN21_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 228 | yes |
| `retail_display_partial` | Display cases, half empty | 92 |  |
| `retail_display_robbed` | Display cases, robbed | 6 |  |

## Illegal Campsite, mobile home, ground floor: `TW10_08_TRL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0AF2445D` | Board | 1 | yes |
| `0xD7809018` | Tourist, wood | 1 |  |

## Immaginazione, warehouse, ground floor: `SN01_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0FAFDBA3` | Nothing to see | 0 |  |

## Inkomplete Tattoo, tattoo parlour, ground floor: `SN27_TAT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 4 | yes |

## Iron & Oak, gun shop, ground floor: `NM05_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 182 | yes |
| `0x17D04B4B` | Gun locker · Cargo trousers, on a hanger · Parachute, bag, display | 74 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 35 |  |
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 15 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Irons Building Supply, warehouse, ground floor: `TW3_08_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x854D8683` | Ammunition · Body armour · Ammo box, assault rifle | 8 | yes |
| `tw3_08_whs_1_gfa_drugs` | Drugs | 7 | yes |
| `0xF7CBF533` | Drugs, commercial, cocaine, wrapped | 4 |  |

## Island Dreams, fishing charter, ground floor: `KY32B_CHA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Shorts, swimming, on a hanger · Swimming, sport, on a hanger · T-shirt, round neck, folded | 16 | yes |
| `ky32b_cha_tshirt_01` | Shorts, swimming, on a hanger · Swimming, sport, on a hanger · T-shirt, round neck, folded | 14 |  |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `0x9570A500` | Map, nautical · Map, vintage · Books, nautical | 3 |  |
| `ky32b_cha_office_blinds_open` | Blinds, office, open · Hat, sport | 2 | yes |
| `ky32b_cha_office_blinds_closed` | Blinds, office, closed | 1 |  |
| `0x664DD975` | Site tool chest | 1 | yes |

## J. F. Seaplane Base, warehouse, ground floor: `LO_LKL04_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `lo_lkl04_whs_1_cash` | Cash | 2 |  |

## Jack of Hearts, nightclub: `NM19_CLB_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBFEF08E8` | Bar, shisha · Ice, bucket · Champagne, Blêuter'd, ice bucket | 292 |  |
| `dj_set_2` | DJ equipment 2 | 23 |  |
| `dj_set_1` | DJ equipment 1 | 22 | yes |
| `0x9EF5AA38` | Cash, bags, office · Cash, stack · Bin bag | 18 |  |
| `0x27EBA077` | Studio, sound, panel · Fan, stand · Studio microphone | 15 | yes |
| `0x4DE33F72` | Office desk · Office chair · Board | 10 |  |
| `0x18DDD0F6` | Mop bucket · Laundry basket · Doctor's bag | 3 | yes |
| `0xCA566B0C` | Adult magazine · Champagne, glass | 3 | yes |
| `nm19_clb_1_money_stage_03` | Money, stage 3 | 2 |  |
| `nm19_clb_1_money_stage_02` | Money, stage 2 | 2 |  |
| `nm19_clb_1_money_stage_01` | Money, stage 1 | 2 | yes |
| `barrier_rope_open` | Rope barrier, open | 2 |  |
| `cash_stack_2` | Stacks of cash 2 | 1 |  |
| `barrier_rope_closed` | Rope barrier, closed | 1 | yes |
| `0x36637185` | Stanchion | 1 | yes |
| `0x9662E45A` | Barrier, rope | 1 |  |
| `0xBB1D2E2B` | Barrier, rope | 1 |  |
| `cash_stack_6` | Stacks of cash 6 | 1 |  |
| `cash_stack_5` | Stacks of cash 5 | 1 |  |

## Jackson Firearms, gun shop, ground floor: `ID17_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 104 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 31 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 17 |  |
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 16 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Jacob's Tavern, bar, ground floor: `NB_NRB01_BAR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nb_nrb01_bar_1_after` | Afterwards | 40 |  |
| `nb_nrb01_bar_1_before` | Beforehand | 25 | yes |
| `set_table_clutter_03` | Things on a table 3 | 6 | yes |
| `set_table_clutter_01` | Things on a table 1 | 4 | yes |
| `set_table_clutter_02` | Things on a table 2 | 3 | yes |

## Janjak's Garage, warehouse, ground floor: `SN18_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0AFB33D7` | Drugs, commercial, cannabis, wrapped | 10 |  |
| `0x72C3BAD5` | Molotov cocktail · Bag, commercial, first aid kit · Ammo box, assault rifle | 10 | yes |
| `sn18_whs_1_com_drugs` | Drugs | 10 | yes |
| `0x7E352AEE` | Rubbish, tyre · Rubbish, tyre, debris | 4 | yes |
| `0x1F116659` | Gun case | 1 |  |
| `0x37D561C2` | Smoke | 1 |  |

## Jason's House, ground floor: `KY35_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAB5C6C8C` | Lucia, boxed · Kitchen, ransacked · Luggage, Lucia | 150 |  |
| `0x5A6D6AB7` | Kitchen · TV, cable, tidy · Sofa, bamboo | 103 |  |
| `0x04ADAF5E` | Kitchen · TV, cable, messy · Sofa, bamboo | 80 | yes |
| `0x4E099AFE` | Kitchen · TV, cable, tidy · Sofa, bamboo | 67 |  |
| `0x2462B9ED` | Kitchen · Kitchen cupboard, sink · Cardboard box, flat | 65 |  |
| `set_snack_cupboard` | Snack cupboard | 46 | yes |
| `0xC64B28C7` | Bed, old, floor · Floor · Sheet of plasterboard | 10 |  |
| `0x78776D6E` | Coffee table · Bowl · Game | 7 |  |
| `0x06884C7B` | Snake tank | 6 |  |
| `0x870099A5` | Coffee table, house | 6 |  |
| `0x4E123323` | Wall, new, blue · Wall, house, new, blue · Skirting board, new | 5 |  |
| `0x5FE36F79` | Wall, new, peach · Wall, house, new, peach · Skirting board, new | 5 |  |
| `0x7EBE9BBF` | TV, cable, messy · TV · Box, wood, painted | 5 |  |
| `0x9E3BB22D` | Wall, new, green · Wall, house, new, green · Skirting board, new | 5 |  |
| `0xFAEC3800` | Coffee table · Bowl · Game | 5 |  |
| `0x88E0B003` | TV, cable, messy · TV · Box, wood, painted | 4 |  |
| `0x9521A742` | Wall, new · Skirting board, new · Shade, bedroom, glass | 3 |  |
| `0x749BD158` | Table lamp, urn · Side table, small | 2 |  |
| `0x8821F864` | Table lamp, urn · Side table, small | 2 |  |
| `0xC3D013A2` | Paint roller · Paint, tray | 2 |  |
| `0x1AB6612D` | Vase of flowers | 1 |  |
| `0x27D69B70` | Sofa, bamboo | 1 |  |
| `0x39EE3F9F` | Sofa, bamboo | 1 |  |
| `0x4D96C241` | Crib, box | 1 |  |
| `0x4F0FAB8B` | Tank, reptile | 1 | yes |
| `0x560641BC` | Box, trinket | 1 |  |
| `0x5790D9EF` | Coffee table | 1 |  |
| `0x683A7B42` | Coffee table | 1 |  |
| `0x6895E28B` | Wicker chair | 1 |  |
| `0x7DC00CDF` | Wicker chair | 1 |  |
| `0x94FD3F7A` | Ceiling, damaged | 1 | yes |
| `0xA1C8F7FC` | Milk, carton | 1 |  |
| `0xA4EB6C43` | Coffee table, house, end | 1 |  |
| `0xB3C5DEF6` | Potted plant, bouquet | 1 |  |
| `0xBDA4F2B4` | Potted plant, bouquet | 1 |  |
| `0xC8688877` | Curtain, house | 1 | yes |
| `0xCE6E5524` | Wall, new | 1 |  |
| `0xD3968ADD` | Potted plant, roses | 1 |  |
| `set_bha_snake_tank_end` | Snake tank, broken | 1 |  |
| `0xD77F7717` | Picture frame, house, Lucia | 1 |  |
| `0xE479904D` | Curtain, house | 1 |  |
| `0xE9642E47` | TV, cable | 1 |  |
| `0xF373BD48` | Sock | 1 |  |
| `0xF53C6278` | Coffee table, house | 1 |  |
| `0x70A232AD` | Nothing to see | 0 |  |
| `0x7880A5A0` | Nothing to see | 0 |  |
| `0xB1944400` | Nothing to see | 0 |  |
| `0xEE09F148` | Nothing to see | 0 |  |

## Jason's House, storage unit: `KY35_LOK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8C23D8B3` | Spade · Shovel · Sledgehammer | 5 | yes |
| `set_ky35_lok_1_paint` | Paint | 2 |  |
| `0x9B591CD0` | Punching bag | 1 | yes |

## Jia Luxury Condos, apartment building, ground floor: `NB12_APH_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9D2F8322` | First aid kit · Screwdriver · Cigarettes, Redwood | 3 | yes |

## Jia Luxury Condos, apartment building, ground floor: `NB12_APH_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x15A055BC` | Luggage · Cash, commercial, envelope · Pills, commercial, bottle | 3 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Jim's Mini Mart, convenience store, ground floor: `TW7_08_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 9 | yes |

## Joyeria Empeños, jeweller, ground floor: `SS67_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 94 | yes |
| `retail_display_partial` | Display cases, half empty | 53 |  |
| `retail_display_robbed` | Display cases, robbed | 3 |  |
| `0x4EACF68C` | Wall, slats | 1 | yes |

## June Import & Export, warehouse, ground floor: `TW10_04D_WHS_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw10_04d_whs_2_cooldown_removal` | Removed for a while after a robbery | 54 | yes |
| `tw10_04d_whs_2_set_1` | Furnishing 1 | 6 |  |
| `tw10_04d_whs_2_ammo` | Ammunition | 5 | yes |
| `tw10_04d_whs_2_set_2` | Furnishing 2 | 4 |  |
| `tw10_04d_whs_2_com_cash` | Cash | 2 | yes |
| `0xAFC5445F` | Injector pen · Cigarettes, Redwood | 2 | yes |
| `tw10_04d_whs_2_com_cash_low` | Cash, a little | 1 |  |
| `0xE3042D81` | Nothing to see | 0 | yes |

## Key Lento Kahuna, clothes shop, ground floor: `KY33_CLT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Flip-flops, rack · Stand, glass · Bin, masks | 27 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 19 |  |
| `0x2EF74352` | Shorts, swimming, on a hanger | 6 | yes |
| `0x6363DFC6` | Swimming, sport, on a hanger | 5 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Key Lento Mini-Mart, convenience store, ground floor: `KY46_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 30 | yes |
| `0xFD6399F6` | Fridge · Shelf, groceries, 1 m · Wine | 30 |  |
| `0x0DA6FB81` | Fridge · Freezer, unit · Grill, commercial | 11 |  |
| `0x24433F97` | Shelf, groceries, 1 m · Wine · Bread, row | 10 | yes |

## Keyline Painters, warehouse, ground floor: `KY37_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ky37_whs_9_r_signage` | Signs, district KY | 2 |  |
| `ky37_whs_1_gfa_cash` | Cash | 1 |  |

## Killtelligence, storeroom, ground floor: `FH_SHL06_STR_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `fh_shl06_str_2_set_3` | Furnishing 3 | 310 |  |
| `fh_shl06_str_2_set_2` | Furnishing 2 | 296 |  |
| `fh_shl06_str_2_set_1` | Furnishing 1 | 251 | yes |
| `fh_shl06_str_2_set_4` | Furnishing 4 | 20 |  |
| `0x91B473A5` | TV · Computer · Light panel, LED | 15 |  |
| `0x461D8BCC` | Tray · Cocaine · Food box | 14 |  |
| `0xE1C20D74` | Tray · Cocaine · Food box | 14 |  |
| `0xC97458CE` | Ceiling fan with light · Fluorescent work light · Table lamp, urn | 10 | yes |
| `0xF38283E7` | Tray, metal · Kidney · Knife | 3 |  |
| `0xB6942B0C` | Deer, carcass, hanging | 1 |  |
| `0xCEDE563C` | Tray, metal | 1 |  |

## Kingfishers Dock, warehouse, ground floor: `MA_MAR03_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ma_mar03_whs_1_com_drugs` | Drugs | 6 |  |
| `0xDB75C573` | Drugs, commercial, cocaine, wrapped | 6 |  |
| `0x044CD84D` | Cash, commercial, envelope · Cash, commercial, roll · Cigarettes, Redwood | 3 | yes |

## Kingfishers Shack, offices, ground floor: `MA_MAR03_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xA0146062` | Ammo box, pistol · Pills, commercial, bottle | 3 | yes |
| `cooldown_removal` | Removed for a while after a robbery | 1 |  |

## Kingfishers Shack, storeroom, ground floor: `MA_MAR03_STR_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cooldown_removal` | Removed for a while after a robbery | 11 |  |
| `0x709D2219` | Bin bag · Bucket | 2 |  |

## Kingfishers Shack, storeroom, ground floor: `TR_MARI03_STR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tr_mari03_str_1_drugs` | Drugs | 2 | yes |
| `0x212A4307` | Bag, commercial, first aid kit | 1 | yes |

## Kingfishers Shack, storeroom, ground floor: `TR_MARI03_STR_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x4E9D7D33` | Drugs, commercial, cocaine, wrapped | 4 |  |
| `tr_mari03_str_2_com_drugs` | Drugs | 4 | yes |
| `0x0A64E05E` | Backpack · Bag, commercial, first aid kit · Pills, commercial, bottle | 3 | yes |
| `tr_mari03_str_2_com_cash` | Cash | 2 | yes |
| `tr_mari03_str_2_ammo` | Ammunition | 0 | yes |

## Kingfishers Stilt House, ground floor: `VK06_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC1DD1E00` | Ammunition · Bag, commercial, trauma kit · Cash, commercial, envelope | 8 |  |

## Kingfishers Trailer, mobile home, ground floor: `MA_MAR03_TRL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8CE223C8` | Ammo box, revolver · Injector pen · Cigarettes, Redwood | 5 |  |
| `cooldown_removal` | Removed for a while after a robbery | 2 |  |
| `ma_mar03_trl_1_safe` | Safe | 1 | yes |
| `ma_mar03_trl_1_com_cash` | Cash | 1 |  |

## Kingpin Bowling, bowling alley: `TW10_03_BWL_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw10_03_bwl_1_ammo` | Ammunition | 13 | yes |
| `0x17ECE55F` | Drugs, commercial, wrapped | 6 |  |
| `tw10_03_bwl_1_com_drugs` | Drugs | 6 | yes |
| `0x55E29B60` | Injector pen · Cigarettes, Redwood · Pills, commercial, bottle | 4 | yes |
| `tw10_03_bwl_1_com_cash` | Cash | 3 | yes |
| `tw10_03_bwl_1_toilet_dressing` | Toilet, furnished | 2 | yes |
| `tw10_03_bwl_1_com_cash_low` | Cash, a little | 1 |  |
| `tw10_03_bwl_1_com_drugs_low` | Drugs, a little | 1 |  |

## Kirkwood Distribution, warehouse, ground floor: `NM14_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nm14_whs_1_dwnply` | Shoe · Clutter, boxes · Cardboard box | 119 | yes |
| `0x45563FA6` | Metal shelf · Pallet, pile · Pallet box | 20 |  |

## Kowalski, jeweller, ground floor: `NB_LEL02_JWL_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 152 | yes |
| `retail_display_partial` | Display cases, half empty | 57 |  |
| `retail_display_robbed` | Display cases, robbed | 20 |  |

## Krystal Inc Electronics, warehouse, ground floor: `SS56_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x30558CB8` | Jewellery, press · Necklace · Lockbox | 14 | yes |
| `ss56_whs_1_cash` | Cash | 12 | yes |
| `ss56_whs_1_drugs` | Drugs | 5 | yes |

## Kurt's Barber Shop, hair salon, ground floor: `TW2_23_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 3 | yes |

## L. S. Hair & Beauty, hair salon, ground floor: `TW7_16_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 2 | yes |

## LPL Substation, electrical substation, ground floor: `INT_SBS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_sbs_1_gfa_unsafe` | Unsafe | 16 | in some copies |
| `0x771BBCDC` | Lockbox · Drugs, commercial, cannabis, wrapped · Hammer | 4 | in some copies |
| `0xFC78C056` | Toolbox · Hammer · Pills, commercial, bottle | 3 | in some copies |

## LTD Gas Station, petrol station, ground floor: `SB31_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 20 | yes |

## LTD Gas Station, petrol station, ground floor: `TW2_05_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 17 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## LTD Gas Station, petrol station, ground floor: `TW4_14_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x04E77715` | Toilet, mess | 1 | yes |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## La Villette, roof access: `NB13_RFA_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Laboratory, ground floor: `INT_LAB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD70D136D` | Cool box · Garden hose · Stepladder | 103 | in some copies |
| `0xD43753FC` | Sea · Sea, laboratory · Garden hose | 100 | in some copies |
| `0xD9375E73` | Clutter, workshop · Tin, row · Equipment, diving | 83 | in some copies |
| `0x6E9908B5` | Stepladder · Clutter · Clutter, workshop | 81 | in some copies |
| `0xB7569A3B` | Wetsuit · Equipment, diving · Microwave | 74 | in some copies |

## Laboratory, ground floor: `INT_LAB_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_lab_2_clean` | Clean | 587 | yes |
| `set_int_lab_2_dirty` | Dirty | 306 |  |
| `set_int_lab_2_lucia` | Lucia's things | 1 |  |
| `set_int_lab_2_gun_open` | Weapon, visible | 1 |  |
| `set_int_lab_2_jason` | Jason's things | 1 |  |
| `set_int_lab_2_gun_closed` | Weapon, put away | 1 |  |

## Larry's Lagoon, clothes shop, ground floor: `SB47_CLT_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Flip-flops, rack · Stand, glass · Bin, masks | 42 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 31 |  |
| `0x2EF74352` | Shorts, swimming, on a hanger · Mannequin | 7 | yes |
| `0x6363DFC6` | Swimming, sport, on a hanger · Mannequin | 7 | yes |

## Layin' Ink, tattoo parlour, ground floor: `TW2_14_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 2 | yes |

## Ledford Motorcycles, custom garage, ground floor: `FH_SHL01_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Legendary Jewelry, jeweller, floor 1: `SB27_JWL_2_F1A`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 44 | yes |
| `retail_display_partial` | Display cases, half empty | 17 |  |
| `retail_display_robbed` | Display cases, robbed | 4 |  |

## Leonida Auto World, fence, ground floor: `ID23F_FEN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6388C965` | TV | 1 | yes |

## Leonida Carrier Ltd, warehouse, ground floor: `ID08_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x96A2BE1A` | Ammunition · Body armour · Ammo box, assault rifle | 7 | yes |
| `id08_whs_1_gfa_cash` | Cash | 3 | yes |

## Leonida Point, apartment building, ground floor: `DN28_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Leonida State Prison, ground floor: `LO_PRI01_PRN_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_lo_pri01_prn2_divider_01` | Partition 1 | 3 | yes |
| `set_lo_pri01_prn2_divider_02` | Partition 2 | 3 | yes |
| `set_lo_pri01_prn2_divider_03` | Partition 3 | 3 | yes |

## Leonida State Prison, ground floor: `LO_PRI01_PRN_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9F83D859` | Mugshot | 1 | yes |

## Leonida State Prison, guard post: `INT_GDT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_gdt_1_var_1` | Variant 1 | 13 | in some copies |
| `set_int_gdt_1_var_3` | Variant 3 | 12 | in some copies |
| `set_int_gdt_1_var_2` | Variant 2 | 10 | in some copies |

## Leonida Truck Stop, petrol station, ground floor: `TW2_03_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 22 | yes |

## Leroy's, clothes shop, ground floor: `KY24_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Bin, masks · T-shirt, round neck, on a hanger, souvenir · Sweatshirt, round neck, on a hanger, souvenir | 16 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 10 |  |

## Liquor Store, ground floor: `SS33_LQR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Lisandra's Clothing, abandoned building, ground floor: `TW2_12_ABD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x43B3400E` | Metal shelf · Display · Table | 42 |  |

## Little Cuba Souvenirs, clothes shop, ground floor: `SS21_CLT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Shirt, casual, on a hanger · Bin, masks · T-shirt, round neck, on a hanger, souvenir | 18 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 14 |  |

## Lockup, storage unit, ground floor: `SB22_LOK_4_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6FF2A270` | Metal shelf · Storage, shelf · Cardboard box, pile | 93 | yes |
| `vehicle_access` | Way in for vehicles | 30 |  |

## Lockup, storage unit, ground floor: `SN16_LOK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6FF2A270` | Clothes · Metal shelf · Storage, shelf | 59 | yes |
| `vehicle_access` | Way in for vehicles | 26 |  |

## Lombank: `DN27_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_dn27_bnk1b_robbed` | Robbed | 81 |  |
| `set_dn27_bnk1b_non_robbed` | Not robbed | 64 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_001` | Computer mouse 1 | 0 | yes |
| `set_mouse_003` | Computer mouse 3 | 0 | yes |
| `set_mouse_005` | Computer mouse 5 | 0 | yes |
| `set_mouse_008` | Computer mouse 8 | 0 | yes |

## Lombank: `SB31_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_009` | Computer mouse 9 | 1 | yes |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |

## Lombank, ground floor: `DN27_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |

## Lombank, ground floor: `DS26_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |

## Lombank, ground floor: `INT_BNK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_bnk1b_robbed` | Robbed | 68 |  |
| `set_int_bnk1b_non_robbed` | Not robbed | 24 | yes |
| `0x6F52C06A` | Filing cabinet · Clutter, commercial · Safe, medium, keypad | 20 | in some copies |
| `0x46086DD6` | Cabinet, drawers · Safe, medium, keypad · Paper shredder | 18 | in some copies |
| `set_mouse_011` | Computer mouse 11 | 1 | yes |
| `set_mouse_010` | Computer mouse 10 | 1 | yes |
| `set_mouse_013` | Computer mouse 13 | 1 |  |
| `set_mouse_012` | Computer mouse 12 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_int_bnk1b_blind_01` | Blind 1 | 1 | in some copies |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_009` | Computer mouse 9 | 1 | yes |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |
| `set_mouse_001` | Computer mouse 1 | 0 | yes |
| `set_mouse_007` | Computer mouse 7 | 0 | yes |

## Lombank, ground floor: `SB31_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |

## Lombank, ground floor: `SB47_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_011` | Computer mouse 11 | 1 | yes |
| `set_mouse_010` | Computer mouse 10 | 1 | yes |
| `set_mouse_012` | Computer mouse 12 | 1 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_009` | Computer mouse 9 | 1 | yes |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |
| `set_mouse_013` | Computer mouse 13 | 0 | yes |

## Los Bollos, café or deli, ground floor: `DS28_DEL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD42AAC4E` | Plate · Coffee · Cutlery, fork | 4 |  |
| `0xC5DC0FB1` | Plate · Glass | 2 |  |
| `grocery_interactive` | Food and drinks to buy | 0 |  |

## Lost Mines Souvenirs, clothes shop, ground floor: `MA_MAR05_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Flip-flops, rack · Bin, masks · Sweatshirt, round neck, on a hanger | 63 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 18 |  |
| `0x2EF74352` | Shorts, swimming, on a hanger | 3 | yes |
| `0x6363DFC6` | Swimming, sport, on a hanger | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Lowballers Customs, custom garage, ground floor: `ID19_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Lucretia Law Group, law firm: `DN10_LAW_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |

## Luxx Apollo Heights, apartment building: `SB30_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Luxx Artemis Heights, roof access, ground floor: `SB30_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## M. Station Radar Base, abandoned building, floor 1: `TW7_02_ABD_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cooldown_removal` | Removed for a while after a robbery | 5 |  |
| `0x900E8592` | Shotgun · Ammo box, tactical · Cigarettes, Redwood | 5 | yes |

## M. Station Radar Base, abandoned building, ground floor: `TW7_02_ABD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cooldown_removal` | Removed for a while after a robbery | 282 | yes |
| `0x8F5F0232` | Drugs, commercial, wrapped · Ammo box, shotgun · Injector pen | 11 | yes |
| `0xA6F1DED5` | Drugs, commercial, wrapped | 6 |  |
| `tw7_02_abd_1_gfa_cash` | Cash | 2 | yes |

## MID, clothes shop, ground floor: `INT_CLT_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6363DFC6` | T-shirt, cropped, on a hanger · Shirt, casual, mix, on a hanger · Shirt, cropped, on a hanger | 136 | yes |
| `0x2EF74352` | Shirt, casual, mix, on a hanger · T-shirt, sports, baseball, on a hanger · Jacket, trucker cap, on a hanger | 91 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 85 |  |
| `0x17D04B4B` | Mug, stack · Cap · Shoes, trainer | 43 | yes |
| `0x36388AD2` | Pavement sign, board · Poster, music · For sale sign | 7 |  |
| `0x4E0D649E` | Blinds · Antenna, security | 3 | in some copies |
| `set_int_clt_2_sb_27` | Antenna, security | 2 | in some copies |

## MID, clothes shop, ground floor: `SB47_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6363DFC6` | T-shirt, cropped, on a hanger · Shirt, casual, mix, on a hanger · Cargo trousers, on a hanger | 134 | yes |
| `0x2EF74352` | Shirt, casual, mix, on a hanger · Jacket, trucker cap, on a hanger · T-shirt, sports, baseball, on a hanger | 105 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 90 |  |
| `0x17D04B4B` | Cap · Shoes, trainer | 43 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `0x82203B54` | Pavement sign, board · Poster | 2 |  |

## Manatee Motel, ground floor: `MA_MAR02_MOT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ma_mar02_mot_1_storage` | Storage | 174 | in some copies |
| `0xB9C48488` | Cables · Curtain · Bathtub, bathroom | 148 | in some copies |
| `0x2EDC4302` | Molotov cocktail · Drugs, commercial, cocaine, wrapped · Gun, commercial, oil | 12 | in some copies |
| `0x7DA625DB` | Banknote counter · Cash, commercial, envelope · Pile of cash, commercial, used | 5 | in some copies |
| `ma_mar02_mot_1_ammo_storage` | Ammunition stock | 4 | in some copies |
| `0x081B948D` | Bag, commercial, first aid kit · Injector pen · Cigarettes, Redwood | 3 | in some copies |
| `ma_mar02_mot_1_tiger_attack` | After the tiger's attack | 1 |  |
| `0xCB03CD21` | Gun case | 1 |  |

## Mansion, floor 1: `VI07B_MAN_2_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `vi07b_man_2_drugs` | Drugs | 7 |  |
| `vi07b_man_2_bed_messy` | Bed, messy | 3 |  |
| `vi07b_man_2_default_bed` | Usual bed | 1 | yes |

## Mansion, ground floor: `DS42_MAN_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9F323E66` | Curtain, office, cloth · Curtains, office | 2 |  |

## Mansion, ground floor: `INT_MAN_7_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_man_7_tnt_party_1` | Party 1, colour to choose | 288 | in some copies |
| `0x21F8AA9D` | Bed · Potted plant, bird of paradise, medium · Sofa | 266 | in some copies |
| `0xED16C6D6` | Potted plant, bamboo · Double bed, ornate · Potted plant, yucca | 205 | in some copies |
| `0x8D43AFD4` | Panel · TV, curtain · Panel, bedroom | 204 | in some copies |
| `0x3A98B114` | Potted plant, bouquet · Statue, lion · Safe, large, keypad | 198 | in some copies |
| `0xFA19EC6F` | Double bed, ornate · Table · Potted plant, large | 149 | in some copies |
| `set_int_man_7_retired_musician` | Retired musician | 133 | in some copies |
| `0xDDA15A39` | Potted plant, croton · Gym ball · Shelf, book, house | 96 | in some copies |
| `set_int_man_7_traveller` | Traveller | 87 | in some copies |
| `0x397E88E2` | Ceiling light, recessed | 49 | in some copies |
| `0x6F48F629` | Rug · Bin · Wall art | 49 | in some copies |
| `0x997B4BBE` | Ceiling light, recessed | 49 | in some copies |
| `0xB0C9FEFB` | Office desk · Art · Modern chair | 48 |  |
| `0x71B65CEE` | Wall art · Vase, bamboo · Table lamp | 47 | in some copies |
| `0x485981DA` | Cable, gym · Vase · Potted plant, bouquet | 39 | in some copies |
| `0x833F83F0` | Potted plant, bouquet · Table, make-up · Golf, bag | 39 | in some copies |
| `0x8E3D445E` | Sofa · Armchair · Potted plant, fern, large | 37 | in some copies |
| `0x9281306D` | Stand · Bed tray · Walking frame | 37 | in some copies |
| `set_int_man_7_dressing_02` | Furniture and objects 2 | 34 | in some copies |
| `set_int_man_7_igm_cellerica` | Cellerica brand | 34 |  |
| `0xB634A6F1` | Sofa · Potted plant, ZZ plant · Coffee table | 34 | in some copies |
| `set_int_man_7_dressing_01` | Furniture and objects 1 | 31 | in some copies |
| `0xAD9E7682` | Double bed, ornate · Potted plant, corn · Sideboard | 31 | in some copies |
| `0x96DD61D8` | Potted plant, monstera, large · Luggage · TV | 26 |  |
| `0x175EA464` | Sofa · Potted plant, clipped shrub, ball, medium · Armchair | 23 | in some copies |
| `0x458048F4` | Potted plant, croton · Gym ball · Potted plant, bouquet | 22 | in some copies |
| `0x8723DFA8` | Sofa · Armchair · Potted plant, fern, large | 21 | in some copies |
| `set_int_man_7_dressing_03` | Furniture and objects 3 | 18 | in some copies |
| `0x63F98016` | Paintings, wrapped · Potted bottle palm, medium · Potted plant, banana | 18 | in some copies |
| `0xCBA2CA39` | Sofa · Sideboard · Side table, small | 18 |  |
| `0x22B65D94` | Cabinet, hotel · Table · Stool | 16 | in some copies |
| `set_int_man_7_tnt_door_01` | Door 1, colour to choose | 14 | yes |
| `set_int_man_7_tnt_champagne_01` | Champagne 1, colour to choose | 14 | in some copies |
| `set_int_man_7_default_lights_off` | Usual lights, off | 11 | in some copies |
| `0x43A5B2E9` | Stool · Modern chair | 10 | in some copies |
| `set_int_man_7_default_lights_on` | Usual lights, on | 9 | in some copies |
| `0x40C1CDA4` | Modern chair | 8 | in some copies |
| `0x2E46C624` | Modern chair | 6 | in some copies |
| `0x35AE16FA` | Sofa · Coffee table · Armchair | 6 | in some copies |
| `0x78C226A7` | Watch, Blanc Giroux · Photo frame · Jewellery, bag | 6 | in some copies |
| `0xADF40587` | Golf, bag · Jewellery, bust · Necklace | 6 | in some copies |
| `0xC2C2DC94` | Sofa · Safe, small, key lock · Bag, groceries, empty | 5 | in some copies |
| `0xD61F346C` | Chandelier, close to the ceiling · Globe pendant light · Details | 5 | in some copies |
| `set_int_man_7_floor_tile_3` | Floor, tiles 3 | 5 | in some copies |
| `0x1B49BFE0` | Panel · Panel, bedroom · TV, panel | 4 | in some copies |
| `0x2335DFB7` | Golf, bag · Bag, groceries, empty · Wallet | 4 | in some copies |
| `0x28DC5B05` | Panel · Panel, bedroom · TV, panel | 4 | in some copies |
| `0x4EAF2ED8` | Potted plant, bouquet · Candlestick | 4 | in some copies |
| `set_int_man_7_floor_wood_3` | Floor, wood 3 | 4 | in some copies |
| `set_int_man_7_ceiling_02` | Ceiling 2 | 4 |  |
| `set_int_man_7_ceiling_01` | Ceiling 1 | 4 | yes |
| `set_int_man_7_floor_wood_1_tint` | Floor, wood 1, colour to choose | 4 | in some copies |
| `0x8B559FF6` | Panel · Panel, bedroom · TV, panel | 4 | in some copies |
| `set_int_man_7_floor_wood_2` | Floor, wood 2 | 4 | in some copies |
| `0x99083B5B` | Panel · Panel, bedroom · TV, panel | 4 | in some copies |
| `set_int_man_7_tnt_walls_1` | Walls 1, colour to choose | 4 | yes |
| `0xBB4C8CF5` | Beer, Barracho, pack · Beer, Lavazas, pack · Crisps, Flaming-Os | 4 | in some copies |
| `0xD52FC465` | Champagne, Antoine · Watch · Jewellery | 4 | in some copies |
| `set_int_man_7_tnt_curtain_01` | Curtain 1, colour to choose | 4 | yes |
| `0x0A3C91F0` | Trim · TV, trim | 3 | in some copies |
| `0x20715F92` | Watch, Blanc Giroux · Jewellery, tray · Pills, commercial, bottle | 3 |  |
| `0x50D8CD4F` | Table, glass · Side table | 3 | in some copies |
| `0x6AFADE3E` | Bowl, fruit · Drugs, commercial, steroids, wrapped · Bar, protein | 3 | in some copies |
| `0x707E735E` | Puzzle piece, alligator · Puzzle piece, mermaid | 3 |  |
| `0x736B73FB` | Panel, wood, paint · Panel, bedroom · TV, panel, wood, paint | 3 | in some copies |
| `0x7EB20DBB` | Safe, small, key lock · Bowl, fruit · Pills, commercial, bottle | 3 | in some copies |
| `0x806EF338` | Picture frame · Puzzle piece, alligator | 3 | in some copies |
| `0xA4600555` | TV, brand sign · Entrance, brand sign · Brand sign, bedroom | 3 | in some copies |
| `0xA99EE4B6` | Horse · Table lamp | 3 | in some copies |
| `0xB93383E3` | Picture frame · Elephant | 3 |  |
| `0x184C9A66` | Sofa · Canvas | 2 |  |
| `0x190F28DD` | Puzzle piece, mermaid | 2 | in some copies |
| `0x1FA2A45F` | Entrance, brand sign · Book to read | 2 | in some copies |
| `0x3991B330` | Living room, brand sign · Brand sign, bedroom | 2 | in some copies |
| `0x40933D0A` | Bowl, fruit · Pills, commercial, bottle | 2 | in some copies |
| `0x4143CE65` | Brand sign, bedroom · Book to read | 2 | in some copies |
| `0x493429BE` | Brand sign, bedroom · Book to read, orca | 2 | in some copies |
| `0x7394D984` | Puzzle piece, alligator | 2 | in some copies |
| `0x813BB780` | TV, brand sign · Brand sign, bedroom | 2 | in some copies |
| `set_int_man_7_cabinet_2` | Cabinet 2 | 2 | in some copies |
| `0x94971DF6` | Entrance, brand sign · TV, brand sign | 2 | in some copies |
| `0xA5E482AA` | Entrance, brand sign · TV, brand sign | 2 | in some copies |
| `0xC45290D3` | Chandelier · Hanging lamp, drum | 2 | in some copies |
| `0xD0ED831A` | Bowl, fruit · Cash, commercial | 2 | in some copies |
| `set_int_man_7_picture_frame` | Picture frame | 2 | in some copies |
| `0xE60B200C` | Puzzle piece, mermaid | 2 | in some copies |
| `0x2D398750` | TV, brand sign | 1 | in some copies |
| `0x382DE8D6` | Top | 1 | in some copies |
| `0x4FB097DB` | Top | 1 | in some copies |
| `0x8071A119` | TV, brand sign | 1 | in some copies |
| `set_int_man_7_floor_tile_1` | Floor, tiles 1 | 1 | in some copies |
| `set_int_man_7_living_wall_02` | Living room, wall 2 | 1 | in some copies |
| `set_int_man_7_cabinet_1` | Cabinet 1 | 1 | in some copies |
| `0xB8EB6A4F` | Top | 1 | in some copies |
| `0xC531D63F` | TV, brand sign | 1 | in some copies |
| `set_int_man_7_living_wall_01` | Living room, wall 1 | 1 | in some copies |
| `set_int_man_7_floor_tile_4` | Floor, tiles 4 | 1 | in some copies |
| `0xE669D621` | TV, panel | 1 | in some copies |
| `0xEB413389` | TV | 1 | in some copies |
| `set_int_man_7_floor_tile_2` | Floor, tiles 2 | 1 | in some copies |

## Mansion, ground floor: `NB46_MAN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB46AFA95` | Sofa · Potted plant, Chinese evergreen, medium · Table, ornate | 51 |  |
| `0xF48D54AB` | Chair · Rug · Sofa | 46 |  |
| `0xC236F797` | Sofa · Coffee table · Console table | 29 | yes |

## Mansion, ground floor: `VI08_MAN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x349955D1` | Coffee table · Armchair · Wall art | 54 |  |
| `0x38F5EFEC` | Skull, sculpture · Coffee table · Potted plant, bouquet, medium | 21 | yes |

## Marbles Counter, fast food, ground floor: `DN05B_FFD_3_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Marbles, fast food, ground floor: `KY28_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_07` | Things on a table 7 | 5 | yes |
| `set_table_clutter_03` | Things on a table 3 | 4 | yes |
| `set_table_clutter_09` | Things on a table 9 | 3 | yes |
| `set_table_clutter_08` | Things on a table 8 | 3 | yes |
| `set_table_clutter_04` | Things on a table 4 | 3 | yes |
| `set_table_clutter_10` | Things on a table 10 | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_02` | Things on a table 2 | 2 | yes |
| `set_table_clutter_01` | Things on a table 1 | 2 | yes |
| `set_table_clutter_06` | Things on a table 6 | 2 | yes |
| `set_table_clutter_05` | Things on a table 5 | 1 | yes |

## Marbles, fast food, ground floor: `MA_CNW02_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_04` | Things on a table 4 | 5 | yes |
| `set_table_clutter_09` | Things on a table 9 | 4 | yes |
| `set_table_clutter_05` | Things on a table 5 | 4 | yes |
| `set_table_clutter_01` | Things on a table 1 | 3 | yes |
| `set_table_clutter_08` | Things on a table 8 | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 2 | yes |
| `set_table_clutter_11` | Things on a table 11 | 2 | yes |
| `set_table_clutter_10` | Things on a table 10 | 1 | yes |
| `set_table_clutter_12` | Things on a table 12 | 1 | yes |
| `set_table_clutter_07` | Things on a table 7 | 1 | yes |
| `set_table_clutter_02` | Things on a table 2 | 1 | yes |
| `set_table_clutter_06` | Things on a table 6 | 1 | yes |

## Marbles, fast food, ground floor: `SS43_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_08` | Things on a table 8 | 13 | yes |
| `set_table_clutter_02` | Things on a table 2 | 11 | yes |
| `set_table_clutter_01` | Things on a table 1 | 8 | yes |
| `set_table_clutter_05` | Things on a table 5 | 5 | yes |
| `set_table_clutter_06` | Things on a table 6 | 5 | yes |
| `set_table_clutter_07` | Things on a table 7 | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_04` | Things on a table 4 | 1 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |

## Marbles, fast food, ground floor: `TW3_06_FFD_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_05` | Things on a table 5 | 16 | yes |
| `set_table_clutter_08` | Things on a table 8 | 12 | yes |
| `set_table_clutter_01` | Things on a table 1 | 6 | yes |
| `set_table_clutter_06` | Things on a table 6 | 6 | yes |
| `set_table_clutter_02` | Things on a table 2 | 5 | yes |
| `set_table_clutter_04` | Things on a table 4 | 5 | yes |
| `set_table_clutter_07` | Things on a table 7 | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |

## Marshal's, jeweller, ground floor: `NB57_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 59 | yes |
| `retail_display_partial` | Display cases, half empty | 29 |  |
| `retail_display_robbed` | Display cases, robbed | 10 |  |

## Martez Empeños, gun shop, ground floor: `SS21_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Slats, bracket | 34 | yes |
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 31 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 9 |  |
| `0x17D04B4B` | Ammunition, row | 8 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## McClane Ventilation, storeroom, ground floor: `TW2_15_STR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xF8581FDE` | Cardboard box, flat · Air conditioner · Cardboard box | 4 | yes |
| `set_tw2_15_str_1_garage` | Garage | 2 | yes |
| `0x3891EF29` | Lockbox | 1 |  |

## McKittrick Farm, warehouse, ground floor: `LO_AFM02_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `stage_02` | Stage 2 | 23 |  |
| `stage_03` | Stage 3 | 19 | yes |
| `stage_01` | Stage 1 | 18 |  |
| `0xAD6E3E00` | Fruit, medium | 5 |  |
| `0x1FCDC4D6` | Container, Mutandis, crate | 1 | yes |
| `0xD04003A9` | Fruit | 1 |  |

## Megamundo, offices, ground floor: `DN28_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD24EC4E3` | Balloon, cluster · Balloon, display · Potted plant, bird of paradise, medium | 38 |  |
| `0xE732B112` | Rolling scaffold · Stepladder · Table | 20 |  |
| `0x0B7AF4D7` | Barrier, no entry | 1 |  |
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Megamundo, offices, lift shaft: `DN28_OFF_1_E1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x3B160C3F` | Shaft, rails · Shaft · Lift cabin | 279 |  |
| `0x5174FCA1` | Shaft · Lift, cable | 2 |  |
| `dn28_off_1_e1_cable_01` | Cables 1 | 1 |  |
| `0xC8ABE354` | Lift door, destroyed | 1 |  |

## Mobile home: `FH_SHL05_TRL_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `fh_shl05_trl1b_ransacked` | Ransacked | 249 | yes |
| `fh_shl05_trl1b_inhabited` | Lived in | 196 |  |

## Mobile home, ground floor: `FH_SHL01_TRL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `fh_shl01_trl1b_ransacked` | Ransacked | 249 |  |
| `fh_shl01_trl1b_inhabited` | Lived in | 231 | yes |
| `fh_shl01_trl1b_myways` | My Ways posters and road signs | 36 | yes |
| `artwork` | Works of art | 6 |  |

## Mobile home, ground floor: `INT_TRL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_trl_1_party` | Party | 144 | in some copies |
| `set_int_trl_1_wrestling` | Wrestling | 119 | in some copies |
| `set_int_trl_1_residential` | Home style | 112 | in some copies |
| `0x8B4F4630` | Sofa · Posters, bedroom · Bedroom, house | 94 | in some copies |
| `0x1A2EBD7C` | Living room, kitchen, cannabis · Posters, bedroom · Hanging weeds | 91 | in some copies |
| `0x25DC3822` | Living room, kitchen, Hollow Earth · T-shirt, round neck, on a hanger · Bedroom, Hollow Earth | 53 | in some copies |
| `int_trl_1_cash` | Cash | 8 | in some copies |
| `set_ma_mar_03_branding` | Brand signs, district MA | 6 | in some copies |
| `0x19892430` | Beer, Barracho, pack · Drugs, commercial, meth, wrapped · Crisps, Flaming-Os | 5 | in some copies |
| `set_int_trl_1_myways` | My Ways posters and road signs | 4 | in some copies |
| `0x82E718A1` | Beer, Barracho, pack · Ammo box · Ammo box, shotgun | 4 | in some copies |
| `0x1345B7C9` | Beer, Barracho, pack · Wallet · Cigarettes, Redwood | 3 | in some copies |
| `set_int_trl_1_lights` | Lights | 3 | in some copies |
| `0x48EB7DC6` | Pills, commercial, bottle | 1 | in some copies |

## Mobile home, ground floor: `INT_TRL_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_trl_2_clutter_med_1` | Clutter, average 1 | 271 | in some copies |
| `set_int_trl_2_party_1` | Party 1 | 266 | in some copies |
| `set_int_trl_2_gang_2` | Gang 2 | 252 | in some copies |
| `0xABA8EDA4` | Mobile home · Bedroom · Mobile home, cloth | 249 | in some copies |
| `0x22A2A025` | Mobile home · Bedroom · Double bed | 233 | in some copies |
| `0xF849E451` | Mobile home, dirt · Dirt, bedroom · Double bed | 223 | in some copies |
| `set_int_trl_2_gang_1` | Gang 1 | 222 | in some copies |
| `set_int_trl_2_dated_1` | Dated style 1 | 204 | in some copies |
| `set_int_trl_2_clutter_2` | Clutter 2 | 202 | in some copies |
| `set_int_trl_2_hunting_1` | Hunting 1 | 171 | in some copies |
| `set_int_trl_2_traditional_2` | Traditional style 2 | 162 | in some copies |
| `set_int_trl_2_med_1` | Average version 1 | 150 | in some copies |
| `set_int_trl_2_vehicle_1` | Vehicle 1 | 149 | in some copies |
| `0x5D1A18BC` | Sofa · Dining table · Coffee table | 144 |  |
| `set_int_trl_2_clutter_3` | Clutter 3 | 144 | in some copies |
| `0x55DCDFC9` | Mobile home, meth · Meth, bedroom · Bathroom, dirty | 131 | in some copies |
| `set_int_trl_2_squatter_1` | Squatter 1 | 128 | in some copies |
| `set_int_trl_2_traditional_1` | Traditional style 1 | 125 | in some copies |
| `set_int_trl_2_clutter_1` | Clutter 1 | 110 | in some copies |
| `0x4B7A9C3A` | Fridge · Chest of drawers · Cooker | 104 | in some copies |
| `set_int_trl_2_reptile_1` | Reptile 1 | 104 | in some copies |
| `0x4025C66E` | Mobile home, mess · Rubbish, armchair · Rubbish, motel | 81 | in some copies |
| `set_int_trl_2_cat_1` | Cat 1 | 79 | in some copies |
| `set_int_trl_2_remodelling_1` | Works 1 | 73 | in some copies |
| `0xD890A11E` | Toy, teddy bear · Ornament · Figurine | 66 | in some copies |
| `set_int_trl_2_traditional_3` | Traditional style 3 | 61 |  |
| `0x64B0E8F5` | Drugs, bedroom · Workbench, wood · Rubbish, shelves | 57 | in some copies |
| `set_int_trl_2_damaged_1` | Damaged 1 | 51 | in some copies |
| `set_int_trl_2_squatter_2` | Squatter 2 | 36 | in some copies |
| `set_int_trl_2_decor_dog_1` | Decoration, dog 1 | 33 | in some copies |
| `0x162B2668` | Potted plant, bouquet, medium · Mobile home, pet · Bed, animal | 32 | in some copies |
| `0x40E49953` | Mobile home, dirt · Dirt, bedroom · Bathroom, dirty | 30 | in some copies |
| `set_int_trl_2_fish_1` | Fish 1 | 19 | in some copies |
| `0x8A969DC8` | Adult magazine · Toy · Toy, egg | 17 | in some copies |
| `0x1D195829` | National flag · Flag, Henshaw · Election sign, Henshaw | 11 | in some copies |
| `0x25AE6BB7` | Election sign, Krever · Mug, US flag · Mug, We Bite | 11 |  |
| `0xFF5BAA30` | Beer, Logger, pack · Bag, commercial, trauma kit · Drugs, commercial, meth, wrapped | 8 | in some copies |
| `int_trl_2_base` | Base furnishing | 7 |  |
| `0x26EC87EF` | Beer, Logger, pack · Ammo box, shotgun · Drugs, commercial, wrapped | 7 | in some copies |
| `0x4B180F76` | Beer, Logger, pack · Bowl, fruit · Jar | 7 | in some copies |
| `set_int_trl_2_door_frame_01` | Door frame 1 | 7 | yes |
| `set_int_trl_2_lighting_med` | Lighting, average | 7 | in some copies |
| `0xB8317502` | Ceiling fan with light · Hanging lamp, shade · Vanity unit | 7 | in some copies |
| `0xFBDF9021` | Bag, groceries, empty · Drugs, commercial, wrapped · Ammo box, pistol | 7 | in some copies |
| `0x2011C265` | Drugs, commercial, cannabis, wrapped · Drugs, commercial, wrapped · Ammo box | 6 | in some copies |
| `0x43AD1ACC` | Beer, Lavazas, pack · Wrench · Ammo box, pistol | 6 | in some copies |
| `0x452E8F30` | Toolbox · Bag, groceries, empty · Fuel can | 6 | in some copies |
| `0x50CC5379` | Crate, beer, Patriot · Fuel can · First aid kit | 6 | in some copies |
| `0x6C4469C7` | Beer, Lavazas, pack · Bag, commercial, first aid kit · Ammo box, revolver | 6 | in some copies |
| `0x7D4F2909` | Cool box · Bowl, fruit · Beer, Patriot, pack | 6 | in some copies |
| `0x8434F99E` | Beer, Lavazas, pack · Drugs, commercial, wrapped · Ammo box, pistol | 6 | in some copies |
| `0x8D32ED96` | Beer, Lavazas, pack · Ammo box, sniper rifle · Wallet | 6 | in some copies |
| `0x9EC47FA9` | Mobile home · Guitar, acoustic · Wind chimes | 6 | in some copies |
| `0xC846FA50` | Beer, Lavazas, pack · Drugs, commercial, meth, wrapped · Ammo box, shotgun | 6 | in some copies |
| `set_int_trl_2_tnt_curtains_1` | Curtains 1, colour to choose | 6 | in some copies |
| `set_int_trl_2_alligator_1` | Alligator 1 | 5 | in some copies |
| `set_int_trl_2_myways` | My Ways posters and road signs | 5 |  |
| `0x7F626ED0` | Crisps, Flaming-Os · Knife, fillet · Cigarettes, Redwood | 5 | in some copies |
| `0x89BEDEA2` | Photo frame · Calendar, animal · Poster, animal | 5 | in some copies |
| `0x909C58A8` | Fuel can · Crisps · Spanner | 5 | in some copies |
| `0xA30910C6` | Poster, garage · Photo frame, car | 5 |  |
| `set_int_trl_2_tnt_curtains_2` | Curtains 2, colour to choose | 5 | in some copies |
| `0xCD2AD21C` | Puzzle piece, alligator | 5 | in some copies |
| `0xF137D407` | Drugs, commercial, meth, wrapped · Ammo box · Knife, fillet | 5 | in some copies |
| `0x3DBDD22C` | Flush light, bowl · Bulb | 4 | in some copies |
| `0x65CFE829` | Puzzle piece, mermaid · Poster, comic | 4 | in some copies |
| `0x66F292D9` | Jar · Cigarettes, Redwood · Pills, commercial, bottle | 4 | in some copies |
| `0xA1CBFB07` | Beer, Barracho, pack · Crisps, bag · Handgun, small | 4 | in some copies |
| `0xA7F9310D` | Crisps, bag · Wallet · Cigarettes, Redwood | 4 |  |
| `0x68456E6C` | Puzzle piece, mermaid · Puzzle piece, flamingo | 3 | in some copies |
| `0x731A6D16` | Puzzle piece, alligator | 3 | in some copies |
| `0x982E4318` | Toolbox · Knife, fillet · Pills, commercial, bottle | 3 | in some copies |
| `0x9A65F9BF` | Drugs, commercial, wrapped · Spanner · Cigarettes, Redwood | 3 | in some copies |
| `0xACDAB6B0` | Cigarettes, Redwood · Pills, commercial, bottle · Knife, vegetable | 3 | in some copies |
| `0xB1CBF9BD` | Drugs, commercial, cannabis, wrapped · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0xB3C601FD` | Flush light, bowl | 3 | in some copies |
| `0xCCF410E7` | Cigarettes, Redwood · Candy bar, candy box · Pills, commercial, bottle | 3 | in some copies |
| `set_tw10_09d_branding` | Brand signs, district TW | 3 | in some copies |
| `0xF9149923` | Mobile home, ceiling · Ceiling, bathroom · Ceiling, bedroom | 3 | yes |
| `0x341A9FA2` | Drugs, commercial, cannabis, wrapped · Cigarettes, Redwood | 2 | in some copies |
| `0x550A5461` | Pills, commercial, bottle · Pile of cash, commercial | 2 | in some copies |
| `set_int_trl_2_toilet_dirty_1` | Toilet, dirty 1 | 2 | in some copies |
| `set_int_trl_2_beam_1` | Beams 1 | 2 | in some copies |
| `set_int_trl_2_bed_clutter_1` | Bed, untidy 1 | 2 | in some copies |
| `0x05DA063E` | Floor, bedroom | 1 | in some copies |
| `0x06379262` | Mobile home | 1 | in some copies |
| `set_int_trl_2_tnt_counters_2` | Counters 2, colour to choose | 1 | in some copies |
| `0x1335A0F5` | Floor, bedroom | 1 | in some copies |
| `0x146DAECE` | Mobile home, wall | 1 | in some copies |
| `0x2792D518` | Mobile home, wall | 1 | in some copies |
| `0x28769CA6` | Mobile home, floor | 1 | in some copies |
| `set_int_trl_2_tnt_cabinets_3` | Cabinets 3, colour to choose | 1 | in some copies |
| `0x32A18B1A` | Wall, kitchen, paper | 1 | in some copies |
| `0x35EC71CB` | Mobile home, wall | 1 | in some copies |
| `0x3641383B` | Mobile home, floor | 1 | in some copies |
| `set_int_trl_2_tnt_cabinets_2` | Cabinets 2, colour to choose | 1 | in some copies |
| `0x408F7BA8` | Floor, bedroom | 1 | in some copies |
| `0x44F674DE` | Floor, bathroom | 1 | in some copies |
| `0x4D6F7AC7` | Wall, bedroom | 1 | in some copies |
| `0x58B30DA0` | Wall, bathroom | 1 | in some copies |
| `0x5B330222` | Mobile home, floor | 1 | in some copies |
| `0x64E36F9D` | Wall, kitchen, paper | 1 | in some copies |
| `0x6BD933EC` | Wall, bathroom | 1 | in some copies |
| `0x73FBCFBB` | Counter, kitchen | 1 | in some copies |
| `0x74DDB577` | Mobile home, floor | 1 | in some copies |
| `int_trl_2_branding_henshaw` | Henshaw election posters | 1 | in some copies |
| `0x874DEAD5` | Wall, bathroom | 1 | in some copies |
| `set_int_trl_2_lightswitch_01` | Light switch 1 | 1 | in some copies |
| `set_int_trl_2_tnt_counters_1` | Counters 1, colour to choose | 1 | in some copies |
| `set_int_trl_2_tnt_cabinets_1` | Cabinets 1, colour to choose | 1 | in some copies |
| `set_int_trl_2_tw10_05c_brand_01` | Brand signs 1, district TW | 1 |  |
| `0x9C6718B9` | Wall, bedroom | 1 | in some copies |
| `0xA639182D` | Mobile home, floor | 1 | in some copies |
| `0xACF736B1` | Mobile home, MyWays | 1 | in some copies |
| `0xAE24BC34` | Wall, bedroom | 1 | in some copies |
| `int_trl_tw3_08_branding` | Brand sign | 1 |  |
| `0xC59BD6F2` | Mobile home, floor | 1 | in some copies |
| `set_int_trl_2_tnt_cabinets_5` | Cabinets 5, colour to choose | 1 | in some copies |
| `0xCFEE0AD3` | Floor, bathroom | 1 | in some copies |
| `set_int_trl_2_lightswitch_04` | Light switch 4 | 1 | in some copies |
| `0xD86EFC98` | Mobile home, floor | 1 | in some copies |
| `0xDB228203` | Mobile home, floor | 1 | in some copies |
| `set_int_trl_2_lightswitch_02` | Light switch 2 | 1 | in some copies |
| `set_int_trl_2_tnt_curtains_3` | Curtains 3, colour to choose | 1 | in some copies |
| `set_int_trl_2_tnt_counters_3` | Counters 3, colour to choose | 1 | in some copies |
| `set_int_trl_2_lightswitch_03` | Light switch 3 | 1 | in some copies |
| `0xFE5767A5` | Floor, bathroom | 1 | in some copies |
| `set_int_trl_2_tree_02` | Tree 2 | 0 | in some copies |

## Mobile home, ground floor: `INT_TRL_3_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xA2D1A41D` | Mobile home, fittings · Bathroom · Double bed | 307 | in some copies |
| `set_int_trl_3_squatter` | Squatter | 283 |  |
| `set_int_trl_3_clutter_dressing` | Clutter and furniture | 248 | in some copies |
| `0xA1CAF1BC` | Mobile home, fittings · Bathroom · Single bed | 242 | in some copies |
| `set_int_trl_3_traditional_dressing` | Traditional furniture | 192 | in some copies |
| `0x2FCC2097` | Mobile home · Wardrobe · Ceiling fan with light | 169 | in some copies |
| `0xCF0FDB9C` | Mobile home, fittings · Workbench, wood · Table saw | 167 | in some copies |
| `set_int_trl_3_remodelling` | Works | 160 | in some copies |
| `0xDCD07D0B` | Metal shelf · Cardboard box, flat · Cardboard box | 108 | in some copies |
| `0xC825E453` | Outside of the mobile home, wear · Sofa · Chair, rocking | 85 | in some copies |
| `set_int_trl_3_bar_dressing_2` | Bar, furnished 2 | 57 | in some copies |
| `0x2C9C138B` | Double bed · Sofa · Chest of drawers | 56 |  |
| `0x443290C3` | Double bed · Sofa · Wheelchair, broken | 47 | in some copies |
| `0x9BF78BF7` | Double bed, ornate · Sofa · Coffee table | 46 | in some copies |
| `set_int_trl_3_bar_dressing_1` | Bar, furnished 1 | 37 | in some copies |
| `0x51E64CF0` | Pile · Wardrobe · Cardboard box, pile | 37 |  |
| `0xA964D295` | Light switch · Socket, wall | 29 | yes |
| `set_int_trl_3_clutter_dressing_2` | Clutter and furniture 2 | 28 | in some copies |
| `set_int_trl_3_clutter_dressing_1` | Clutter and furniture 1 | 19 | in some copies |
| `0xA5192E9D` | Ceiling fan with light · Floor lamp · Desk lamp | 16 |  |
| `0x27922D5B` | Ceiling fan with light · Floor lamp · Flush light, bowl | 14 | in some copies |
| `0x811B3F98` | Ceiling fan with light · Floor lamp, lampshade · Table lamp, urn | 14 | in some copies |
| `0xAFBCA215` | Dog, bed · Pet food · Safe, small, keypad | 13 | in some copies |
| `set_int_trl_3_doors_tnt` | Doors, colour to choose | 12 | yes |
| `0x0E48DD75` | Ceiling fan with light · Floor lamp, lampshade · Desk lamp | 10 | in some copies |
| `0xF9AD4364` | Safe, small, keypad · Bowl, fruit · Beer, Lavazas, pack | 10 | in some copies |
| `int_trl_3_lighting_bar` | Lighting of the bar | 9 | in some copies |
| `int_trl_3_lighting_remodelling` | Lighting, during the works | 9 | in some copies |
| `0x388184B3` | Wardrobe · Chest of drawers · Coffee table | 8 | in some copies |
| `0xE437B36D` | Floor lamp, lampshade · Flush light, bowl · Bulb | 7 |  |
| `set_int_trl_3_walls_3` | Walls 3 | 6 |  |
| `0x1D731FAD` | Crate, beer, Logger · Safe, small, key lock · Jar | 6 | in some copies |
| `set_int_trl_3_walls_2` | Walls 2 | 6 | in some copies |
| `set_int_trl_3_tnt_walls_1` | Walls 1, colour to choose | 6 | in some copies |
| `set_int_trl_3_bar_floors` | Bar, floors | 6 | in some copies |
| `0x9880589F` | Outside of the mobile home, frilly curtains · Frilly curtains, bedroom · Cloth | 6 | in some copies |
| `set_int_trl_3_tnt_floors_2` | Floors 2, colour to choose | 6 | in some copies |
| `set_int_trl_3_floors_3` | Floors 3 | 6 |  |
| `0xC13A6B84` | Details, bathroom | 6 | in some copies |
| `set_int_trl_3_floors_4` | Floors 4 | 6 | in some copies |
| `set_int_trl_3_tnt_floors_1` | Floors 1, colour to choose | 6 | in some copies |
| `set_int_trl_3_tnt_curtains_1` | Curtains 1, colour to choose | 6 | in some copies |
| `set_int_trl_3_floors_6` | Floors 6 | 6 | in some copies |
| `0x24D3FAEF` | Outside of the mobile home · Mobile home · Curtains, bedroom | 5 | in some copies |
| `0x0022FAE9` | Outside of the mobile home · Bedroom · Mobile home, bed | 4 | in some copies |
| `0x27A295D7` | Outside of the mobile home · Mobile home · Bedroom | 4 | in some copies |
| `0x3B9A51A5` | Beer, Lavazas, pack · Drugs, commercial, cannabis, wrapped · Cigarettes, Redwood | 4 | in some copies |
| `set_int_trl_3_cobwebs` | Cobwebs | 4 |  |
| `set_int_trl_3_curtains_2` | Curtains 2 | 4 | in some copies |
| `0xABA133B1` | Mug, Hollow Earth · Mug, alien · Book to read, Hollow Earth | 4 | in some copies |
| `set_int_trl_3_walls_tint_4` | Walls 4, colour to choose | 4 | in some copies |
| `0x048FCAC2` | Hammer · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0x13A14552` | Mobile home · Mug, alien · Sign, alien | 3 | in some copies |
| `0x29F1DD85` | Mobile home, wall · Mobile home, bed, wall · Mobile home, bath, wall | 3 | in some copies |
| `set_int_trl_3_walls_5_tint` | Walls 5, colour to choose | 3 | in some copies |
| `0x6238D821` | Sofa · Armchair | 3 |  |
| `0xA39A798B` | Cool box · Bag, commercial, first aid kit · Cigarettes, Redwood | 3 |  |
| `0xC4C0C6CA` | Bar, bunting, cloth · Bar · Bar, brand sign | 3 | in some copies |
| `0xE5D692D2` | Fridge · Cooker | 3 | in some copies |
| `set_int_trl_3_walls_4` | Walls 4 | 3 | in some copies |
| `0x195E2AB6` | Outside of the mobile home · Bathroom | 2 | in some copies |
| `0x9D1844D9` | Mobile home, bed · Mobile home, bath | 2 | in some copies |
| `0xFC4AB477` | Puzzle piece, alligator | 2 | in some copies |
| `0x09E7F5F0` | Outside of the mobile home | 1 |  |
| `0x11C03D89` | Mobile home, bath, ceiling | 1 |  |
| `0x921D70A0` | Brand sign, Henshaw | 1 | in some copies |
| `set_int_trl_3_brand_election` | Election posters | 1 |  |
| `0xA4D21019` | Suspended ceiling, bathroom | 1 | in some copies |
| `0xA73F2176` | Sofa | 1 | in some copies |
| `0xCDAD468D` | Mobile home | 1 | in some copies |
| `0xEC1A3553` | Crisps | 1 | in some copies |
| `0xF637A3B0` | Outside of the mobile home, suspended ceiling | 1 | in some copies |
| `0xFAD4C7E9` | Brand sign | 1 | in some copies |

## Mobile home, ground floor: `INT_TRL_5_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xE4C318F3` | Beach · House, kitchen · Double bed, ornate | 260 | in some copies |
| `0xB130CFE7` | UFO · UFO, bed · Double bed | 257 | in some copies |
| `0x24678B72` | Brand sign · Double bed · Brand sign, bed | 216 | in some copies |
| `0xB91D6C66` | Double bed · Workbench, wood · Painting, easel | 216 | in some copies |
| `0xA952441F` | House, kitchen · Double bed · Armchair | 206 | in some copies |
| `0xEE1DC226` | Party · Bed, party · Sofa | 195 | in some copies |
| `0x4F72EE95` | Beach · House, kitchen · Potted plant, parlour palm | 192 | in some copies |
| `0xDCDC9FA4` | Party · Double bed · Bed, party | 186 | in some copies |
| `0xA0228649` | Squat · Squat, cloth · Squat, bed | 178 | in some copies |
| `0x85A70D52` | House, kitchen · Double bed · Sofa | 149 | in some copies |
| `0x62EBBBA7` | Fridge · Potted plant, snake plant · Door, folding | 120 | in some copies |
| `0xEE607E48` | Fridge · Potted plant, snake plant · Console table | 118 | in some copies |
| `0xB17FF814` | Damaged · ID card · Squat, cloth | 112 | in some copies |
| `0x1AF23262` | Floor, house · House, kitchen · Damaged curtain, cloth | 90 | in some copies |
| `0x844640F2` | Counter, kitchen · Plastic table · Table, metal | 85 | in some copies |
| `0x4E74B1FF` | Shelf, book · Clothes, bag · Cardboard box, flat | 76 | in some copies |
| `0xE76EB507` | Clutter, medium · Laundry basket · Pillow | 65 | in some copies |
| `0xA0A1D658` | Bed tray · Wheelchair, folded · Backpack | 57 | in some copies |
| `0x61825816` | Broom · Backpack · Crate, beer, Logger | 51 | in some copies |
| `0x55E382DB` | Damaged · Bed, damaged · Counter, kitchen | 45 | in some copies |
| `0x2883F594` | Double bed · Sofa · Console table | 32 | in some copies |
| `0xBCFC8F11` | Rubbish, plastic chair · Plastic crate · Rubbish, TV | 32 | in some copies |
| `0x860205D8` | Cupboards, kitchen, open · Door, folding · Cardboard box, flat | 30 | in some copies |
| `0xF0AC98CF` | Walking frame · Bed, animal · Oxygen cylinder | 29 | in some copies |
| `0x424CFCAF` | Double bed · Sofa · Dining table | 27 | in some copies |
| `0x9985FDC8` | Armchair · Console table · Chest of drawers | 26 | in some copies |
| `0xB40CF006` | Double bed · Sofa · Chest of drawers | 26 | in some copies |
| `0xE26F4454` | Toilet, portable · Toilet roll, pack · Bucket | 25 | in some copies |
| `0x9FA51309` | National flag · Jackhammer · Bucket | 21 | in some copies |
| `0x0AFB775F` | Double bed · Dining table · Clutter, boxes | 19 | in some copies |
| `0x98E87324` | Ceiling fan with light · Floor lamp, lampshade · Table lamp, urn | 10 |  |
| `0x067E404A` | Ceiling fan with light · TV · Table lamp, urn | 9 |  |
| `0x4928ED37` | Ceiling fan with light · Floor lamp, lampshade · Table lamp, urn | 8 |  |
| `0x7863339D` | TV · Table lamp, urn · Hanging lamp, drum | 8 |  |
| `0xA061108D` | Ceiling fan with light · Floor lamp, lampshade · TV | 8 | in some copies |
| `0xAA57BBB0` | Cool box · Bag, groceries, empty · Jar | 8 | in some copies |
| `0xB6AB67FA` | Mess · Plastic table, folding · Rubbish, glass | 8 |  |
| `0x8011E86D` | TV · Table lamp, urn · Floor lamp | 7 |  |
| `set_int_trl_5_lighting_dressing_01` | Lamps 1 | 7 | in some copies |
| `0xC61AE16B` | Ceiling fan with light · Floor lamp, lampshade · Table lamp, urn | 7 |  |
| `0xC8BFAAE4` | Election · Plastic crate · Bunting | 7 | in some copies |
| `0x10514861` | Beer, Patriot, pack · Ammo box · Knife, fillet | 6 | in some copies |
| `0x38F9DA42` | Floor lamp, lampshade · TV · Table lamp, lampshade | 6 |  |
| `0x49A8D79A` | Toolbox · Golf, sports · Knife, fillet | 6 | in some copies |
| `0x5094C680` | Beer, Patriot, pack · Drugs, commercial, cannabis, wrapped · Crisps, bag | 6 | in some copies |
| `0x5DD63A6D` | Gas tank · Bag, commercial, trauma kit · Wallet | 6 | in some copies |
| `0xCEA4788A` | Ceiling fan with light · Flush light, bowl · Bulb | 6 | in some copies |
| `0xEB90F086` | Election · National flag · Cup, flags | 6 | in some copies |
| `0x341C71EB` | Beer, Barracho, pack · Crisps, bag · Cigarettes, Redwood | 5 | in some copies |
| `0x3F5F0F25` | Toolbox · Lockbox · Wallet | 5 | in some copies |
| `set_int_trl_5_lighting_dressing_02` | Lamps 2 | 5 | in some copies |
| `0x61A5D5A8` | Bed, animal · Pet food · Dog, bowl | 5 | in some copies |
| `0x6DA94825` | Beer, Logger, pack · Jar · Cigarettes, Redwood | 5 | in some copies |
| `0x73720C8F` | Lockbox · Bowl, fruit · Jar | 5 | in some copies |
| `0x83B91C87` | Golf, bag · Book to read · Golf, marker | 5 | in some copies |
| `0x9178ED83` | Curtain, cloth · Curtains | 5 | in some copies |
| `0xAB970A46` | Flush light, bowl · Fluorescent work light | 5 | in some copies |
| `0xAFAF0B73` | Crisps, Flaming-Os · Book to read, ashes · Cigarettes, Redwood | 5 | in some copies |
| `0xCCBBEB79` | Bath, cabinet · Oil, lamp · Fuel can | 5 | in some copies |
| `0xDAA08706` | Beer, Barracho, pack · Beer, Barracho, open can | 5 | in some copies |
| `0x13F11FC0` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `0x1CDEAA91` | Poster, comic · Poster, game, retro | 4 | in some copies |
| `0x26324442` | Door, 1.1 m · Door frame, 1.1 m | 4 | in some copies |
| `0x48FCFE5D` | Lockbox · Cigarettes, Redwood · Knife | 4 | in some copies |
| `0x59DEE86F` | Beer, Patriot, pack · Ammo box, pistol · Cigarettes, Redwood | 4 | in some copies |
| `0x5D655B21` | Flush light, bowl · Bulb | 4 | in some copies |
| `0x8F962B90` | Toolbox · Beer, Logger, pack · Cigarettes, Redwood | 4 | in some copies |
| `0x94006B0E` | Beer, Lavazas, pack · Wallet · Cigarettes, Redwood | 4 | in some copies |
| `0xA233B132` | Photo frame · Candle | 4 | in some copies |
| `0xB63C1E3F` | Bag, groceries, empty · Jar · Wallet | 4 | in some copies |
| `0xEB369A97` | Beer, Patriot, pack · Drugs, commercial, meth, wrapped · Ammo box, pistol | 4 | in some copies |
| `0xFC1A5EC2` | Beer, Barracho, pack · Beer, Patriot, pack · Ammo box, pistol | 4 | in some copies |
| `0x1B988D57` | Wall, kitchen and living room · Wall, bed · Wall, bathroom | 3 | in some copies |
| `0x3FFAB233` | Wear · Wear, bed · Wear, bathroom | 3 | in some copies |
| `0x47FE68A8` | Jar · Bag, commercial, first aid kit · Cigarettes, Redwood | 3 | in some copies |
| `0x727ABB1A` | Wall, kitchen and living room · Wall, bed · Wall, bathroom | 3 | in some copies |
| `0x802CD67E` | Wall, kitchen and living room · Wall, bed · Wall, bathroom | 3 | in some copies |
| `0xBD157992` | Bag, groceries, empty · Beer, Logger, pack · Cigarettes, Redwood | 3 | in some copies |
| `0x3C5E1B7E` | Floor, kitchen and living room · Floor, bed | 2 | in some copies |
| `0x3FD15B33` | Cigarettes, Redwood · Pills, commercial, bottle | 2 | in some copies |
| `0x6A35772C` | Floor, kitchen and living room · Floor, bed | 2 | in some copies |
| `int_trl_5_branding_henshaw` | Henshaw election posters | 2 | in some copies |
| `0x73A20A05` | Floor, kitchen and living room · Floor, bed | 2 | in some copies |
| `0x800522D7` | Puzzle piece, alligator · Puzzle piece, mermaid | 2 | in some copies |
| `0xC9D40C66` | Pills, commercial, bottle | 2 |  |
| `0x05F66546` | TV | 1 | in some copies |
| `0x1D85AFE5` | Mobile home, cracks | 1 | in some copies |
| `0x23C0F54C` | Pile of cash, commercial | 1 |  |
| `0x5F47BD13` | Pills, commercial, bottle | 1 | in some copies |
| `0xAB3E7B32` | Counter, kitchen | 1 | in some copies |
| `0xAE539AAD` | Mesh | 1 |  |
| `0xAEB636C2` | Drugs, commercial, cannabis, wrapped | 1 |  |
| `0xB90F11A4` | Candy bar, Meteorite | 1 | in some copies |
| `0xDC4B0935` | Cupboards, kitchen | 1 | in some copies |
| `0xE660273F` | Bathroom, tiles | 1 | in some copies |
| `0x766C0CA6` | Nothing to see | 0 |  |

## Mobile home, ground floor: `INT_TRL_6_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_style_drugs` | Style, drugs | 233 |  |
| `0x61E78926` | Bed · Cloth · Double bed | 223 | yes |
| `set_style_drugs_02` | Style, drugs 2 | 198 |  |
| `0x85510649` | Bedroom · Cloth · Cardboard box, pile | 64 |  |
| `set_style_02` | Style 2 | 63 |  |
| `set_style_01` | Style 1 | 58 |  |
| `set_burnt_02` | Burnt 2 | 24 |  |
| `set_burnt` | Burnt | 20 |  |
| `0xEF3D120C` | Gun case · Lockbox · Ammo box, assault rifle | 8 |  |
| `0xEAE1B642` | Bag, groceries, empty · Beer, Lavazas, pack · Knife, fillet | 5 | yes |

## Moonstone Boutique, accessories shop, ground floor: `KY50_ACC_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAC3350B8` | Paint · Toothbrush · Shell | 8 | yes |
| `ky50_acc_1_drugs` | Drugs | 4 |  |
| `ky50_acc_safe` | Safe, medium, key lock · Litter · Mug | 4 |  |
| `ky50_acc_lockbox` | Lockbox · Litter · Mug | 4 | yes |
| `0x17D04B4B` | Till | 1 | yes |
| `0xBA85A1C5` | Nothing to see | 0 |  |

## Motel, ground floor: `INT_MOT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x449595A8` | Floor · Sign · Desk, motel | 142 | in some copies |
| `0x18F3BABD` | Floor · Ceiling · Sign | 117 | in some copies |
| `set_int_mot_1_wall_cracks` | Wall, cracks | 1 | in some copies |
| `set_int_mot_1_tnt_walls_1` | Walls 1, colour to choose | 1 | yes |

## Mount Hailes Club, offices, ground floor: `NB_LEL05_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nb_lel05_off_1_com_drugs_pharma` | Drugs, medicines | 7 | yes |
| `0x43FC1DDA` | Cigar box, Macizo · Pills, commercial, bottle | 4 | yes |
| `nb_lel05_off_1_cash` | Cash | 2 | yes |

## NINE1NINE, nightclub, ground floor: `DN03B_CLB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8FD1FF73` | Cash, commercial, strap, wrapped | 24 |  |
| `dj_set_1` | DJ equipment 1 | 8 | yes |
| `vip_table` | VIP table | 7 |  |
| `0x739769D3` | Stage · Rolling scaffold · Beer, Barracho, open bottle | 3 |  |

## National Coast Guard, military building, ground floor: `LO_RTRK01_MIL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## National Coast Guard, warehouse, ground floor: `VI14_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x076DC6F0` | Cocaine, bale · Cocaine, bale, damaged | 185 |  |
| `0x8926D8B3` | Stepladder · Trolley, flatbed · Cargo ship, life jacket, box | 20 |  |
| `0x41C0E4E8` | Crate, pallet · Crate · Crate, container | 8 | yes |

## Neo Paloma Apts, apartment building, floor 1: `DS01B_APT_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD4E303E6` | Pool, entrance hall · Balloon, display · AudaCity sculpture, tile | 43 |  |
| `default` | As usual | 10 | yes |
| `ds01b_apt_1_pool_shootout` | Pool, after a shootout | 7 |  |

## Neo Paloma Apts, apartment building, ground floor: `DS01B_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0CD4EC08` | Sculpture · Light · Balloon, cluster | 73 |  |
| `default` | As usual | 3 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## New Quay Plaza, offices: `DN21_OFF_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## New Shores Apts, apartment building, ground floor: `SB28B_APT_2_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `character_pickups` | Things of the characters | 1 | yes |
| `0xBE951528` | Pile of cash, commercial | 1 | yes |
| `sb28b_apt_2_sign` | Sign | 1 |  |

## Nifty Threads, clothes shop, ground floor: `KY44_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 71 |  |
| `0x2EF74352` | Shirt, office, on a hanger · Tops, mix, on a hanger · Shirt, casual, on a hanger | 33 | yes |
| `0x17D04B4B` | Jacket, on a hanger · Shirt, casual, on a hanger · Track jacket, on a hanger | 28 | yes |
| `0x6363DFC6` | Jersey, rugby, on a hanger · Tops, mix, on a hanger · Shirt, casual, mix, on a hanger | 28 | yes |

## Nightclub, ground floor: `SB01_CLB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x967FDDAB` | Champagne, Blêuter'd, ice bucket · Champagne, bottle · Cocktail | 232 |  |
| `set_3` | Champagne, Blêuter'd, ice bucket · Ice, bucket · Champagne, ice bucket | 74 |  |
| `set_1` | Champagne, Blêuter'd, ice bucket · Ice, bucket · Champagne, ice bucket | 73 |  |
| `set_5` | Champagne, Blêuter'd, ice bucket · Ice, bucket · Champagne, ice bucket | 69 |  |
| `set_2` | Champagne, Blêuter'd, ice bucket · Ice, bucket · Champagne, ice bucket | 67 |  |
| `set_6` | Champagne, Blêuter'd, ice bucket · Ice, bucket · Jug, water | 65 |  |
| `set_4` | Champagne, Blêuter'd, ice bucket · Ice, bucket · Champagne, ice bucket | 62 |  |
| `0xECE2D21A` | Coffee table · Bench · Stool | 16 | yes |
| `0x2FAC059E` | Mop bucket · Sign, wet floor · Dustpan | 13 |  |
| `0x75B52FBC` | Champagne, ice bucket · Champagne, bottle · Tray, waiter | 11 |  |
| `0x6FA845E2` | Coffee table · Bench · Stool | 8 |  |
| `dj_set_2` | DJ equipment 2 | 8 |  |
| `dj_set_1` | DJ equipment 1 | 4 | yes |
| `0x3390B5CE` | Stanchion | 2 |  |
| `stepladder` | Stepladder | 1 |  |
| `0xD9446287` | Barrier, rope | 1 |  |

## Nola, clothes shop, ground floor: `INT_CLT_7_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x415836EC` | Shirt, cropped, on a hanger · Skirt, long, on a hanger · Jacket, blazer, on a hanger | 53 |  |
| `0x6363DFC6` | Shirt, cropped, on a hanger · Skirt, long, on a hanger · Jacket, blazer, on a hanger | 51 | yes |
| `0x9DA04169` | Display · Shirt, casual, mix, on a hanger · Shirt, office, on a hanger | 43 |  |
| `0x2EF74352` | Shirt, casual, mix, on a hanger · Shirt, office, on a hanger · Shirt, office, on a hanger, linen | 40 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 37 |  |
| `0x33413A09` | Developer markers: grey dummies and arrows on the floor | 36 |  |
| `shop_front_ds22` | Shop front, district DS 22 | 9 | in some copies |
| `shop_front_sb15` | Shop front, district SB 15 | 9 | in some copies |
| `shop_front_tw4_20` | Shop front, district TW 4 20 | 9 | in some copies |
| `0x17D04B4B` | Display, sunglasses, tray · Sunglasses, square · Sunglasses | 7 | yes |
| `shop_front_sb39` | Shop front, district SB 39 | 5 | in some copies |
| `0x0E4D7BDE` | Mannequin, base · Mannequin | 4 | in some copies |
| `0x6270D664` | Mannequin, base · Mannequin | 4 | in some copies |
| `0x0E82B343` | Store, blinds | 1 | in some copies |

## Nova Auto Repair, storage unit, ground floor: `TW2_14_LOK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD53078F1` | Molotov cocktail · First aid kit · Pills, commercial, bottle | 3 | yes |

## Ocala Court, apartment building: `SB36_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Ocean Bay Apts, apartment building: `SB01C_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Ocean Beach Liquor, liquor store, ground floor: `SB21_LQR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 14 | yes |
| `stock_level_2` | Stock, level 2 | 1 |  |
| `stock_level_1` | Stock, level 1 | 1 |  |

## Offices: `DN19_OFF_2_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Offices: `NM30_OFF_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |

## Offices, floor 1: `INT_OFF_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_off_1_commercial_clean` | Office style, clean | 86 | in some copies |
| `0x7CDF8066` | Toilet roll, pack · Bucket · Shovel | 85 | in some copies |
| `set_int_off_1_commercial_dirty` | Office style, dirty | 85 | in some copies |
| `0x6A88E7F0` | Cabinet, office · Desk, metal · Desk | 78 | in some copies |
| `0xE97E346C` | Projector, screen · Cabinet, office · Water cooler | 76 | in some copies |
| `set_int_off_1_pizza_party` | Pizza party | 70 | in some copies |
| `set_int_off_1_security` | Security | 66 | in some copies |
| `set_int_off_1_mukbang` | Eating on camera | 61 | in some copies |
| `set_int_off_1_rural_clean` | Country style, clean | 56 | in some copies |
| `set_int_off_1_storage_room_dirty` | Storeroom, dirty | 54 | in some copies |
| `set_int_off_1_rural_dirty` | Country style, dirty | 49 | in some copies |
| `0x0D40F346` | Blood · Storage, shelf · Office desk | 47 | in some copies |
| `0x8D877C36` | Wall · Lockers, office · Laundry, bag | 39 | in some copies |
| `0x35B4A9AD` | Locker · Bin · Bench | 26 | in some copies |
| `set_int_off_1_storage_room` | Storeroom | 23 | in some copies |
| `0xBD6E875B` | Pictures · Poster, plain · Poster | 17 | in some copies |
| `0x8A8DAC1F` | Ceiling · Light panel, fluorescent · Security camera | 5 | in some copies |
| `0x8CD3B26D` | Wheelchair, folded · Oxygen cylinder · Crutch | 5 | in some copies |
| `0x13E5E718` | Wall · Calendar, beach | 4 | in some copies |
| `0x3455063A` | Wall · Marks | 4 | in some copies |
| `0x1D767423` | Door, 1 m · Door frame, 2 m | 3 | yes |
| `0x6FBE32BF` | Wall · Breeze block, paint | 3 |  |
| `0xB1FAE93D` | First aid kit · Wallet · Cigarettes, Redwood | 3 | in some copies |
| `0xDABC1B07` | Crisps, Flaming-Os · Cigarettes, Redwood · Candy bar, Meteorite | 3 | in some copies |
| `0xDF07E1BB` | Ceiling · Light panel, fluorescent | 3 | in some copies |
| `0xF1AD9FED` | Bag, commercial, first aid kit · Pills, commercial, bottle | 3 | in some copies |
| `0xFA20F689` | Bag, commercial, first aid kit · Cigarettes, Redwood · Candy bar, candy box | 3 | in some copies |
| `0x3822FD40` | Wall | 2 | in some copies |
| `0x55877604` | Wall | 2 | in some copies |
| `0x609D055E` | Bag, commercial, first aid kit · Cigarettes, Redwood | 2 | in some copies |
| `0xB2281C41` | Lockbox · Candy bar, candy box | 2 | in some copies |
| `set_off1_off_lvng_07` | Office and living room 7 | 2 | in some copies |
| `0xE91786E7` | Bag, commercial, first aid kit · Cigarettes, Redwood | 2 | in some copies |
| `0xF0E1BA70` | Bag, commercial, first aid kit · Wallet | 2 | in some copies |
| `0xF109390B` | Wall | 2 | in some copies |
| `0xF48994B5` | Wall | 2 | in some copies |
| `set_int_off_1_aircon` | Air conditioning | 1 | in some copies |
| `0x0E61E113` | Gun, posters | 1 | in some copies |
| `set_int_off_1_plastictrims` | Plastic trims | 1 | in some copies |
| `0x3302CA5D` | Nothing to see | 1 | in some copies |
| `0x37211C20` | Fluorescent work light | 1 | in some copies |
| `0x49E241A2` | Fluorescent work light | 1 | in some copies |
| `set_int_off_1_floor_carpet_tint` | Floor, carpet, colour to choose | 1 | in some copies |
| `set_nb_tpk_04` | Wall, brand sign | 1 | in some copies |
| `set_int_off_1_exposed_fittings` | Bare fittings | 1 | in some copies |
| `0x71A78A2B` | Fluorescent work light | 1 | in some copies |
| `0x75F00D82` | Nothing to see | 1 | in some copies |
| `0x8A50D81A` | Bar, protein | 1 | in some copies |
| `set_int_off_1_ceiling_wood_tint` | Ceiling, wood, colour to choose | 1 | in some copies |
| `0x91C5CB5A` | Floor | 1 | in some copies |
| `set_int_off_1_floor_lino_tint` | Floor, lino, colour to choose | 1 | in some copies |
| `0xAE684ADC` | Pile of cash, commercial | 1 | in some copies |
| `0xB6AED1D3` | Lockbox | 1 | in some copies |
| `0xE3267FE1` | Floor | 1 | in some copies |
| `0xEC3BBDD6` | Ceiling | 1 | in some copies |
| `0xF8A3E603` | Toolbox | 1 | in some copies |

## Offices, floor 1: `TW3_12_OFF_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFD54C643` | USB drive | 4 |  |

## Offices, floor 3: `DN28_OFF_1_F3A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB3E974C7` | Balloon · Table, display, cloth · TV | 72 | yes |
| `dn28_off_1_main_area_messy` | Main room, messy | 53 |  |
| `0xB17AB66B` | Plastic table · Paint, tin · Paint, tray | 10 | yes |
| `0x060DBFC9` | Sofa · Sculpture · Side table, small | 9 |  |
| `0xD89064CB` | Sofa · Sculpture · Side table, small | 9 |  |
| `0x4993ED23` | Repair · Stepladder · Paint roller | 8 |  |
| `0x984603F6` | Plastic table · Paint, tin · Paint, tray | 8 |  |
| `0x1A9BCFFA` | Blood splatter, office, 1 · Lift · Closed | 3 |  |
| `0x5D8966E5` | Blood splatter, office, 1 · Lift · Lift door, destroyed | 3 |  |
| `0x038374A9` | Lift door, modern · Closed | 2 | yes |
| `0x481B7D4B` | Lift door, modern | 1 | yes |
| `dn28_off_1_vent_closed_01` | Vent, closed 1 | 1 | yes |
| `0x61BF89C1` | Door | 1 | yes |
| `0xACA3B79F` | Door, damaged | 1 |  |
| `dn28_off_1_vent_opened_01` | Vent, open 1 | 1 |  |
| `0xE87AE8E4` | Doors, construction site | 1 |  |
| `0xAAD44873` | Nothing to see | 0 | yes |

## Offices, floor 4: `DN28_OFF_1_F4A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x09503E9D` | Injector pen · Pills, commercial, bottle | 4 | yes |
| `dn28_off_1_main_area_messy` | Main room, messy | 1 |  |
| `0xB3E974C7` | Lift door, modern | 1 | yes |

## Offices, ground floor: `INT_OFF_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_off_2_var_2` | Variant 2 | 38 | in some copies |
| `0xFB70DA65` | Garden ornament, flamingo · Trophy, deer, antlers · Beer, Dreich, pack | 35 | in some copies |
| `set_int_off_2_var_3` | Variant 3 | 30 | in some copies |
| `set_int_off_2_var_1` | Variant 1 | 29 | in some copies |
| `int_off_2_ammo_dressing` | Ammunition, laid out | 27 | in some copies |
| `set_int_off_2_shell` | Walls and floor | 6 | yes |
| `0xA3246406` | Cool box · Beer, Barracho, pack · Crisps, Flaming-Os | 5 | in some copies |
| `0xC5CAD3D5` | Droppings · Toilet | 2 | in some copies |
| `0xE1DDCFE0` | Graffiti · Graffiti, birds | 2 | in some copies |
| `int_off_2_branding_graffiti` | Graffiti | 1 | in some copies |
| `0xC2D8B3E5` | Toilet, mess | 1 |  |

## Offices, ground floor: `TW2_13_OFF_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw2_13_off_1_drugs` | Drugs | 2 | yes |
| `0xA0FC5BEB` | Pills, commercial, bottle | 1 | yes |

## One Eyed Willie's, custom garage, ground floor: `NB_RNF01_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## One Stop Liquor, liquor store, ground floor: `KY23_LQR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 6 | yes |

## One Stop Liquor, liquor store, ground floor: `SB47_LQR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |

## Onyx Salon, hair salon, ground floor: `NM01B_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 3 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## Oomph!, hair salon, ground floor: `NB15B_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 5 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## Otaria, yacht, ground floor: `INT_YHT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `dj_set_1` | DJ equipment 1 | 9 | yes |
| `0x63A63497` | Dress | 3 |  |
| `0x19250F13` | Dress | 1 | yes |
| `0x2762AB8E` | Dress | 1 | yes |
| `0x6BB5343A` | Dress | 1 | yes |

## Ozius, apartment building: `NM08_APT_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## P. B. Luxury Condos, roof access, ground floor: `DS32_RFA_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## P. B. Luxury Condos, roof access, ground floor: `DS32_RFA_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Paint shop, ground floor: `INT_PNS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_pns_1_dressing_01a` | Furniture and objects 1A | 196 | in some copies |
| `int_pns_1_dressing_02a` | Furniture and objects 2A | 179 | in some copies |
| `0x05AD6881` | Cabin · Door, 1.1 m · Bare walls, paint | 4 | yes |
| `0x45D1BC97` | Banner · Brand sign | 3 | in some copies |
| `int_pns_1_paint_02a` | Paint 2A | 1 | in some copies |
| `int_pns_1_paint_01a` | Paint 1A | 1 | in some copies |
| `int_pns_1_cracks` | Cracks | 1 | in some copies |

## Paint shop, ground floor: `INT_PNS_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_pns_2_dressing_01a` | Furniture and objects 1A | 226 | in some copies |
| `int_pns_2_dressing_02a` | Furniture and objects 2A | 216 | in some copies |
| `0x1906B169` | Cables · Sheets, plastic · Drawer | 214 | in some copies |
| `int_pns_2_dressing_03a` | Furniture and objects 3A | 170 | in some copies |
| `int_pns_2_decor_02a` | Decoration 2A | 5 | in some copies |
| `0x379D7E9A` | Puzzle piece, mermaid | 2 | in some copies |
| `0x917E0CAD` | Bare walls, paint · Paint | 2 | yes |
| `int_pns_2_decor_01a` | Decoration 1A | 1 | in some copies |
| `int_pns_2_paint_02a` | Paint 2A | 1 | in some copies |
| `int_pns_2_paint_01a` | Paint 1A | 1 | in some copies |
| `int_pns_2_decor_03a` | Decoration 3A | 1 | in some copies |

## Palmer Fisheries, storeroom, ground floor: `TW7_04_STR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xECF80695` | Shotgun · Ammo box, sniper rifle · Cigar box, Macizo | 7 | yes |

## Palmis Liquor, liquor store, ground floor: `SN20_LQR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x43B8E887` | Kiosk, cigar, box · Cigar box, Macizo | 4 | yes |
| `grocery_interactive` | Food and drinks to buy | 4 | yes |
| `sn20_lqr_1_cash` | Cash | 2 |  |

## Paper Boys, warehouse, ground floor: `TW5_13_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Parlor Apts, apartment building, floor 4: `SN42_APT_2_F4`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sn42_apt_2_f4_com_drugs` | Drugs | 7 | yes |
| `sn42_apt_2_f4_ammo` | Ammunition | 4 | yes |
| `sn42_apt_2_f4_com_cash` | Cash | 2 | yes |

## Parlor Apts, apartment building, ground floor: `SN42_APT_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6935D4B5` | Beer, pack | 2 |  |

## Pawn & Gun, gun shop, ground floor: `TW10_04B_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 60 | yes |
| `0xD68DBEF3` | Ammunition, row | 24 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 11 |  |
| `0xB8CF488E` | Rifle, assault rifle · Slats, bracket | 9 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Pawn City, pawn shop, ground floor: `SS31_PWN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 31 |  |
| `retail_display_partial` | Display cases, half empty | 6 |  |
| `retail_display_robbed` | Display cases, robbed | 4 |  |
| `ss31_pwn_1_drugs` | Drugs | 3 | yes |

## Pawn Stash, jeweller, ground floor: `SN08_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 24 | yes |
| `retail_display_partial` | Display cases, half empty | 5 |  |
| `retail_display_robbed` | Display cases, robbed | 1 |  |

## Payday Loans Store, floor 1: `SS10_PAY_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB44B3359` | Reception, skirt · Reception, desk · Papers, reception | 50 |  |
| `set_ss10_pay_1_default` | As usual | 40 | yes |

## Payday Loans Store, ground floor: `SN29_PAY_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Peacock Bay Condos, roof access, ground floor: `DS33_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Peacock Bay Condos, roof access, ground floor: `DS33_RFA_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Peacock, jeweller, ground floor: `DN05B_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 71 | yes |
| `retail_display_partial` | Display cases, half empty | 36 |  |
| `retail_display_robbed` | Display cases, robbed | 10 |  |

## Pearl Hair Salon, ground floor: `TW10_03_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDC1346D4` | Drugs, commercial, cannabis, wrapped | 5 |  |
| `set_interactive_hair` | Hairdresser's chairs | 3 | yes |
| `stock_level_3` | Stock, level 3 | 0 |  |
| `stock_level_2` | Stock, level 2 | 0 |  |
| `stock_level_1` | Stock, level 1 | 0 |  |

## Peewees Counter, fast food, ground floor: `DN05C_FFD_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Peewees, fast food, ground floor: `SN47_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_05` | Things on a table 5 | 10 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_01` | Things on a table 1 | 3 | yes |
| `set_table_clutter_02` | Things on a table 2 | 2 | yes |
| `set_table_clutter_04` | Things on a table 4 | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |
| `set_table_clutter_06` | Things on a table 6 | 1 | yes |

## Peewees, fast food, ground floor: `SS72_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_01` | Things on a table 1 | 9 | yes |
| `set_table_clutter_05` | Things on a table 5 | 5 | yes |
| `set_table_clutter_02` | Things on a table 2 | 5 | yes |
| `set_table_clutter_08` | Things on a table 8 | 4 | yes |
| `set_table_clutter_06` | Things on a table 6 | 4 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_04` | Things on a table 4 | 3 | yes |
| `set_table_clutter_09` | Things on a table 9 | 2 | yes |
| `set_table_clutter_07` | Things on a table 7 | 1 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |

## Peewees, fast food, ground floor: `TW5_05_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_07` | Things on a table 7 | 6 | yes |
| `set_table_clutter_04` | Things on a table 4 | 6 | yes |
| `set_table_clutter_01` | Things on a table 1 | 5 | yes |
| `set_table_clutter_02` | Things on a table 2 | 4 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_09` | Things on a table 9 | 1 | yes |
| `set_table_clutter_05` | Things on a table 5 | 1 | yes |
| `set_table_clutter_08` | Things on a table 8 | 1 | yes |
| `set_table_clutter_03` | Things on a table 3 | 1 | yes |
| `set_table_clutter_06` | Things on a table 6 | 1 | yes |

## Pegassi Residences, apartment building, floor 1: `BK04_APT_1_F1B_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDF419D49` | Windows, office · Blinds, office · Panels, stone, office | 162 |  |
| `0x50EC4266` | Panels, office, concrete · Desk, new, hanging · Panels, stone, office | 139 | yes |
| `0x299E0803` | Panels, office, concrete · Desk, new, hanging · Panels, stone, office | 46 | yes |

## Pegassi Residences, apartment building, ground floor: `BK04_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xE56F557C` | Car seat · Laundry basket · Clothes rail, high stand | 82 | yes |
| `0x3711A9CD` | Crate, military · Gun case · Ammo box | 56 |  |
| `0x92DB40E5` | Key fob, scanner | 37 | yes |
| `bk04_apt1b_wardrobe_2` | Wardrobe 2 | 31 |  |
| `0x8DB0B66A` | Potted plant, bouquet · Tray, wood · Tissues, box | 19 |  |
| `bk04_apt1b_wardrobe_1` | Wardrobe 1 | 14 | yes |
| `0xDFB0C1E5` | Wine, crate · Wine, crate, small | 12 | yes |
| `0xFF3DBF0B` | Stool · Side table, stump · Wine, Spread Eagle, bottle | 6 |  |
| `0xD7A8FCFC` | Champagne, Blêuter'd, ice bucket · Napkin, cloth · Champagne, glass | 4 |  |
| `0xACC35C13` | Stool · Side table, stump | 2 | yes |
| `bk04_apt1b_curtain_open_l2lo` | Curtain, open (l2lo) | 1 | yes |
| `0x03496160` | Entrance hall, closed | 1 |  |
| `0x08F20BA6` | Pictures, stack | 1 |  |
| `bk04_apt1b_curtain_open_l1jo` | Curtain, open (l1jo) | 1 | yes |
| `bk04_apt1b_curtain_closed_l3ec` | Curtain, closed (l3ec) | 1 | yes |
| `bk04_apt1b_curtain_open_l1no` | Curtain, open (l1no) | 1 | yes |
| `bk04_apt1b_curtain_closed_l2cc` | Curtain, closed (l2cc) | 1 | yes |
| `bk04_apt1b_curtain_open_l3go` | Curtain, open (l3go) | 1 | yes |
| `bk04_apt1b_curtain_open_l3jo` | Curtain, open (l3jo) | 1 | yes |
| `bk04_apt1b_curtain_open_l1mo` | Curtain, open (l1mo) | 1 | yes |
| `bk04_apt1b_curtain_open_l3abo` | Curtain, open (l3abo) | 1 | yes |
| `bk04_apt1b_curtain_closed_l3lc` | Curtain, closed (l3lc) | 1 | yes |
| `bk04_apt1b_curtain_open_l1fo` | Curtain, open (l1fo) | 1 | yes |
| `bk04_apt1b_games_windows_closed` | Games room windows, closed | 1 | yes |
| `bk04_apt1b_curtain_open_l1io` | Curtain, open (l1io) | 1 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `bk04_apt1b_curtain_closed_l3ic` | Curtain, closed (l3ic) | 1 | yes |
| `bk04_apt1b_curtain_open_l1eo` | Curtain, open (l1eo) | 1 | yes |
| `bk04_apt1b_standard_dancefloor` | Dance floor, plain | 1 | yes |
| `bk04_apt1b_curtain_open_l2go` | Curtain, open (l2go) | 1 | yes |
| `bk04_apt1b_curtain_open_l1do` | Curtain, open (l1do) | 1 | yes |
| `0x497D2B12` | Entrance hall | 1 | yes |
| `bk04_apt1b_curtain_open_l2fo` | Curtain, open (l2fo) | 1 | yes |
| `bk04_apt1b_curtain_closed_l1cc` | Curtain, closed (l1cc) | 1 | yes |
| `bk04_apt1b_curtain_open_l2ao` | Curtain, open (l2ao) | 1 | yes |
| `bk04_apt1b_curtain_closed_l3cc` | Curtain, closed (l3cc) | 1 | yes |
| `0x6857402D` | Child's drawing | 1 |  |
| `bk04_apt1b_curtain_open_l3eo` | Curtain, open (l3eo) | 1 | yes |
| `0x71ACDD34` | Whiskey | 1 |  |
| `bk04_apt1b_curtain_open_l3ho` | Curtain, open (l3ho) | 1 | yes |
| `bk04_apt1b_animated_dancefloor` | Dance floor, lit up | 1 |  |
| `bk04_apt1b_curtain_closed_l2ec` | Curtain, closed (l2ec) | 1 | yes |
| `bk04_apt1b_curtain_closed_l2kc` | Curtain, closed (l2kc) | 1 | yes |
| `bk04_apt1b_curtain_open_l3mno` | Curtain, open (l3mno) | 1 | yes |
| `bk04_apt1b_curtain_open_l3ko` | Curtain, open (l3ko) | 1 | yes |
| `bk04_apt1b_curtain_closed_l3dc` | Curtain, closed (l3dc) | 1 | yes |
| `bk04_apt1b_curtain_open_l2no` | Curtain, open (l2no) | 1 | yes |
| `bk04_apt1b_curtain_open_l2ho` | Curtain, open (l2ho) | 1 | yes |
| `0xAA8C49AA` | Windows, closed | 1 |  |
| `bk04_apt1b_curtain_open_l2bo` | Curtain, open (l2bo) | 1 | yes |
| `bk04_apt1b_curtain_open_l1ho` | Curtain, open (l1ho) | 1 | yes |
| `0xC739D402` | Windows | 1 | yes |
| `bk04_apt1b_curtain_closed_l1lc` | Curtain, closed (l1lc) | 1 | yes |
| `bk04_apt1b_curtain_open_l1go` | Curtain, open (l1go) | 1 | yes |
| `bk04_apt1b_curtain_open_l1ko` | Curtain, open (l1ko) | 1 | yes |
| `bk04_apt1b_curtain_open_l2io` | Curtain, open (l2io) | 1 | yes |
| `bk04_apt1b_curtain_closed_l2mc` | Curtain, closed (l2mc) | 1 | yes |
| `bk04_apt1b_curtain_open_l1ao` | Curtain, open (l1ao) | 1 | yes |
| `0xD9549D1C` | Box, trinket | 1 |  |
| `bk04_apt1b_curtain_open_l1bo` | Curtain, open (l1bo) | 1 | yes |
| `bk04_apt1b_curtain_open_l2do` | Curtain, open (l2do) | 1 | yes |
| `0x6D81C969` | Nothing to see | 0 |  |
| `0xB1AF52A3` | Nothing to see | 0 |  |

## Pegassi Residences, apartment building, stairs: `BK04_APT_1_S1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `bk04_apt_1_s1_damaged` | Damaged | 46 | in some copies |
| `bk04_apt_1_s1_intact` | Intact | 26 | in some copies |
| `0xA1B0A440` | Key fob, scanner | 11 | in some copies |
| `0xF99463EC` | Key fob, scanner | 11 |  |
| `0x7722E083` | Key fob, scanner | 10 | in some copies |

## Pegassi Residences, entrance hall, ground floor: `BK04_FOY_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_005` | Computer mouse 5 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |
| `set_mouse_006` | Computer mouse 6 | 1 |  |

## Pegassi Residences, roof access, floor 1: `BK04_RFA_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Pegassi Residences, roof access, ground floor: `BK04_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Phil's Ammu-Nation, gun shop, ground floor: `SS72_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Gun case · Counter, gun, display · Rifle, assault rifle | 201 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Shirt, casual, mix, on a hanger | 120 | yes |
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 76 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 50 |  |
| `0x2EF74352` | Cargo trousers, on a hanger, gun · Shorts, cargo, on a hanger · Mannequin | 4 | yes |
| `0x6363DFC6` | Cargo trousers, on a hanger, gun · Chino shorts, on a hanger · Mannequin | 3 | yes |
| `0x4205EA02` | Nothing to see | 0 |  |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Plush, jeweller, floor 1: `DS09_JWL_1_F1A`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 61 | yes |
| `retail_display_partial` | Display cases, half empty | 10 |  |
| `retail_display_robbed` | Display cases, robbed | 1 |  |

## Podium Sports, shoe shop, ground floor: `INT_SHO_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Shoes, on a hanger · Cap · Shoes, trainer | 108 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 23 |  |
| `0x2EF74352` | Shoes, trainer | 1 | yes |
| `0x6363DFC6` | Shoes, trainer | 1 | yes |

## Podium Sports, shoe shop, ground floor: `INT_SHO_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Shoes, on a hanger · Cap · Shoes, trainer | 75 | yes |
| `0x2EF74352` | Shoes, trainer | 41 | yes |
| `0x6363DFC6` | Shoes, trainer | 37 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 26 |  |
| `0xBC5B074B` | Brand sign · Store · Antenna, security | 16 | in some copies |
| `0xC6584A4E` | Brand sign · Store · Door frame, 2 m | 15 | in some copies |
| `0x1F02A24A` | Brand sign · Store · Antenna, security | 14 | in some copies |
| `0xD86A6D36` | Brand sign · Store · Antenna, security | 13 | in some copies |

## Pollo Diablo Counter, fast food, ground floor: `DN05C_FFD_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Pollo Diablo, fast food, ground floor: `NB_LEL01_FFD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_05` | Things on a table 5 | 7 | yes |
| `set_table_clutter_04` | Things on a table 4 | 5 | yes |
| `set_table_clutter_09` | Things on a table 9 | 4 | yes |
| `set_table_clutter_08` | Things on a table 8 | 4 | yes |
| `set_table_clutter_02` | Things on a table 2 | 4 | yes |
| `set_table_clutter_06` | Things on a table 6 | 4 | yes |
| `set_table_clutter_01` | Things on a table 1 | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 2 | yes |
| `set_table_clutter_07` | Things on a table 7 | 1 | yes |

## Pollo Diablo, fast food, ground floor: `NB_TPK05_FFD_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_06` | Things on a table 6 | 7 | yes |
| `set_table_clutter_10` | Things on a table 10 | 5 | yes |
| `set_table_clutter_02` | Things on a table 2 | 5 | yes |
| `set_table_clutter_11` | Things on a table 11 | 5 | yes |
| `set_table_clutter_08` | Things on a table 8 | 4 | yes |
| `set_table_clutter_04` | Things on a table 4 | 4 | yes |
| `set_table_clutter_01` | Things on a table 1 | 3 | yes |
| `set_table_clutter_03` | Things on a table 3 | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_09` | Things on a table 9 | 1 | yes |
| `set_table_clutter_05` | Things on a table 5 | 1 | yes |
| `set_table_clutter_07` | Things on a table 7 | 1 | yes |

## Pollo Diablo, fast food, ground floor: `SB27_FFD_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_08` | Things on a table 8 | 6 | yes |
| `set_table_clutter_07` | Things on a table 7 | 6 | yes |
| `set_table_clutter_01` | Things on a table 1 | 6 | yes |
| `set_table_clutter_03` | Things on a table 3 | 6 | yes |
| `set_table_clutter_11` | Things on a table 11 | 5 | yes |
| `set_table_clutter_10` | Things on a table 10 | 4 | yes |
| `set_table_clutter_09` | Things on a table 9 | 4 | yes |
| `set_table_clutter_05` | Things on a table 5 | 4 | yes |
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_02` | Things on a table 2 | 3 | yes |
| `set_table_clutter_06` | Things on a table 6 | 3 | yes |
| `set_table_clutter_12` | Things on a table 12 | 2 | yes |
| `set_table_clutter_04` | Things on a table 4 | 2 | yes |

## Pollo Diablo, fast food, ground floor: `SS30_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_01` | Things on a table 1 | 16 | yes |
| `set_table_clutter_03` | Things on a table 3 | 9 | yes |
| `set_table_clutter_05` | Things on a table 5 | 7 | yes |
| `set_table_clutter_02` | Things on a table 2 | 7 | yes |
| `set_table_clutter_09` | Things on a table 9 | 5 | yes |
| `set_table_clutter_08` | Things on a table 8 | 5 | yes |
| `set_table_clutter_07` | Things on a table 7 | 3 | yes |
| `set_table_clutter_06` | Things on a table 6 | 3 | yes |
| `set_table_clutter_11` | Things on a table 11 | 2 | yes |
| `set_table_clutter_10` | Things on a table 10 | 1 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |
| `set_table_clutter_04` | Things on a table 4 | 1 | yes |

## Pollo Diablo, fast food, ground floor: `TW2_08_FFD_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_05` | Things on a table 5 | 6 | yes |
| `set_table_clutter_11` | Things on a table 11 | 6 | yes |
| `set_table_clutter_10` | Things on a table 10 | 5 | yes |
| `set_table_clutter_02` | Things on a table 2 | 5 | yes |
| `set_table_clutter_07` | Things on a table 7 | 4 | yes |
| `set_table_clutter_04` | Things on a table 4 | 4 | yes |
| `set_table_clutter_01` | Things on a table 1 | 4 | yes |
| `set_table_clutter_08` | Things on a table 8 | 2 | yes |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 2 | yes |
| `set_table_clutter_09` | Things on a table 9 | 1 | yes |
| `set_table_clutter_06` | Things on a table 6 | 1 | yes |

## Poppers Convenience, convenience store, ground floor: `TW7_18_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0x17D04B4B` | Bin, masks · T-shirt, round neck, on a hanger · Cap, curved peak | 7 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Powell's Construction, warehouse, ground floor: `TW10_11B_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xCB6F6171` | Cable drum · Water cooler · First aid kit | 6 | yes |

## Prestige Firearms, gun shop, ground floor: `SB15_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Slats, bracket | 82 | yes |
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 72 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 33 |  |
| `0x17D04B4B` | Stand, glass · Parachute, bag, display · T-shirt, round neck, on a hanger | 22 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Promenade Bistro, café or deli: `SB17_DEL_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 3 | yes |
| `set_table_clutter_02` | Things on a table 2 | 3 | yes |
| `set_table_clutter_03` | Things on a table 3 | 3 | yes |
| `set_table_clutter_04` | Things on a table 4 | 2 | yes |
| `set_table_clutter_01` | Things on a table 1 | 1 | yes |

## Pronto Art, interior: `NM05B_PLN_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x34C013C5` | Floor, cables · Stepladder · Whiteboard | 604 |  |
| `0x11DF030F` | Stack · Rolling scaffold · Woodpile | 177 |  |
| `0x92309E6F` | Work light · Office chair · Pallet | 100 |  |
| `0x8529F33A` | Door, open · Vault · Trolley, flatbed | 90 |  |
| `0xB0619FAE` | Door, open · Wooden crate · Plastic table | 79 |  |
| `0xCC88BC98` | Door, open · Trolley, flatbed · Work light | 74 |  |
| `0xE1641941` | Pull-up bar · Workbench, metal · Rubbish, cardboard | 65 |  |
| `0x30562D16` | Pull-up bar · Workbench, metal · Rubbish, cardboard | 62 |  |
| `0xB4286916` | Cardboard box, pile · Cardboard box · Chair, metal | 57 |  |
| `0xCBE6D8A1` | Bomb · Plastic table · Printer | 51 |  |
| `0x2ECA5561` | Pallet box · Workbench, metal · Rubbish, cardboard | 48 |  |
| `0x79C877CE` | Camera, digital · Duffle bag, empty · Gun case | 46 |  |
| `0x27AF8DF2` | Rack, clothes · Rubbish, cardboard · Flight case | 45 |  |
| `0x6DFFC46A` | Workbench, metal · Rubbish, cardboard · Cardboard box, flat | 39 |  |
| `0x3A477160` | Brand sign · Brand sign, office · Workbench, metal | 35 |  |
| `0x51A241A1` | Wooden crate · Trolley, flatbed · Door, closed | 31 |  |
| `0xCB93CDCB` | Pallet box · Workbench, metal · Flight case | 30 |  |
| `0x673411CA` | Door, open · Vault · Trolley, flatbed | 29 |  |
| `0xAD9E67D3` | Tarp, construction site, pallet · Wooden crate · Door, closed | 25 |  |
| `0xF643ED48` | Crate, military · Cardboard box, flat · Folder, stack | 25 |  |
| `0x2BCD9C7B` | Flight case · Ammo box · Gun case | 17 |  |
| `0xE394279F` | Plastic table · Printer · Monitor, LCD | 16 |  |
| `0x348FB653` | Fence · Cardboard box, pile · Stepladder | 10 |  |
| `0xDE49B9D5` | Car jack · Welder, trolley · Cabinet | 8 |  |
| `0xDEFBE845` | Car jack · Welder, trolley · Cabinet | 6 |  |
| `0xF26D756D` | Bag, commercial, trauma kit · Ammo box, assault rifle · Ammo box | 6 |  |
| `0x50715F7E` | Chinos, on a hanger · Dress, mini, on a hanger · Tank top, cropped, on a hanger | 4 |  |
| `0xFEEF2F55` | Floor, cables · Work light · Office chair | 3 |  |
| `0x7D1B8ACB` | Ammunition · Bag, commercial, first aid kit | 2 |  |
| `0x0684C16C` | Projector | 1 |  |
| `set_projector_default` | Projector | 1 | yes |
| `0x0CB1188A` | Projector | 1 |  |
| `0xC4B1B148` | Projector | 1 |  |
| `0xD6B565DA` | Projector | 1 |  |
| `0xF9581EC9` | Player bag, rucksack | 1 |  |

## Pronto Art, vault door mechanism, ground floor: `INT_BOR_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `bor_lay_1` | Borescope mount · Safe mechanism, spacer, borescope · Safe mechanism, housing, borescope | 16 | yes |

## Quick Buck Loans, payday loans, ground floor: `TW2_24_PAY_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Quick Picks Mini Mart, convenience store, ground floor: `DN25_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 10 | yes |

## Quickscope, gun shop, ground floor: `DN09_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 117 | yes |
| `0x17D04B4B` | Gun, on a hanger · Till · Parachute, bag, display | 55 | yes |
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 54 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 30 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## R. Willis Jr. Supplies, gun shop, ground floor: `FH_SHL04_GUN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 34 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 29 | yes |
| `0xB8CF488E` | Rifle, assault rifle · Rifle, sniper rifle · Slats, bracket | 24 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 14 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## RON Gas Station, petrol station, ground floor: `ID23E_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |
| `0xC9AD35AF` | Lockbox · Crisps, bag, open · Bar, protein | 3 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## RON Gas Station, petrol station, ground floor: `ID25_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## RON Gas Station, petrol station, ground floor: `NB25_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## RON Gas Station, petrol station, ground floor: `NM06B_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 25 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## RON Gas Station, petrol station, ground floor: `SS03_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 17 | yes |

## RON Gas Station, petrol station, ground floor: `SS16_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 11 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## RON Gas Station, petrol station, ground floor: `SS56_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDDEB033A` | Rubbish, glass · Noodles, pack · Cereal, box | 129 |  |
| `grocery_interactive` | Food and drinks to buy | 17 | yes |

## Radio Station, abandoned building, ground floor: `LO_PEN01_ABD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x775F8767` | Cardboard box, medical · Pills, box · Vials, box | 12 |  |
| `0xE7F1565E` | Injector pen | 2 |  |

## Ramon's Groceries, convenience store, ground floor: `TW2_06_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 17 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Raul's Houseboat, ground floor: `INT_HSB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_hsb1b_struggle` | After a struggle | 82 | in some copies |
| `int_hsb1b_default` | As usual | 64 | in some copies |
| `0x93902EC6` | Closet · Gun, rack · Gun case | 39 |  |
| `0x1E3CF910` | Closet · Gun, rack · Gun case | 38 |  |
| `0xEBFF0D47` | Injector pen · Pills | 2 |  |
| `0xFB29E26A` | Wall, blood | 1 |  |

## Recovery Center, military building, ground floor: `LO_RTRK01_MIL_3_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xF94C5A40` | Crate, pallet · Crate · Barrel, gang, Kolt | 8 |  |

## Redshaw's Store, petrol station, ground floor: `FH_SHL04_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 13 | yes |

## Reggie's Soul Food, café or deli, ground floor: `INT_DEL_22_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Research Facility, cabin, ground floor: `MA_MAR03_CAB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x602D2044` | Nothing to see | 1 |  |

## Research Facility, laboratory, ground floor: `MA_MAR03_LAB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6FF2A270` | Clipboard | 1 |  |

## Residential House, ground floor: `KY34_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x54F4FF4F` | Clutter · Pot · Bowl, plastic | 29 |  |
| `0x956F9D5C` | Kitchen, water | 1 |  |

## Residential House, ground floor: `SS42_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ss42_hse_1_bed_dressing` | Bed, made up | 14 | yes |
| `0x5F1D48D2` | Blind · Tissues, box · Game | 8 |  |
| `0xF66AB5DE` | Mug, Hollow Earth · Book to read, Hollow Earth | 3 | yes |

## Residential House, ground floor: `TW5_02_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x3206FA74` | Potted plant, yucca · Sofa · Clutter, boxes | 367 | yes |
| `0xFCD2AC67` | Potted plant, yucca · Sofa · Dining table | 316 |  |

## Richardson Hunting, gun shop, ground floor: `MA_MAR05_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Gun, stand · Rifle, assault rifle · Slats, bracket | 63 | yes |
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 38 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 11 |  |
| `0xD68DBEF3` | Gun locker · Display, scarves, tray · Ammunition, row | 8 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Richardson Jewelry, jeweller, ground floor: `DN20_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 103 | yes |
| `retail_display_partial` | Display cases, half empty | 58 |  |
| `retail_display_robbed` | Display cases, robbed | 1 |  |

## Rico Huxley Hotels, roof access, ground floor: `DN33_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |

## Rico's Convenience Store, ground floor: `SN37_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 10 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `0x17D04B4B` | Bin, masks · Tank top, casual, on a hanger · Shoes, flip-flops, on a hanger | 3 | yes |

## Rideout Customs, custom garage, ground floor: `SN35_MOD_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Righto Cash & Carry, convenience store, ground floor: `TW2_12_CNV_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 22 | yes |
| `tw2_12_cnv_1_counter_default` | Counter, as usual | 1 | yes |

## Rococo Rich, jeweller, ground floor: `SB11_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 191 | yes |
| `retail_display_partial` | Display cases, half empty | 80 |  |
| `retail_display_robbed` | Display cases, robbed | 10 |  |

## Rodgers Ranch, gun shop, ground floor: `LO_SHC01_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Gun case · Display, gun · Gun, rack | 36 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 21 | yes |
| `0xB8CF488E` | Rifle, assault rifle · Slats, bracket | 14 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 12 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Roof access: `SB38_RFA_1_RTB`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x5FE52B58` | Litter · Rubbish, glass · Champagne, Blêuter'd, ice bucket | 25 |  |

## Roof access, ground floor: `DN04_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Roof access, ground floor: `DS07_RFA_5_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Roof access, ground floor: `NB09_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Roof access, ground floor: `NB57_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Roof access, ground floor: `NM33_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |

## Roof access, ground floor: `SB44_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Rosita's Cuban Cafe, café or deli, ground floor: `SS10_DEL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFC746196` | Brand sign · Chair, metal · Condiments | 35 |  |
| `set_ss10_del_1_default` | As usual | 34 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Roval Jewelry, jeweller, ground floor: `NM02_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 152 | yes |
| `retail_display_partial` | Display cases, half empty | 58 |  |
| `retail_display_robbed` | Display cases, robbed | 20 |  |

## Saber Shipping, shipping depot, ground floor: `ID11B_DLV_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x3EE9CCE4` | Molotov cocktail · Ammo box · Pile of cash, commercial | 6 | yes |
| `0x1C26EEC8` | Drugs, commercial, cocaine, wrapped | 5 |  |
| `id11b_dlv_1_gfa_drugs` | Drugs | 5 | yes |
| `id11b_dlv_1_gfa_cash` | Cash | 2 | yes |

## Safe Hands Storage, warehouse, ground floor: `MA_CNW06_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x2FBAA15F` | Cigar box, Macizo · Pile of cash, commercial · Pills, commercial, bottle | 4 | yes |

## Sahara, roof access: `DS10_RFA_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Salon Belle, hair salon, ground floor: `SN37_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 2 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## Salon Pérez, hair salon, ground floor: `SS24_HAR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 3 | yes |

## San4San Stash House, ground floor: `SN04_STH_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x00CCAB2D` | Drugs, commercial, cannabis, wrapped · Drugs, commercial, cocaine, wrapped · Drugs, commercial, wrapped | 8 | yes |
| `0xF04C2D46` | Drugs, commercial, cannabis, wrapped · Drugs, commercial, cocaine, wrapped · Drugs, commercial, wrapped | 8 |  |
| `0x3CAAA812` | Cigar box, Macizo · Injector pen · Pills, commercial, bottle | 4 | yes |
| `0x239C82DC` | Pile of cash, commercial | 2 | yes |
| `0x9F74233C` | Ammo box | 2 | yes |

## Sara's Unisex Salon, hair salon, ground floor: `TW2_14_HAR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_hair` | Hairdresser's chairs | 3 | yes |
| `set_interactive_nail_staff` | Nail salon chairs | 1 | yes |

## Sarena's Bargain Store, clothes shop, ground floor: `TW10_05B_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Flip-flops, rack · Stand, glass · T-shirt, round neck, on a hanger | 22 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 11 |  |
| `grocery_interactive` | Food and drinks to buy | 9 | yes |

## Seville Tower, apartment building: `NB14_APT_2_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Shed, ground floor: `INT_SHD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_shd_1_drug_lab` | Drug laboratory | 109 | in some copies |
| `int_shd_1_storage_2` | Storage 2 | 80 | in some copies |
| `set_int_shd_1_alcohol` | Alcohol | 73 | in some copies |
| `set_int_shd_1_industrial_2` | Industrial style 2 | 44 | in some copies |
| `set_int_shd_1_industrial` | Industrial style | 42 | in some copies |
| `set_int_shd_1_industrial_3` | Industrial style 3 | 36 | in some copies |
| `0x1E5D8CFD` | Fishing, net · Storage, shelf · Fishing nets, display | 35 | in some copies |
| `set_int_shd_1_residential` | Home style | 35 | in some copies |
| `int_shd_1_storage_3` | Storage 3 | 34 |  |
| `0x4B54D155` | Storage, shelf · Workbench, wood · Clutter, paint | 34 | in some copies |
| `0xFF7D7985` | Storage, shelf · Workbench, wood · Clutter, paint | 34 | in some copies |
| `int_shd_1_storage_1` | Storage 1 | 32 | in some copies |
| `set_int_shd_1_poster` | Poster | 32 | in some copies |
| `set_int_shd_1_horror` | Horror | 32 | in some copies |
| `int_shd_1_toilet_1` | Toilet 1 | 31 | in some copies |
| `int_shd_1_storage_5` | Storage 5 | 25 | in some copies |
| `set_int_shd_1_veg` | Plants | 24 | in some copies |
| `int_shd_1_storage_4` | Storage 4 | 15 | in some copies |
| `0xCFA97CD9` | Bucket · Toilet roll · Toilet roll, pack | 14 | in some copies |
| `0xF8A1A0A5` | Bag of compost · Container | 13 | in some copies |
| `set_int_shd_1_horse` | Horse | 8 | in some copies |
| `int_shd_1_myways` | My Ways posters and road signs | 5 | in some copies |
| `0x21F07A53` | Fuel can · Lockbox · Hammer | 4 | in some copies |
| `int_shd_1_hollowearth` | Hollow Earth believers | 4 | in some copies |
| `0x220FB3FA` | Gas tank · Lockbox · Bag, commercial, first aid kit | 3 | in some copies |
| `0x382A949A` | Lockbox · Beer, Logger, pack · Cigarettes, Redwood | 3 | in some copies |
| `0x6A61FCEE` | Plastic table · Trap, animal · Lockbox | 3 | in some copies |
| `int_shd_1_metal_wall` | Metal wall | 3 | in some copies |
| `0xD0EB08AB` | Beer, Barracho, pack · Cigarettes, Redwood · Knife | 3 | in some copies |
| `0xD7BD8DBE` | Fuel can · Lockbox · Hammer | 3 | in some copies |
| `0xEAB16F1E` | Fuel can · Lockbox · Crisps | 3 | in some copies |
| `0x0EAB307B` | Toolbox · Lockbox | 2 | in some copies |
| `0x3B2FF7AD` | Lockbox · Hammer | 2 | in some copies |
| `0x3CAC15C6` | Drugs, commercial, cannabis, wrapped · Pills, commercial, bottle | 2 | in some copies |
| `int_shd_1_wood_wall` | Wooden wall | 2 | in some copies |
| `0xD00B62DF` | Lockbox · Pills, commercial, bottle | 2 | in some copies |
| `0xD23628AE` | Wall, wood · Details | 2 | in some copies |
| `0x014415A0` | Lockbox | 1 | in some copies |
| `0x07C75F94` | Log, book | 1 |  |
| `0x1A9043AB` | Graffiti | 1 | in some copies |
| `int_shd_1_wood_light_on` | Lamp, on | 1 | in some copies |
| `0x2F370BC2` | Lockbox | 1 | in some copies |
| `0x38460DAF` | Lockbox | 1 | in some copies |
| `0x6FF2A270` | Log, book | 1 |  |
| `0x85269F62` | Lockbox | 1 | in some copies |
| `int_shd_1_wood_light_off` | Lamp, off | 1 | in some copies |
| `0xB378C7D1` | Stickers, MyWays | 1 | in some copies |
| `set_int_shd_1_frame_right` | Frame, right | 1 | in some copies |
| `set_int_shd_1_frame_left` | Frame, left | 1 | in some copies |

## Ship, floor 1: `INT_SHP_3_F1B`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDD9E9C4F` | Soda, Mr. Enigma, open can · Coffee | 2 | yes |

## Ship, ground floor: `INT_SHP_2_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBEBE21DC` | Safe, reinforced, large · Office chair · Filing cabinet | 181 | in some copies |
| `set_int_shp_2_gfa_default_dressing` | Furniture, as usual | 84 | in some copies |
| `set_int_shp_2_gfa_curtains_01` | Curtains 1 | 6 | yes |
| `0xD391090B` | Door, ship | 2 |  |
| `0xF5FD9DE8` | Door, ship | 2 | in some copies |

## Ship, ground floor: `INT_SHP_2_GFB`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_shp_2_gfb_curtains_01` | Curtains 1 | 6 | in some copies |
| `0x1D404EF7` | Bridge, floor, stair, brand sign | 2 | in some copies |
| `0x28995E83` | Bridge, floor, stair, brand sign | 2 | in some copies |
| `0x542749D1` | Bridge, floor, stair, brand sign | 2 | in some copies |
| `0xC25C49F9` | Bridge, floor, stair, brand sign | 2 | in some copies |

## Ship, ground floor: `INT_SHP_2_GFC`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9F1F1F14` | Bridge, floor, stair, brand sign | 2 | in some copies |
| `0xC0EDB48D` | Bridge, floor, stair, brand sign | 2 |  |
| `set_int_shp_2_gfc_one` | Bridge, floor, stair, brand sign | 2 | in some copies |

## Ship, ground floor: `INT_SHP_2_GFD`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_shp_2_gfd_pipe_var_2` | Pipes, variant 2 | 56 | in some copies |
| `set_int_shp_2_gfd_pipe_var_1` | Pipes, variant 1 | 56 | in some copies |
| `0x7718D128` | Ceiling light · Fan, kitchen | 13 | in some copies |
| `0x2B71A9C9` | Ceiling light · Fan, kitchen | 12 |  |
| `0x871FA301` | Cargo ship, door | 2 | in some copies |
| `set_int_shp_2_gfd_door_open` | Door, open | 2 | in some copies |

## Ship, ground floor: `INT_SHP_2_GFF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_shp_2_gff_pipe_var_2` | Pipes, variant 2 | 48 | in some copies |
| `set_int_shp_2_gff_pipe_var_1` | Pipes, variant 1 | 48 | in some copies |
| `0x155468D2` | Flat rack container · Container · Container, tank | 39 | in some copies |
| `0x32F1DD11` | Ceiling light · Fan, kitchen · Wall light | 39 |  |
| `0xC50755B1` | Ceiling light · Fan, kitchen · Wall light | 39 | in some copies |
| `0xF97C86FA` | Flat rack container · Container · Container, tank | 38 | in some copies |
| `0x070ACC3F` | Flat rack container · Container · Tarp, construction site, pallet | 31 | in some copies |
| `0x2737626F` | Flat rack container · Container · Tarp, construction site, pallet | 31 | in some copies |
| `0xBF9FC78F` | Flat rack container · Container · Tarp, construction site, pallet | 31 |  |
| `0x554A319A` | Container | 29 |  |
| `0x6426CF4F` | Container | 24 |  |
| `0xAB31DD68` | Container | 21 |  |
| `set_int_shp_2_gff_debris_1` | Rubble 1 | 18 |  |
| `0x26860B35` | Container | 16 |  |
| `0x46809407` | Container | 16 |  |
| `0x529F3942` | Container | 16 |  |
| `0x5DE6CFD1` | Container | 14 | in some copies |
| `0xA94E9AED` | Container | 14 |  |
| `0xF936B097` | Container | 14 | in some copies |
| `0xBBE87ED5` | Container | 13 |  |
| `0x00228748` | Container | 11 |  |
| `0x72756BEC` | Container | 7 |  |
| `0xE37E6149` | Handrail, cover | 6 | in some copies |
| `0x00B73133` | Cargo ship, cabin, water · Cargo ship, left corridor · Cargo ship, cabin | 3 | in some copies |
| `0xF9E6063B` | Cargo ship, cabin, water · Cargo ship, left corridor · Cargo ship, cabin | 3 | in some copies |
| `0x81376AFE` | Cargo ship, cabin · Cargo ship, water | 2 | in some copies |
| `0x309A750E` | Cargo ship, right corridor | 1 | in some copies |
| `0x5D2FCCEB` | Cargo ship, door, water | 1 |  |
| `0x65C3E5D6` | Handrail, cover | 1 | in some copies |
| `0x7CCACDBE` | Cargo ship, right corridor | 1 | in some copies |
| `set_int_shp_2_gff_closed_1` | Closed 1 | 1 | in some copies |
| `0xC1DCA774` | Cargo ship, water | 1 | in some copies |
| `set_int_shp_2_gff_prop_var_1` | Object, variant 1 | 1 | in some copies |

## Ship, ground floor: `INT_SHP_2_GFG`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_shp_2_gfg_pipe_var_2` | Pipes, variant 2 | 84 | in some copies |
| `set_int_shp_2_gfg_pipe_var_1` | Pipes, variant 1 | 84 | in some copies |
| `0x8759CE4E` | Ceiling light · Fan, kitchen · Wall light | 53 | in some copies |
| `0xC12F754B` | Ceiling light · Fan, kitchen · Wall light | 53 |  |
| `0x1BC2BD99` | Container · Container, tank · Container, tank, tarp cover | 31 | in some copies |
| `0x229183A6` | Container · Container, tank · Container, tank, tarp cover | 31 | in some copies |
| `0xC0DC0244` | Container · Container, tank · Container, tank, tarp cover | 31 |  |
| `0x20DC02F0` | Container | 29 |  |
| `0xE8899248` | Container | 24 |  |
| `0xA5414B0F` | Container | 22 |  |
| `0xA57A5106` | Container | 22 |  |
| `0xD7DE6E3D` | Container | 22 |  |
| `0x1D94FC52` | Container | 21 |  |
| `0x32A1A67B` | Container | 16 | in some copies |
| `0x97A9B565` | Container | 14 | in some copies |
| `0xE4C40818` | Container | 14 | in some copies |
| `0xFF9D7FC6` | Container | 14 |  |
| `0x0C5A59DD` | Container | 13 |  |
| `0x6D2B6069` | Container | 13 |  |
| `0x8B1016AD` | Container | 13 |  |
| `0xC19B41B7` | Container | 13 |  |
| `0x0D5D5BEF` | Container | 11 |  |
| `0x1BDBF8EC` | Container | 7 |  |
| `set_int_shp_2_gfg_back_closed_1` | Back, closed 1 | 5 | in some copies |
| `set_cargo_ship_m_lftcrdr_vfx_gfg_1` | Cargo ship, crane, water · Cargo ship, left corridor · Cargo ship, crane | 3 | in some copies |
| `0x0FB4F191` | Cargo ship, water | 1 | in some copies |
| `0x428C4017` | Cargo ship, door | 1 | in some copies |
| `0x854EF6CD` | Fan, kitchen | 1 |  |
| `0xC0A63C76` | Cargo ship, door | 1 | in some copies |
| `set_int_shp_2_gfg_front_closed_1` | Front, closed 1 | 1 |  |
| `set_cargo_ship_m_rhtcrdr_vfx_gfg_1` | Cargo ship, right corridor | 1 | in some copies |

## Ship, ground floor: `INT_SHP_3_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_shp_3_door_open` | Door, open | 1 | yes |
| `set_int_shp_3_door_closed` | Door, closed | 1 |  |

## ShoreFront, bank: `SB47_BNK_2_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 0 | yes |

## ShoreFront, bank, floor 1: `SB27_BNK_1_F1A`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |

## ShoreFront, bank, ground floor: `DN25_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD178B3C1` | Computer, mouse | 1 |  |

## ShoreFront, bank, ground floor: `SB47_BNK_2_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |

## ShoreFront, bank, ground floor: `SN36_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `0x84969650` | Cart, medical | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 |  |

## ShoreFront, bank, ground floor: `TW3_12_BNK_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD178B3C1` | Computer, mouse | 1 |  |

## ShoreFront, bank, ground floor: `TW7_12_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0C352939` | Computer, mouse | 1 |  |
| `0x1A7645BB` | Computer, mouse | 1 |  |
| `0x36AB7E25` | Computer, mouse | 1 |  |
| `0x84969650` | Cart, medical | 1 | yes |
| `0xD178B3C1` | Computer, mouse | 1 |  |
| `0xFDBA8C44` | Computer, mouse | 1 |  |

## Simply Sound, electronics shop, ground floor: `DN11_ELC_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 20 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Sinfrontera Bank: `DS13_BNK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_ds13_bnk_1_default_office` | Office, as usual | 63 | yes |
| `0x8781EB63` | Office, clean · Divider, office · Office desk | 60 |  |
| `0x857C0163` | Office, destroyed · Office, destroyed, plaster · Ceiling, office, destroyed | 39 |  |
| `0x8F560640` | TV · Monitor, LCD | 31 | yes |
| `0xDC39781E` | TV · Monitor, LCD | 30 |  |
| `0xE1073564` | Banknote counter · Cash, commercial, envelope · Cash, commercial, roll | 20 | yes |
| `0xECAFB17B` | Stairs, floor · Stairs, planter · Stairs | 8 |  |
| `0x89082E9C` | Stairs | 2 | yes |
| `set_mouse_011` | Computer mouse 11 | 1 |  |
| `set_mouse_017` | Computer mouse 17 | 1 | yes |
| `set_mouse_010` | Computer mouse 10 | 1 |  |
| `set_mouse_016` | Computer mouse 16 | 1 | yes |
| `set_mouse_013` | Computer mouse 13 | 1 | yes |
| `set_mouse_012` | Computer mouse 12 | 1 |  |
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_022` | Computer mouse 22 | 1 | yes |
| `set_mouse_020` | Computer mouse 20 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_021` | Computer mouse 21 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_019` | Computer mouse 19 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_018` | Computer mouse 18 | 1 | yes |
| `set_mouse_009` | Computer mouse 9 | 1 |  |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |
| `set_mouse_015` | Computer mouse 15 | 1 | yes |
| `set_mouse_014` | Computer mouse 14 | 1 | yes |

## Sinfrontera Bank, ground floor: `DS13_BNK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_ds13_bnk_1_post_explosion_vault` | Vault, after the explosion | 19 |  |
| `0x65DD1A9B` | TV · Monitor, LCD | 16 |  |
| `0xEA5D29B4` | TV · Monitor, LCD | 16 | yes |
| `0xCA632C5C` | Vault, lobby, ceiling · Vault, door · Light panel, LED | 14 |  |
| `0x98D3AE14` | Vault, lobby, ceiling · Vault door, 2.5 m · Light panel, LED | 13 | yes |
| `0xA2299D8B` | Vault, door, end · Vault, lobby, ceiling · Light panel, LED | 12 |  |
| `0x3F62C88A` | Cart, metal · Bundle of cash, commercial, wrapped | 11 | yes |
| `ds13_bnk_1_off_dressing` | Office, furnished | 10 | yes |
| `0x4BB0F5AC` | Flagpole · Fax machine · Diplomas, business | 10 |  |
| `0x1049D95A` | Server | 2 | yes |
| `0x3710480E` | Server | 2 |  |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `0x5892AEAA` | Post, explosion, dust | 1 |  |
| `0x75B79ECB` | Cart, medical | 1 | yes |
| `0xA543E355` | Server | 1 |  |
| `0xC5E86F78` | Vault, door, end | 1 |  |
| `0xCCD4706E` | Server | 1 |  |
| `0xCF55F565` | Server | 1 |  |
| `0xE5499220` | Server | 1 |  |

## Sinfrontera Bank, vault door mechanism, ground floor: `INT_BOR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `bor_lay_1` | Borescope mount · Safe mechanism, spacer, borescope · Cable | 26 |  |
| `bor_lay_2` | Borescope mount · Safe mechanism, spacer, borescope · Cable | 24 |  |
| `bor_lay_5` | Borescope mount · Safe mechanism, spacer, borescope · Safe mechanism, housing, borescope | 23 |  |
| `bor_lay_3` | Borescope mount · Safe mechanism, spacer, borescope · Safe mechanism, housing, borescope | 23 |  |
| `bor_lay_4` | Borescope mount · Safe mechanism, spacer, borescope · Safe mechanism, housing, borescope | 19 |  |

## Site office, floor 1: `TW10_08D_POT_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw10_08d_pot_1_com_cash` | Cash | 5 | yes |
| `tw10_08d_pot_1_ammo` | Ammunition | 2 | yes |
| `0x68676FFD` | Cigarettes, Redwood · Pills, commercial, bottle | 2 | yes |
| `tw10_08d_pot_1_com_cash_low` | Cash, a little | 1 |  |
| `0x43D5BF24` | Nothing to see | 0 | yes |

## Site office, ground floor: `INT_POT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_pot_1_sports` | Sports | 93 | in some copies |
| `set_int_pot_1_car` | Car | 92 | in some copies |
| `set_int_pot_1_pink_dressing` | Pink furniture | 91 | in some copies |
| `0x3A2D657F` | Table, modern · Office desk · Coat rack | 66 | in some copies |
| `0xBEBE1511` | Desk · Cabinet, office · Office chair | 61 | in some copies |
| `0xFCD4D765` | Kitchen · Plastic table · Desk | 57 | in some copies |
| `0x2AC1B33E` | Plastic table · Coat rack · Desk | 54 | in some copies |
| `set_int_pot_1_party` | Party | 49 | in some copies |
| `0x9721B7BC` | Vest, safety · Wall, board, cork · Coat hooks | 15 | in some copies |
| `0x4D54405E` | Vest, safety · Wall, board, cork · Clutter, paper | 13 |  |
| `0xC1A593E9` | Vest, safety · Wall, board, cork · Coat hooks | 12 | in some copies |
| `0x095883B0` | Bowl, fruit · Lockbox · Beer, Logger, pack | 6 | in some copies |
| `0x11B9E7FD` | Bowl, fruit · Jar · Ammo box, pistol | 6 | in some copies |
| `0x4FD8FD86` | Crate, beer, Patriot · Bowl, fruit · Drugs, commercial, cannabis, wrapped | 6 | in some copies |
| `0x89F3230B` | Desk · Photos · Crate of vegetables, banana | 6 | in some copies |
| `0x8B2D31B9` | Lockbox · Beer, Patriot, pack · Ammo box, pistol | 6 | in some copies |
| `0xBF42FB3A` | Bowl, fruit · Screwdriver · Wallet | 5 | in some copies |
| `0x26F79D8A` | Lockbox · Drugs, commercial, wrapped · Cigarettes, Redwood | 4 | in some copies |
| `0x2FE0A532` | Lockbox · Crisps, bag · Cigarettes, Redwood | 4 | in some copies |
| `0xA849043D` | Drugs, commercial, wrapped · Clutch bag · Cigar box, Macizo | 4 | in some copies |
| `0xDBBEA448` | Lockbox · Wallet · Candy bar, Meteorite | 3 | in some copies |
| `0x2B473278` | Fluorescent work light | 2 | in some copies |
| `0x057314BE` | Lockbox | 1 | in some copies |
| `set_int_pot_1_wall_dated` | Wall, dated style | 1 | in some copies |
| `0x3F73D3D9` | Lockbox | 1 | in some copies |
| `set_int_pot_1_floor_lino` | Floor, lino | 1 | in some copies |
| `0x989814EE` | Lockbox | 1 | in some copies |
| `0xAB9BE503` | Nothing to see | 1 | in some copies |
| `0xB26EB407` | Floor, carpet | 1 | in some copies |
| `0xB5A1F9A1` | Flush light, bowl | 1 | in some copies |
| `set_int_pot_1_ceiling_2` | Ceiling 2 | 1 | in some copies |
| `set_int_pot_1_ceiling_tnt` | Ceiling, colour to choose | 1 | in some copies |
| `0xE271AA2C` | Floor | 1 | in some copies |
| `set_int_pot_1_wall_tnt` | Wall, colour to choose | 1 | in some copies |

## Site office, ground floor: `INT_POT_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_pot_2_cluttered` | Cluttered | 218 | in some copies |
| `int_pot_2_neutral` | Structure · Cables · Office desk | 167 | in some copies |
| `int_pot_2_tidy` | Tidy | 163 | in some copies |
| `0xEE033973` | Structure · Kitchen · Table | 103 | in some copies |
| `int_pot_2_rural` | Country style | 58 | in some copies |
| `0xA5CED11E` | Structure · Kitchen · Plastic table | 57 | in some copies |
| `0x4DE560AB` | Structure · Kitchen · Plastic table | 56 | in some copies |
| `0xD4D79179` | Structure · Wall, wood · Kitchen | 54 | in some copies |
| `int_pot_2_party` | Party | 45 | in some copies |
| `0x325A472B` | Fluorescent work light · Flush light, bowl · Chicken, plate | 16 | in some copies |
| `int_pot_2_lights` | Lights | 7 | in some copies |
| `int_pot_2_beach` | Beach style | 6 | in some copies |
| `0x1FDC5705` | Lockbox · Crisps · Wallet | 5 | in some copies |
| `0x6708F16B` | Lockbox · Crisps, Flaming-Os · Beer, Patriot, open can | 5 | in some copies |
| `0xBCD5CB5A` | Lockbox · Crisps, Flaming-Os · Hammer | 5 | in some copies |
| `0x0B369868` | Crisps, Flaming-Os · Cigarettes, Redwood · Pills, commercial, bottle | 4 | in some copies |
| `0x68D95822` | Bag, groceries, empty · Lockbox · Hammer | 4 | in some copies |
| `set_int_pot_2_myways_2` | My Ways posters and road signs 2 | 4 | in some copies |
| `0xDF63FAB6` | Lockbox · Crisps, bag · Pills, commercial, bottle | 4 | in some copies |
| `0x0292CB9F` | Bag, groceries, empty · Lockbox · Cigarettes, Redwood | 3 | in some copies |
| `0x123BAB77` | Lockbox · Screwdriver · Pills, commercial, bottle | 3 | in some copies |
| `0x2F4B5381` | Crisps · Cigar box, Macizo · Knife, vegetable | 3 | in some copies |
| `0xB1711D0A` | Bag, groceries, empty · Lockbox · Protein bar, EgoChaser | 3 | in some copies |
| `int_pot_2_myways` | My Ways posters and road signs | 3 | in some copies |
| `0xC052B03A` | Screwdriver · Cigarettes, Redwood · Candy bar, candy box | 3 | in some copies |
| `0xDD22990F` | Lockbox · Hammer · Crisps, bag | 3 | in some copies |
| `0xF1A3CF9B` | Clutch bag · Wallet · Candy bar, Meteorite | 3 | in some copies |
| `0x091474D0` | Marks | 2 | in some copies |
| `0x2CE7A938` | Raceway, brand sign · Raceway, brand sign, cloth | 2 | in some copies |
| `0x6A820C96` | Wallet · Cigarettes, Redwood | 2 | in some copies |
| `0xDE5A37AB` | Lockbox · Candy bar, Meteorite | 2 | in some copies |
| `0x1F3C44F2` | Safe, small, key lock | 1 | in some copies |
| `0x88E25831` | Poster, strip club | 1 | in some copies |
| `int_pot_2_rural_tnt` | Country style, colour to choose | 1 | in some copies |

## Sixth & Harper, shopping centre: `SB27_MAL_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_26` | Things on a table 26 | 13 | yes |
| `set_table_clutter_03` | Things on a table 3 | 10 | yes |
| `set_table_clutter_13` | Things on a table 13 | 10 | yes |
| `set_table_clutter_07` | Things on a table 7 | 8 | yes |
| `set_table_clutter_25` | Things on a table 25 | 6 | yes |
| `set_table_clutter_17` | Things on a table 17 | 5 | yes |
| `set_table_clutter_05` | Things on a table 5 | 5 | yes |
| `set_table_clutter_14` | Things on a table 14 | 5 | yes |
| `set_table_clutter_10` | Things on a table 10 | 4 | yes |
| `set_table_clutter_09` | Things on a table 9 | 4 | yes |
| `set_table_clutter_04` | Things on a table 4 | 4 | yes |
| `set_table_clutter_15` | Things on a table 15 | 4 | yes |
| `set_table_clutter_06` | Things on a table 6 | 4 | yes |
| `set_table_clutter_12` | Things on a table 12 | 3 | yes |
| `set_table_clutter_19` | Things on a table 19 | 3 | yes |
| `set_table_clutter_16` | Things on a table 16 | 3 | yes |
| `set_table_clutter_11` | Things on a table 11 | 3 | yes |
| `set_table_clutter_24` | Things on a table 24 | 1 | yes |
| `set_table_clutter_28` | Things on a table 28 | 1 | yes |
| `0x3119CFF2` | Shutter, closed | 1 |  |
| `set_table_clutter_22` | Things on a table 22 | 1 | yes |
| `set_table_clutter_21` | Things on a table 21 | 1 | yes |
| `set_table_clutter_08` | Things on a table 8 | 1 | yes |
| `0x647A3478` | Shutter, closed | 1 |  |
| `set_table_clutter_23` | Things on a table 23 | 1 | yes |
| `0x7CDA3606` | Shutter, closed | 1 |  |
| `0x9BC11A30` | Jewellery, door, open | 1 |  |
| `set_table_clutter_20` | Things on a table 20 | 1 | yes |
| `set_table_clutter_18` | Things on a table 18 | 1 | yes |
| `0xC314C585` | Shutter, closed | 1 |  |
| `0xFBA37AD5` | Jewellery, door, open | 1 | yes |
| `0xFD9C4371` | Shutter, closed | 1 |  |
| `set_table_clutter_27` | Things on a table 27 | 1 | yes |
| `0xFE7C2BC9` | Jewellery, door, closed | 1 |  |
| `set_table_clutter_29` | Things on a table 29 | 0 |  |
| `set_table_clutter_02` | Things on a table 2 | 0 |  |
| `set_table_clutter_01` | Things on a table 1 | 0 |  |

## Skala, jeweller, ground floor: `NB_LEL02_JWL_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 262 | yes |
| `retail_display_partial` | Display cases, half empty | 101 |  |
| `retail_display_robbed` | Display cases, robbed | 3 |  |

## Sky Garage, ground floor: `BK04_SKY_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `bk04_sky_1_gfa_armoury` | Armoury | 88 |  |
| `bk04_sky_1_gfa_heist_prep` | Preparation of a robbery | 77 |  |
| `bk04_sky_1_gfa_workshop_base` | Workshop, base | 38 | yes |
| `0x205BCB45` | Key fob, scanner | 18 |  |
| `0x6123502F` | Key fob, scanner | 18 | yes |
| `bk04_sky_1_gfa_curtains_open` | Curtains, open | 6 | yes |
| `bk04_sky_1_gfa_curtains_closed` | Curtains, closed | 2 |  |
| `bk04_sky_1_gfa_temp_cars` | Cars, for a while | 1 | yes |

## Slator Towing Inc, offices, ground floor: `SS50_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ss50_off_1_com_cash` | Cash | 2 | yes |

## Slator Towing Inc, warehouse, ground floor: `SS50_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xF09E7972` | Compressor · Fan · Scrap, truck, battery | 6 |  |
| `0xF00A87B2` | Seat, Furia | 2 | yes |

## Slinger, clothes shop, ground floor: `INT_CLT_3_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Jacket, trucker cap, on a hanger · Shirt, casual, on a hanger · Tank top, casual, on a hanger | 48 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 26 |  |
| `0x2EF74352` | Shorts, jeans, on a hanger · Sweatshirt, round neck, on a hanger · T-shirt, round neck, on a hanger | 22 | yes |
| `0x6363DFC6` | Trousers, jeans, on a hanger · Shorts, jeans, on a hanger · Top, round neck, cropped, on a hanger | 12 | yes |
| `shop_front_a` | Shop front A | 2 | in some copies |
| `0x300E29D7` | Front | 1 | in some copies |
| `0x7F80EC01` | Blinds | 1 | in some copies |

## Sound4Sound, recording studio, ground floor: `SN02_STU_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sn02_stu_1_cooldown_removal` | Removed for a while after a robbery | 54 | yes |
| `0xE3ACB419` | Ammunition · Ammo box, assault rifle · Ammo box, shotgun | 15 | yes |
| `0x2D55990E` | Cannabis, bag · Drugs, commercial, wrapped | 3 |  |
| `sn02_stu_1_com_drugs` | Drugs | 2 | yes |
| `sn02_stu_1_com_cash` | Cash | 2 | yes |

## Sound4Sound, warehouse, ground floor: `SN02_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x26750733` | Lockbox · Watch · Jewellery | 8 | yes |
| `sn02_whs_1_com_drugs` | Drugs | 6 | yes |
| `sn02_whs_1_com_cash` | Cash | 3 | yes |
| `0x0243C202` | Camera, digital · Stool | 2 | yes |

## Southside Storage, storeroom, ground floor: `SS50_STR_2_GFB`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6FF2A270` | Metal shelf · Pallet box · Trolley, cage | 69 | yes |
| `0x94F4519B` | Cardboard box, flat · Cables, wall · Clutter, commercial | 32 |  |

## Southside Storage, warehouse, ground floor: `SS50_WHS_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_ss50_whs_2_garage` | Garage | 19 | yes |
| `0x90A49EB1` | Studio, softbox | 1 | yes |

## Southside Trap House, ground floor: `SS63_HSE_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFEFCAD49` | Molotov cocktail · Banknote counter · Lockbox | 19 | yes |
| `0xEE9AC70B` | Drugs, commercial, cannabis, wrapped | 8 |  |

## Spire Theatre, roof access, ground floor: `SS21_RFA_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAE8A4F4B` | Backpack · Tobacco · Pills, commercial, bottle | 3 | yes |

## St. Vitus Medical, hospital, ground floor: `NB43_HSP_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_02` | Computer mouse 2 | 1 |  |
| `set_mouse_03` | Computer mouse 3 | 1 |  |
| `set_mouse_04` | Computer mouse 4 | 1 |  |
| `set_mouse_01` | Computer mouse 1 | 1 |  |

## Starlet Motel, ground floor: `LO_INT101_MOT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x4FBF75AC` | Table · Plastic chair · Cardboard box | 62 |  |
| `0x14A71CFC` | Table · Plastic chair · Chair, wood | 16 | yes |
| `0xB407B73D` | Table · Plastic chair · Chair, wood | 11 |  |
| `0x9E506F1A` | Plastic chair · Chair, wood · Chess | 3 |  |

## Starlet Motel, ground floor: `LO_INT101_MOT_1_GFC_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xCE75BD0E` | Reception, cables · Cables, office · Drawers, office | 223 | yes |
| `lo_int101_mot1_post_shootout` | After a shootout | 48 |  |
| `0xEB3AEDD5` | Marks, office | 1 |  |

## Starlet Motel, ground floor: `LO_INT101_MOT_1_GFD_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `lo_int101_mot_1_gfd_vicki_default` | Vicki's place, as usual | 235 | in some copies |
| `0x40AC8B9F` | Kitchen, messy · Messy · Door, 1.1 m | 128 | in some copies |
| `0x75E9F619` | Kitchen · Double bed · Sofa | 21 |  |
| `0x48F84541` | Table lamp, urn · Flush light, bowl · TV | 14 | in some copies |
| `0xA40CD918` | Kitchen · Double bed · Sofa | 12 | in some copies |
| `0x182DBA9E` | Kitchen · Double bed · Sofa | 10 |  |
| `0x6A0ADE5B` | Kitchen · Double bed · Sofa | 10 |  |
| `0x12766263` | Table lamp, urn · Flush light, bowl · Wall light, shade | 8 | in some copies |
| `0xABBE028E` | Table lamp, urn · Flush light, bowl · Wall light, shade | 7 | in some copies |

## Starlet Motel, ground floor: `LO_INT101_MOT_1_GFE_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_snack_cupboard` | Snack cupboard | 41 |  |
| `lo_int101_mot1_clutter_02` | Clutter 2 | 26 |  |
| `lo_int101_mot1_clutter_01` | Clutter 1 | 16 |  |
| `lo_int101_mot1_wdr_02` | Wardrobe 2 | 8 |  |
| `0x2D6A3C6A` | Jug, water · Tissues, box · Cup, plastic | 7 |  |
| `0x294680DE` | Bandage · Bath mat · Blood | 3 |  |
| `lo_int101_mot1_wdr_01` | Wardrobe 1 | 2 | yes |
| `0x320FD8A2` | Raine, water, bottle | 1 | yes |
| `0x3EE7E8F3` | Blanket, folded | 1 |  |
| `0x794E0214` | Pictures, stack | 1 |  |
| `0x7CB843F9` | Photo | 1 |  |
| `0xB0E44550` | Box, trinket | 1 |  |
| `lo_int101_mot1_bag` | Bag | 1 |  |
| `lo_int101_mot1_tshirt` | T-shirt | 1 |  |

## Starlet Motel, ground floor: `LO_INT101_MOT_1_GFF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x0034CA32` | Brand sign · Cloth · Double bed | 237 | in some copies |
| `0xAB49E6D9` | Double bed · Curtain · Camera, digital | 173 | in some copies |
| `0x47A94BC5` | Table lamp, urn · TV · Wall light, shade | 8 | in some copies |
| `0x8D343138` | Table lamp, urn · TV · Wall light, shade | 8 | in some copies |
| `lo_int101_mot_1_gff_default` | As usual | 7 | in some copies |

## Stash House, ground floor: `TW10_07B_STH_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `tw10_07b_sth_1_base` | Base furnishing | 186 | yes |
| `0x0F0FFE1E` | Plastic table · Chair, wood · Plastic chair | 148 |  |
| `0x1C497D77` | Plastic table · Chair, wood · Chair, metal | 57 |  |
| `0xD961714D` | Backpack · Molotov cocktail · Ammo box, shotgun | 7 | yes |
| `tw10_07b_sth_1_com_cash` | Cash | 5 | yes |
| `tw10_07b_sth_1_com_drugs` | Drugs | 4 | yes |
| `0xA86B36E5` | Pills, commercial, bottle | 2 | yes |

## Station or terminal, ground floor: `PO01_TER_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8955952E` | Bag, commercial, trauma kit · Clutch bag · Wallet | 5 | yes |
| `set_mouse_011` | Computer mouse 11 | 1 | yes |
| `set_mouse_034` | Computer mouse 34 | 1 | yes |
| `set_mouse_038` | Computer mouse 38 | 1 | yes |
| `set_mouse_042` | Computer mouse 42 | 1 | yes |
| `set_mouse_017` | Computer mouse 17 | 1 | yes |
| `set_mouse_010` | Computer mouse 10 | 1 | yes |
| `set_mouse_027` | Computer mouse 27 | 1 | yes |
| `set_mouse_060` | Computer mouse 60 | 1 | yes |
| `set_mouse_033` | Computer mouse 33 | 1 | yes |
| `set_mouse_037` | Computer mouse 37 | 1 | yes |
| `set_mouse_016` | Computer mouse 16 | 1 | yes |
| `set_mouse_041` | Computer mouse 41 | 1 | yes |
| `set_mouse_051` | Computer mouse 51 | 1 | yes |
| `set_mouse_013` | Computer mouse 13 | 1 | yes |
| `set_mouse_024` | Computer mouse 24 | 1 | yes |
| `set_mouse_061` | Computer mouse 61 | 1 | yes |
| `set_mouse_059` | Computer mouse 59 | 1 | yes |
| `set_mouse_031` | Computer mouse 31 | 1 | yes |
| `set_mouse_012` | Computer mouse 12 | 1 | yes |
| `set_mouse_044` | Computer mouse 44 | 1 | yes |
| `set_mouse_001` | Computer mouse 1 | 1 | yes |
| `set_mouse_050` | Computer mouse 50 | 1 | yes |
| `set_mouse_025` | Computer mouse 25 | 1 | yes |
| `set_mouse_062` | Computer mouse 62 | 1 | yes |
| `set_mouse_043` | Computer mouse 43 | 1 | yes |
| `set_mouse_022` | Computer mouse 22 | 1 | yes |
| `set_mouse_023` | Computer mouse 23 | 1 | yes |
| `set_mouse_057` | Computer mouse 57 | 1 | yes |
| `set_mouse_046` | Computer mouse 46 | 1 | yes |
| `set_mouse_032` | Computer mouse 32 | 1 | yes |
| `set_mouse_020` | Computer mouse 20 | 1 | yes |
| `set_mouse_058` | Computer mouse 58 | 1 | yes |
| `set_mouse_003` | Computer mouse 3 | 1 | yes |
| `set_mouse_055` | Computer mouse 55 | 1 | yes |
| `set_mouse_045` | Computer mouse 45 | 1 | yes |
| `set_mouse_021` | Computer mouse 21 | 1 | yes |
| `set_mouse_056` | Computer mouse 56 | 1 | yes |
| `set_mouse_030` | Computer mouse 30 | 1 | yes |
| `set_mouse_002` | Computer mouse 2 | 1 | yes |
| `set_mouse_048` | Computer mouse 48 | 1 | yes |
| `set_mouse_005` | Computer mouse 5 | 1 | yes |
| `set_mouse_053` | Computer mouse 53 | 1 | yes |
| `set_mouse_047` | Computer mouse 47 | 1 | yes |
| `set_mouse_004` | Computer mouse 4 | 1 | yes |
| `set_mouse_054` | Computer mouse 54 | 1 | yes |
| `set_mouse_049` | Computer mouse 49 | 1 | yes |
| `set_mouse_007` | Computer mouse 7 | 1 | yes |
| `set_mouse_019` | Computer mouse 19 | 1 | yes |
| `set_mouse_006` | Computer mouse 6 | 1 | yes |
| `set_mouse_018` | Computer mouse 18 | 1 | yes |
| `set_mouse_028` | Computer mouse 28 | 1 | yes |
| `set_mouse_009` | Computer mouse 9 | 1 | yes |
| `set_mouse_036` | Computer mouse 36 | 1 | yes |
| `set_mouse_029` | Computer mouse 29 | 1 | yes |
| `set_mouse_008` | Computer mouse 8 | 1 | yes |
| `set_mouse_040` | Computer mouse 40 | 1 | yes |
| `set_mouse_052` | Computer mouse 52 | 1 | yes |
| `set_mouse_026` | Computer mouse 26 | 1 | yes |
| `set_mouse_035` | Computer mouse 35 | 1 | yes |
| `set_mouse_015` | Computer mouse 15 | 1 | yes |
| `set_mouse_039` | Computer mouse 39 | 1 | yes |
| `set_mouse_014` | Computer mouse 14 | 1 | yes |

## Status Auto Imports, car showroom: `NM11_CSR_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x663EF7B7` | Nothing to see | 0 |  |
| `0x7856BA87` | Nothing to see | 0 |  |
| `0x7DECC0EC` | Nothing to see | 0 |  |

## Stock 305, clothes shop, ground floor: `NM05_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6363DFC6` | Jacket, baseball, on a hanger · Jacket, trucker cap, on a hanger · Cargo trousers, on a hanger | 49 | yes |
| `0x2EF74352` | Sweatshirt, round neck, on a hanger · Jacket, baseball, on a hanger · Jacket, trucker cap, on a hanger | 44 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 40 |  |
| `0x17D04B4B` | Display, sunglasses, tray · Display, scarves, tray · Hat, bucket | 15 | yes |

## Stockyard Speedshop, custom garage, ground floor: `NM03_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Stone Hills Sawmill, warehouse, ground floor: `FH_SHL02_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `fh_shl02_whs_1_gfa_bespoke_cash` | Cash | 11 | yes |

## Storage unit, ground floor: `INT_LOK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_lok_1_shoes` | Shoes | 147 | in some copies |
| `0xF2D85846` | Shelf, industrial · Pallet box · Cardboard box, pile | 135 | in some copies |
| `int_lok_1_rent` | Rented by someone | 88 | in some copies |
| `int_lok_1_boxes` | Boxes | 42 | in some copies |
| `int_lok_1_gym` | Gym | 40 | in some copies |
| `int_lok_1_storage_2` | Storage 2 | 37 | in some copies |
| `int_lok_1_storage_3` | Storage 3 | 33 | in some copies |
| `0x6B058C92` | Woodpile · Wooden crate · Pallet, tub | 28 | in some copies |
| `0x620BE71E` | Fridge · Rug, roll · Chest of drawers | 26 | in some copies |
| `int_lok_1_storage_1` | Storage 1 | 21 |  |
| `int_lok_1_basic_1` | Simple version 1 | 16 |  |
| `0x28E9C21D` | Lockbox · Beer, Barracho, pack · Clutch bag | 12 | in some copies |
| `0x2825DF3A` | Bag, groceries, empty · Golf, sports · Lockbox | 7 | in some copies |
| `0xB8CCC908` | Sofa · Chair, wood · Cardboard box | 5 |  |
| `0x8761024E` | Crate · Rifle, assault rifle · Ammo box, assault rifle | 4 | in some copies |
| `0xCF61BF92` | Golf, bag · Luggage · Fuel can | 4 |  |
| `0x271AF383` | Lockbox · Injector pen · Pills, commercial, bottle | 3 | in some copies |
| `0xED56E015` | Luggage · Lockbox | 2 |  |
| `0x176CBF6F` | Lockbox | 1 | in some copies |
| `int_lok_1_lighting_on` | Lighting, on | 1 | yes |
| `0xC08A8366` | Storage | 1 | in some copies |
| `int_lok_1_lighting_off` | Lighting, off | 1 |  |
| `0xEB4C4648` | Details, base | 1 | in some copies |

## Storage unit, ground floor: `INT_LOK_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_lok_2_e` | Metal shelf · Tank, oxygen · Kitchen units | 61 | in some copies |
| `int_lok_2_d` | Kitchen units · Metal shelf · Fridge | 48 | in some copies |
| `int_lok_2_c` | Storage, shelf · Shelves, wooden · Fridge | 45 | in some copies |
| `int_lok_2_b` | Metal shelf · Storage, shelf · Shelf, storage | 41 | in some copies |
| `int_lok_2_a` | Metal shelf · Fridge · Shelf, plastic | 34 | in some copies |
| `0x31247703` | Beer, Lavazas, pack · Drugs, commercial, cocaine, wrapped · Ammo box, assault rifle | 5 | in some copies |
| `0xCDFD4347` | Crate, beer, Pißwasser · Lockbox · Bag, commercial, trauma kit | 5 | in some copies |
| `0x0BECE395` | Fuel can · Drugs, commercial, wrapped · Ammo box, pistol | 4 | in some copies |
| `0x2F2C8E98` | Bag, groceries, empty · Fuel can · Cigar box, Macizo | 4 | in some copies |
| `0xF21B55A1` | Bag, commercial, first aid kit · Ammo box, shotgun · Knife | 4 | in some copies |
| `0x3F855449` | Wall light | 2 | in some copies |
| `0x4860A63B` | Fuel can · Lockbox | 2 | in some copies |
| `0xA808CC2E` | Wall light | 2 | in some copies |
| `0x033E16CE` | Fluorescent work light | 1 | in some copies |
| `int_lok_2_lighting_default_on` | Usual lighting, on | 1 | in some copies |
| `int_lok_2_lighting_default_off` | Usual lighting, off | 1 | in some copies |
| `set_int_lok_2_wall_tnt_1` | Wall 1, colour to choose | 1 | yes |
| `0xD6DC92F9` | Fluorescent work light | 1 |  |
| `0xD8C45F51` | Flush light, bowl | 1 |  |
| `0xFAE589EB` | Flush light, bowl | 1 | in some copies |

## Storage unit, ground floor: `INT_LOK_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_lok_3_stalker_01` | Stalker 1 | 150 | in some copies |
| `int_lok_3_prop_01` | Object 1 | 85 | in some copies |
| `int_lok_3_tw3_24` | Workbench, wood · Worktop, unit · Shelf, evidence | 80 | in some copies |
| `0x4EDF78A2` | Toilet · Workbench, wood · Worktop, unit | 71 | in some copies |
| `int_lok_3_prop_02` | Object 2 | 61 | in some copies |
| `int_lok_3_prop_03` | Object 3 | 37 | in some copies |
| `int_lok_3_prop_04` | Object 4 | 19 | in some copies |
| `0x7355E1C1` | Fluorescent work light · Wall light | 4 | in some copies |
| `int_lok_3_lighting_default` | Lighting, as usual | 4 | in some copies |
| `int_lok_3_detail_01` | Details 1 | 4 | in some copies |
| `0xE1709E6B` | Fluorescent work light · Desk lamp | 3 | in some copies |
| `int_lok_3_branding_1` | Brand signs 1 | 3 | in some copies |
| `int_lok_3_branding_3` | Brand signs 3 | 2 | in some copies |
| `int_lok_3_branding_2` | Brand signs 2 | 2 | in some copies |
| `int_lok_3_toilet_1` | Toilet 1 | 2 | in some copies |
| `int_lok_3_ceiling_2` | Ceiling 2 | 1 | in some copies |
| `int_lok_3_wall_1` | Wall 1 | 1 | in some copies |
| `int_lok_3_glue_1` | Glue 1 | 1 | in some copies |
| `int_lok_3_floor_1` | Floor 1 | 1 | in some copies |
| `int_lok_3_floor_2` | Floor 2 | 1 | in some copies |
| `int_lok_3_ceiling_1` | Ceiling 1 | 1 | in some copies |
| `int_lok_3_floor_3` | Floor 3 | 1 | in some copies |

## Storage unit, ground floor: `INT_LOK_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `mesh_tinting` | Room, colour to choose | 1 | yes |
| `0x56C71FC0` | Details | 1 | in some copies |
| `0xF5C72568` | Details | 1 | in some copies |

## Storage unit, ground floor: `INT_LOK_5_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_lok_5_ss_33` | Storage, shelf · Shelves, wooden · Fridge | 55 | in some copies |
| `int_lok_5_shell_01` | Walls and floor 1 | 48 | in some copies |
| `int_lok_5_shell_02` | Walls and floor 2 | 41 | in some copies |
| `int_lok_5_graffiti` | Graffiti | 1 | in some copies |

## Storage unit, ground floor: `NM18_LOK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `nm18_lok_1_gfa_jewelry` | Jewellery | 4 | yes |
| `0x15023CBE` | Ammo box, assault rifle · Ammo box, pistol | 3 | yes |
| `nm18_lok_1_gfa_drugs` | Drugs | 1 | yes |

## Storage unit, ground floor: `SS15_LOK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_cash_1` | Cash 1 | 13 | yes |
| `0x976A9E82` | Ammunition · Body armour · Bag, commercial, first aid kit | 13 | yes |
| `0x4981B3DD` | Map, nautical · Laptop · Car | 11 |  |
| `0xCDD96289` | Necklace · Watch · Gems, commercial, wrapped | 7 | yes |

## Storage unit, ground floor: `TW10_04C_LOK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8672EF5B` | Police | 9 |  |
| `0x93AAE481` | Outfit · Shoes, trainer · Sunglasses | 4 |  |
| `tw10_04c_lok_1_trophies` | Trophies | 1 | yes |
| `0xDE73A244` | Door, closed | 1 |  |

## Storage unit, ground floor: `TW2_01_LOK_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x97801487` | Drugs, commercial, wrapped | 3 |  |

## Store n' Bolt, storage unit, ground floor: `TW3_22_LOK_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_tw3_22_lok_1_clutter_1` | Clutter 1 | 131 | yes |
| `set_tw3_22_lok_1_clutter_2` | Clutter 2 | 64 |  |

## Suburban, clothes shop, ground floor: `DN15B_CLT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Hoodie, pullover, on a hanger · Jacket, baseball, on a hanger · Cargo trousers, on a hanger | 100 | yes |
| `0x6363DFC6` | Swimming, bikini, on a hanger · Dress, mini, on a hanger · Swimming, sport, on a hanger | 48 | yes |
| `0x2EF74352` | Sweatshirt, on a hanger · Sweatshirt, round neck, on a hanger · Shirt, casual, mix, on a hanger | 42 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 39 |  |

## Super Friki Inc., electronics shop, ground floor: `SS11B_ELC_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 12 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |

## Sweetbay Inn, motel, ground floor: `INT_MOT_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `int_mot_2_facade_03` | Front of the building 3 | 3 |  |
| `int_mot_2_facade_01` | Front of the building 1 | 2 | in some copies |
| `0x1604A9FB` | Lockbox | 1 | in some copies |
| `0x46C9708E` | Table lamp | 1 | in some copies |
| `int_mot_2_facade_02` | Front of the building 2 | 1 | in some copies |
| `0x89A457CF` | Pills, commercial, bottle | 1 | in some copies |
| `int_mot_2_curtain` | Curtain | 1 | in some copies |
| `int_mot_2_curtain_open` | Curtain, open | 1 | in some copies |

## Synthetics Lab, drug lab, ground floor: `INT_DRG_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_style_drugs` | Style, drugs | 186 | in some copies |
| `set_style_drugs_02` | Style, drugs 2 | 176 | in some copies |
| `0x85510649` | Bedroom · Cloth · Cardboard box, pile | 67 | in some copies |
| `set_style_02` | Style 2 | 66 | in some copies |
| `set_style_01` | Style 1 | 59 | in some copies |
| `set_burnt_02` | Burnt 2 | 25 | in some copies |
| `set_burnt` | Burnt | 18 | in some copies |
| `0x7E027DAD` | Wood, medium | 1 | in some copies |
| `0x8D22289A` | Tube | 1 | in some copies |
| `set_radio` | Radio | 1 | in some copies |
| `0xFA57EEFE` | Tube, burnt | 1 | in some copies |

## Synthetics Lab, drug lab, ground floor: `INT_DRG_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_drugs_02` | Drugs 2 | 183 | in some copies |
| `0xADC980F6` | Fridge · Armchair · Shelf, plastic | 166 | in some copies |
| `set_drugs` | Drugs | 110 | in some copies |
| `set_style_01` | Style 1 | 52 | in some copies |
| `set_style_02` | Style 2 | 50 | in some copies |
| `set_style_03` | Style 3 | 49 | in some copies |
| `set_burnt_02` | Burnt 2 | 27 | in some copies |
| `set_burnt` | Burnt | 26 | in some copies |
| `0x1A5D62F3` | Tube, bathroom · Living room, tube | 2 | in some copies |
| `0x6AFA42E6` | Living room, tube · Tube, bathroom | 2 | in some copies |
| `0xE5FA696D` | Chair, wood · Stereo | 2 | in some copies |
| `set_blinds` | Blinds | 1 | in some copies |

## Synthetics Lab, drug lab, ground floor: `INT_DRG_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_drugs_03` | Drugs 3 | 217 | in some copies |
| `set_drugs_02` | Drugs 2 | 209 | in some copies |
| `0x8C770633` | Metal shelf · Workbench, wood · Shelf, plastic | 209 | in some copies |
| `set_drugs` | Drugs | 168 | in some copies |
| `set_burnt` | Burnt | 15 | in some copies |
| `set_burnt_02` | Burnt 2 | 15 | in some copies |
| `0x220C683A` | Cables · Vent, shaft · Fuse, box | 11 | in some copies |
| `set_style_01` | Style 1 | 11 | in some copies |
| `set_style_02` | Style 2 | 10 | in some copies |
| `set_radio` | Radio | 1 | in some copies |

## Taco Bomb, fast food, ground floor: `INT_FFD_5_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_10` | Things on a table 10 | 5 | in some copies |
| `set_table_clutter_14` | Things on a table 14 | 5 | in some copies |
| `set_table_clutter_07` | Things on a table 7 | 4 | in some copies |
| `set_table_clutter_06` | Things on a table 6 | 4 | in some copies |
| `set_table_clutter_09` | Things on a table 9 | 3 |  |
| `set_table_clutter_12` | Things on a table 12 | 3 | in some copies |
| `set_table_clutter_02` | Things on a table 2 | 3 |  |
| `set_table_clutter_16` | Things on a table 16 | 3 | in some copies |
| `set_table_clutter_15` | Things on a table 15 | 3 |  |
| `set_table_clutter_01` | Things on a table 1 | 3 | in some copies |
| `set_table_clutter_11` | Things on a table 11 | 3 | in some copies |
| `set_table_clutter_13` | Things on a table 13 | 3 |  |
| `set_table_clutter_08` | Things on a table 8 | 2 | in some copies |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |
| `set_table_clutter_03` | Things on a table 3 | 2 | in some copies |
| `set_table_clutter_05` | Things on a table 5 | 1 | in some copies |
| `0x63C1DFC6` | Bag, commercial, first aid kit | 1 | in some copies |
| `set_table_clutter_04` | Things on a table 4 | 1 | in some copies |
| `0xDA1ABA72` | Bag, commercial, first aid kit | 1 | in some copies |
| `0xEBC96DD3` | Bag, commercial, first aid kit | 1 | in some copies |

## Tactical Outlet Guns, gun shop, ground floor: `LO_SPL06_GUN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 119 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 37 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 16 |  |
| `0xB8CF488E` | Rifle, assault rifle · Slats, bracket | 12 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Tech Point, electronics shop, ground floor: `DS02_ELC_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 64 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 12 |  |

## Tech Point, electronics shop, ground floor: `SB13_ELC_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 31 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Telegraphe, clothes shop, ground floor: `DN05B_CLT_10_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Stand, glass · Bin, masks · Tank top, casual, on a hanger | 23 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 11 |  |

## Temner Technologies, warehouse, ground floor: `TW4_10_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xA55B2AE8` | Wooden crate | 1 |  |

## Tequesta Guns, gun shop, ground floor: `DS11_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Shotgun · Rifle, sniper rifle · Clothes rail, wall | 74 | yes |
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 26 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Till | 19 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 15 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Tequesta Tides, roof access, ground floor: `DS07_RFA_3_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## The Grain of Truth, storage unit, ground floor: `SB51_LOK_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xEB1D2F87` | Bed, folded · Metal shelf · Office desk | 210 | yes |
| `sb51_lok_1_gfa_a` | Litter · Cardboard box, flat · Bin | 17 |  |

## The High Life Hotel, bar, ground floor: `SB40_BAR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## The High Life Hotel, bar, ground floor: `SB40_BAR_1_GFB_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## The Inked Mermaid, tattoo parlour, ground floor: `KY34_TAT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 4 | yes |

## The Rusty Anchor, bar, ground floor: `KY27B_BAR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xE069205E` | Crisps, bag, open · Beer, open bottle · Beer, Pride Brew, open bottle | 82 |  |
| `0xC142A7F2` | Beer, open bottle · Beer, Pride Brew, open bottle · Beer, Patriot, open bottle | 46 | yes |
| `0x07B7E2CB` | Dining table · Chair, wood · Rubbish, glass | 23 |  |
| `0x0450C07B` | Drum kit · Microphone, stand · Speaker | 12 | yes |
| `0xC497EEED` | Dining table · Chair, wood · Table menu, bar | 11 | yes |
| `0xE85E1615` | Drum kit · Piano, keyboard · Microphone, stand | 11 |  |
| `0x8988A94E` | Beer, open bottle · Beer, Patriot, open bottle · Glass | 6 | yes |
| `0xFC501054` | Dining table · Chair, wood · Table menu, bar | 6 | yes |
| `0xD2700CBD` | Map · Poster | 4 |  |
| `0xFC363853` | Stool | 4 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0xE45F7059` | Beer, open bottle · Glass | 2 | yes |
| `0x17D04B4B` | T-shirt, round neck, on a hanger | 1 | yes |
| `0x23E97953` | Cloth | 1 |  |
| `0xC3021BCE` | Cloth | 1 | yes |

## The Siren's Chest, jeweller, ground floor: `KY24_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 114 | yes |
| `retail_display_partial` | Display cases, half empty | 30 |  |
| `retail_display_robbed` | Display cases, robbed | 1 |  |

## The Thirsty Wolf, bar, ground floor: `LO_LKL04_BAR_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `lo_lkl04_bar_1_cooldown_removal` | Removed for a while after a robbery | 32 |  |
| `0x1F5F3DB9` | Molotov cocktail · Duffle bag, empty · Ammo box, shotgun | 10 | yes |
| `lo_lkl04_bar_1_com_drugs` | Drugs | 4 | yes |
| `0x2EDB13FA` | Drugs, commercial, meth, wrapped | 4 |  |
| `lo_lkl04_bar_1_com_cash` | Cash | 2 | yes |

## The Vault, nightclub, ground floor: `DN02B_CLB_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBDABD99F` | Champagne, ice bucket · Glass, stack · Tray, metal | 53 |  |
| `0xF72318BE` | Cooler, Cazafortunas · Champagne, bottle · Beer, Pride Brew, open bottle | 45 |  |
| `0xDC16AECC` | Ice, bucket · Cooler, Cazafortunas · Glass, stack | 36 |  |
| `0x3BB156D3` | Champagne, ice bucket · Glass, stack · Tray, metal | 30 |  |
| `0xC5434A99` | Side table, small · Side table · Beer, Barracho, open bottle | 19 |  |
| `0xAF04507F` | DJ, monitor, vault · Turntable · Analogue mixing desk | 18 | yes |
| `dj_set_1` | DJ equipment 1 | 14 |  |
| `0x5FB61715` | Champagne, bottle · Beer, Barracho, open bottle · Beer, Steamboat, open bottle | 13 |  |
| `0x7B19E87F` | Fan, desk · Turntable · Analogue mixing desk | 8 | yes |
| `0xEA26CFE3` | Breakable pane, 5.4 m | 3 |  |
| `0x97188242` | Barrier, rope | 2 |  |
| `0x013CDCB5` | DJ, curtain | 1 |  |
| `0x36CDB03D` | Sink | 1 | yes |
| `roller_doors` | Roller doors | 1 |  |
| `0x6EC65813` | Sink | 1 |  |
| `0xBBF04F99` | Barrier, rope | 1 |  |
| `0xF8FF4AD6` | Cables, DJ | 1 | yes |

## This / That, clothes shop, ground floor: `INT_CLT_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x2EF74352` | Shirt, casual, on a hanger · T-shirt, polo shirt, on a hanger · Sweatshirt, on a hanger | 150 | yes |
| `0x6363DFC6` | Chinos, on a hanger, linen · Jacket, trucker cap, on a hanger · Trousers, jeans, on a hanger | 141 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 85 |  |
| `shop_front_nm02` | Shop front, district NM 2 | 13 | in some copies |
| `shop_front_sb17` | Shop front, district SB 17 | 13 | in some copies |
| `shop_front_sb39` | Shop front, district SB 39 | 13 | in some copies |
| `0xE0287C95` | Sign · Mannequin, base · Mannequin | 10 | in some copies |
| `0x17D04B4B` | Display, sunglasses, tray | 1 | yes |

## Three Sheets Liquor, liquor store, ground floor: `KY42_LQR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 8 | yes |
| `0xFB483F21` | Tobacco · Cigarettes, Redwood | 2 | yes |
| `ky42_lqr_1_com_cash` | Cash | 1 | yes |
| `0x61CE1467` | Nothing to see | 0 |  |

## Timeless Peculiars, jeweller, ground floor: `TW7_19_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 35 | yes |
| `retail_display_partial` | Display cases, half empty | 5 |  |
| `retail_display_robbed` | Display cases, robbed | 3 |  |

## Toilets, ground floor: `INT_TOI_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8F63C4BE` | Sink · To let · Fluorescent work light | 16 | in some copies |
| `0xF020235E` | Sink · Toilet, public · Fluorescent work light | 15 | in some copies |
| `0x53EDA4A9` | To let · Sink · Toilet roll | 14 | in some copies |
| `0xA8B954A1` | Toilet, public · Sink · Bin | 14 | in some copies |
| `0xCE02CF0B` | Toilet, public · Sink · Toilet roll | 14 | in some copies |
| `set_int_toi_1_office_dressing` | Office, furnished | 13 | in some copies |
| `0x7563081C` | Alligator, mess · Litter · Beer, Logger, open can | 13 | in some copies |
| `0xA160C5CC` | Toilet, public · Sink · Bin | 13 | in some copies |
| `0xB5249CF9` | Toilet, public · Sink · Toilet roll | 13 | in some copies |
| `0xF07213E9` | Toilet, public · Sink · Toilet roll | 13 | in some copies |
| `0xFDB221F0` | To let · Sink · Toilet roll | 13 | in some copies |
| `0x37402F00` | Toilet, public · Sink · Bin | 12 | in some copies |
| `0x98079D83` | Sink · To let · Bin | 12 | in some copies |
| `0xE1F7870D` | Sink · Toilet, public · Bin | 11 | in some copies |
| `0x06ED89F5` | Litter · Litter, ball · Litter, lid | 10 | in some copies |
| `0x43B3252D` | Sink · Toilet, public · Mushrooms | 10 | in some copies |
| `0xE2C2E34A` | Sink · Mushrooms · Toilet, public | 10 | in some copies |
| `0xFFAD91B9` | Leftover food, burrito · Beer, Barracho, open can · Cigarette, packet, open | 9 | in some copies |
| `0xE350C554` | Plaster · Skirting board · Door frame, 1.1 m | 6 | in some copies |
| `0x782F2FE2` | Door frame, 1.1 m · Under-cabinet light · Toilet roll | 5 | in some copies |
| `0x7D764319` | Wine, open bottle | 5 | in some copies |
| `0x065B9195` | Door frame, 1.1 m · Details | 4 | in some copies |
| `0x31788254` | Apple | 3 | in some copies |
| `0xF68F69F5` | Details | 3 | in some copies |
| `0x60BA539F` | Graffiti · Sign, toilet | 2 | in some copies |
| `0x757A8658` | Graffiti · Sign, toilet | 2 | in some copies |
| `0x7EC3D266` | Panel | 2 | in some copies |
| `set_int_toi_1_mess_5` | Mess 5 | 2 | in some copies |
| `0x003D8FE2` | Poster | 1 | in some copies |
| `0x02D02EB2` | Graffiti | 1 | in some copies |
| `0x1F9DADB5` | Dirt | 1 | in some copies |
| `0x27235460` | Toy | 1 | in some copies |
| `0x29079629` | Flyer | 1 | in some copies |
| `0x32978F64` | Graffiti | 1 | in some copies |
| `0x34E77935` | Poster | 1 | in some copies |
| `0x3FF32A1B` | Graffiti | 1 | in some copies |
| `set_int_toi_1_mess_2` | Mess 2 | 1 | in some copies |
| `0x46AD9C4F` | Graffiti | 1 | in some copies |
| `0x47548998` | Fluorescent work light | 1 | in some copies |
| `0x4BCAFE52` | Toilet, fish | 1 | in some copies |
| `0x53E8E994` | Graffiti | 1 | in some copies |
| `0x54191144` | Graffiti | 1 | in some copies |
| `set_int_toi_1_rural_decals_1` | Country style, marks 1 | 1 | in some copies |
| `0x68965CDB` | Graffiti | 1 | in some copies |
| `0x6A02FB16` | Graffiti | 1 | in some copies |
| `0x6D585240` | Fluorescent work light | 1 | in some copies |
| `0x6E0EEC0D` | Wall light | 1 | in some copies |
| `set_int_toi_1_mess_3` | Mess 3 | 1 | in some copies |
| `0x7B7E9C57` | Puddle | 1 | in some copies |
| `0x83733B38` | Graffiti | 1 | in some copies |
| `0x86823210` | Graffiti | 1 | in some copies |
| `0x88AC2043` | Poster | 1 | in some copies |
| `set_int_toi_1_dirt_2` | Dirt 2 | 1 | in some copies |
| `0x8AD581C7` | Graffiti | 1 | in some copies |
| `set_int_toi_1_con_toilet` | Building site toilet | 1 |  |
| `set_int_toi_1_rural_decals_2` | Country style, marks 2 | 1 | in some copies |
| `0x98D037E8` | Wall light | 1 | in some copies |
| `0x9B07A48F` | Dirt | 1 | in some copies |
| `set_int_toi_1_mess_1` | Mess 1 | 1 | in some copies |
| `0xA7C68B20` | Poster | 1 | in some copies |
| `0xADEE5A9C` | Tile | 1 | in some copies |
| `0xAF54C224` | Graffiti, brand sign | 1 | in some copies |
| `0xB87AC343` | Poster | 1 | in some copies |
| `0xC255E466` | Graffiti | 1 | in some copies |
| `0xC74860DE` | Poster | 1 | in some copies |
| `0xCB0C9543` | Graffiti | 1 | in some copies |
| `set_int_toi_1_mess_4` | Mess 4 | 1 | in some copies |
| `0xD290E0B4` | Poster | 1 | in some copies |
| `0xE6EC91C7` | Ice cream | 1 | in some copies |
| `0xEC52036F` | Graffiti | 1 | in some copies |
| `0xF49AF823` | Poster | 1 | in some copies |
| `0xFCE40CC5` | Nothing to see | 0 | in some copies |

## Transport Security, offices, ground floor: `AP14_OFF_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_005` | Computer mouse 5 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |
| `set_mouse_007` | Computer mouse 7 | 1 |  |
| `set_mouse_006` | Computer mouse 6 | 1 |  |

## Trawls Deep, storeroom, ground floor: `KY51_STR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x66E6C829` | Crate, beer, Logger · Cigarettes, Redwood | 2 |  |

## Tropik Haze, fence, ground floor: `SS21_FEN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x03C78BA7` | Tissues, box · Clutter, mat · Tobacco, Vapeamin | 12 |  |
| `grocery_interactive` | Food and drinks to buy | 2 | yes |

## Trotman's, convenience store, ground floor: `NB_NRB01_CNV_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |
| `0x17D04B4B` | Bin, masks · T-shirt, round neck, on a hanger · Cap | 8 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Tucker's Citrus Farms, convenience store, ground floor: `LO_ORC01_CNV_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |
| `0xBA85A1C5` | Nothing to see | 0 |  |

## Twa Ponya Tattoo, tattoo parlour, ground floor: `SN15_TAT_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_interactive_tattoo` | Tattooist's chairs | 2 | yes |

## Two Wheel Fury Motorsports, custom garage: `SS68_MOD_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## UFO, ground floor: `INT_UFO_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC16BB514` | Keypad · Corridor | 2 |  |
| `int_ufo_1_corridor03_code` | Corridor | 1 |  |

## Uncle Jack's Liquor, liquor store, ground floor: `DS05_LQR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 9 | yes |

## Uncle Jack's Liquor, liquor store, ground floor: `NM17_LQR_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 8 | yes |

## Uncle Jack's Liquor, liquor store, ground floor: `TW10_05E_LQR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cafeteria` | Cafeteria | 81 |  |
| `default` | As usual | 39 | yes |
| `no_flap` | Door without its flap | 35 |  |
| `grocery_interactive` | Food and drinks to buy | 22 | yes |

## Urban Edge, offices: `SB13_OFF_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Urban Legendz, clothes shop, ground floor: `NM19_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Track trousers, on a hanger · T-shirt, round neck, on a hanger · Hoodie, pullover, on a hanger | 31 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 13 |  |
| `0x2EF74352` | Sweatshirt, round neck, on a hanger | 6 | yes |
| `0x2219CB9B` | Mannequin, base · Mannequin | 4 |  |
| `0x6363DFC6` | Hoodie, pullover, cropped, on a hanger | 3 | yes |
| `set_mission_off` | Outside missions | 1 | yes |

## Utility room, ground floor: `INT_UTL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_int_utl_1_clutter_3` | Clutter 3 | 31 | in some copies |
| `set_int_utl_1_clutter_1` | Clutter 1 | 30 | in some copies |
| `set_int_utl_1_clutter_2` | Clutter 2 | 29 | in some copies |
| `0x5526FA28` | Homeless camp, cart · Homeless camp, bed · Bin bag | 15 | in some copies |
| `0x4E1A3748` | Gas tank · Lockbox · Wrench | 6 | in some copies |
| `0xF6199D16` | Fuel can · Lockbox · Beer, Barracho, pack | 6 | in some copies |
| `0x39F78081` | Fuel can · Lockbox · Bag, commercial, first aid kit | 5 | in some copies |
| `set_int_utl_1_lighting_off` | Lighting, off | 4 | in some copies |
| `set_int_utl_1_lighting_on` | Lighting, on | 4 | in some copies |
| `0x8CCAC33C` | Lockbox · Cigarettes, Redwood | 2 | in some copies |

## Utility room, ground floor: `INT_UTL_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xAA6D56F2` | Office desk · Plastic chair · Stepladder | 127 | in some copies |
| `0xD8FBEE25` | Wall, paint · Wall, dirty · Ceiling, dirty | 96 | in some copies |
| `0xC8C74751` | Stepladder · Fan, wall · Fire extinguisher | 64 | in some copies |
| `0x371C631F` | Electrical box · Plastic table · Rubbish, toilet, chair | 57 | in some copies |
| `0x44DBB8C1` | Electrical box · Metal shelf, wire · Cable, tray | 55 | in some copies |
| `0xA57B0EE8` | Electrical box · Metal shelf · Cart | 49 | in some copies |
| `set_int_utl_2_fh_shl_02` | Wall, paint · Wall, dirty · Ceiling, dirty | 49 |  |
| `0xF7601C67` | Electrical box · Carcass · Cable, tray | 43 | in some copies |
| `set_int_utl_2_dressing_03` | Furniture and objects 3 | 24 | in some copies |
| `set_int_utl_2_dressing_02` | Furniture and objects 2 | 18 | in some copies |
| `0x5B73427F` | Table · Drone · Cardboard box, flat | 17 | in some copies |
| `set_int_utl_2_dressing_01` | Furniture and objects 1 | 12 | in some copies |
| `0x979449BB` | Wall, brick · Ceiling, dirty · Cables, wall | 11 |  |
| `0xEA3C186D` | Bin, paper · Toilet roll · Sun cream | 11 | in some copies |
| `set_int_utl_2_clean` | Clean | 10 | in some copies |
| `0x18609A88` | Electrical box · Electrical cabinet · Cardboard box | 10 | in some copies |
| `set_int_utl_2_dirty` | Dirty | 9 | in some copies |
| `0x6E898109` | Wall, paint · Door, 1 m · Door frame, 2 m | 5 | in some copies |
| `set_int_utl_2_lighting_on` | Lighting, on | 5 | in some copies |
| `set_int_utl_2_lighting_off` | Lighting, off | 5 | in some copies |
| `0x6CA1EF21` | First aid kit · Lockbox · Screwdriver | 4 | in some copies |
| `0x2BC23118` | First aid kit · Lockbox · Cigarettes, Redwood | 3 | in some copies |
| `0x484BFF99` | Explosive jerrycan · Crisps · Cigarettes, Redwood | 3 | in some copies |
| `set_int_utl_2_hollowearth` | Hollow Earth believers | 3 | in some copies |
| `0x7D83147E` | First aid kit · Lockbox · Bowl, fruit | 3 | in some copies |
| `0xBEDA748F` | Cool box · Drugs, commercial, cannabis, wrapped · Cigarettes, Redwood | 3 | in some copies |
| `0xCA4D47FB` | First aid kit · Hammer · Cigarettes, Redwood | 3 | in some copies |
| `0xD1769641` | Drugs, commercial, cannabis, wrapped · Cigarettes, Redwood · Pills, commercial, bottle | 3 | in some copies |
| `0xD572E196` | Fuel can · Lockbox · Screwdriver | 3 | in some copies |
| `0xF571BF75` | Clothes · Toy · Condom, pack | 3 | in some copies |
| `0xC541D0B1` | First aid kit · Hammer | 2 | in some copies |
| `0x1AC1CA63` | Wall, clean | 1 | in some copies |
| `0x2429C2B4` | Wall, dirty | 1 | in some copies |
| `0x2D96F6D6` | Cable, tray, hanging | 1 | in some copies |
| `0x32520B5C` | Floor, clean | 1 | in some copies |
| `set_int_utl_2_cable_tray` | Cable tray | 1 | in some copies |
| `0x758B51BC` | Ceiling, dirty | 1 | in some copies |
| `0x91C3713D` | Lockbox | 1 | in some copies |
| `0x94DDCA81` | Ceiling, clean | 1 | in some copies |
| `0x9A448E19` | Nothing to see | 1 | in some copies |
| `0xA4519722` | Wall, clean | 1 | in some copies |
| `0xBB08720A` | Floor, dirty | 1 | in some copies |
| `0xBDE3761F` | Lockbox | 1 | in some copies |
| `0xE1070858` | Wall, dirty | 1 | in some copies |
| `0xE2E392CF` | Hammer | 1 | in some copies |
| `set_int_utl_2_alarm` | Alarm | 1 | in some copies |
| `0xE9761EA4` | Pills, commercial, bottle | 1 | in some copies |
| `0xFE92E6ED` | Lockbox | 1 | in some copies |

## VC Heights Apts, apartment building, ground floor: `NM16_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xC309302B` | Lounge · Lounge, pole · Lounge, kitchen | 146 | yes |
| `0x66A89E7E` | Lounge, pole, tidy · Bedroom, ransacked · Lounge, door trim, ransacked | 126 |  |
| `0x3DC49A60` | Lounge, pole, tidy · Lounge, door trim, ransacked · Bedroom, tidy | 123 |  |
| `0x33F35C83` | Lounge, pole, tidy · Lounge, ransacked · Bedroom, ransacked | 94 |  |
| `0x6F3B8CB0` | Lounge, pole, tidy · Bedroom, ransacked · Lounge, kitchen | 78 |  |
| `0x18C98709` | Lounge, pole, tidy · Lounge, kitchen · Bedroom, tidy | 75 |  |
| `0x756518C0` | Lounge, pole, tidy · Bedroom, ransacked · Lounge, kitchen | 63 |  |
| `0x75A409F8` | Lounge, pole, tidy · Bedroom · Lounge, kitchen | 52 |  |
| `set_snack_cupboard` | Snack cupboard | 45 |  |
| `0x09C1C348` | Lounge, pole, tidy · Bedroom · Lounge, kitchen | 23 |  |
| `0x1423A900` | Mattress · Double bed, flat · Pillow | 4 |  |
| `0x3237D563` | Mattress · Double bed, flat · Pillow | 4 |  |
| `0x49409B05` | Mattress · Double bed, flat · Pillow | 4 |  |
| `0x95E49CC3` | Mattress · Double bed, flat · Pillow | 4 |  |
| `0x5311A7C1` | Player bag, shopping · Paper, bag · Shopping bag | 3 |  |
| `0x1E1A9DD4` | Pictures, stack | 1 |  |
| `0x622203AE` | Player bag | 1 |  |
| `0x8400D944` | Bathroom | 1 | yes |
| `0xA2C74A9F` | Box, trinket | 1 |  |
| `0xAE090E6E` | Double bed, flat | 1 |  |
| `0xD6801EAA` | Curtain, shower | 1 |  |
| `0x093B39AC` | Nothing to see | 0 |  |

## VCIA Central Terminal, station or terminal, ground floor: `INT_TER_2_GFB_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xADFF570D` | Cash, trolley · Workbench, metal · Cart, medical | 57 | yes |
| `post_robbery` | After the robbery | 19 |  |
| `0x91EFD7D2` | Key fob | 2 | yes |

## VCIA Manatee Parking, car park stairs: `INT_TST_2_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x168F63FA` | Crate, beer, Patriot · Pills, commercial, bottle | 2 | in some copies |
| `0xD771D7EC` | Luggage · First aid kit | 2 | in some copies |
| `mesh_tinting` | Room, colour to choose | 1 | yes |

## Valdemar, apartment building, ground floor: `SS37_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |

## Valentín's Cuisine, café or deli, ground floor: `TW2_14_DEL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD42AAC4E` | Chair, wood · Plate · Coffee | 5 | yes |
| `0xC5DC0FB1` | Chair, wood · Plate · Glass | 3 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Velvet Palm Motel, apartment building, ground floor: `DS08_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `ds08_apt_1_gfa_bespoke_curtains_closed` | Curtains, closed | 3 | yes |
| `fallen_curtain_02` | Fallen curtain 2 | 1 |  |
| `fallen_curtain_03` | Fallen curtain 3 | 1 |  |
| `curtain_1` | Curtain 1 | 1 |  |
| `fallen_curtain_01` | Fallen curtain 1 | 1 |  |
| `ds08_apt_1_gfa_bespoke_curtains_opened` | Curtains, open | 1 |  |
| `curtain_2` | Curtain 2 | 1 |  |
| `curtain_3` | Curtain 3 | 1 |  |

## Venture Apts, apartment building, floor 2: `SN42_APT_1_F2A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sn42_apt_1_f2a_exit` | Way out | 58 |  |
| `0xCD73C424` | Dining table · Sofa · Coffee table | 48 |  |
| `0x2BA2B956` | Nothing to see | 1 |  |
| `0x634572CD` | Nothing to see | 1 |  |

## Venture Apts, apartment building, floor 3: `SN42_APT_1_F3A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x2933EA3B` | Injector pen · Pills, commercial, bottle | 2 |  |

## Venture Apts, apartment building, ground floor: `SN42_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sn42_apt_1_gfa_exploded` | Blown up | 43 |  |
| `sn42_apt_1_gfa_exit` | Way out | 41 |  |
| `0x39563FA9` | Sofa · Fridge · Washing machine, industrial | 31 |  |
| `0xC2ECB8EC` | Bin bag · Rubbish, motel · Cabinet, display | 30 |  |
| `0x7B630C37` | Bin bag · Rubbish, motel · Cabinet, display | 29 |  |
| `0x2D0FB232` | Rubbish, fridge · Rubbish, washing machine | 2 |  |
| `0x6F4B7CF4` | Ceiling, collapsing, end | 1 |  |
| `sn42_apt_1_gfa_anim` | Moving parts | 1 |  |
| `0xE0763781` | Ceiling, collapsing | 1 |  |
| `0x8863A3EC` | Nothing to see | 0 |  |

## Venus Fitness, gym, ground floor: `SB21_GYM_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | T-shirt, on a hanger · T-shirt, round neck, on a hanger · Tank top, casual, on a hanger | 11 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x58984C56` | Nothing to see | 0 |  |
| `0x8FE81404` | Nothing to see | 0 |  |

## Versal Marine, custom garage, ground floor: `INT_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x015DDC7D` | Nothing to see | 2 |  |

## Vetiver Minimarket, convenience store, ground floor: `SN17_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |
| `0xCEBB0A94` | Hot dog, pack · Sign | 2 |  |

## Vice Auto Customs, custom garage, ground floor: `ID21_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Vice City Firearms, gun shop, ground floor: `SS41_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 94 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Parachute, bag, display | 50 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 25 |  |
| `0xB8CF488E` | Rifle, sniper rifle | 14 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Vice City Gun & Pawn, gun shop, ground floor: `SN45_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Small | 49 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## Vice City Hospital, ground floor: `SN34_HSP_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_default_stage` | Usual step | 15 | yes |
| `0xE1E03BF0` | First aid kit · Bag, commercial, trauma kit · Injector pen | 15 | yes |
| `0xACB2249F` | Clutter, paint · Stepladder · Paint, tin | 6 |  |
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_003` | Computer mouse 3 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |
| `set_mouse_004` | Computer mouse 4 | 1 |  |

## Vice City Hospital, ground floor: `SN34_HSP_1_GFB_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_default_stage` | Usual step | 79 | yes |
| `0xACB2249F` | Hall, repair · Table, paints · Stepladder | 49 |  |
| `0xCF1F166E` | First aid kit · Bag, commercial, trauma kit · Injector pen | 17 | yes |
| `0x00E6B219` | Injector pen | 1 |  |
| `0x0A299722` | Doors, sliding | 1 | yes |
| `0x53E6344F` | Doors, sliding | 1 |  |

## Vice City Pawn, pawn shop, ground floor: `NM19_PWN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 71 | yes |
| `retail_display_partial` | Display cases, half empty | 25 |  |
| `retail_display_robbed` | Display cases, robbed | 4 |  |

## Vice Civic Center, roof access, ground floor: `DN11_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Vice Civic Center, shopping centre, ground floor: `DN11_MAL_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_table_clutter_12` | Things on a table 12 | 7 | yes |
| `set_table_clutter_02` | Things on a table 2 | 6 | yes |
| `set_table_clutter_11` | Things on a table 11 | 6 | yes |
| `set_table_clutter_08` | Things on a table 8 | 5 | yes |
| `set_table_clutter_19` | Things on a table 19 | 5 | yes |
| `set_table_clutter_04` | Things on a table 4 | 5 | yes |
| `set_table_clutter_06` | Things on a table 6 | 5 | yes |
| `set_table_clutter_01` | Things on a table 1 | 4 | yes |
| `0x2999607D` | Kiosks, shopping mall, shutter | 3 |  |
| `set_table_clutter_21` | Things on a table 21 | 3 | yes |
| `set_table_clutter_03` | Things on a table 3 | 3 | yes |
| `set_table_clutter_13` | Things on a table 13 | 3 | yes |
| `set_table_clutter_10` | Things on a table 10 | 2 | yes |
| `set_table_clutter_09` | Things on a table 9 | 2 | yes |
| `set_table_clutter_22` | Things on a table 22 | 2 | yes |
| `set_table_clutter_17` | Things on a table 17 | 2 | yes |
| `set_table_clutter_05` | Things on a table 5 | 2 | yes |
| `set_table_clutter_07` | Things on a table 7 | 2 | yes |
| `set_table_clutter_23` | Things on a table 23 | 2 | yes |
| `set_table_clutter_16` | Things on a table 16 | 2 | yes |
| `set_table_clutter_15` | Things on a table 15 | 2 | yes |
| `set_table_clutter_18` | Things on a table 18 | 2 | yes |
| `set_table_clutter_14` | Things on a table 14 | 2 | yes |
| `set_table_clutter_20` | Things on a table 20 | 1 | yes |

## Vice Noveltease, warehouse, ground floor: `NM03_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x6FF2A270` | Metal shelf · Wooden crate · Sex robot, B | 372 | yes |
| `vehicle_access` | Way in for vehicles | 283 |  |
| `0x7E2EB188` | Box, polystyrene · Laptop · Clutter, workshop | 10 | yes |

## Vice Re:Designed, storage unit, ground floor: `NB19_LOK_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x9DB59185` | Safe, small, key lock | 1 | yes |

## Vice Seven Condos, apartment building, floor 1: `DS09_APT_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x44FF195A` | Nothing to see | 0 |  |
| `0x5FF7F93C` | Nothing to see | 0 |  |

## Vice Seven Condos, apartment building, ground floor: `DS09_APT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Vice Vinyl, custom garage: `NM05B_MOD_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | T-shirt, round neck, on a hanger · Cap | 15 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |
| `0x2EF74352` | Sweatshirt, round neck, on a hanger | 1 | yes |
| `set_camera_collision` | Limits for the camera | 1 |  |
| `set_doors_opened` | Doors, open | 1 |  |
| `0x6363DFC6` | Hoodie, pullover, cropped, on a hanger | 1 | yes |
| `set_doors_closed` | Doors, closed | 1 | yes |

## Vice-Dale Water Dept., warehouse, ground floor: `SS35_WHS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xD4650616` | Rack, clothes · Bag, cardboard · Belt, construction site | 12 | yes |
| `0x324C8B2E` | Whiteboard | 1 |  |
| `0xC5DF655A` | Whiteboard | 1 |  |

## Victoria Lee Jeweler, jeweller, ground floor: `TW4_21_JWL_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 79 | yes |
| `retail_display_partial` | Display cases, half empty | 34 |  |
| `retail_display_robbed` | Display cases, robbed | 5 |  |

## Walker Farm, warehouse, ground floor: `LO_AFM05_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xDCB3CF1F` | Drugs, commercial, mushrooms, wrapped | 14 | yes |
| `0x988038FC` | Drugs, commercial, mushrooms, wrapped | 12 |  |
| `0x5838F23A` | Pills, commercial, bottle | 2 | yes |

## Warehouse, ground floor: `MA_SFM12_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x1DDFC490` | Crate, military · Gun case · Body armour | 6 |  |
| `default` | As usual | 2 | yes |

## Warehouse, ground floor: `MA_SQR05_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xA53EE202` | Engine, hoist · Rear bumper, Cypher · Trolley | 45 | yes |
| `0x0DF4DED8` | Car jack · Car | 2 |  |

## Warehouse, ground floor: `NB_TPK03_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x8FF76365` | Drugs, commercial, cannabis, wrapped | 9 |  |
| `nb_tpk03_whs_1_gfa_bespoke_drugs` | Drugs | 9 | yes |
| `nb_tpk03_whs_1_gfa_bespoke_cash` | Cash | 2 | yes |

## Warehouse, ground floor: `SB17_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `sb17_whs_drugs` | Drugs, commercial, wrapped | 6 | yes |
| `0xCE6FE7CE` | Drugs, commercial, wrapped | 6 |  |
| `0x7305694E` | Gas tank · Ammo box, pistol · Injector pen | 4 | yes |
| `sb17_whs_cash` | Pile of cash, commercial · Cash, commercial | 2 | yes |

## Warehouse, ground floor: `TW2_14_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x1BB1E788` | Drugs, commercial, meth, wrapped | 4 |  |
| `tw2_14_whs_1_com_drugs` | Drugs | 4 | yes |
| `tw2_14_whs_1_ammo` | Ammunition | 4 | yes |
| `0x0993DC24` | Tobacco · Pills, commercial, bottle | 2 | yes |
| `0x4FF7F0E3` | Phone | 1 | yes |
| `tw2_14_whs_1_cash` | Cash | 1 |  |

## Warehouse, ground floor: `TW7_04_WHS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x66A51014` | Drugs, commercial, cocaine, wrapped | 6 |  |
| `tw7_04_whs_1_com_drugs` | Drugs | 6 | yes |
| `0x1A8361B2` | Pills, commercial, bottle | 1 | yes |

## Warehouse, storage unit: `LO_INT101_LOK_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_lo_int101_lok_1_garage` | Garage | 8 | yes |

## Warehouse, storage unit, ground floor: `SS09_LOK_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `cooldown_removal` | Removed for a while after a robbery | 21 | yes |
| `0x9A6E2CFC` | Drugs, commercial, cocaine, wrapped | 5 |  |
| `ss09_lok_1_com_drugs` | Drugs | 4 | yes |
| `ss09_lok_1_ammo` | Ammunition | 4 | yes |
| `ss09_lok_1_com_cash` | Cash | 4 | yes |
| `0x52FE9548` | Pills, commercial, bottle | 1 | yes |

## Warehouse, storeroom, ground floor: `NM04_STR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x31DFC275` | Table, glass · Office desk · Office chair | 45 | yes |
| `0x40338AA8` | Nothing to see | 0 |  |

## Wash Haus, roof access, ground floor: `NB11_RFA_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_mouse_001` | Computer mouse 1 | 1 |  |
| `set_mouse_002` | Computer mouse 2 | 1 |  |

## Washed Ashore, clothes shop, ground floor: `DN05C_CLT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Bin, masks · Sweatshirt, round neck, on a hanger, souvenir · Tank top, casual, on a hanger, souvenir | 31 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 8 |  |

## Waste Water Plant, electrical substation, ground floor: `VK01_SBS_3_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `vk01_sbs_3_liquid` | Liquid | 1 |  |

## Wasteland Off-Road, custom garage, ground floor: `TW10_07D_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## Watkins Auto Parts, fence, ground floor: `TW10_03_FEN_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_tw10_03_fen1b_welding` | Welding | 3 |  |
| `set_tw10_03_fen1b_standard` | Welder · Stereo | 2 | yes |

## Watson Bay Safehouse, ground floor: `TW7_30_HSE_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x24B64B60` | Cigarettes, Redwood · Pills, commercial, bottle | 4 | yes |
| `0x4D8F8797` | Drugs, commercial, cocaine, wrapped | 3 | yes |
| `0x7F546D6B` | Pile of cash, commercial | 2 | yes |
| `0x91611ED9` | Ammo box, assault rifle · Ammo box, pistol | 2 | yes |

## Waves, clothes shop, ground floor: `SB47_CLT_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Flip-flops, rack · Stand, glass · Sweatshirt, round neck, on a hanger | 53 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 25 |  |
| `0x6363DFC6` | Swimming, bikini, on a hanger · Swimming, sport, on a hanger | 9 | yes |
| `0x2EF74352` | Shorts, swimming, on a hanger | 2 | yes |

## We Have Shoes, shoe shop, ground floor: `INT_SHO_4_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Shoes, clogs, on a hanger · Shoes, trainer · Shoes, boot | 67 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 29 |  |
| `0x2EF74352` | Shoes, clogs, on a hanger · Shoes, trainer · Shoes, sandals | 28 | yes |
| `0x6363DFC6` | Shoes, clogs, on a hanger · Shoes, trainer · Shoes, boot | 28 | yes |
| `0x15E986F5` | Brand sign · Sign, exit · Mesh | 5 | in some copies |
| `0x5DD1AF86` | Sign, exit · Mesh · Bare walls | 4 | in some copies |
| `0x35E0C0F8` | Brand sign · Door frame, 2 m · Sign, exit | 3 | in some copies |
| `0x276C26C6` | Brand sign | 1 | in some copies |
| `0xA7042B89` | Brand sign | 1 | in some copies |

## We Have Shoes, shoe shop, ground floor: `TW10_05E_SHO_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Shoes, clogs, on a hanger · Shoes, trainer · Shoes, boot | 67 | yes |
| `0x6363DFC6` | Shoes, clogs, on a hanger · Shoes, trainer · Shoes, boot | 32 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 29 |  |
| `0x2EF74352` | Shoes, clogs, on a hanger · Shoes, trainer · Shoes, sandals | 28 | yes |
| `0xDDB89FC4` | Nothing to see | 0 |  |

## Wells Rosa, convenience store, ground floor: `DS27_CNV_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 7 | yes |

## Whisler Motorsport, custom garage, ground floor: `LO_RTRK02_MOD_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_camera_collision` | Limits for the camera | 1 |  |

## White Sand Pawn, jeweller, ground floor: `SN27_JWL_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `retail_display_full` | Display cases, full | 35 | yes |
| `retail_display_partial` | Display cases, half empty | 9 |  |
| `retail_display_robbed` | Display cases, robbed | 3 |  |

## Wonder Whale, clothes shop: `KY50_CLT_2_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 35 |  |
| `0x17D04B4B` | T-shirt, round neck, on a hanger · Flip-flops, rack · Stand, glass | 22 | yes |
| `0x6363DFC6` | Dress, mini, on a hanger · Swimming, sport, on a hanger · Display, bracelet, stand | 17 | yes |
| `0x083DC0CF` | Mannequin, base · Mannequin | 4 |  |
| `0x2EF74352` | Shorts, swimming, on a hanger · Shorts, cargo, on a hanger | 3 | yes |

## Woodhatch, gun shop, ground floor: `TW4_30_GUN_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xFB61630F` | Counter, gun, display · Rifle, assault rifle · Shotgun | 199 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 23 |  |
| `0xB8CF488E` | Shotgun · Rifle, sniper rifle | 18 | yes |
| `0x17D04B4B` | Gun locker · Gun, on a hanger · Bait, box | 11 | yes |
| `grocery_interactive` | Food and drinks to buy | 0 | yes |

## Wyman's Auto Salvage, warehouse, ground floor: `MA_CFM06_WHS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xCE52F036` | Trolley · Toolbox · Stereo | 6 |  |
| `cars` | Cars | 5 | yes |
| `0xD4BC69FA` | Trolley · Stereo · Oil, can | 4 |  |

## XYZ Market, convenience store, ground floor: `NM24_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 21 | yes |
| `0x17D04B4B` | T-shirt, round neck, on a hanger · Bin, masks · Shoes, flip-flops, on a hanger | 13 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |

## Xero Gas + 247, petrol station, ground floor: `NB02_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 19 | yes |
| `0x17D04B4B` | Stand, glass · Bin, masks · T-shirt, round neck, on a hanger | 6 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 6 |  |

## Xero Gas Station, petrol station: `NB_LEL02E_GAS_1_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 15 | yes |

## Xero Gas Station, petrol station, ground floor: `DS01_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x64A603FA` | Rubbish, glass · Shopping basket · Crisps | 151 |  |
| `grocery_interactive` | Food and drinks to buy | 17 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `LO_SPL07_GAS_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 17 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 7 |  |
| `0x17D04B4B` | Stand, glass · Bin, masks · T-shirt, round neck, on a hanger | 4 | yes |

## Xero Gas Station, petrol station, ground floor: `MA_CFM02_GAS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |
| `set_cash_1` | Cash 1 | 2 |  |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `MA_MAR04_GAS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 24 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `MA_MAR05_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 17 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |
| `0x9F1A9A7C` | Nothing to see | 0 |  |

## Xero Gas Station, petrol station, ground floor: `MA_SSF02_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 29 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `MA_SSF02_GAS_2_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 20 | yes |

## Xero Gas Station, petrol station, ground floor: `NB_NRB01_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 24 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `NM19_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
| `0xFD6399F6` | Shelf, fruit · Crisp, shelf · Crisps, display | 13 |  |
| `0x0DA6FB81` | Fridge · Grill, commercial · Dispenser | 6 |  |
| `0x24433F97` | Row of groceries · Juice, pack | 3 | yes |

## Xero Gas Station, petrol station, ground floor: `SN02_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 11 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `SN28_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 29 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 2 |  |
| `0x17D04B4B` | Stand, glass | 1 | yes |

## Xero Gas Station, petrol station, ground floor: `SS18_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 12 | yes |

## Xero Gas Station, petrol station, ground floor: `SS63_GAS_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 10 | yes |

## Xero Gas Station, petrol station, ground floor: `TR_ABI02_GAS_1_GF_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 19 | yes |

## Xero Gas Station, petrol station, ground floor: `TW3_14_GAS_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Bin, masks · T-shirt, round neck, on a hanger, gas · Cap | 16 | yes |
| `grocery_interactive` | Food and drinks to buy | 14 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `0x3D241D37` | Nothing to see | 0 |  |

## Xero Gas Station, petrol station, ground floor: `TW4_31_GAS_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 18 | yes |

## Y Hotel, floor 1: `NB15B_HOT_1_F1A_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `set_snack_cupboard` | Snack cupboard | 68 | yes |
| `nb15b_hot_1_inhabited` | Lived in | 61 |  |
| `0x430E9023` | Trolley, hotel · Modern chair · Garment bag | 21 | yes |
| `nb15b_hot_1_clutter_01` | Clutter 1 | 17 |  |
| `0xDE4AB052` | Unrolled yoga mat · Tub, protein, jackhammer · Boxing, glove | 13 |  |
| `0xE186D483` | Tray, hotel · Potted plant, bouquet · Vase | 11 |  |
| `0xB8D3910F` | Tray, leather, hotel · Table menu, book · Wine, red | 10 |  |
| `0xFBB53125` | Vase of flowers · Tray, wood · Napkin, cloth | 10 |  |
| `0x0CDAD370` | Vase of flowers · Tray, wood · Napkin, cloth | 9 |  |
| `0xEDDBCF74` | Yoga mat · Tub, protein, jackhammer · Boxing, glove | 9 |  |
| `0x5049B15D` | Balloon, display · Brand sign, birthday | 8 |  |
| `0xC9E80621` | Floor squeegee · Toilet roll · Plunger | 7 |  |
| `0xE1ABA3CC` | Trolley · Luggage · Luggage, Sessanta Nove | 7 |  |
| `nb15b_hot_1_champagne` | Champagne | 7 |  |
| `0xDF3DA3EA` | Brand sign, wedding · Balloon, display | 4 |  |
| `0xAB55D0B6` | Plate · Plate, empty | 3 |  |
| `0x3175F593` | Mattress · Double bed, hotel | 2 |  |
| `0x3B3DF8CA` | Mattress · Double bed, hotel | 2 | yes |
| `0xA8E5B245` | Trolley | 2 |  |
| `0xD14B19E6` | Mattress · Double bed, hotel | 2 | yes |
| `0xD9C4A5DA` | Laundry, cart · Laundry basket | 2 |  |
| `0xF7B5236E` | Mattress · Double bed, hotel | 2 |  |
| `0x394D68C4` | Box, trinket | 1 |  |
| `0x51989D3D` | Trolley, hotel | 1 |  |
| `0x7553AF70` | Pictures, stack | 1 |  |
| `0xB996ED38` | Tray, hotel | 1 |  |
| `0xC43A12D9` | Coffee, mug | 1 |  |
| `0xF829E2A4` | Floor scrubber | 1 |  |

## Y Hotel, ground floor: `NB15B_HOT_1_GFA_BESPOKE`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xCFF0DECE` | Luggage · Luggage, Sessanta Nove · Bag, laptop | 14 |  |
| `0xF769CF48` | Trolley · Luggage · Luggage, Sessanta Nove | 8 |  |
| `0xF1014CAC` | Book · Magazine, handmade · Cocktail, Rosita | 7 |  |
| `0xFA24DEF7` | Magazine, fashion · Magazine, handmade · Magazine | 7 |  |
| `0xA8E5B245` | Trolley · Luggage · Luggage, Sessanta Nove | 5 |  |
| `0xE1ABA3CC` | Trolley · Luggage · Doctor's bag | 5 |  |
| `0xF3E626B8` | Luggage · Doctor's bag | 5 |  |
| `0xF829E2A4` | Cleaning, trolley · Sign, wet floor | 3 |  |
| `0xC9E80621` | Cleaning, trolley · Sign, wet floor | 2 |  |
| `0xD9C4A5DA` | Cleaning, trolley · Sign, wet floor | 2 |  |
| `0x96168922` | Rack, gym, hooks | 1 |  |
| `0xE325B223` | Rack, gym, hooks | 1 |  |

## Zak's Liquor, liquor store, ground floor: `SN05_LQR_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 6 | yes |

## Zekes Gadgets, electronics shop, ground floor: `TW2_05_ELC_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0x17D04B4B` | Display, phone · Headphones, boxed · Earbuds | 8 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |

## Zenith, gym, ground floor: `DN32C_GYM_1_GFA`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 5 |  |
| `0x17D04B4B` | T-shirt, round neck, on a hanger, gym | 3 | yes |
| `0x2EF74352` | T-shirt, on a hanger, gym | 3 | yes |
| `0x6363DFC6` | Tank top, casual, on a hanger · Tank top, casual, on a hanger, gym | 2 | yes |
| `0x7746C6C3` | Nothing to see | 0 |  |
| `0xD2CF7FD0` | Nothing to see | 0 |  |

## Zenon's Pawn Shop, gun shop, ground floor: `SN15_GUN_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `0xB8CF488E` | Rifle, assault rifle · Shotgun · Slats, bracket | 63 | yes |
| `0xFB61630F` | Rifle, assault rifle · Shotgun · Rifle, sniper rifle | 41 | yes |
| `0xBA85A1C5` | Developer markers: grey dummies and arrows on the floor | 10 |  |
| `0x17D04B4B` | Ammunition, row | 8 | yes |
| `grocery_interactive` | Food and drinks to buy | 1 | yes |

## ¡Superprecios! Market, convenience store, ground floor: `SB33_CNV_1_GF`

| Set | What it brings | Objects | There at the start |
|---|---|---|---|
| `grocery_interactive` | Food and drinks to buy | 16 | yes |
