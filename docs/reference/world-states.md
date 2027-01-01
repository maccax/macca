# States of the world

715 places of the game that change all at once: a laboratory whole or burnt, a beach by day or by night, doors locked or not. [RequestWorldState](natives/STREAMING/RequestWorldState.md) sets one,
[ReleaseWorldState](natives/STREAMING/ReleaseWorldState.md) gives it back. In bold, the usual state.

```lua
-- client: the laboratory of the mansion at work, then as it was
local me, place = 'my-resource', 0x01AF7940
RequestWorldState(me, place, 'highyield', 2, true, false, 0.0, 0)
-- later:
ReleaseWorldState(me, place, true)
```

## Scenery

| Place | What it is | Near | Where | States |
|---|---|---|---|---|
| `0x613B9093` | Car wash, in business | Acacia St, Ambrosia | -2773.9 4071.7 22.7 | `baseencounter`, **`emptyencounter`**, `lawaftermath`, `cooldownencounter` |
| `0x1C1EE4DD` | Hog Stars, offices, ground floor | Acacia St, Ambrosia | -2780.5 4057.7 22.7 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xA4F21CCF` | Pier gate, open | Admiral Cswy, Ocean Beach | 1417.1 103.9 3.5 | `0x3515d119`, `0x64ec886c`, `0x90b257ed`, `0xc148a5e2`, **`0xddf10e67`** |
| `0x30B0B893` | Car crash debris | Admiral Cswy, Panos Plaza | 140.5 462.7 12.3 | `active`, `aftermath`, `default` |
| `0x748AB4CE` | Crane, excavator · Tower crane jib · Barge | Admiral Cswy, Panos Plaza | -61.2 528.9 14.6 | **`bridgeintact`**, `postmissionconstruction`, `bridgedestroyed` |
| `0x56E4C0CB` | Ladder guard | Admiral Cswy, Starfish Island | 1238.1 92.6 4.7 | `0x725e753c`, **`0xf3346e63`** |
| `0xEFA8B99E` | Coast guard raid, crates and cargo | Admiral Cswy, Waxman Island | 1095.0 -34.9 4.0 | `0x8efeb426`, **`default`** |
| `0x8FF25109` | Balloon | Aerostat Rd, Maroon Key | -4440.6 -6796.1 1.7 | **`active`**, `inactive` |
| `0x73D5ED72` | Ambrosia circuit, figure of eight, second version | Ambrosia | -2960.3 4719.5 23.3 | **`defaultovalrace`**, `0x2e81867c`, `0x4d0fbbf7`, `raceinactive`, `ovalrace` |
| `0x22B65FDF` | Seedy motel, in business | Aminita Rd, Pelican Valley | -3030.7 -4118.0 2.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0xD1C2E6A2` | Gazebo · Balloon, display, arch · Table, display, cloth | Atlantic Ave, Oldby Island | 1821.5 1474.3 5.1 | `active`, **`inactive`** |
| `0x387D49B3` | Garage for sale, sign | Atlantic Ct, Ocean Beach | 1825.6 1024.7 4.8 | `sign`, **`nosign`** |
| `0xA98DFBA0` | Ecologists' group, car park | Barentine Dr, Catalan Key | 17.9 -1842.0 2.6 | `propson`, **`propsoff`** |
| `0x3080F70C` | Champagne, Blêuter'd, ice bucket · Flamingo, float · Assorted canapés | Barlow St, Oldby Island | 1932.9 1572.0 73.1 | **`off`**, `on` |
| `0xA837F079` | Clothes on the floor | Barlow St, Oldby Island | 2025.4 1605.1 3.7 | `0xe4d35c58`, **`0xe7cf42e2`** |
| `0xD30A511F` | Champagne, Blêuter'd, ice bucket · Tray, waiter · Pitcher | Barlow St, Vice Beach | 1487.5 1330.8 43.9 | **`default`**, `mission_active` |
| `0xA9FD6EDE` | LPN gang safehouse, working | Baypoint Rd, Grassrivers | -4582.4 -2926.8 2.1 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x17172F46` | Cash machine, plain | Bayside Dr, Tequesta | -853.0 -989.9 1.7 | `active`, **`default`** |
| `0xE3A0DD4C` | Drug lab, intact | Bayside Dr, Tequesta | -1522.9 -702.1 2.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0xB92E8F90` | Drone dock on the roof | Bayside Dr, Tequesta Retreat | 1.7 -907.0 183.3 | `enabled`, **`disabled`** |
| `0xC2B3D1A2` | Drone dock on the roof | Bayside Dr, Tequesta Retreat | 1.7 -907.0 183.3 | `droneenable`, **`default`** |
| `0x6EB76EB3` | Helicopter crash, debris in the street | Bayside Dr, Tequesta Retreat | -106.2 -917.2 14.9 | `crash`, **`default`** |
| `0x3855B7AA` | Penthouse doors A, closed | Bayside Dr, Tequesta Retreat | 11.0 -932.0 185.3 | **`closed`**, `open` |
| `0xDCF869FD` | Penthouse terrace doors, closed | Bayside Dr, Tequesta Retreat | 8.9 -943.6 190.3 | `0x76cc276a`, **`0xa88c69b0`** |
| `0xE6B21CA6` | Rubble, group, small · Scaffolding · Scaffolding, set | Bayside Dr, Tequesta Retreat | -157.2 -916.0 151.9 | **`start`**, `end` |
| `0xE1A4B912` | Soap lab in a garage, Watson Bay | Beaumont Ave, Watson Bay | -4793.4 -3318.9 1.4 | `enabled`, **`disabled`**, `aftermath` |
| `0xB761AA21` | Pink flamingo boat on fire | Belpoint | -8648.0 -332.2 0.9 | `active`, `aftermath`, **`inactive`** |
| `0xDD92C7BC` | Ranger's island, party remains | Belpoint | -7961.9 -500.9 2.0 | `active`, **`inactive`** |
| `0x35068228` | Effect piece, fire · Effect piece, sugar, fire · Effect piece, sugar, smoke | Belville | -1972.9 3420.7 20.5 | `sat`, `off`, `0x9e54a420`, `wed`, `fri` |
| `0xDB5F53D8` | Dumpster · Pallet, bag · Portable toilet | Big Pine | -5317.2 -1162.5 37.9 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x3CF6FEB3` | Piece of scenery | Big Pine | -5310.8 -1999.6 0.7 | **`0x4d8485f4`**, `0xd671dec9` |
| `0x744FDA0B` | Clubhouse, in business | Birch St, Ambrosia | -3012.3 3954.1 21.2 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x6BBFEDA7` | Trolley, flatbed · Cage, animal | Bluegrass | -2409.7 -1679.2 3.2 | **`coveroff`**, `coveron` |
| `0xE89A08C3` | Paraglider caught in a tree | Bobcat Bight | -7337.1 -721.1 20.1 | `completed`, **`incomplete`** |
| `0xA4A01BCB` | Camp on a boat, with a dog | Bobcat Key | -6381.3 -2251.7 0.9 | `portgellhorncoast`, `capricoast`, **`none`**, `graysoncoast`, `0x82b7efbf`, `waningsands`, `indiankey`, `bobcatkey`, `gambitbay` |
| `0xAE765038` | Car in the mud, boot open | Bonanza | -3902.7 8386.6 17.9 | **`closed`**, `open` |
| `0x95BFEB19` | Container · Feather flag, Grease Nation · Feather flag, Boone, speedway | Boone Speedway | -3096.6 -3346.1 5.1 | `0x7437a9f3`, **`figure8race`**, `ovalrace` |
| `0x3C03D2F9` | Piece of scenery | Boundary Rd, Shoeless Keys | -2820.9 -4492.7 1.4 | `coveroff`, `coveron`, **`nocover`** |
| `0xB09754AF` | Car thieves' garage, working | Bowsprit St, Panos Plaza | 106.1 355.6 2.7 | `0x0d1f3bb2`, `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `0xcbaa62fe`, `lawaftermathencounter` |
| `0x50D5CF7B` | Bag, construction site · Metal barrier · Pallet | Breakwater Quarry | -3720.0 -982.1 27.1 | `active`, **`inactive`** |
| `0xBE307F35` | Piece of scenery | Breakwater Quarry | -3736.7 -982.4 8.7 | `0x06678689`, **`ladderdown`**, `ladderup` |
| `0xEDABEB3B` | Container · Wreck, pickup · Boat, row | Buckskin Swamp | -3798.7 984.7 3.3 | `0x839daab9`, **`0xf587b838`** |
| `0x381E284F` | House, ground floor | Bush Ct, Hamlet | -2866.2 -3341.9 6.6 | `level2`, `level5`, `level4`, `level3`, **`level1`** |
| `0x64E122AC` | Kingfishers Dock, warehouse, ground floor | Bushwack Rd, Cottonmouth Lake | -3474.5 -4558.9 1.4 | `highyield`, `0x1a1ea983`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xF972ED8A` | Kingfishers Shack, storeroom, ground floor | Bushwack Rd, Cottonmouth Lake | -3501.3 -4453.1 1.4 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `introboatchase`, `firstencounter`, `lawaftermathencounter` |
| `0x43985623` | Handbag, commercial · Make-up, powder · Make-up, foundation | Butternut Rd, Port Gellhorn | -5689.5 3333.8 67.8 | `enable`, **`default`** |
| `0x39E98C29` | Plastic table · Plastic chair · Chair, metal | CR 62, Frogswater | -5337.2 3445.6 65.8 | `active`, **`inactive`** |
| `0x0FF67528` | Drug lab, intact | Caledonia Blvd, La Perle | -691.1 1550.1 2.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x0187C51E` | Parasol, beach · Alligator, inflatable · Sun lounger | Capri | -7201.3 19.0 2.0 | `night`, **`day`** |
| `0x6ECF4E73` | Shooting course, high-rise 1 | Cargo Rd, Balsero | -2425.4 1403.9 2.1 | `preload`, `on`, **`default`** |
| `0x421E7512` | Shooting course, high-rise 2 | Cargo Rd, Balsero | -2427.4 1407.7 2.8 | `preload`, `on`, **`default`** |
| `0x48600B01` | Shooting course, high-rise, barriers | Cargo Rd, Balsero | -2423.9 1399.4 4.8 | `preload`, `on`, **`default`** |
| `0x185F69B3` | Ecologists' protest | Cargo Rd, Bluegrass | -2242.7 -1685.4 3.4 | `enabled`, **`disabled`**, `missionactive` |
| `0x8C193D68` | AudaCity Stunts, giant ramp and two barges on the lake | Cargo Rd, Three Toe Lake | -3804.5 -357.7 6.5 | `enabled`, **`disabled`** |
| `0xC751BFE1` | Concrete barrier | Cargo Rd, Three Toe Lake | -3643.8 -666.8 10.6 | `0xd7137d42`, **`default`**, `0xfe541d6b` |
| `0xE3C377EC` | Container · Container, Navitrak | Catalan Bay | 1176.8 -448.2 4.3 | **`active`**, `inactive` |
| `0x9A964F90` | Containers | Catalan Bay | 602.8 -778.2 4.1 | `0x47da92b9`, **`default`** |
| `0xA729A2EC` | Ladder | Catalan Bay | 474.8 -1235.1 7.3 | `0x0f0cafd4`, **`0x2e6998e4`** |
| `0x94E17485` | Dining table · Barbecue · Speaker | Catalan Blvd, Leith River | 270.4 3957.4 3.2 | **`0xb36fa05c`**, `0xf2d1832b` |
| `0xAAE61451` | Date palm, medium, lights · Flamingo, inflatable · Pelican, inflatable | Catalan Blvd, Tequesta | -655.1 -797.7 33.4 | `0xa38f3719`, **`default`** |
| `0xD78BF603` | Feather flag, AudaCity · Balloon, display · Work light | Catalan Blvd, Tequesta | -609.3 -861.5 2.1 | `enabled`, **`disabled`** |
| `0xEC552C5D` | TV crew | Catalan Key | -326.1 -1835.1 4.4 | **`default`**, `0xeac6dcf6` |
| `0x9FB3BB0F` | Chair, camping · Backpack · Beer, Logger, open bottle | Catalan Way, Downtown | -358.6 -79.9 2.2 | `active`, **`inactive`** |
| `0x5340CC51` | Barrel, metal | Cavalry St, Port Gellhorn | -6421.8 3355.6 3.9 | `nobarrels`, `default` |
| `0x6C50E890` | Dumpster · Rubbish, scrap · Metal barrier | Cavalry St, Port Gellhorn | -6414.7 3319.7 4.0 | **`0x0593804c`**, `0x3fd10b74` |
| `0x1FE79B91` | Garage for sale, sign | Cedar St, Ambrosia | -2920.6 4218.2 24.7 | `sign`, **`nosign`** |
| `0x5BEC45F2` | Farmfix, warehouse, ground floor | Chastity Ave, Belville | -1189.9 3744.7 34.4 | `baseencounter`, **`emptyencounter`**, `0x2f1fc252`, `cooldownencounter`, `firstencounter`, `0xbfd4c041`, `lawaftermathencounter` |
| `0xB536CC90` | Handbag, commercial · Make-up, powder · Make-up, foundation | Chastity Ave, Belville | -1370.1 4043.5 45.6 | `enable`, **`default`** |
| `0xF1E94D69` | Pane, glass | Chastity Ave, Belville | -1189.8 3748.0 44.3 | `boarded`, **`intact`**, `broken` |
| `0x4CA2DBF5` | Soap lab in a garage, Millport | Chestnut Dr, Millport | -1039.6 6364.3 30.8 | `enabled`, **`disabled`**, `aftermath` |
| `0xEBEF1324` | Crashed plane on fire, luggage | Cicada Ave, Boone Speedway | -3019.6 -3872.1 1.1 | `destroyed`, **`empty`**, `crashed` |
| `0x6130A9A1` | Crashed plane, drugs to take | Cicada Ave, Boone Speedway | -3021.0 -3869.1 1.0 | **`pickupsdisabled`**, `pickupsenabled` |
| `0x703FE7BB` | Camino, part 1 | Cicada Ave, Hamlet | -2591.4 -3175.4 10.7 | `level2`, `level4`, `level3`, **`level1`** |
| `0x390D0A6B` | Fence, wood, board | Cicada Ave, Hamlet | -2607.7 -3134.3 8.2 | `active`, **`default`** |
| `0xC872F564` | Cash machine | Coral Ave, Stockyard | -72.6 1921.8 2.3 | `active`, **`default`** |
| `0xD6EB2AB7` | Grate, shipwreck | Corsair Key | -494.4 -5278.6 -27.2 | **`base_state`**, `0xafb4495e` |
| `0xDA49AE03` | House on stilts, before the party, furniture | Corsair Key | -158.6 -3417.8 0.1 | `0x08da2a0b`, **`beforeparty`**, `aftermath`, `aftermath2`, `afterparty` |
| `0x816AB20A` | Boat, row · Camping, tent · Homeless camp, tent | Cottonmouth Lake | -3841.2 -4643.3 1.2 | `enabled`, **`disabled`** |
| `0x3693D072` | Sun lounger, shade · Camera, digital · Plastic table, folding | Cottonmouth Lake | -3940.2 -5444.8 1.4 | `active`, **`inactive`** |
| `0x5F12E72C` | Arms traffickers' depot, working | Criollo Way, Balsero | -2367.4 696.8 2.7 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0xC534DB18` | Beach kiosk, night | Dalton Island | 2095.2 -771.1 2.1 | `0x492322d4`, **`0x970e1ac9`** |
| `0x411CB5DA` | Log, book | Dawson Dam | -3053.9 7100.7 180.3 | **`active`**, `inactive` |
| `0x03C5ED4D` | Piece of scenery | Dawson Dam | -2619.0 6815.7 158.9 | `active`, **`inactive`** |
| `0x31C78D77` | Sofa turned into a swing 3, broken | Dawson Dam | -2771.4 6871.9 134.8 | `0x0bafbd9b`, **`aftermath`**, `inactive` |
| `0xC1597297` | Drip Drops, shoe shop, ground floor | Del Rio Blvd, La Perle | -1009.0 1489.9 3.5 | `baseencounter`, **`emptyencounter`**, `0x1e7872f9`, `cooldownencounter`, `0x8a74c7e5`, `lawaftermathencounter` |
| `0x097C1C6B` | Drug lab, intact | Del Rio Blvd, Rockridge | -1063.9 1137.0 4.5 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x32BF6D8B` | Paper roll | Discovery St, Belville | -1016.7 2914.6 10.1 | `enabled`, **`default`** |
| `0x67C955E4` | Terrace, open | Dolphin Dr, Key Lento | -2030.8 -5646.0 3.5 | **`open`** |
| `0x0EB82D6F` | Party in the Keys, the day after | Dolphin Dr, Shoeless Keys | -1866.1 -5341.6 2.6 | `after`, **`before`** |
| `0x093CDE17` | Sun lounger · Plastic table · Table, garden | Dolphin Dr, Shoeless Keys | -1837.5 -5375.5 2.1 | `0x5ff8fb38`, **`0x8fa81e71`** |
| `0x4E23AB22` | Helicopter tank covers, open | Draper Island | -8018.5 4857.9 6.7 | `0xb3e94a77`, **`0xc54bf2da`** |
| `0x863FD493` | Potted plant, areca palm, medium · Boat, row · Picnic table | Emerald River | -4306.2 1927.5 9.6 | **`base`** |
| `0x425AA8FF` | Rear of a crashed plane | Emerald River | -4435.8 2154.3 6.2 | `crashedback`, `crashedfront`, **`empty`** |
| `0xFE704F41` | Dodo pavilion | Emerald Springs | -4259.6 2701.9 10.9 | **`off`**, `premission`, `on` |
| `0xFE316020` | Roof vent · Rubbish, scrap pile · Rubbish, rubble | Flamingo Pkwy, Leith River | 321.3 4431.6 25.8 | **`nometeorites`**, `allactive`, `inactive` |
| `0x18663F89` | Raul's houseboat | Flamingo Pkwy, Vinewood Beach | 589.5 3694.0 5.0 | `active`, **`inactive`** |
| `0x8BB1C4FF` | Motorway sign, straight on · Motorway sign, exit direction · Highway, sign | Flamingo Pkwy, Waning Sands | -162.3 5052.3 23.5 | `sign_disabled`, **`sign_enabled`** |
| `0x4299B67F` | Missing tourist, crate, lid · Light | Forest Mill Rd, Dawson Dam | -3003.8 6904.3 71.3 | `coffinclosed`, `coffinopen`, **`default`** |
| `0xC80A343C` | Dawson reservoir, high water | Forest Mill Rd, Kalaga Reservoir | -2898.0 6752.0 107.0 | `low`, **`high`**, `normal` |
| `0xA23BD246` | House for sale, building works, later | Formosa Ave, Hamlet | -2670.9 -3215.6 5.7 | **`disabled`**, `aftermath`, `postmission`, `onmission` |
| `0x1DE4F71A` | Piece of scenery | Formosa Ave, Hamlet | -2479.0 -3232.7 12.9 | **`signoff`**, `signon` |
| `0x52B18934` | Beer, Barracho, open can | Frampton Islands | -1889.3 7995.3 2.8 | `active`, **`inactive`** |
| `0x5B447FDB` | Parasol, beach · Plastic table · Chair, metal | Frampton Islands | -1890.5 7930.2 2.4 | `propson`, **`propsoff`** |
| `0x4FD50B62` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2189.1 -6604.9 150.0 | `0x0673e9a0`, **`0x11c451f2`**, `0x51b6c2b2`, `0xcc748863` |
| `0xDC135C81` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2178.9 -6672.3 150.0 | `0x06bd3030`, `0x4d611fac`, **`0xc302c74d`** |
| `0xE002C632` | Chain-link fence, 3 m · Chain-link fence, 2 m · Concrete barrier | Freedom City, arcade game Street Trash 3 | 2258.5 -6593.6 150.0 | `0x130c2c9a`, `0x61826246`, `0x6f481e43`, **`0x9d1dcec3`** |
| `0xE75E3C39` | Freedom City, ambulance and medical supplies 2 | Freedom City, arcade game Street Trash 3 | 2181.1 -6497.0 150.0 | `ambulance3`, **`ambulanceinactive`**, `ambulance4`, `ambulance1`, `ambulance2` |
| `0xCDC1D7E3` | Freedom City, crashed helicopter | Freedom City, arcade game Street Trash 3 | 2227.3 -6535.4 150.0 | **`aircraftinactive`**, `0x8d06608c`, `0xfa16dedb` |
| `0xB3FAB329` | Freedom City, police van and weapon cases 1 | Freedom City, arcade game Street Trash 3 | 2176.3 -6543.1 149.9 | `swat4`, **`swatinactive`**, `swat2`, `swat3`, `swat1` |
| `0x1A8E5E8B` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2216.9 -6592.3 150.2 | `0x457ab31f`, `0x574056aa`, `0x9e47b2b7`, **`0xaedd2802`**, `0xef74903b`, `0xf3ecf0d2` |
| `0x3B025AF5` | Rubbish, pile · Dumpster · Metal barrier | Freedom City, arcade game Street Trash 3 | 2257.5 -6636.0 150.1 | `0x0c1e5e04`, `0x1ae1fb8b`, **`0x246a7205`**, `0x3d78ab7e`, `0xbba43540` |
| `0xF81AB3EA` | Wreck · Rubbish, pile · Wreck, sedan | Freedom City, arcade game Street Trash 3 | 2314.2 -6562.7 150.0 | `0x2c6874fc`, **`constructioninactive`**, `0x6491ba53` |
| `0xC186EB6A` | Bale, racing · Track marker, post | Frogswater | -4157.6 4460.4 44.9 | `0x099f1c23`, `0x193bbb5c`, `0x5f8147ea`, **`0x6cc4e271`**, `raceinactive`, `0x98193919`, `0xa58e5403` |
| `0x448CB5B2` | Barn, afterwards, broken doors | Frogswater | -5051.4 3645.3 36.0 | `enabled`, **`disabled`** |
| `0xD6FD1A2F` | Farm, barn door closed | Frogswater | -3963.5 4028.9 47.1 | `preloadclosed`, `closed`, `preloadopen`, **`open`**, `aftermath`, `preloadbroken`, `broken` |
| `0x568F35B6` | Farm, police tape | Frogswater | -3962.5 4026.9 46.3 | `enabled`, **`default`** |
| `0xC7331AA1` | Feather flag, Grease Nation · Feather flag, United States · Road block | Frogswater | -3861.8 5053.6 15.5 | `figure8raceactive`, `figure8raceinactive`, `0xb96832f6`, **`ovalraceactive`** |
| `0xC7FE48FB` | Mannequin, base | Frogswater | -4776.6 4441.2 15.3 | **`notavailable`**, `available` |
| `0x978125F7` | Mushroom farm, deserted | Frogswater | -4737.0 4153.9 42.3 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0xFA6AE120` | Panther chase, exercise spot 1 | Frogswater | -5205.2 3872.8 8.1 | **`0x9b219f4a`** |
| `0x46ED850B` | Racing tent · Racing tent, Thrillbilly · Gazebo | Frogswater | -3775.5 4967.4 16.8 | `0x12fb879e`, **`0x9e428bcc`**, `0xa916a4ba` |
| `0x02EEEF24` | Racing tent, Thrillbilly · Camping, tent · Lift, cherry picker | Frogswater | -4099.4 4690.8 31.8 | **`eventactive`**, `eventinactive` |
| `0x2352B785` | Racing tent, Thrillbilly · Camping, tent · Lift, cherry picker | Frogswater | -4099.4 4690.8 31.8 | **`0x8821b973`**, `0xda849f73` |
| `0x3FF929DA` | Sofa turned into a swing 2, broken | Frogswater | -5069.3 3885.9 1.6 | `0x0bafbd9b`, **`aftermath`**, `inactive` |
| `0xC821BEA3` | Tables made of barrels | Frogswater | -3780.9 4909.4 18.4 | **`eventactive`**, `eventinactive` |
| `0x557C5B34` | Walker Farm, warehouse, ground floor | Frogswater | -4712.2 4152.4 41.7 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x07B2E8FF` | Film set, foundation | Gable Dr, Peacock Estates | -1020.1 -2672.9 2.2 | `0x38cb033b`, `0xc66ba9e0`, **`default`** |
| `0x823CE947` | Safe being torn off | Gable Dr, Peacock Estates | -1036.1 -2678.7 6.3 | `pull`, **`0x15f528bf`**, `default_windowsopen`, `0xbeb07468`, `post`, `0xf5a573ba` |
| `0xFFEF3E70` | Wall light · Intercom | Gable Dr, Peacock Estates | -1068.0 -2697.0 4.7 | **`base`**, `inactive` |
| `0xD9F20BF2` | Junkyard, deserted | Galerina St, Hamlet | -2496.1 -3354.1 9.2 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0xAFF2ED93` | Jason and Lucia, engraving | Gambit Bay | -2288.3 -5237.1 1.9 | `active`, **`inactive`** |
| `0x0EF72DD1` | Container · Boat, row · Rubbish, fridge | Gellhorn | -6033.0 1350.8 48.6 | `0x5b6a781c`, **`0xedd61603`** |
| `0xFFDD8F9E` | Container · Wreck, pickup · Animal target | Gellhorn | -5674.6 1727.8 51.1 | **`0x5eb8a48b`**, `0xfdf63e14` |
| `0x24F7C2A0` | Handbag, commercial · Make-up, powder · Make-up, foundation | Gellhorn | -6143.3 1241.9 42.2 | `enable`, **`default`** |
| `0x4AF3878A` | Handbag, commercial · Make-up, powder · Make-up, foundation | Gellhorn | -5430.4 2331.3 42.6 | `enable`, **`default`** |
| `0x48E241A1` | Ammunition · Body armour · Bag, commercial, first aid kit | Gellhorn Ave, Port Gellhorn | -6855.7 3984.1 14.1 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x5BDF2C16` | Arrow sign | Gellhorn Ave, Port Gellhorn | -6767.3 4031.9 2.9 | `sign04`, `sign02`, **`sign01`**, `sign03` |
| `0x55070084` | Beach party | Gellhorn Ave, Port Gellhorn | -6755.8 3850.3 2.2 | **`bonfire_empty`**, `bonfire_medium` |
| `0x15F5CABF` | Devanity car · Wreck, Blista | Gellhorn Ave, Port Gellhorn | -6540.1 3930.3 9.1 | **`junkyardactive`** |
| `0x537678AF` | Homeless camp, tent · Homeless camp, cart · Rubbish, cardboard | Gellhorn Ave, Port Gellhorn | -6866.5 3962.6 14.4 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0xC6523AAB` | Partition, wood · Football, mini · Chute, construction site | Gellhorn Ave, Port Gellhorn | -6786.6 3817.1 6.0 | **`active`**, `inactive` |
| `0x570AB4FC` | Police tape, door, cloth | Gellhorn Ave, Port Gellhorn | -6186.3 4521.2 15.1 | `robberyaftermath`, **`base`** |
| `0x5D90D9D2` | Police tape, door, cloth | Gellhorn Ave, Port Gellhorn | -6186.3 4521.2 15.1 | `enabled`, **`disabled`** |
| `0x2A4D6470` | Speaker, stage · Speaker · Cable, roll | Gellhorn Ave, Port Gellhorn | -6517.5 4025.7 13.2 | `enabled`, **`disabled`** |
| `0x83F00F4C` | Stash House, ground floor | Gellhorn Ave, Port Gellhorn | -6358.2 4326.0 12.0 | `highyield`, `0x179198a6`, **`emptyyield`**, `lowyield` |
| `0x85723201` | Stash House, ground floor | Gellhorn Ave, Port Gellhorn | -6358.2 4326.0 12.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `0xad0757ce`, `lawaftermathencounter` |
| `0x675B2D34` | Sunken car, dirty window | Gellhorn Ave, Port Gellhorn | -6948.7 3513.6 -0.2 | **`dirty`**, `wipe` |
| `0x6F5054CA` | Blown-up whale | Gellhorn Raceway | -7220.7 1466.0 1.6 | `0x4bb630ea`, `0x52dbfb31`, **`inactive`** |
| `0x9F4E7E44` | Gellhorn circuit, barriers of the full loop | Gellhorn Raceway | -6965.1 2139.9 17.6 | `basicloop`, `alternateloop`, `0x3066147c`, `intermediateloop`, `longloop`, `shortloop`, **`fullloop`**, `0x86976dda`, `noevents`, `0xfeb7e91b` |
| `0xB820868C` | Superbike races, organiser's paddock | Gellhorn Raceway | -6808.4 2245.4 17.6 | **`0x4257509c`**, `0xd4e5cfad` |
| `0x3BD6A322` | Supercar races, organiser's paddock | Gellhorn Raceway | -6848.2 2195.6 17.6 | **`0x9784049b`**, `0xa9ed9062` |
| `0xAA50DFE6` | Tyre wall, block · Concrete barrier · Tyre wall, double | Gellhorn Raceway | -7132.9 1969.3 19.6 | `0x26b63555`, `0x541a88e9`, **`0x80ad2075`**, `0xe5d05e9d` |
| `0x45F40AFF` | Wade Howard's paddock | Gellhorn Raceway | -6732.9 2322.3 17.6 | **`0x210c6327`**, `0xf58e4389` |
| `0x179C67F5` | June Import & Export, warehouse, ground floor | Glenwood Ave, Port Gellhorn | -6498.9 3559.0 4.2 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x97286FF4` | June Import & Export, warehouse, ground floor | Glenwood Ave, Port Gellhorn | -6498.9 3559.0 4.2 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `0x60a4665e`, `lawaftermathencounter` |
| `0xAB32C510` | Ladies' night sign | Glenwood Ave, Port Gellhorn | -6361.5 3590.6 7.9 | **`off`**, `on` |
| `0x602B5BFD` | Strip club, inside | Glenwood Ave, Port Gellhorn | -6371.7 3575.7 6.7 | `0x0366a0e5`, **`0x0c6cc83f`**, `0x79823ee2`, `0x8bb9a522`, `delightsaftermath` |
| `0x2090A1F4` | Parasol, beach · Alligator, inflatable · Sun lounger | Gloriana Key Rd, Catalan Key | 371.0 -2154.8 2.0 | `night`, **`day`** |
| `0xF9779937` | Air base, just after the helicopter theft | Goose Key | -7160.2 -6921.9 3.0 | **`intact`**, `exploded` |
| `0x6B548116` | Air base, ladders | Goose Key | -7055.0 -7000.0 17.6 | `disable`, **`enable`** |
| `0xF1685FF2` | Stunt jump ramp | Grisette Ave, Boone Speedway | -2850.6 -3505.6 4.2 | **`rampon`**, `rampoff` |
| `0xC928408B` | Footprint in the mangrove | Gullet Marsh | -4100.0 -3793.9 1.3 | `enabled`, **`disabled`** |
| `0xAF41E803` | Mr Mangrove's pit 6 | Gullet Marsh | -3840.6 -3593.2 0.6 | `showtrees`, `0x38203f33`, `shownest`, `0x7cfe61d5`, **`0x94b9ce30`**, `showeffigy` |
| `0x23C52467` | Truck, sack · Chair, metal · Plastic crate | Hamlet | -2944.2 -2663.7 8.1 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter` |
| `0x2A538FC0` | Warehouse, ground floor | Hamlet | -2484.2 -3408.2 8.9 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x73218278` | Board, vandalised | Harbor Key Loop, Catalan Key | 59.8 -1602.7 17.4 | **`premission`**, `0x9ebeee87`, `postmission`, `missionactive` |
| `0xCE96C53A` | Crate, water · Cement mixer · Plastic barrier | Harborside Ave, Ocean Beach | 1436.8 487.0 10.9 | `coveractive`, **`nocover`** |
| `0x0938C968` | Gazebo · Table, display, cloth · Chair, metal | Harmony Dr, Belville | -1267.7 2712.6 10.6 | `0x25f7157b`, **`0x30017794`** |
| `0x0D4A2C15` | Murder island, screens and ammunition | Hyde Island | -2543.6 9080.5 7.1 | `baseencounter`, **`inactive`** |
| `0x2A0D7719` | Work light | I-404, Salton | -1697.5 324.3 3.4 | `active`, **`default`** |
| `0xA96E904A` | Sahara delivery, spot 4 | I-97, Tequesta | -1040.8 -559.8 29.3 | `0x0d58d96e`, `0x178f5486`, `active`, `0x3d577f2a`, `hamlet`, `0x6df1396e`, `salton`, `0x842ffc52`, `0x9cce9b46`, `0xb2f18b44`, **`inactive`**, `0xf4c0d018` |
| `0xB38AB110` | Belongings thrown out of a house, the cheater caught | Ignatius Rd, Port Gellhorn | -6947.5 3689.0 3.2 | `0x2ac61a3a`, `fight`, `busted`, `after`, **`inactive`** |
| `0xB8858BC7` | Camping, tent · Plastic table · Chair, camping | Kalaga Reservoir | -3151.0 6300.4 314.7 | **`active`**, `inactive` |
| `0x9DF7358A` | Logbook | Kalaga Reservoir | -2680.8 6541.5 173.8 | **`active`**, `inactive` |
| `0xA982BF51` | Panther chase, exercise spot 7 | Kalaga Reservoir | -2457.9 6187.2 149.5 | **`0x61afa982`** |
| `0x5A4120CB` | Panther chase, exercise spot 8 | Kalaga Reservoir | -2261.5 6165.3 107.4 | **`0x1d6418b5`** |
| `0xE51B329F` | Separated couple's house | Key Lento | -2530.2 -5715.0 5.0 | **`disable`**, `enable` |
| `0x9664CD7A` | Overdose at a party, second part | Koko Blvd, Ocean Beach | 1585.0 -181.9 86.0 | `active`, **`inactive`** |
| `0x96390441` | Electric fence, off | Lake Leonida | -2596.9 5534.1 40.8 | `off`, **`on`**, `fixedon`, `fixedoff` |
| `0x48CCC1B8` | Piece of scenery | Lake Leonida | -2597.2 5535.7 45.3 | **`fixed`**, `broken` |
| `0xAFDDA121` | Piece of scenery | Lake Leonida | -2478.1 5589.3 56.3 | **`open`**, `fixed` |
| `0xB05457D1` | Piece of scenery | Lake Leonida | -2433.8 5473.7 38.1 | **`open`**, `fixed` |
| `0xE36F672B` | Drug container, the gang's things, afterwards | Lake Tallaloko | -1408.9 7067.0 31.1 | `active`, **`inactive`** |
| `0x1D77D286` | Logs, tied bundle · Container · Wreck, pickup, Duneloader | Lake Tallaloko | -1421.7 7057.3 95.7 | `active_2`, **`inactive`**, `active_1`, `0xda3d8932`, `0xe64bba65` |
| `0x2E942500` | SOS on a beach, with a fire | Leonida Bay | -7274.5 -3908.8 1.5 | **`active`**, `inactive` |
| `0x2B41AC1B` | Treasure ship Gabriella | Leonida Bay | -6497.1 -4396.0 5.4 | `0x0b490c64`, `position2`, `position1`, `position3`, `0xa185e3a4`, **`default`**, `position4` |
| `0xA7199502` | Beach kiosk, day | Little Hardin Island | 2202.2 6399.9 38.0 | **`0xc53080b9`**, `0xcc512ede` |
| `0x4C397505` | Target practice, round 1 | MacAlister Gold Mine | -3819.1 7448.7 39.8 | **`0x5eb8a48b`**, `0xfdf63e14` |
| `0x69EF84C5` | Wreck, pickup · Parasol, beach · Portable toilet | MacAlister Gold Mine | -3815.6 7447.5 39.6 | `active`, **`inactive`** |
| `0x43D06BB3` | Jason and Lucia's carving 2 | Magnolia Rd, Ambrosia | -3354.6 4244.5 34.4 | `luciaactive`, `jasonactive`, **`inactive`** |
| `0x1A714EF5` | Killer Karen, at her house | Mamey Cir, Atlantic Island | 151.7 3383.1 2.9 | `active`, **`inactive`**, `post` |
| `0x879320CA` | Bread, basket · Cake · Towel, roll | Mamey Cir, Leith River | 51.6 3656.0 3.1 | **`off`**, `on` |
| `0xFEDEF35D` | Killer Karen, the confrontation | Mamey Cir, Leith River | -64.2 3593.6 3.2 | `active`, **`inactive`**, `post` |
| `0xA15B1739` | Killer Karen, the wash | Mamey Cir, Leith River | 8.4 3411.7 2.7 | `active`, **`inactive`**, `post` |
| `0x8326EF50` | Toolbox · Bag, beach · Pipe | Mamey Cir, Leith River | 3.2 3502.5 3.3 | `active`, **`inactive`** |
| `0xC300C4CE` | Emergency landing, belongings on the ground | Manifest Canyon | -5455.8 5582.8 123.7 | `postcrashed`, **`empty`**, `crashed` |
| `0x4461ABA5` | Gazebo · Camping, tent · Plastic table | Manifest Canyon | -4706.6 5898.8 219.0 | `active`, **`inactive`** |
| `0xAD6D54B2` | Piece of scenery | Manifest Canyon | -4703.7 5890.8 218.1 | `0x34a329a3`, `clean` |
| `0x264ED75D` | Road accident | Manifest Canyon | -4783.6 4939.7 65.6 | `active`, **`inactive`** |
| `0xF152EA0E` | UFO hunter's camp by the river | Manifest Canyon | -5406.5 4598.8 2.2 | **`off`**, `on`, `aftermath` |
| `0x3A0DD589` | Attack on a truck on the highway | Mariner's Hwy, Catalan Bay | 597.3 -661.3 4.0 | `active`, `aftermath`, **`default`** |
| `0x1CD71699` | Railing, before the crash | Mariner's Hwy, Catalan Bay | 483.4 -641.0 -4.5 | **`railingenabled`**, `railingdisabled` |
| `0x9DD4A379` | Air cargo · Pallet box · Truck, pallet | Mariner's Hwy, Waxman Island | 248.8 -304.1 3.9 | `coverenabled`, **`default`** |
| `0x551A83E3` | Broom · Beer, Lavazas, pack · Cleaning product, spray | Mariner's Hwy, Waxman Island | 298.5 -285.1 36.8 | `enabled`, **`default`** |
| `0x2385C23F` | Rolling scaffold · Garden hose · Trolley, cage | Mariner's Hwy, Waxman Island | 425.9 -302.1 39.8 | `clutterremoved`, **`default`** |
| `0xD3225231` | Rolling scaffold · Stepladder · Cleaning, trolley | Mariner's Hwy, Waxman Island | 402.4 -321.0 9.4 | `closed`, **`open`** |
| `0x6FD436C1` | Drug lab, intact | Mirimar Dr, Crosstown | -764.7 1248.5 5.0 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x581512A1` | Police tape, door frame, cloth | Mirimar Dr, La Perle | -709.0 1302.5 5.4 | `0x04d45390`, `0x5513f2b1`, `0xc850b710`, **`default`** |
| `0xFB531422` | Train carriages, for the race | Moreau | -3455.2 7727.9 71.0 | **`0x045f9f43`**, `0x74b48dd3` |
| `0x9472498E` | UFO hunter's camp in Moreau | Moreau | -3650.7 8233.7 70.9 | **`off`**, `on`, `aftermath` |
| `0x63073253` | Panther chase, exercise spot 2 | Moreau River | -2276.8 7966.8 3.4 | **`0xdd47dc3e`** |
| `0xEFBD7C66` | Satellite dish · Rubbish, scrap pile | Moreau River | -2521.4 7710.6 55.4 | **`off`**, `on`, `aftermath` |
| `0xE926DE3F` | Flag, hand | Mount Kalaga National Park | -3443.8 6475.1 394.2 | `flag`, **`noflag`** |
| `0x1BD964CC` | Marks on the watchtower | Mount Kalaga National Park | -4253.1 6546.4 279.8 | **`active`**, `inactive` |
| `0x54DD9600` | Panther chase, exercise spot 3 | Mount Kalaga National Park | -4704.2 6282.4 262.7 | **`0xe5ccb1df`** |
| `0xCC80E44B` | Parachute caught in a tree | Mount Kalaga National Park | -3353.2 6233.2 360.5 | `active`, **`inactive`** |
| `0x7010F20F` | Bin bag · Rubbish, cardboard · Rubbish, plastic chair | NE 14th St, Stockyard | -346.4 1686.9 2.3 | `leaseactive`, **`disabled`** |
| `0xC94A187A` | DJ, desk · Laptop · Mat, entrance | NE 15th St, Stockyard | -359.4 1718.3 3.2 | `disable`, **`enable`** |
| `0xE3B1547E` | Cash machine, plain | NE 1st Ct, Downtown | -571.5 22.7 2.0 | `active`, **`default`** |
| `0x57047C2D` | Film crew | NE 2nd Ave, Crosstown | -615.3 921.5 1.9 | `0x324cb9af`, `0x69368153`, **`inactive`** |
| `0x7A17947B` | Scissor lift, up | NE 3rd Ave, Bayside | -539.5 1242.9 2.7 | **`default`**, `0xe851b833` |
| `0xCD211559` | Drug lab, intact | NE 3rd Ave, Crosstown | -647.1 1110.7 5.2 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x68053BB9` | Car dealership, doors open | NE 4th Ave, Bayside | -535.5 1450.1 2.2 | `0x0dcb44a9`, `bothoff`, `0x5b8f1c97`, **`0x6b1e50bd`**, `0xdb0d3b2c`, `bothon` |
| `0x84386A09` | Cash machine | NE 4th Ave, Crosstown | -712.1 1161.3 2.2 | `initial`, **`post`** |
| `0xB7CC3585` | Cash machine | NE 4th Ave, Crosstown | -712.1 1161.3 2.2 | `active`, **`default`** |
| `0xB8C8EFA6` | Housing block | NE 4th Ave, Crosstown | -781.5 1166.7 7.0 | `0x0b347935`, **`base`** |
| `0xA2ECB5CF` | Status Auto Imports, car showroom | NE 5th Ave, Bayside | -571.7 1471.7 1.9 | `aftermathinitial`, `aftermathpost`, `aftermathintermediate`, **`default`** |
| `0x28D2173E` | Equipment, box · Bag, parachute · Cone, beach | NE Vice Ct, Downtown | -580.5 -337.0 177.0 | **`enabled`**, `disabled` |
| `0xAA779E73` | San4San Stash House, ground floor | NW 10th Ave, La Perle | -784.7 1709.2 4.8 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xAA692ED4` | San4San gang drug house, working | NW 10th Ave, La Perle | -786.6 1701.0 4.4 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0x2E23D67A` | Drug lab, intact | NW 10th Ave, Rockridge | -1249.2 992.6 5.2 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x9FF7D9F5` | Car crash debris | NW 11th Pl, La Perle | -1160.9 1487.7 4.0 | **`off`**, `on` |
| `0xE18A3D52` | Chain-link fence | NW 11th Pl, La Perle | -1148.3 1457.8 4.2 | **`intact`**, `broken` |
| `0xC2343101` | Drug lab, intact | NW 11th Pl, La Perle | -1180.7 1342.9 4.5 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x844F87D2` | Piece of scenery | NW 11th Pl, La Perle | -1122.0 1470.5 10.7 | **`off`**, `preload`, `on` |
| `0x3AB5A176` | Drug lab, intact | NW 12th Ave, Salton | -1858.1 493.0 2.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x57D3A44B` | Bong · Rum, bottle · Glass | NW 12th St, La Perle | -971.3 1565.4 4.2 | **`inactive`**, `0xb669fbfa` |
| `0xE0172F10` | Fallen pallet | NW 14th Ave, Salton | -1811.5 337.9 2.3 | **`droppedoff`**, `droppedon` |
| `0xAAFE9F08` | Road blocked by works, second part | NW 14th Ave, Salton | -1802.4 308.7 2.3 | **`blockadeoff`**, `blockadeon` |
| `0x4427EB63` | Scaffolding | NW 14th Ave, Salton | -1793.6 331.2 4.8 | `balconydestroyed`, **`balconyon`** |
| `0x58D374E8` | Scaffolding | NW 14th Ave, Salton | -1793.6 331.2 4.8 | **`default_state`**, `broken_state` |
| `0x704ADB7C` | Scaffolding | NW 14th Ave, Salton | -1793.6 331.2 4.8 | `missionaftermath`, **`premission`**, `postmission` |
| `0x42467EFE` | Concrete barrier | NW 17th St, Salton | -1682.8 351.6 13.4 | **`barriersoff`**, `barrierson` |
| `0xA0B37C0F` | Skid marks after the airport robbery | NW 17th St, Salton | -1683.0 349.7 13.6 | `debrison`, **`debrisoff`** |
| `0x3FB31A91` | Wooden crate · Wooden crate, vintage | NW 17th St, Salton | -1663.0 361.0 13.8 | **`cratesoff`**, `crateson` |
| `0x311F3952` | Bollard | NW 1st Ave, Crosstown | -786.9 490.0 1.8 | **`fullbollards`**, `0xf90ba606` |
| `0x4806CCCA` | Money escort, police tape afterwards | NW 1st Ave, Crosstown | -775.9 485.9 3.1 | `offactivity`, `0x5d7ff659`, **`0xa53095b5`**, `moneyescort`, `0xd80a4333`, `0xef4b8450`, `0xfb9f1b1a` |
| `0x5EC816A3` | Rooftop antenna mast 1, collapsed | NW 1st St, Downtown | -850.9 -127.9 44.7 | `destroyed`, `underconstruction`, **`default`** |
| `0x40253DF7` | Drug lab, intact | NW 22nd Pl, Balsero | -2675.4 544.7 2.5 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x28297A6F` | Work light | NW 27th St, Balsero | -2338.4 776.9 2.5 | `active`, **`default`** |
| `0x69B2C802` | Car shell, sport, Elegy · Scrap, truck · Table | NW 2nd Ave, Crosstown | -903.8 857.2 2.3 | **`enabled`**, `disabled` |
| `0x0FEC2270` | Drug lab, intact | NW 3rd Ave, Little Cuba | -1036.1 91.7 2.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x08043459` | Storage unit, ground floor | NW 3rd Ave, Little Cuba | -1134.0 389.7 2.3 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x2C9C6C7D` | Vice Civic Center, shopping centre, ground floor | NW 3rd St, Downtown | -876.0 86.6 2.0 | `intialaftermath`, **`default`** |
| `0x4BF6203B` | Air cargo · Traffic cone | NW 3rd St, Little Cuba | -901.9 62.0 157.6 | `cover`, **`nocover`** |
| `0xEB42F9DA` | Fast Cash, jeweller, ground floor | NW 4th Ave, Little Cuba | -1185.7 226.9 0.6 | `active`, **`default`** |
| `0x3BA0AA20` | Roller door, 3 × 2.7 m · Plastic table · Door, metal bars | NW 6th Ave, Rockridge | -1105.5 915.1 5.2 | `0x0aea0122`, **`0xe4f69154`** |
| `0x09FBAEF6` | Janjak's Garage, warehouse, ground floor | NW 7th Ave, Rockridge | -1268.6 1201.5 3.4 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `0xc8ba8109`, `lawaftermathencounter` |
| `0x4578528B` | Stepladder · Pallet, pile · Barrel | NW 8th Ave, Rockridge | -1169.8 1237.1 4.2 | **`disable`**, `enable` |
| `0x2041EDE1` | Tower block | NW 8th Pl, Rockridge | -1316.0 640.6 2.5 | `towerblockactive`, **`base`**, `aftermath` |
| `0xB27D9FDC` | Ghost hotel | NW 8th St, Crosstown | -652.3 662.8 11.0 | `active`, **`inactive`** |
| `0xC8BA9F48` | Drug lab, intact | NW 9th Ave, Crosstown | -907.3 913.8 3.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x5B69A21C` | Attack on a truck on the highway, afterwards | NW 9th St, Crosstown | -955.7 792.7 11.6 | `active`, `aftermath`, `default` |
| `0x9F66E473` | Drug lab, intact | NW 9th St, Rockridge | -1087.8 796.1 3.7 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0xE99AD64A` | Irrigation of the fields | Nehrling River | -5688.4 409.7 10.3 | **`enabled`**, `disabled` |
| `0xACCEFA72` | Mound of earth, cartel kidnapping | Neptune Cir, Rialto Islands | 419.3 1445.9 1.9 | `active`, **`inactive`** |
| `0xF71397DC` | Drug lab, intact | North Vice Ave, Crosstown | -731.7 948.9 2.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x4215D511` | Apartment, furnished | North Vice Ave, Downtown | -691.3 -122.8 99.5 | **`default`**, `interioron` |
| `0x4AF6B16D` | Barbecue, smoker · Parasol · Barbecue | Northbrook Dr, Little Cuba | -1319.8 -36.2 2.3 | **`enabled`**, `disabled` |
| `0xF7CAB3C1` | Guardia gang boatyard, working | Northbrook Dr, Little Cuba | -1449.9 159.5 9.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x0652F760` | Warehouse, storage unit, ground floor | Northbrook Dr, Little Cuba | -1421.3 182.5 1.6 | `highyield`, **`emptyyield`**, `maxyield`, `highyieldch5`, `lowyield` |
| `0x813E41DC` | Piece of scenery | Northbrook Dr, Rockridge | -1340.2 636.7 10.2 | `0x54d4b879`, `0xbe503f40`, `intro`, `0xdc6d47a8`, **`default`** |
| `0x9A79892E` | San4San gang tower block, deserted | Northbrook Dr, Rockridge | -1342.0 700.8 5.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x8BA6D619` | Gun case · Backpack · Food box, burger | Northside Ave, Washington Island | 1675.2 2319.7 73.1 | `active`, **`inactive`** |
| `0x278DCD6E` | AudaCity Stunts, ramp by the marina | Ocean Beach | 1569.7 -356.6 3.4 | `on`, `0x9ca2b6c1`, **`default`** |
| `0x156D3B55` | Beach kiosk, day | Ocean Beach | 2148.9 587.5 3.4 | **`0xe9fa2e7a`**, `0xf0702307` |
| `0x35554952` | Beach kiosk, day | Ocean Beach | 2142.4 -101.2 2.1 | **`0xcf66cded`**, `0xf5cef142` |
| `0x4F69940A` | Gazebo · Parasol, beach · Sun lounger, bed | Ocean Beach | 2152.4 34.2 1.7 | `night`, **`day`** |
| `0xB2885956` | Gazebo · Parasol, beach · Sun lounger, bed | Ocean Beach | 2153.3 480.7 2.3 | `night`, **`day`** |
| `0xC2D177A0` | Parasol, beach · Parasol · Sun lounger, shade | Ocean Beach | 2218.4 1065.6 1.9 | `night`, **`day`** |
| `0x1A12AA81` | Sea rocks, medium, pile · Gazebo · Parasol, beach | Ocean Beach | 2170.2 -349.4 1.5 | `night`, **`day`** |
| `0x30EEE7E6` | Speaker, portable | Ocean Beach | 2171.8 317.8 0.8 | `active`, **`inactive`** |
| `0xC07186ED` | Speaker, portable | Ocean Beach | 2213.3 812.1 1.4 | `active`, **`inactive`** |
| `0x072D1463` | Stereo | Ocean Beach | 2173.7 389.6 1.1 | `active`, **`inactive`** |
| `0x22B8CB7A` | Stereo | Ocean Beach | 2181.2 517.6 1.4 | `active`, **`inactive`** |
| `0xCDBB2180` | Stereo | Ocean Beach | 2186.1 655.9 2.0 | `active`, **`inactive`** |
| `0x53FA2591` | Concrete barrier | Ocean Sound Rd, Corsair Key | -668.6 -3288.9 -5.8 | `bridgedestroyed`, **`default`** |
| `0xFBA5019D` | LPN gang fish warehouse, working | Ockola Way, Watson Bay | -5373.9 -3109.8 2.4 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x6AFFC12C` | Meditation in the swamp, candle and incense | Old Fort Rd, Cottonmouth Lake | -3494.9 -5071.6 0.9 | `enabled`, **`disabled`** |
| `0xEEBDE2F8` | Billionaire's island, usual state | Old Fort Rd, Shoeless Keys | -2650.7 -4733.2 1.8 | `initial`, **`default`**, `intermediate` |
| `0x98F7E1AF` | Nightclub, walls and bar | Oldby Island | 1296.3 1601.9 301.8 | `active`, **`inactive`** |
| `0x5019D830` | Yard sale | Orchard Ave, Gellhorn | -6521.9 2960.1 4.2 | `baseencounter`, **`inactive`** |
| `0x1E7CF2CD` | Parasol · Potted plant, bird of paradise, medium · Pallet, bag | Palladia Ln, Peacock Estates | -1095.7 -2785.2 2.3 | **`default`**, `onmission` |
| `0x031B0628` | Garage for sale, sign | Palmetto Ave, Hamlet | -2349.6 -3423.1 10.3 | `sign`, **`nosign`** |
| `0x91A5D1E7` | Sign, construction site · Plastic barrier · Traffic drum | Palmetto Ave, Hamlet | -2624.4 -3502.1 8.0 | **`default`**, `onmission` |
| `0x10630715` | Eris, shoe shop, ground floor | Paradiso Cir, Panos Plaza | -201.8 394.1 6.6 | **`erisdefault`**, `erisevent`, `0xd5996f1b` |
| `0x6207B450` | Lift | Paradiso Cir, Panos Plaza | -259.0 419.2 10.1 | `elevatorblocked`, **`0xdb1ee3b7`** |
| `0x7A670F1F` | Office gate 2, open | Paradiso Cir, Panos Plaza | -196.7 461.9 11.2 | `doorclosed`, **`dooropen`** |
| `0xC147F24F` | Office gate 3, open | Paradiso Cir, Panos Plaza | -209.9 461.6 14.6 | `preload`, `doorclosed`, **`dooropen`** |
| `0xC3D51383` | Office gate, open | Paradiso Cir, Panos Plaza | -180.3 463.0 7.3 | `doorclosed`, **`dooropen`** |
| `0x5B3A6551` | Red carpet | Paradiso Cir, Panos Plaza | -196.9 457.6 10.1 | `eventactive`, **`default`** |
| `0x8E4FEEEE` | Dumpster by the steps | Peach Palm Dr, Gambit Bay | -2345.3 -5532.6 3.3 | `fixed`, **`default`**, `broken` |
| `0xD81BAF44` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `fixed`, `0xc9599114`, `fixing`, **`default`**, `broken` |
| `0x0620E0A4` | Jason's House, storage unit | Peach Palm Dr, Gambit Bay | -2348.5 -5521.2 1.9 | **`notfixed`**, `fixed` |
| `0x9080E5E3` | Jason's house: broken boards | Peach Palm Dr, Gambit Bay | -2352.1 -5521.8 5.4 | `fixed`, **`default`**, `broken` |
| `0x2A1334D6` | Piece of scenery | Peach Palm Dr, Gambit Bay | -2236.2 -5463.4 2.6 | **`0x44843fc0`**, `0xfa00a19b` |
| `0x2856B554` | Shirley's place, usual | Peach Palm Dr, Gambit Bay | -2299.0 -5537.0 2.0 | `0x7038a447`, `0xb4d041db`, `tidy`, **`default`** |
| `0x04C63BBB` | The Rusty Anchor, bar, ground floor | Peach Palm Dr, Gambit Bay | -2256.4 -5271.4 3.0 | `enabled`, **`disabled`** |
| `0x5606C33C` | Trailer | Peach Palm Dr, Gambit Bay | -2348.8 -5561.8 4.1 | `enabled`, **`disabled`** |
| `0x09D226CE` | Work light · Traffic cone | Peach Palm Dr, Gambit Bay | -2336.7 -5574.4 2.5 | `restrictionsdisabled`, `0xabfe8b41`, `0xc13f749e`, **`restrictionsenabled`** |
| `0x316395A8` | Raul's houseboat, first mooring | Peacock Bay | -787.5 -1985.8 5.0 | `active`, **`inactive`** |
| `0x78CCB91D` | Gazebo · Feather flag, Top Fun · Picnic table | Pelican River | -4042.0 -2913.4 1.7 | `0x5ae935b2`, **`disabled`**, `race` |
| `0x6DAE435C` | Tree log · Swamp lily | Pelican River | -3636.6 -3217.3 1.4 | `0x0192c841`, `0x4908572b`, **`0xb2c5aaa8`**, `0xcc895e2f`, `0xcf3b6393`, `0xf76233e0` |
| `0x7C98DFC8` | Cool box · Life jacket · Rubbish, debris | Pelican Valley | -3320.8 -4068.8 0.6 | `enabled`, **`disabled`** |
| `0x895D62BD` | Rubbish, scrap pile · Luggage · Bag, laptop | Pelican Valley | -4109.8 -3964.1 0.4 | **`active`**, `inactive` |
| `0x6F0F0087` | Workbench, wood · Litter · Cage, animal | Pelican Valley | -3569.8 -4084.4 1.5 | **`active`**, `inactive` |
| `0x60929C1D` | Piece of scenery | Penny Bun St, Hamlet | -2513.6 -3606.9 6.8 | **`inactive`**, `torture` |
| `0x1E4CB97B` | Beach party, small 4 | Permit Keys | -5760.4 -6702.0 0.7 | **`bonfire_empty`**, `bonfire_small` |
| `0xF59BB8E5` | Garage for sale, sign | Persistence Rd, Belville | -1705.4 2634.3 14.9 | `sign`, **`nosign`** |
| `0x23980727` | Soap lab in a garage, Ambrosia | Pine St, Ambrosia | -3088.0 4141.8 24.2 | `enabled`, **`disabled`**, `aftermath` |
| `0xC5B820E0` | Brooks Boatworks, warehouse, ground floor | Port Gellhorn | -6559.4 4334.0 -1.1 | `highyield`, **`emptyyield`**, `maxyield`, `highyieldch5`, `lowyield` |
| `0x2ED277DA` | Kolt gang docks, working | Port Gellhorn | -6559.8 4305.2 3.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x44F519D0` | Shooting range in the wild, targets | Port Gellhorn | -6093.7 3806.8 38.1 | `0x9edf7a8f`, **`0xe791a443`** |
| `0x56039AEE` | Fracking site, intact, tower | Powerstation Rd, Watson Bay | -4457.9 -3745.4 36.4 | `0x6366b7f5`, `0x74a4da71`, `0xe300372a`, **`default`** |
| `0x5698743B` | Litter · Torn paper · Envelope | Reservoir St, Ambrosia | -2740.1 4560.6 22.7 | `active`, **`inactive`** |
| `0x2CD6C4BC` | Rooftop party | Rialto Cswy, Catalan Island | 294.9 1126.1 61.7 | `active`, **`default`** |
| `0xE6F825A6` | Drug lab, intact | Rialto Cswy, Crosstown | -604.1 1052.6 2.5 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x9D0475C2` | Hospital | Rialto Cswy, Rockridge | -1056.5 921.6 4.9 | **`offmission`**, `aftermath_intermediate`, `aftermath_initial`, `onmission` |
| `0xD801C8FE` | Drug kingpin's mansion, lived in | Rialto Cswy, Vespucci Island | 475.9 1208.7 2.8 | **`baseencounter`**, `emptyencounter`, `cooldownencounter`, `0x8588f643`, `lawaftermathencounter` |
| `0x01AF7940` | Mansion, floor 1 | Rialto Cswy, Vespucci Island | 487.3 1211.2 1.9 | `highyield`, **`emptyyield`**, `maxyield`, `highyieldch5`, `lowyield` |
| `0xB09DA563` | Attack on a truck on the highway | Rialto Cswy, Vice Beach | 1135.3 1413.3 5.3 | `active`, `aftermath`, **`default`** |
| `0x3AF9427A` | Debris · Life ring · Cocaine, bale, damaged | Riquezas Keys | -7402.7 -5294.4 -0.0 | `active`, **`inactive`** |
| `0x47977B74` | Panther chase, exercise spot 4 | Rockledge Rd, Grayson | -4962.8 7111.2 4.5 | **`0x25e8413e`** |
| `0xAA60C430` | Sign · Sign, Logging Ahead · Sign, do not enter | Rockledge Rd, Grayson | -5080.3 7054.6 31.8 | `enabled`, **`default`** |
| `0x007EC010` | Grayson Motel | Rockledge Rd, MacAlister Gold Mine | -4216.3 7345.0 38.9 | **`notexploded`**, `exploded` |
| `0x0B3C0607` | Grayson Motel | Rockledge Rd, MacAlister Gold Mine | -4216.3 7345.0 38.9 | `rubbleon`, **`rubbleoff`** |
| `0x877B0922` | Haunted freeway | Rockledge Rd, MacAlister Gold Mine | -3924.5 7447.9 63.9 | **`0x10f73385`**, `0x5f8e330e` |
| `0xD57A2163` | Haunted freeway | Rockledge Rd, MacAlister Gold Mine | -4683.8 7173.0 54.2 | **`0x10f73385`**, `0x5f8e330e` |
| `0x1C2CF044` | Party, candles at the exit | SE 1st St, Downtown | -476.4 -310.2 2.9 | `0x14e45057`, `0x1aef9603`, `0x60acb958`, `0xa102b370`, `0xa856efcc`, **`default`** |
| `0xE368B1F7` | Cash machine, plain | SE 2nd Ave, Downtown | -572.6 -490.8 1.8 | `active`, **`default`** |
| `0x590F8C14` | Bank tower, floors A seen through the glass | SE 2nd Ave, Tequesta | -598.8 -942.2 44.5 | `postaftermath`, **`default`**, `initialaftermath` |
| `0x6C176FEA` | Barge · Container · Steel sheet | SE 3rd St, Tequesta | -649.9 -679.5 2.2 | **`enabled`**, `disabled` |
| `0x185F7ED5` | Garage, ground floor | SR-120, Waning Sands | -435.9 4222.0 3.4 | `active`, **`inactive`**, `post` |
| `0x92BC821D` | Cash machine | SR-25, Little Cuba | -1219.1 152.9 0.1 | `active`, **`default`** |
| `0x03254783` | Drug lab, intact | SR-25, Salton | -1683.9 -14.9 2.4 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0xE4768DB9` | The Thirsty Wolf, bar, ground floor | SR-27, Ambrosia | -2027.0 3901.9 25.1 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xF2CED107` | The Thirsty Wolf, bar, ground floor | SR-27, Ambrosia | -2027.0 3901.9 25.1 | `baseencounter`, **`emptyencounter`**, `cooldownencounter` |
| `0xFEF24E1A` | Haunted freeway | SR-45, Grayson | -5786.9 6219.3 38.6 | **`0x10f73385`**, `0x5f8e330e` |
| `0xA5B419B3` | House on fire | SR-45, Grayson | -5561.7 6897.2 7.9 | **`intact`**, `burnt`, `repair`, `burning` |
| `0x7D03F35B` | Parasol, beach · Plastic table · Chair, metal | SR-45, Grayson | -5675.2 6805.5 7.3 | `propson`, **`propsoff`** |
| `0x0F76DB52` | Soap lab in a garage, Grayson | SR-45, Grayson | -5640.4 6766.2 16.3 | `enabled`, **`disabled`**, `aftermath` |
| `0x3D3855A3` | Roadside fire | SR-73, Grayson | -5590.5 6598.4 47.0 | `active`, **`inactive`** |
| `0x74CCAEDD` | Ruins | SR-73, Grayson | -5346.2 6688.8 65.9 | **`intact`**, `burnt`, `burning` |
| `0xCDA5F0A0` | Handbag, commercial · Make-up, powder · Make-up, foundation | SR-73, Manifest Canyon | -5646.5 5687.8 94.0 | `enable`, **`default`** |
| `0x363CFB42` | Piece of scenery | SR-73, Manifest Canyon | -5871.3 5542.6 122.3 | `active`, **`inactive`** |
| `0x908FA8B0` | Rubbish, sofa · Chair, camping · Plastic chair | SW 12th St, Southside | -1697.9 -1965.7 4.5 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x8DEF0967` | Truck, pallet · Trolley, cage · Rubbish, tyre, pile | SW 13th St, Southside | -1730.3 -1820.2 5.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x13A82F59` | Cash machine, plain | SW 3rd Ave, Southside | -1772.5 -2203.6 4.3 | `active`, **`default`** |
| `0xC65D605A` | Parasol · Rubbish, cardboard · Table | SW 3rd Ave, Southside | -1713.1 -2153.2 5.1 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x58B3D224` | Apartment building roof, terrace | SW 3rd St, Tequesta | -904.4 -854.0 22.3 | `stage_2`, `stage_4`, `0x1f5d8923`, `stage_1`, `stage_3`, `stage_7`, `stage_5`, `stage_8`, `0x7287fd1a`, **`default`**, `stage_6` |
| `0xA5347020` | Neo Paloma Apts, apartment building, floor 1 | SW 3rd St, Tequesta | -872.8 -810.3 22.2 | `0x2963aef7`, `0x65f9423c`, `0xb3e82dc6`, `0xb88f58bd`, `0xc2a882de`, **`default`** |
| `0x7E622A74` | Drug lab, intact | SW 4th Ave, Tequesta | -1104.7 -971.8 5.1 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x655ABDFC` | Hotel Sapphire, apartment building | SW 4th St, Oldby Island | 1671.2 1840.7 1.8 | `active`, **`inactive`** |
| `0x56B7E1BA` | Drug lab, intact | SW 4th St, Stockyard | -423.2 2110.2 2.2 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0xFBC14801` | Trolley, flatbed · Trolley, cage · Litter | SW 4th St, Stockyard | -385.2 1929.5 2.9 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x480B310B` | Drug lab, intact | SW 7th Ave, Tequesta | -1454.6 -1306.0 2.6 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x63BB591B` | Dumpster · Rubbish, fridge · Sofa | SW 7th Ave, Tequesta | -1460.6 -1310.7 2.5 | `enabled`, **`disabled`** |
| `0x08C6764D` | House party | SW 7th Ave, Tequesta | -1348.7 -741.0 2.5 | **`base`**, `clubscuffleactive` |
| `0x73122163` | Sign, for sale, garage | SW 7th Ave, Tequesta | -1401.9 -697.6 4.5 | `sign`, **`nosign`** |
| `0x768D3E11` | Slator Towing Inc, warehouse, ground floor | SW 7th Ave, Tequesta | -1433.8 -1353.1 3.0 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x112B9DBF` | Dante Fresh's mansion, curtain | Sabal Cir, Starfish Island | 562.4 380.9 9.5 | `0x9990fb04`, `0xd68e97bf` |
| `0x7EC6D1AF` | Dante Fresh's mansion, ladder and tools | Sabal Cir, Starfish Island | 609.6 408.1 3.9 | `0xd5949a3e`, `0xdf10c44b` |
| `0x9518978E` | Mansion, car wash | Sabal Cir, Starfish Island | 907.4 461.1 3.2 | `enabled`, **`disabled`** |
| `0x86F1E4A6` | Piece of scenery | Sabal Cir, Starfish Island | 898.5 434.5 3.5 | **`base_state`**, `door_broken` |
| `0x5F9B06AB` | Cabin | Saint Attaway Islands | -3306.1 8344.4 10.9 | **`closed`**, `open` |
| `0x3962DF0B` | Panther chase, exercise spot 5 | Saint Attaway Islands | -3369.4 8322.9 9.5 | **`0x8c8bdbba`** |
| `0xADAB0704` | Rubbish, pile · Wreck, muscle · Rubbish, rubble pile | Saltbank Rd, La Perle | -1108.5 1530.5 9.3 | `off`, **`on`** |
| `0xABCB476F` | Cash machine, plain | Santiago Ave, Rockridge | -1369.4 802.2 3.7 | `active`, **`default`** |
| `0x091AE05F` | Drug lab, intact | Santiago Ave, Rockridge | -1431.5 804.3 6.1 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x84700609` | Haunted freeway | Sassafrass Rd, Dawson Dam | -2767.7 7547.0 68.1 | **`0x10f73385`**, `0x5f8e330e` |
| `0x143D14D5` | Hunting shop signs | Sassafrass Rd, Dawson Dam | -2753.1 7377.8 67.1 | **`locked`**, `new`, `old` |
| `0x2EA5FEA0` | Hunting shop, closed | Sassafrass Rd, Dawson Dam | -2789.1 7372.7 71.2 | **`closed`**, `open` |
| `0x82B910F5` | Haunted freeway | Sassafrass Rd, Tallaloko | -2047.6 7523.0 55.0 | **`0x10f73385`**, `0x5f8e330e` |
| `0x7547AB00` | Panther chase, exercise spot 10 | Sassafrass Rd, Tallaloko | -2373.4 7400.7 65.9 | **`0x8d7759ef`** |
| `0xCD2642B8` | Message written with traffic cones 2 | Seabell Ave, Grassrivers | -4078.8 -2475.7 24.5 | `sign2`, `sign5`, `sign6`, `sign3`, `sign4`, **`sign1`** |
| `0x35378366` | Gazebo · Deck chair · Chair, camping | Seabell Ave, Pelican River | -4408.4 -3327.5 3.4 | **`active`**, `disabled`, `aftermath` |
| `0x4BDDB4A2` | Sand sculptures of cars | Shore Dr, Ocean Beach | 2017.5 315.5 2.4 | **`active`**, `inactive` |
| `0xB2AEA8E7` | Shooting on a café terrace, crime scene | Shore Dr, Ocean Beach | 1932.6 412.8 2.3 | `active`, **`inactive`** |
| `0x24E67D39` | Shooting on a café terrace, marks on the ground | Shore Dr, Ocean Beach | 1921.4 413.9 5.0 | `active`, `0x94c4edc0`, **`inactive`** |
| `0x13D27F23` | Ayoka Jewelers, jeweller, ground floor | Shorefront Ave, Oldby Island | 1657.5 1349.3 2.0 | `active`, **`default`** |
| `0x1FABFF36` | Can, energy drink · Hatch · Drug, bag, empty | South Cunningham Dr, Capri | -6843.8 -60.0 7.5 | `fountainnight`, **`inactive`** |
| `0xD33A3354` | Rooftop antenna mast 3, collapsed | South Vice Ave, Downtown | -737.8 -443.3 45.4 | `destroyed`, `underconstruction`, **`default`** |
| `0x862CC2D5` | Bank entrance | South Vice Ave, Tequesta | -936.6 -1250.7 3.7 | **`intact`**, `destroyed`, `bankheistaftermath`, `0xae7308ce` |
| `0x7851BDAF` | Bank, drilling mini-game | South Vice Ave, Tequesta | -964.0 -1239.0 -27.5 | `minigameactive`, **`default`** |
| `0x5AFA0BC0` | Boat hoist, slings lowered | Sunbelt Hwy, Key Lento | -2540.0 -5828.5 2.3 | `0x7ac3ac55`, `props`, **`disabled`**, `0xded1ddc3` |
| `0x8FA55DC4` | Brian's Marina, fence, ground floor | Sunbelt Hwy, Key Lento | -2538.4 -5856.7 0.3 | `penthouse`, `prisonrelease`, `boatchase`, **`default`**, `airboat`, `planeshepherd` |
| `0x15207758` | Exotic animal traffickers, working | Sunbelt Hwy, Key Lento | -2461.2 -5983.1 3.5 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0x3DED89FE` | Piece of scenery | Sunbelt Hwy, Key Lento | -2931.9 -6424.7 4.1 | **`default`**, `sign` |
| `0xA35E4C57` | Three Sheets Liquor, liquor store, ground floor | Sunbelt Hwy, Key Lento | -2476.4 -5972.1 3.4 | `highyield`, **`emptyyield`**, `lowyield` |
| `0xB1E572E5` | Cool box | Sunset Dr, Key Lento | -2680.2 -6047.7 2.2 | **`active`**, `aftermath` |
| `0x5B9C7172` | Donnie's trailer, flag up | Sunset Dr, Key Lento | -2686.5 -6048.6 7.0 | **`flagup`**, `0x4ad9fb66`, `flagdown` |
| `0xEE958B85` | Flower stall, open | Sunset Dr, Key Lento | -2929.9 -6365.7 2.1 | **`0x2ec8c687`**, `0xbfcad340` |
| `0x6CB716F4` | Cal's tiki barbecue | Surfside Dr, Key Lento | -2955.0 -6681.8 1.3 | `0x1eff67d3`, **`tiki_default`**, `0xc2870dee` |
| `0x414AE510` | Crime scene in Key Lento, afterwards | Surfside Dr, Key Lento | -2582.4 -6292.2 3.3 | **`crimescene`**, `aftercrimescene` |
| `0xFF7605F8` | Wreck, pickup · Scrap, car, exhaust · Rubbish, pile | Surfside Dr, Key Lento | -3069.5 -6633.2 2.0 | `0x510d60d6`, **`default`** |
| `0xFBF802B0` | Handbag, commercial · Make-up, powder · Make-up, foundation | Swamp Cabbage Rd, Emerald Springs | -4504.3 2601.4 10.9 | `enable`, **`default`** |
| `0xA48277C5` | Haunted freeway | Swamp Cabbage Rd, Emerald Springs | -4471.1 2782.4 22.0 | **`0x10f73385`**, `0x5f8e330e` |
| `0xAFD962A5` | Handbag, commercial · Make-up, powder · Make-up, foundation | Sweetbay Rd, Grassrivers | -4381.6 -2455.0 3.4 | `enable`, **`default`** |
| `0x41CD5186` | M. Station Radar Base, abandoned building, ground floor | Sweetbay Rd, Grassrivers | -4949.0 -2549.2 1.9 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0xBF545D5F` | Street race meet, Big Pine | Sweetbay Rd, Grassrivers | -4658.0 -2480.3 1.1 | `full`, **`disabled`**, `lite`, `min` |
| `0xB472DFFA` | Effect piece, river | Tallaloko | -2384.7 7610.5 32.6 | **`closed`**, `opening`, `open` |
| `0x8FCCF967` | Logbook | Tallaloko Lake Rd, Kalaga Reservoir | -2557.1 6286.7 233.2 | **`active`**, `inactive` |
| `0x4BD4F3D5` | Plastic table · Chair, metal · Plastic crate | Tallaloko Lake Rd, Lake Tallaloko | -1242.5 7035.4 28.9 | `propson`, **`propsoff`** |
| `0x9CA3578D` | Dumpster · Dumpster, scrap · Rubbish, scrap pile | Tanglewood Ln, Port Gellhorn | -6548.5 3719.7 9.5 | `active`, **`inactive`** |
| `0x4D32444C` | Sofa turned into a swing 1, broken | Tanglewood Ln, Port Gellhorn | -6458.7 3679.7 7.9 | `0x0bafbd9b`, **`aftermath`**, `inactive` |
| `0x2ED50565` | Tenebrae Lux, container open | Tenebrae Lux, video game | -10102.4 -2740.4 0.6 | `closed`, `open`, **`inactive`** |
| `0x3BED8CB3` | Truck, pallet · Pallet box · Cardboard box | Thicket Ln, Crosstown | -833.3 1128.8 2.1 | **`default`** |
| `0x4F4A38CB` | Traffic light · Parasol · Dumpster | Thompson Ct, Ocean Beach | 1682.4 903.5 3.6 | `0xa9634ece`, **`default`** |
| `0x7F82681E` | Hatch, tank | Tola Bay | -6645.0 -1699.7 0.4 | **`closed`**, `open` |
| `0x3E2B3FE8` | Deputy's camp, police scene | Tortoise Lake | -6633.0 786.8 2.5 | `aftermath_crimescene`, `enabled`, **`disabled`** |
| `0x11B62262` | Attack on a truck on the highway | US-10, Penmarch Isle | 904.3 1955.6 2.1 | `active`, `0xa6d0a0eb`, `aftermath`, `0xd6e4af6f`, `default` |
| `0xAFDA1CD4` | Street light | US-10, Penmarch Isle | 904.5 1954.8 2.1 | **`off`**, `on` |
| `0x052F6D4D` | Litter · Plastic chair · Litter, strip, 4 m | US-183, Frogswater | -5314.5 3473.7 65.1 | `pump`, **`full`**, `empty` |
| `0x7A3AD6D2` | Manure behind the house | US-183, Frogswater | -5028.8 3126.3 49.5 | `manure`, **`default`** |
| `0x3388EB7C` | Manure by the garage | US-183, Frogswater | -5003.8 3134.3 49.6 | `manure`, **`default`** |
| `0xB827CDA7` | Manure in front of the house | US-183, Frogswater | -5011.6 3117.7 49.8 | `manure`, **`default`** |
| `0xB90B4F48` | Manure on the left of the house | US-183, Frogswater | -5026.7 3114.8 49.7 | `manure`, **`default`** |
| `0xB49ED04D` | Pipes, plastic, stack · Generator · Road block | US-183, Frogswater | -5276.5 3452.1 64.7 | `0x498f551f`, `0x56436e87`, **`0x6d021c14`**, `0x7badb96b` |
| `0x61DA9DC1` | Pool, water full of manure | US-183, Frogswater | -5021.1 3137.5 46.7 | `manure`, `preloadmanure`, **`default`**, `nowater` |
| `0x546612B8` | Sign, for sale, garage | US-183, Frogswater | -5448.2 3597.5 69.2 | `sign`, **`nosign`** |
| `0xF18309F4` | Swimming pool, clean | US-183, Frogswater | -5019.7 3138.7 50.0 | `manure`, **`default`** |
| `0x8A78A679` | Handbag, commercial · Make-up, powder · Make-up, foundation | US-183, Port Gellhorn | -5635.5 3607.5 82.2 | `enable`, **`default`** |
| `0x1FDE3FE7` | Pipes, concrete | US-183, Port Gellhorn | -6170.3 3972.2 21.9 | `active`, **`inactive`** |
| `0xED28E030` | Roadworks, road closed | US-183, Port Gellhorn | -6051.5 3930.4 29.2 | **`closed`**, `open` |
| `0x8C484160` | Bungee jumper, his things on the bridge | US-183, Tortoise Lake | -6127.7 391.4 59.5 | `active`, **`inactive`** |
| `0x685762C0` | Food trucks, police scene | US-35, Ambrosia | -2856.5 4558.5 22.8 | `aftermathactive`, **`default`**, `onmission` |
| `0xE67BB56B` | Garage for sale, sign | US-35, Ambrosia | -2677.1 4029.4 25.3 | `sign`, **`nosign`** |
| `0x779EC182` | Rubbish, concrete, debris · Traffic cone | US-35, Salton | -1573.9 -428.6 10.8 | `walldestroyed`, `wallintactonmission`, **`wallintact`**, `wallintermediate` |
| `0xC9195E60` | Backpack · Bottle | US-628, Tallaloko | -2025.5 7615.0 20.5 | `active`, **`inactive`** |
| `0x6E9D7CC1` | Billboard, usual | US-70, Belville | -1254.6 3252.2 30.9 | `0x09d7e1d5`, **`default`** |
| `0x20325047` | Container · Wreck, pickup · Rubbish, fridge | US-70, Frogswater | -5059.5 4573.2 4.0 | **`0x3eb52b79`**, `0xe855051b` |
| `0xC7EA93D7` | Killer Karen, the building site, police scene | US-70, Leith River | -114.9 3462.2 3.1 | `active`, **`inactive`**, `post` |
| `0x6EB28440` | Handbag, commercial · Make-up, powder · Make-up, foundation | US-70, Manifest Canyon | -5443.5 4763.4 4.1 | `enable`, **`default`** |
| `0x4C158474` | Panther chase, exercise spot 9 | US-70, Manifest Canyon | -4885.2 5268.5 120.4 | **`0x82130827`** |
| `0xD6A0BEC3` | Bench | US-82, Hamlet | -2692.6 -2946.5 11.0 | `bench`, **`default`** |
| `0x8F5F3050` | Kingpin Bowling, bowling alley | US-9, Port Gellhorn | -6389.8 3217.2 3.5 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `firstencounter`, `lawaftermathencounter` |
| `0xB413109B` | Concrete barrier · Plastic barrier | VCIA | -2378.8 -917.4 4.0 | **`active`**, `inactive` |
| `0x646095C9` | Trailer, stairs · Traffic cone · Bollard | VCIA | -2134.3 -1124.3 4.1 | `off`, **`on`** |
| `0xA1C4082D` | Garage for sale, sign | Vela Rota Dr, Capri | -6835.6 13.6 10.5 | `sign`, **`nosign`** |
| `0x53FECEA8` | Cash machine, Hobbs Milford | Vickery Dr, Oldby Island | 1466.7 1751.8 4.9 | `active`, **`default`** |
| `0x4AB31137` | Garden hose · Paddling pool · Wheelchair, broken | Vinewood Beach | 647.8 3879.2 5.2 | `morning`, `night`, `disabled`, **`midday`** |
| `0xF47A854A` | Sign, for sale, garage | Vineyard Dr, Washington Island | 1508.2 2051.4 6.9 | `sign`, **`nosign`** |
| `0x0520FE08` | Hangar, as usual | Waning Sands | -769.7 4378.2 19.8 | `active`, **`inactive`** |
| `0xD8857EB5` | Reward for the base jump | Waning Sands | -807.8 4410.6 19.1 | `0x08a02459`, **`0x1e1f13c8`** |
| `0xFCA7D79F` | Beach kiosk, day | Washington Beach | 2179.7 1566.9 5.5 | `0x2467b0c8`, **`0xcc2d661a`** |
| `0x946E25EA` | Gazebo · Parasol, beach · Sun lounger, bed | Washington Beach | 2184.8 1583.2 2.0 | `night`, **`day`** |
| `0x25BEADD7` | Pool decoration | Washington Beach | 2039.5 1958.8 2.0 | **`active`**, `inactive` |
| `0xD7DC5B9F` | Beach kiosk, day | Washington Island | 1692.7 2591.7 3.6 | `0xa4761b0a`, **`0xce316907`** |
| `0x68DD0EC8` | Gazebo · Parasol, beach · Sun lounger, bed | Washington Island | 1648.6 2657.2 1.2 | `night`, **`day`** |
| `0x8E4F44DB` | Raul's houseboat, second mooring | Waxman Island | 1285.3 -31.6 5.0 | **`0x6692dcc6`**, `0x8d187744` |
| `0x811A490B` | Rooftop antenna mast 2, collapsed | West Royale St, Downtown | -716.3 -158.5 59.6 | `destroyed`, `underconstruction`, **`default`** |
| `0x8565561C` | Drug lab, intact | Westbrook Dr, Balsero | -1985.8 843.7 2.2 | `intactlab`, `burntlab`, **`default`**, `intactlabexploded` |
| `0x8D91BA60` | Barge · Container | Westbrook Dr, Rockridge | -1614.0 692.5 1.9 | **`disable`**, `enable` |
| `0xEF5306F3` | Saber Shipping, shipping depot, ground floor | Westbrook Dr, Rockridge | -1556.1 596.9 3.3 | `baseencounter`, **`emptyencounter`**, `cooldownencounter`, `lawaftermathencounter` |
| `0x6E281464` | Pool bar, in a mess | Westbrook Dr, Tequesta | -1152.6 -638.5 2.4 | **`poolbar_mess_enabled`**, `poolbar_mess_disabled` |
| `0x74609C96` | Cool box · Toolbox · Crisps, bag, open | Wetman Bay | -3897.7 -4768.9 1.6 | `enabled`, **`disabled`** |
| `0xE50FE950` | Mat, gym · Beach towel · Towel, pile | Wetman Bay | -4604.8 -4147.8 0.6 | `active`, **`inactive`** |
| `0x112758F1` | Pamphlet | Wetman Bay | -4809.8 -4242.0 3.2 | **`active`**, `inactive` |
| `0x833A58D5` | Container washed ashore | Wild Hog Point | -7752.2 3202.0 1.1 | **`active`** |
| `0x42AE63E2` | Hallucination: gates of hell | Zephyr Islands | -7506.5 6481.9 125.1 | `active`, **`inactive`** |

## Interiors

| Place | What it is | Near | Where | States |
|---|---|---|---|---|
| `0x00C8F04E` | Inside of a building |  |  | **`none`**, `closed`, `opening`, `open` |
| `0x181B6A7C` | Inside of a building |  |  | `default` |
| `0x1B64EAC0` | Inside of a building |  |  | `highyield`, **`emptyyield`**, `maxyield`, `lowyield` |
| `0x2995191D` | Inside of a building |  |  | `none`, `0x58ac76b4`, `podium`, **`underconstruction`**, `0xf4bcbd7b` |
| `0x29F6ACAD` | Inside of a building |  |  | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x49B272C3` | Inside of a building |  |  | **`partitionopen`**, `partitionclosed` |
| `0x4C0EA7D9` | Inside of a building |  |  | `monty`, `money`, `guns`, `jewelry`, **`default`** |
| `0x8237AEC4` | Inside of a building |  |  | **`premission`**, `postmission` |
| `0x8CF4C026` | Inside of a building |  |  | `highyield`, **`emptyyield`**, `0x839b0e8e`, `highyieldch5`, `lowyield` |
| `0xBD144600` | Inside of a building |  |  | `floating`, **`none`**, `fallen`, `falling` |
| `0xC4C51930` | Inside of a building |  |  | `0x2cfd1352`, **`pristine`**, `destroyed`, `0xfe82c269` |
| `0xEAD9ED23` | Inside of a building |  |  | `ieactive`, **`default`** |
| `0x0CE4A3A2` | National Coast Guard, warehouse, ground floor | Admiral Cswy, Waxman Island | 1085.3 -13.0 4.0 | `0x9b2bb226`, **`default`** |
| `0x11E6901A` | 247, convenience store, ground floor | Atlantic Ave, Ocean Beach | 1801.1 310.7 2.8 | **`active`**, `inactive` |
| `0x3D809AD7` | Doigt d'Or, nightclub, ground floor | Atlantic Ave, Oldby Island | 1964.6 1153.0 4.2 | `anim`, **`default`** |
| `0x11F07664` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | `active`, **`inactive`** |
| `0x5C00215C` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | **`enabled`**, `disabled` |
| `0x64E651FB` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | `enabled`, **`disabled`** |
| `0x771FE919` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | `inhabitedactive`, `0x5a82a66e`, `0x6227407f`, `0x9eeabca0`, **`arriveactive`** |
| `0x854D858D` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | `active`, **`inactive`** |
| `0xACE84C86` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | `0x1add9309`, **`tidyactive`**, `0xce3f1fce`, `interactive` |
| `0xD72A43A5` | Y Hotel, floor 1 | Barlow St, Oldby Island | 1975.2 1582.4 24.7 | `enabled`, **`disabled`** |
| `0x9F354BF6` | Watson Bay Safehouse, ground floor | Baypoint Rd, Watson Bay | -4578.4 -2931.7 5.2 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xDF8F69B9` | Velvet Palm Motel, apartment building, ground floor | Bayside Dr, Tequesta | -1133.7 -965.6 4.3 | `0x067a4875`, `allopen`, `allclosed`, **`disabled`**, `0x9c552b3e`, `0xa4cb8b0e`, `0xaee6b475`, `0xafbc6043`, `0xfdea922c` |
| `0x13227A35` | Pegassi Residences, apartment building, ground floor | Bayside Dr, Tequesta Retreat | -3.7 -943.5 183.2 | `active`, **`inactive`** |
| `0x2573B7B6` | Pegassi Residences, apartment building, ground floor | Bayside Dr, Tequesta Retreat | -3.7 -943.5 183.2 | `active`, **`inactive`** |
| `0x493B8CE1` | Pegassi Residences, apartment building, ground floor | Bayside Dr, Tequesta Retreat | -3.7 -943.5 183.2 | **`curtainsclosed`**, `curtainsopen` |
| `0x92C7F315` | Pegassi Residences, apartment building, ground floor | Bayside Dr, Tequesta Retreat | -3.7 -943.5 183.2 | `pregnant`, `postpregnant`, `welcome`, **`default`**, `settled` |
| `0xD2CA0A65` | Pegassi Residences, apartment building, ground floor | Bayside Dr, Tequesta Retreat | -3.7 -943.5 183.2 | `enabled`, **`disabled`** |
| `0xDB3E1774` | Pegassi Residences, apartment building, stairs | Bayside Dr, Tequesta Retreat | -16.4 -951.9 162.6 | `aftermeetboss`, `0x6b09e4ba`, `disabled`, **`beforemeetboss`** |
| `0xB8622C7C` | Sky Garage, ground floor | Bayside Dr, Tequesta Retreat | -7.6 -929.5 162.8 | `0x305dc83b`, `0xd5002f13`, **`default`** |
| `0x1BF97A12` | Cecilia's Mansion, ground floor | Belville | -1421.7 3365.8 32.6 | `initiation`, **`default`** |
| `0x28F82BFD` | Factory, ground floor | Big Pine | -5398.9 -1125.2 37.4 | `highyield`, **`emptyyield`**, `lowyield` |
| `0x60397D74` | Irons Building Supply, warehouse, ground floor | Birch St, Ambrosia | -3023.5 3965.9 21.2 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x07B100A2` | Warehouse, ground floor | Bluegrass | -3117.2 -2042.7 1.6 | **`off`**, `on` |
| `0x77E604F3` | Carter Mining Co., factory, ground floor | Bonanza | -3896.6 8593.3 -1.1 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x78F25FCA` | Abandoned Site, bunker, ground floor | Boundary Rd, Shoeless Keys | -2647.0 -4165.2 -1.3 | `postescape`, **`default`** |
| `0xF97E126D` | Chatfield Storage, site office, ground floor | Bowsprit St, Waxman Island | 118.7 359.0 6.1 | `highyield`, **`emptyyield`**, `lowyield` |
| `0xDC1969CA` | People having a drink | Breakwater Yard, Powderhouse Rd | -5257.61 -3024.19 2.27 | **`offmission`**, `postmission`, `onmission` |
| `0xCD4B01B7` | Starlet Motel, ground floor | CR 62, Frogswater | -5329.4 3440.8 65.8 | **`default`**, `0xe794f921`, `0xeb50c605` |
| `0xD4795CCA` | J. F. Seaplane Base, warehouse, ground floor | Caravel Ct, Lake Leonida | -1516.4 4488.7 20.8 | `occupied`, `0x35939eb5`, **`empty`** |
| `0xF9338FDA` | J. F. Seaplane Base, warehouse, ground floor | Caravel Ct, Lake Leonida | -1516.4 4488.7 20.8 | **`off`**, `on` |
| `0xA688E2B1` | Waste Water Plant, electrical substation, ground floor | Catalan Bay | 465.0 -1247.3 2.5 | **`enabled`** |
| `0x21EDD859` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `active`, **`inactive`** |
| `0x22016516` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `0x00fb52e9`, **`disabled`** |
| `0x2B46AD26` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `active`, **`inactive`** |
| `0x60811DC9` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `enabled`, **`disabled`** |
| `0x70640E71` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | **`active`**, `inactive` |
| `0x769171C8` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `active`, **`inactive`** |
| `0x867E5435` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `0x1fdaf5aa`, `0x2d5f147c`, `0x31560050`, `0x380229c2`, **`0x5b78a3b6`** |
| `0xA6094CDB` | VC Heights Apts, apartment building, ground floor | Catalan Blvd, Bayside | -470.5 1237.4 7.1 | `tidied`, `0x1e13ed51`, `0x2ad50767`, `ransacked`, `tidymoving`, `moving`, **`default`**, `0xe72850d8` |
| `0xCA47905F` | Megamundo, offices, lift shaft | Catalan Blvd, Downtown | -471.1 -289.6 2.4 | **`0x29d14988`**, `0x4e0b14ab` |
| `0x2AFF9F21` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | `disable`, **`enable`** |
| `0x51470234` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | **`inactive`**, `0xd7d076bb`, `ammo1active` |
| `0x5D9672C2` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | `clothingactive`, `posthack`, `bagactive`, `0x4904d9c0`, `stage2active`, `0x67091dce`, `tidyactive`, `0x8a07f9cc`, `inactive`, **`stage1active`**, `stage3active`, `0xf9b27d28` |
| `0x61FDBF47` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | `0x00052e5b`, `0x105741fa`, `0x41e4ae00`, `cateringtruck`, `prenicole`, `0x7180519f`, **`inactive`**, `afternicole` |
| `0x819C7628` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | `enabled`, **`disabled`** |
| `0x8F522252` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | **`0x27430cd5`**, `bombsactive`, `bodybuilderactive`, `inactive`, `default`, `camerasactive`, `0xf6b44580` |
| `0xBF96B03C` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | **`enabled`**, `disabled` |
| `0xEC2E0FC7` | Pronto Art, interior | Catalan Blvd, Stockyard | -334.8 1670.8 2.1 | **`disabled`**, `0xaa004626` |
| `0x6BAB41F7` | Storage unit, ground floor | Cavalry St, Port Gellhorn | -6424.5 3339.4 3.9 | `lockeropen`, **`lockerclosed`**, `0x8a23757f` |
| `0x2759FBA9` | House, ground floor | Cedar St, Ambrosia | -3252.7 4084.1 28.8 | `enabled`, **`default`** |
| `0x650C0653` | House, ground floor | Cedar St, Ambrosia | -3252.7 4084.1 28.8 | `enabled`, **`default`** |
| `0x9863726B` | House, ground floor | Cedar St, Ambrosia | -3252.7 4084.1 28.8 | `enabled`, **`default`** |
| `0xE61D6A65` | House, ground floor | Cedar St, Ambrosia | -3252.7 4084.1 28.8 | `enabled`, **`default`** |
| `0x6B481D1C` | Store n' Bolt, storage unit, ground floor | Cedar St, Ambrosia | -2926.2 4212.7 22.6 | `unlocked`, **`locked`** |
| `0xEB81D9D3` | Farmfix, warehouse, ground floor | Chastity Ave, Belville | -1189.9 3744.7 34.4 | `highyield`, **`emptyyield`**, `maxyield`, `highyieldch5`, `lowyield` |
| `0xDEB2A1D7` | Drip Drops, shoe shop, ground floor | Del Rio Blvd, La Perle | -1009.0 1489.9 3.5 | `highyield`, **`emptyyield`**, `lowyield` |
| `0x8162CE0B` | Palmis Liquor, liquor store, ground floor | Del Rio Blvd, La Perle | -1070.2 1265.5 4.2 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x8F61F117` | Vetiver Minimarket, convenience store, ground floor | Del Rio Blvd, La Perle | -1007.7 1540.9 3.6 | `removed`, **`default`** |
| `0xFACF9C0A` | 247 Gas Station, petrol station, ground floor | Discovery St, Emerald Springs | -3374.1 2817.2 11.7 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x0DC1478F` | Temner Technologies, warehouse, ground floor | East Buckley Dr, Tortoise Lake | -6624.0 510.2 10.7 | `enabled`, **`default`** |
| `0x976369CB` | Krystal Inc Electronics, warehouse, ground floor | El Joven Blvd, Southside | -1712.4 -1813.9 5.0 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xBD59BA52` | Garage, ground floor | Flamingo Pkwy, Waning Sands | 145.4 4980.2 3.5 | `enabled`, **`default`** |
| `0xC20BFD22` | Garage, ground floor | Flamingo Pkwy, Waning Sands | 145.4 4980.2 3.5 | `enabled`, **`default`** |
| `0xCE8EDC84` | Garage, ground floor | Flamingo Pkwy, Waning Sands | 145.4 4980.2 3.5 | `enabled`, **`default`** |
| `0xAE7FFA83` | McKittrick Farm, warehouse, ground floor | Frogswater | -3954.4 4024.6 45.1 | **`stage1`**, `stage2`, `stage3` |
| `0xFA5192EE` | McKittrick Farm, warehouse, ground floor | Frogswater | -3954.4 4024.6 45.1 | **`removed`**, `0xbef98fe2` |
| `0x39933C57` | Garage, ground floor | Gable Dr, Peacock Estates | -1072.3 -2651.0 2.3 | `enabled`, **`default`** |
| `0x5948EA77` | Garage, ground floor | Gable Dr, Peacock Estates | -1072.3 -2651.0 2.3 | `enabled`, **`default`** |
| `0x88F5A491` | Garage, ground floor | Gable Dr, Peacock Estates | -1072.3 -2651.0 2.3 | `enabled`, **`default`** |
| `0xAF901EBF` | Garage, ground floor | Gable Dr, Peacock Estates | -1072.3 -2651.0 2.3 | `enabled`, **`default`** |
| `0xD303E5A6` | Garage, ground floor | Gable Dr, Peacock Estates | -1072.3 -2651.0 2.3 | `enabled`, **`default`** |
| `0xE0EA8173` | Garage, ground floor | Gable Dr, Peacock Estates | -1072.3 -2651.0 2.3 | `enabled`, **`default`** |
| `0x00BEDD48` | Illegal Campsite, mobile home, ground floor | Gellhorn Ave, Port Gellhorn | -6334.5 4557.3 8.9 | **`closed`**, `open` |
| `0xBAA547ED` | House, ground floor | Grace Ave, Belville | -1443.5 2993.9 14.2 | **`0x185d0824`**, `0x4b419e03`, `0x9d7cb0bf`, `movedout`, `0xd9721d8a` |
| `0x910DE82A` | Warehouse, ground floor | Grape St, Ocean Beach | 1808.1 604.9 2.1 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x5BACB9AD` | UFO, ground floor | Grassrivers | -5052.8 -2428.4 146.4 | `disable`, **`enable`** |
| `0xBD4566C0` | UFO, ground floor | Grassrivers | -5052.8 -2428.4 146.4 | `room01`, **`default`** |
| `0x8C45359A` | Righto Cash & Carry, convenience store, ground floor | Grisette Ave, Hamlet | -2754.2 -3356.7 3.5 | **`missioninactive`**, `missionactive` |
| `0x154720FD` | Storage unit, ground floor | Hamlet | -2945.1 -2656.5 8.1 | `highyield`, **`emptyyield`**, `maxyield`, `highyieldch5`, `lowyield` |
| `0x3CD160CE` | Jacob's Tavern, bar, ground floor | Jackson Lane, Millport | -1105.4 6488.0 29.6 | **`default`**, `trashed` |
| `0x7197DFEB` | House, ground floor | Kingston Rd, Watson Bay | -4922.9 -2987.2 6.6 | `0x0fc9d2ff`, **`default`** |
| `0x900431F5` | House, ground floor | Kingston Rd, Watson Bay | -4922.9 -2987.2 6.6 | `0x0fc9d2ff`, **`default`** |
| `0xF0DDA75D` | House, ground floor | Kingston Rd, Watson Bay | -4922.9 -2987.2 6.6 | `0x0fc9d2ff`, **`default`** |
| `0xFF6313CD` | House, ground floor | Kingston Rd, Watson Bay | -4922.9 -2987.2 6.6 | `0x0fc9d2ff`, **`default`** |
| `0x65357860` | House, ground floor | Lakewood Way, Ambrosia | -2690.6 4301.4 22.2 | **`default`**, `0xee74073a`, `0xff3bfd0d` |
| `0xD36461AD` | House, ground floor | Lakewood Way, Ambrosia | -2690.6 4301.4 22.2 | **`default`**, `0xee74073a`, `0xff3bfd0d` |
| `0xE1E357C1` | House, ground floor | Lakewood Way, Ambrosia | -2690.6 4301.4 22.2 | **`default`**, `0xee74073a`, `0xff3bfd0d` |
| `0x545CABEC` | Wonder Whale, clothes shop | Lemon St, Key Lento | -2941.1 -6399.3 3.2 | `0x34b71ac3`, **`0xc99f9afa`** |
| `0x241DEA94` | Garage by the phone tower, a body | MacAlister Gold Mine | -4552.8 7515.2 3.6 | `active`, **`inactive`** |
| `0x41E5E76F` | House, ground floor | Maple Ln, Ambrosia | -3251.6 4040.1 27.1 | `0x0fc9d2ff`, **`default`** |
| `0x6B8D206B` | House, ground floor | Maple Ln, Ambrosia | -3251.6 4040.1 27.1 | `0x0fc9d2ff`, **`default`** |
| `0xC43B620B` | House, ground floor | Maple Ln, Ambrosia | -3251.6 4040.1 27.1 | `0x0fc9d2ff`, **`default`** |
| `0xFF12BA78` | House, ground floor | Maple Ln, Ambrosia | -3251.6 4040.1 27.1 | `0x0fc9d2ff`, **`default`** |
| `0x3A8CF2F2` | Mount Hailes Club, offices, ground floor | Mount Hailes Club | -1145.5 5349.9 34.3 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0xB8618BE7` | Shed, ground floor | Mount Kalaga National Park | -4253.5 6544.7 278.2 | **`active`**, `inactive` |
| `0xF4A03A73` | Urban Legendz, clothes shop, ground floor | NE 3rd Ave, Crosstown | -647.3 1179.6 2.2 | **`notavailable`**, `available` |
| `0x00C8CDDE` | Jack of Hearts, nightclub | NE 4th Ave, Crosstown | -683.4 1218.9 2.2 | **`disable`**, `enable` |
| `0x56B6BEAB` | Jack of Hearts, nightclub | NE 4th Ave, Crosstown | -683.4 1218.9 2.2 | **`0x0cf967b2`**, `nobarrier`, `0xd51891c3` |
| `0x6F7F02DC` | Jack of Hearts, nightclub | NE 4th Ave, Crosstown | -683.4 1218.9 2.2 | `off`, `0x0a34c3f6`, **`default`** |
| `0x9AC6E1BB` | Jack of Hearts, nightclub | NE 4th Ave, Crosstown | -683.4 1218.9 2.2 | `veryhighactivity`, `0x24042ed7`, `closedstate`, `0x4255eb73`, `towerblockactive`, `0x48cf3826`, `clubscuffle`, `lowactivity`, `0x93c25f1f`, `midhighactivity`, **`highactivity`** |
| `0xFEC1252E` | Jack of Hearts, nightclub | NE 4th Ave, Crosstown | -683.4 1218.9 2.2 | `ropeoff`, **`ropeon`** |
| `0x2CA075F8` | Kirkwood Distribution, warehouse, ground floor | NE 4th Ave, La Perle | -662.3 1344.2 1.6 | `0x1c658c8f`, **`0x618efd3c`** |
| `0x611DDB43` | Car dealership | NE 5th Ave, Bayside | -571.7 1471.7 1.9 | `emptyshowroom`, **`defaultshowroom`** |
| `0x36C8B70B` | Lombank | NE Vice Ct, Downtown | -592.7 -299.4 2.4 | **`none`**, `downtown`, `0x294695c7` |
| `0x472229F4` | Mobile home, ground floor | NW 24th Pl, Balsero | -2686.8 419.2 3.1 | `enabled`, **`disabled`** |
| `0x9035F307` | Storage unit, ground floor | NW 3rd Ave, Little Cuba | -1134.0 389.7 2.3 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x26D3EFB7` | Payday Loans Store, floor 1 | NW 4th Ave, Little Cuba | -1296.7 448.1 5.4 | `prologue`, **`default`** |
| `0x6AE9DFE6` | Rosita's Cuban Cafe, café or deli, ground floor | NW 4th Ave, Little Cuba | -1290.4 395.4 0.7 | `prologue`, **`default`** |
| `0x92B0D13B` | Rosita's Cuban Cafe, café or deli, ground floor | NW 4th Ave, Little Cuba | -1290.4 395.4 0.7 | `prologue`, **`default`** |
| `0x416E1743` | The Vault, nightclub, ground floor | NW 6th St, Crosstown | -782.9 469.5 11.3 | **`side_locked`**, `all_locked`, `all_unlocked` |
| `0xAADD549B` | Janjak's Garage, warehouse, ground floor | NW 7th Ave, Rockridge | -1268.6 1201.5 3.4 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x0C65757D` | Venture Apts, apartment building, ground floor | NW 8th Pl, Rockridge | -1312.5 650.7 11.4 | `togethervariation`, **`default`** |
| `0xEB44C640` | Venture Apts, apartment building, ground floor | NW 8th Pl, Rockridge | -1312.5 650.7 11.4 | `barricade`, **`default`** |
| `0x92165413` | Parlor Apts, apartment building, ground floor | Northbrook Dr, Rockridge | -1324.5 725.3 3.7 | `highyield`, **`emptyyield`**, `lowyield` |
| `0xCE0CCB37` | Warehouse, ground floor | Ockola Way, Watson Bay | -5359.6 -3130.0 3.2 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x0D4F6C14` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | `disable`, **`enable`** |
| `0x31876B1A` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | `alloff`, **`0x2cee9b7f`**, `0x3ea03ee2` |
| `0x430B89BF` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | `disable`, **`enable`** |
| `0x6FA845E2` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | **`disable`**, `enable` |
| `0x854A3787` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | **`disable`**, `enable` |
| `0xBE7E1BEE` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | `0x2b71098b`, `clubclosed`, `0x84b11542`, `0x884a9c71`, `0x967038c0`, `0xc1278e2a`, `0xddfb47d1`, **`default`**, `0xef6f6ab9` |
| `0xECE2D21A` | Nightclub, ground floor | Oldby Island | 2009.9 1169.7 1.1 | `disable`, **`enable`** |
| `0x721048F8` | Hamlet Police Dept., police station | Palmetto Ave, Hamlet | -2653.9 -3531.9 9.3 | **`intact`**, `damaged` |
| `0x7E9A5A5B` | Hamlet Police Dept., police station | Palmetto Ave, Hamlet | -2653.9 -3531.9 9.3 | **`intact`**, `damaged` |
| `0x35203370` | Eris, shoe shop, ground floor | Paradiso Cir, Panos Plaza | -201.8 394.1 6.6 | `active`, **`stationary`** |
| `0x8C271FBE` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `0x04e179ab`, `0x67f78292`, `0xa50b2aab`, **`nowall`**, `greenwall` |
| `0x9243AB6E` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `roses`, `bouquet`, `largeroses`, **`disabled`**, `largebouquet` |
| `0x95C92259` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `active`, **`inactive`** |
| `0xC1C0BE90` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `enabled`, **`disabled`** |
| `0xC6895E57` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `messy`, **`disabled`** |
| `0xF932D146` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `disabled`, `end`, `smashed`, **`default`** |
| `0xFAFEF92B` | Jason's House, ground floor | Peach Palm Dr, Gambit Bay | -2350.4 -5528.7 5.8 | `missionstart`, **`disabled`** |
| `0xBF951926` | The Rusty Anchor, bar, ground floor | Peach Palm Dr, Gambit Bay | -2256.4 -5271.4 3.0 | `0x0e1699db`, `0x22ed4ef7`, `0x77ac3f9d`, **`default`** |
| `0x0AAE27DA` | Research Facility, laboratory, ground floor | Pelican Valley | -3972.7 -4096.3 1.6 | **`active`**, `inactive` |
| `0x91D502E3` | Wyman's Auto Salvage, warehouse, ground floor | Pigeon Plum Rd, Nehrling River | -5978.5 -170.0 2.1 | `avataractive`, `scrapyardintro`, `0x6a2a281e`, `activatecontact`, **`inactive`** |
| `0xB7F7199C` | Recovery Center, military building, ground floor | Pitchpole Rd, Gellhorn Raceway | -7547.2 2023.0 1.8 | `enabled`, **`disabled`** |
| `0xC37B67C9` | Haymarket, apartment building | Portside Ln, Starfish Island | 1256.4 594.5 2.7 | `active`, **`inactive`** |
| `0x11120088` | House, ground floor | Reservoir St, Ambrosia | -2585.3 4098.4 22.2 | `0x6dc4b156`, **`default`**, `0xee74073a` |
| `0x36123170` | House, ground floor | Reservoir St, Ambrosia | -2585.3 4098.4 22.2 | **`default`**, `0xee74073a`, `0xff3bfd0d` |
| `0xC2D364FD` | House, ground floor | Reservoir St, Ambrosia | -2585.3 4098.4 22.2 | **`default`**, `0xee74073a`, `0xff3bfd0d` |
| `0xEEC4BDDE` | House, ground floor | Reservoir St, Ambrosia | -2585.3 4098.4 22.2 | **`default`**, `0xee74073a`, `0xff3bfd0d` |
| `0xA8294327` | Mobile home, ground floor | Rockledge Rd, Grayson | -5086.0 7070.0 31.5 | `enabled`, **`disabled`** |
| `0xA923343E` | Grayson Motel | Rockledge Rd, MacAlister Gold Mine | -4216.3 7345.0 38.9 | `0x9b573add`, **`0xea512dea`** |
| `0xAC3E0259` | Grayson Motel | Rockledge Rd, MacAlister Gold Mine | -4216.3 7345.0 38.9 | `0x2ce3f531`, **`0x82f77c46`** |
| `0x7AD55654` | Black Eagle, gun shop, ground floor | SR-120, Balsero | -2578.2 1371.8 7.6 | **`active`**, `inactive` |
| `0x843A7C74` | Community Center, abandoned building, ground floor | SW 12th St, Southside | -1690.4 -1968.7 4.1 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x0F8542DB` | Southside Trap House, ground floor | SW 3rd Ave, Southside | -1718.3 -2157.5 4.7 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x68C1A1B6` | Sound4Sound, recording studio, ground floor | SW 4th St, Stockyard | -397.9 1913.9 2.4 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x42659BC3` | Nola, clothes shop, ground floor | SW 5th Ave, Peacock Bay | -1309.4 -1641.4 7.2 | `0x40077fcf`, **`default`** |
| `0x424FD5FC` | Killtelligence, storeroom, ground floor | Sassafrass Rd, Dawson Dam | -2789.0 7371.9 69.2 | `0x003d27ac`, **`locked`**, `0x98ecd911`, `0xf1f80b22` |
| `0x2220E8D6` | Garage, ground floor | Sassafrass Rd, Moreau River | -2634.2 7538.8 61.9 | **`active`** |
| `0xFA434871` | Garage, ground floor | Sassafrass Rd, Moreau River | -2634.2 7538.8 61.9 | `active`, **`inactive`** |
| `0x61E1C93A` | House, ground floor | Seagull Ln, Key Lento | -2290.3 -5849.1 5.2 | **`active`**, `inactive` |
| `0x403BF62E` | Sixth & Harper, shopping centre | Seaview Blvd, Ocean Beach | 1601.4 230.6 1.8 | **`0x2cb382f8`**, `mallrobberyset` |
| `0x06F4DAAB` | Albany Hotel, ground floor | Shorebeach Rd, Washington Beach | 1976.8 1822.5 16.1 | **`0xb440cc86`**, `0xbb412c84` |
| `0xB0732532` | Sinfrontera Bank, ground floor | South Vice Ave, Tequesta | -962.9 -1225.6 -2.1 | **`lockdowninactive`**, `lockdownactive` |
| `0x40854320` | Sinfrontera Bank, vault door mechanism, ground floor | South Vice Ave, Tequesta | -964.0 -1236.0 -30.0 | `0x1b40228f`, **`none`**, `0x98a91d5f`, `0xd1988f41`, `0xed05461a`, `0xffda6bc4` |
| `0x549896FF` | Brian's Marina, fence, ground floor | Sunbelt Hwy, Key Lento | -2538.4 -5856.7 0.3 | `penthouse`, **`disabled`** |
| `0x2FE3D318` | Moonstone Boutique, accessories shop, ground floor | Sunset Dr, Key Lento | -2953.4 -6370.3 2.1 | **`off`**, `on` |
| `0x5C5DF94B` | Moonstone Boutique, accessories shop, ground floor | Sunset Dr, Key Lento | -2953.4 -6370.3 2.1 | `0x01f93489`, **`0xbe9426cd`** |
| `0x034EFFF3` | M. Station Radar Base, abandoned building, ground floor | Sweetbay Rd, Grassrivers | -4949.0 -2549.2 1.9 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x0834E70B` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | **`none`**, `inshower` |
| `0x19AE5805` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | `active`, **`inactive`** |
| `0x20C86D9E` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | **`base`**, `0x769cb316`, `0x9a467a69`, `0xc246ecc5`, `0xc4554e86`, `checkedin`, `settled` |
| `0x4F6C9C81` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | `enabled`, **`disabled`** |
| `0x7E4C66DB` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | **`base`**, `0x5736efff`, `motelshootout` |
| `0x89B24F67` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | **`none`**, `0xce5132bd` |
| `0x8D9E4FBA` | Starlet Motel, ground floor | US-183, Frogswater | -5358.5 3503.3 65.8 | `0x211ccf5a`, `0x7d2f60ac`, **`roomlocked`**, `roomclean`, `0xc0c8cc22`, `0xe273f639` |
| `0xA20FEBC9` | Starlet Motel, ground floor | US-183, Frogswater | -5367.0 3481.6 65.8 | `enabled`, **`disabled`** |
| `0xFBC988DE` | Starlet Motel, ground floor | US-183, Frogswater | -5345.2 3510.3 65.8 | **`intact`**, `smashed`, `boardedup` |
| `0xF0B71906` | Garage, ground floor | US-183, Leonida State Prison | -4973.7 2108.2 25.5 | `active`, **`inactive`** |
| `0x77C8149F` | Kingpin Bowling, bowling alley | US-9, Port Gellhorn | -6389.8 3217.2 3.5 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |
| `0x1D868B0D` | Saber Shipping, shipping depot, ground floor | Westbrook Dr, Rockridge | -1556.1 596.9 3.3 | `highyield`, **`emptyyield`**, `highyieldch5`, `lowyield` |

## Doors

| Place | What it is | Near | Where | States |
|---|---|---|---|---|
| `0x00AF8E5C` | Doors |  |  | `unlocked`, `0x2085ad2d`, `locked`, **`0xeb059726`** |
| `0x01E0A32D` | Doors |  |  | `active`, **`default`** |
| `0x0C324E7B` | Doors |  |  | **`unlocked`**, `alllocked`, `bilprecinct`, `locked` |
| `0x101476CE` | Doors |  |  | **`locked`** |
| `0x11AD727E` | Doors |  |  | `0x08b0b06a`, **`0x77443dd5`**, `0xbb75d9a3` |
| `0x1E35CACA` | Doors |  |  | `unlocked`, **`locked`** |
| `0x308DD1A8` | Doors |  |  | `pinnedopen`, **`default`** |
| `0x34DEF135` | Doors |  |  | `unlocked`, **`locked`** |
| `0x357F4FCB` | Doors |  |  | `unlocked`, **`locked`** |
| `0x3FB591A2` | Doors |  |  | **`unlocked`**, `locked` |
| `0x453827F1` | Doors |  |  | `unlocked`, `0x46fd497d`, **`locked`** |
| `0x563041E3` | Doors |  |  | **`unlocked`**, `locked` |
| `0x5BD8289D` | Doors |  |  | `doors_missionactive`, **`doors_default`**, `0xcb2c28dd` |
| `0x5C418E58` | Doors |  |  | **`oceanarium_day`**, `oceanarium_night` |
| `0x5C62BFF7` | Doors |  |  | `unlocked`, **`locked`** |
| `0x60F28AB5` | Doors |  |  | **`unlocked`**, `locked` |
| `0x650BCB61` | Doors |  |  | `pinnedopen`, **`default`** |
| `0x71DAECD2` | Doors |  |  | `unlocked`, **`locked`** |
| `0x79D552E1` | Doors |  |  | **`locked`** |
| `0x830B596C` | Doors |  |  | **`0x24b068e5`**, `0xb1fa1968` |
| `0x84ED6B9D` | Doors |  |  | `unlocked`, **`locked`** |
| `0x8AA18E70` | Doors |  |  | `unlocked`, **`locked`** |
| `0x94BDAC5D` | Doors |  |  | **`unlocked`**, `locked` |
| `0x98AD9C16` | Doors |  |  | **`locked`**, `open` |
| `0x9D85E00B` | Doors |  |  | `locked`, `stealcontracts`, `drivetotown`, **`ambient`** |
| `0xA58B1992` | Doors |  |  | **`gate_open`**, `gate_closed` |
| `0xA595497A` | Doors |  |  | `0x5b006533`, **`0xb474440f`** |
| `0xAAB9FC18` | Doors |  |  | **`locked`** |
| `0xB6D4C137` | Doors |  |  | `unlocked`, **`locked`** |
| `0xBA05C629` | Doors |  |  | `island_unlocked`, **`island_locked`** |
| `0xC2346340` | Doors |  |  | `unlocked`, **`locked`** |
| `0xC40AAA72` | Doors |  |  | **`0x1175a9d1`**, `0x6bae11d1` |
| `0xCBA8C5BA` | Doors |  |  | **`unlocked`**, `locked` |
| `0xCBF47D52` | Doors |  |  | `unlocked`, **`locked`**, `0xd116eaff` |
| `0xD38DD24B` | Doors |  |  | **`unlocked`**, `locked` |
| `0xD3F211EA` | Doors |  |  | **`0x11288854`**, `exteriorunlocked`, `exteriorlocked`, `0x4fbaa757`, `0xa832fadc` |
| `0xD50DDE9C` | Doors |  |  | `unlocked`, **`locked`** |
| `0xD52E6EC2` | Doors |  |  | **`gates_unlocked`**, `gates_locked` |
| `0xDA22DA6F` | Doors |  |  | **`0x0b8ff625`**, `0xbfa8d2c8` |
| `0xDDBD1A59` | Doors |  |  | `unlocked`, **`locked`** |
| `0xDEA9E268` | Doors |  |  | `doorsredherring`, **`doorsunlocked`**, `0xe3b1e4f8`, `doorslocked` |
| `0xE7666B95` | Doors |  |  | `unlocked`, **`locked`** |
| `0xE7B0B1BB` | Doors |  |  | **`locked`**, `open` |
| `0xEB585A05` | Doors |  |  | **`off`**, `on` |
| `0xFAC05A53` | Doors |  |  | **`zoo_day`**, `zoo_night` |
| `0xFE5FEAE7` | Doors |  |  | **`unlocked`**, `locked` |
| `0x31D2E21E` | Doigt d'Or, nightclub, ground floor | Atlantic Ave, Oldby Island | 1964.6 1153.0 4.2 | **`unlocked`**, `locked` |
| `0x600F4477` | Y Hotel, ground floor | Barlow St, Oldby Island | 1968.5 1581.8 3.6 | `doorsunlocked`, **`default`**, `doorslocked` |
| `0xBF0C97A6` | Goliath Global, utility room, ground floor | Breakwater Quarry | -3749.4 -988.4 16.8 | `unlocked`, **`locked`** |
| `0x1E38A32C` | Doors | Catalan Bay | 1289.24 -581.30 5.02 | `active`, **`inactive`** |
| `0x8962860E` | People standing around | Cellerica Center, Harmony Dr | -1295.22 2678.57 9.88 | **`0x11288854`**, `0x4fbaa757`, `0xa832fadc`, `0xb221fed1` |
| `0x7803ACC5` | People standing around | Dept. Of Corrections, US-82 | -2775.08 -2897.68 11.03 | `prologue`, `prisonrelease`, `0x90b5b24a`, **`default`** |
| `0x4FDE13AF` | Parked vehicles | Frogswater | -5057.09 3652.07 35.88 | **`0x7f5fdbd1`**, `0xb923e12d` |
| `0x2F2FC00C` | People standing around | Harmony Dr, Belville | -1058.03 2681.07 10.40 | `close`, **`open`** |
| `0x05E9A0AC` | People on the phone | Island Dreams, Dolphin Dr | -2010.84 -5708.48 1.23 | **`unlocked`**, `locked` |
| `0xDFE7DAA1` | People standing around | Jason's House, Peach Palm Dr | -2355.58 -5531.04 5.99 | **`base`**, `0x7836ae12`, `ransacked`, `0x99e9f8d0`, `0xa5f77709`, `0xa6c519f2`, `0xbdf7667a`, `0xf7316f97` |
| `0xC11160BF` | People standing around | Ocean Beach | 1383.82 -155.77 1.81 | **`close`**, `open` |
| `0x1D7B444A` | Parked vehicles | Safe Hands Storage, Riverbend Rd | -4389.75 -279.90 11.97 | **`active`**, `inactive` |
| `0xF0CE841E` | Autograph Aviation, station or terminal, ground floor | VCIA | -2696.6 -78.7 3.4 | `moneypartyhard`, **`default`** |
| `0xC6BD8AA1` | People on the phone | Zenith | -843.00 -558.06 1.97 | `0x08b0b06a`, **`0x77443dd5`**, `0xbb75d9a3` |
