# Materials

What the ground, the walls and the bodies are made of: 199 materials. [GetShapeTestResultIncludingMaterial](natives/TASK/GetShapeTestResultIncludingMaterial.md) gives the hash of the name: compare it with `GetHashKey`. Read it only when the test is over and
has hit something. The place is one where the material can be found.

```lua
-- client: am I on a road?
local me = PlayerPedId()
local at = GetEntityCoords(me)
local test = StartExpensiveSynchronousShapeTestLosProbe(at, at - vector3(0.0, 0.0, 3.0), 511, me, 7)
local done, hit, point, normal, material = GetShapeTestResultIncludingMaterial(test)
if done == 2 and hit == 1 then print(material == GetHashKey('ROAD_TARMAC')) end
```

## Roads and paths

| Name | What it is | A place |
|---|---|---|
| `PATH_BRICK` | Path, brick | 2055.1 1123.4 4.1 |
| `PATH_CONCRETE` | Path, concrete | -1798.9 -1141.7 14.0 |
| `PATH_DIRT_TRACK` | Path, dirt | -1326.6 1918.0 4.6 |
| `PATH_GRAVEL` | Path, gravel | -116.7 4380.3 3.3 |
| `PATH_PAVING_STONE` | Path, paving stones | 1893.6 1145.5 4.1 |
| `PATH_SAND_TRACK` | Path, sand | -4238.1 -832.9 4.8 |
| `PATH_TARMAC` | Path, tarmac |  |
| `RAILROAD_GRAVEL` | Railway, gravel | -2171.0 933.9 2.5 |
| `RAILROAD_RAIL` | Railway, rail | -3008.4 3859.8 19.9 |
| `RAILROAD_SLEEPER` | Railway, sleeper | -2838.8 3155.6 14.4 |
| `ROAD_COBBLESTONE` | Road, cobblestones | -2587.6 -3360.1 8.4 |
| `ROAD_CONCRETE` | Road, concrete | -6765.4 4052.6 3.1 |
| `ROAD_CONCRETE_GROOVED` | Road, concrete, grooved | -2445.2 2667.4 10.1 |
| `ROAD_CONCRETE_OLD` | Road, concrete, old | -147.0 -900.6 8.9 |
| `ROAD_CONCRETE_SEAM` | Road, concrete, seam | -7919.2 4221.8 3.9 |
| `ROAD_CONCRETE_SLABS` | Road, concrete, slabs | 1442.7 470.6 3.1 |
| `ROAD_DAMAGE` | Road, damaged | -1074.1 655.8 2.9 |
| `ROAD_EXPANSION_JOINT` | Road, expansion joint | -2970.9 193.6 12.9 |
| `ROAD_GRAVEL` | Road, gravel | -1446.6 -1613.0 2.1 |
| `ROAD_GRAVEL_LOOSE` | Road, gravel, loose | -1382.9 7095.0 31.0 |
| `ROAD_METAL_HOLLOW_GENERIC` | Road, hollow metal | -2832.5 3527.7 15.3 |
| `ROAD_METAL_MANHOLE_COVER` | Road, manhole cover | -440.9 -480.9 2.1 |
| `ROAD_OIL` | Road, oil | -6640.2 217.5 6.0 |
| `ROAD_SAND_TRACK` | Road, sand | -3635.3 -1299.7 6.3 |
| `ROAD_TARMAC` | Road, tarmac | 642.0 -814.8 4.1 |
| `ROAD_TARMAC_NEW` | Road, tarmac, new | -7845.2 4808.9 5.1 |
| `ROAD_TARMAC_OLD` | Road, tarmac, old | 1219.5 -463.2 4.1 |
| `ROAD_TARMAC_RUMBLE_STRIP` | Road, tarmac, rumble strip | -2915.8 662.7 12.1 |

## Ground

| Name | What it is | A place |
|---|---|---|
| `POM_MUD` | Ground in relief, mud | -1983.5 5900.5 47.3 |
| `TERRAIN_CLAY_HARD` | Ground, clay, hard | -914.5 4263.1 16.3 |
| `TERRAIN_DIRT_COMPACT` | Ground, dirt, compact | -4766.4 2441.7 16.0 |
| `TERRAIN_DIRT_LOOSE` | Ground, dirt, loose | -3665.3 2310.1 16.9 |
| `TERRAIN_GRASS_DEAD` | Ground, grass, dead | -6591.9 5020.3 0.5 |
| `TERRAIN_GRASS_GOLF` | Ground, grass, golf | 632.0 2303.9 4.5 |
| `TERRAIN_GRASS_GOLF_FAIRWAY` | Ground, grass, golf, fairway | -590.2 5052.1 30.4 |
| `TERRAIN_GRASS_GOLF_GREEN` | Ground, grass, golf, green | 535.1 2471.2 5.9 |
| `TERRAIN_GRASS_LONG` | Ground, grass, long | -7046.5 1076.0 2.2 |
| `TERRAIN_GRASS_LUSH` | Ground, grass, lush | -5110.3 233.9 2.7 |
| `TERRAIN_GRASS_MINI_GOLF` | Ground, grass, mini golf | -283.0 3770.3 8.3 |
| `TERRAIN_GRASS_SHORT` | Ground, grass, short | -1646.3 -2950.6 4.2 |
| `TERRAIN_GRAVEL_LARGE` | Ground, gravel, large | -3967.5 7479.3 33.8 |
| `TERRAIN_GRAVEL_MEDIUM` | Ground, gravel, medium | -4616.7 -759.7 4.8 |
| `TERRAIN_GRAVEL_SMALL` | Ground, gravel, small | -3825.6 -1473.2 4.7 |
| `TERRAIN_ICE` | Ground, ice |  |
| `TERRAIN_LEAVES` | Ground, leaves | -1568.5 4674.5 17.5 |
| `TERRAIN_LEAVES_DEAD` | Ground, leaves, dead | 1041.3 -1671.3 3.5 |
| `TERRAIN_MARSH` | Ground, marsh | -5063.1 -2181.9 0.8 |
| `TERRAIN_MIXED_DIRT_GRASS` | Ground, mixed, dirt, grass | -3888.6 -4659.8 1.1 |
| `TERRAIN_MIXED_GRAVEL_DIRT` | Ground, mixed, gravel, dirt | -3897.2 -1564.3 3.1 |
| `TERRAIN_MIXED_GRAVEL_GRASS` | Ground, mixed, gravel, grass | -4947.7 -2227.7 0.7 |
| `TERRAIN_MIXED_SAND_DIRT` | Ground, mixed, sand, dirt | -1944.4 1926.1 22.4 |
| `TERRAIN_MIXED_SAND_GRASS` | Ground, mixed, sand, grass | -7450.2 2891.9 2.7 |
| `TERRAIN_MIXED_SAND_GRAVEL` | Ground, mixed, sand, gravel | -3932.2 -1214.8 5.9 |
| `TERRAIN_MIXED_SCREE_MEDIUM_DIRT` | Ground, mixed, scree, medium, dirt | -1920.7 -3653.7 0.2 |
| `TERRAIN_MIXED_SCREE_SMALL_DIRT` | Ground, mixed, scree, small, dirt | -4209.4 -4204.2 0.2 |
| `TERRAIN_MOSSY` | Ground, moss | -4122.8 -3783.6 1.1 |
| `TERRAIN_MUD_HARD` | Ground, mud, hard | -3809.1 7686.0 98.3 |
| `TERRAIN_MUD_SOFT` | Ground, mud, soft | -1477.2 4755.2 17.5 |
| `TERRAIN_MULCH_ORANGE` | Ground, mulch, orange | -1262.2 5823.8 66.5 |
| `TERRAIN_PERIPHYTON_HARD` | Ground, green slime, hard | -3859.3 -3283.8 0.6 |
| `TERRAIN_PINE_NEEDLES` | Ground, pine needles | -4028.0 -1586.0 7.1 |
| `TERRAIN_ROCK_HARD` | Ground, rock, hard | -4529.1 6103.0 272.8 |
| `TERRAIN_ROCK_MOSS` | Ground, rock, moss | -4584.8 -6839.1 0.4 |
| `TERRAIN_SAND_COMPACT` | Ground, sand, compact | -2884.3 8206.5 0.1 |
| `TERRAIN_SAND_LOOSE` | Ground, sand, loose | 575.7 6279.3 0.9 |
| `TERRAIN_SAND_WET` | Ground, sand, wet | -6514.3 -2386.4 0.1 |
| `TERRAIN_SCREE_LARGE` | Ground, scree, large | -5107.0 907.9 34.1 |
| `TERRAIN_SCREE_MEDIUM` | Ground, scree, medium | -5721.8 773.8 38.1 |
| `TERRAIN_SCREE_SMALL` | Ground, scree, small | -6987.3 5355.8 3.8 |
| `TERRAIN_SNOW_COMPACT` | Ground, snow, compact | -339.6 3747.0 9.4 |
| `TERRAIN_SOIL` | Ground, earth | -2223.7 -2638.3 2.6 |
| `TERRAIN_WOODCHIPS` | Ground, wood chips | -888.5 6677.8 4.9 |

## Ground that keeps marks, water

| Name | What it is | A place |
|---|---|---|
| `DEFORM_ALGAE` | Ground that keeps marks, algae | -1318.9 1048.3 3.3 |
| `DEFORM_ALGAE_THICK` | Ground that keeps marks, algae, thick |  |
| `DEFORM_BAGASSE` | Ground that keeps marks, sugar cane waste |  |
| `DEFORM_CLAY` | Ground that keeps marks, clay | -2347.7 2834.1 13.8 |
| `DEFORM_DIRT_COMPACT` | Ground that keeps marks, dirt, compact | -1596.5 2225.5 3.0 |
| `DEFORM_DIRT_LOOSE` | Ground that keeps marks, dirt, loose | -825.9 2553.0 9.0 |
| `DEFORM_GRAVEL` | Ground that keeps marks, gravel | -3835.6 -997.0 4.8 |
| `DEFORM_GRAVEL_LARGE` | Ground that keeps marks, gravel, large | -1351.5 -3014.5 1.6 |
| `DEFORM_GRAVEL_TRAP` | Ground that keeps marks, gravel, trap | -7282.5 2078.5 13.7 |
| `DEFORM_MUD_DRY` | Ground that keeps marks, mud, dry | -2397.7 3421.6 16.7 |
| `DEFORM_MUD_GRASS` | Ground that keeps marks, mud, grass | -1325.0 7822.2 0.5 |
| `DEFORM_MUD_STICKY` | Ground that keeps marks, mud, sticky | -3058.5 1345.0 0.5 |
| `DEFORM_MUD_WET` | Ground that keeps marks, mud, wet | -4690.4 -3795.8 -0.1 |
| `DEFORM_PERIPHYTON_SOFT` | Ground that keeps marks, green slime, soft | -3910.8 -3278.3 -0.4 |
| `DEFORM_PLASTIC_MULCH` | Ground that keeps marks, plastic mulch | -2988.8 2015.3 1.7 |
| `DEFORM_QUICKSAND` | Ground that keeps marks, quicksand | -4094.4 1610.5 1.1 |
| `DEFORM_RUBBISH` | Ground that keeps marks, rubbish | -8105.9 4245.8 14.8 |
| `DEFORM_SAND_DRY` | Ground that keeps marks, sand, dry | 2150.0 490.7 1.5 |
| `DEFORM_SAND_SHELL` | Ground that keeps marks, sand, with shells | -8873.6 718.5 -0.6 |
| `DEFORM_SAND_STICKY` | Ground that keeps marks, sand, sticky | -5955.0 -6694.4 0.1 |
| `DEFORM_SAND_WET` | Ground that keeps marks, sand, wet | -6534.1 -1801.5 2.2 |
| `DEFORM_SEAWEED` | Ground that keeps marks, seaweed | -2039.9 -4150.1 -0.5 |
| `DEFORM_SNOW` | Ground that keeps marks, snow |  |
| `DEFORM_TAR_PIT` | Ground that keeps marks, tar pit |  |
| `LIQ_WATER` | Liquid, water | -4810.1 964.8 1.5 |
| `SUBMERGED_MUD` | Under water, mud | -6843.2 3839.6 -0.9 |

## Race tracks and stunts

| Name | What it is | A place |
|---|---|---|
| `STUNT_DIRT_COMPACT` | Stunt area, dirt, compact | -3984.8 -834.2 3.0 |
| `STUNT_GRASS_LUSH` | Stunt area, grass, lush | -5444.3 2820.6 73.7 |
| `STUNT_GRASS_SHORT` | Stunt area, grass, short | -4317.2 -597.8 2.2 |
| `STUNT_MIXED_DIRT_GRASS` | Stunt area, mixed, dirt, grass | -711.9 2323.9 2.5 |
| `STUNT_SOIL` | Stunt area, earth | -2330.9 2082.4 29.4 |
| `TRACK_DIRT_COMPACT` | Race track, dirt, compact | -4154.6 -3020.5 2.5 |
| `TRACK_DIRT_LOOSE` | Race track, dirt, loose | -5444.8 3691.9 66.5 |
| `TRACK_GRASS_DEAD` | Race track, grass, dead | 714.2 -1279.8 3.7 |
| `TRACK_GRASS_LUSH` | Race track, grass, lush | -921.7 2298.4 5.6 |
| `TRACK_GRASS_SHORT` | Race track, grass, short | -901.0 4460.6 20.3 |
| `TRACK_GRAVEL_MEDIUM` | Race track, gravel, medium | -3467.0 -1227.0 7.8 |
| `TRACK_GRAVEL_SMALL` | Race track, gravel, small | -1758.3 2038.2 4.6 |
| `TRACK_LEAVES_DEAD` | Race track, leaves, dead | -2662.9 7576.7 62.6 |
| `TRACK_MIXED_DIRT_GRASS` | Race track, mixed, dirt, grass | -3637.2 8050.9 93.3 |
| `TRACK_MIXED_GRAVEL_DIRT` | Race track, mixed, gravel, dirt | -5033.3 -1181.0 35.7 |
| `TRACK_MIXED_SAND_DIRT` | Race track, mixed, sand, dirt | -4518.6 -6797.7 1.4 |
| `TRACK_MIXED_SAND_GRAVEL` | Race track, mixed, sand, gravel | -733.0 3807.2 14.9 |
| `TRACK_MUD_HARD` | Race track, mud, hard | -2031.9 2811.3 22.4 |
| `TRACK_MUD_SOFT` | Race track, mud, soft | -5307.4 -1978.3 0.1 |
| `TRACK_PINE_NEEDLES` | Race track, pine needles | -1631.8 2642.9 14.1 |
| `TRACK_ROCK_BRITTLE` | Race track, rock, crumbly | -3556.7 6088.3 262.5 |
| `TRACK_SAND_COMPACT` | Race track, sand, compact | -4572.0 -6804.2 1.7 |
| `TRACK_SAND_LOOSE` | Race track, sand, loose | -732.5 3812.5 15.1 |
| `TRACK_SOIL` | Race track, earth | -6277.5 -686.0 6.9 |

## Walls and objects

| Name | What it is | A place |
|---|---|---|
| `DISPLAY_FEATHER` | Display, feather |  |
| `GLASS_BULLETPROOF_CLEAR` | Glass, bulletproof, clear | -82.7 2265.3 8.9 |
| `GLASS_BULLETPROOF_OPAQUE` | Glass, bulletproof, opaque | -5405.8 4604.7 2.4 |
| `GLASS_CLEAR` | Glass, clear |  |
| `GLASS_OPAQUE` | Glass, opaque |  |
| `GLASS_TEMPERED_CLEAR` | Glass, tempered, clear |  |
| `GLASS_TEMPERED_OPAQUE` | Glass, tempered, opaque |  |
| `INT_CLOTH` | Interior, cloth | 2015.0 1630.0 11.8 |
| `METAL_CHAINLINK` | Metal, chain-link | -5377.3 4767.8 24.3 |
| `METAL_CORRUGATED_IRON` | Metal, corrugated iron | -3489.2 -2817.3 6.8 |
| `METAL_MANHOLE_COVER` | Metal, manhole cover | 324.2 4605.6 6.1 |
| `METAL_RAILING` | Metal, railing |  |
| `METAL_REBAR` | Metal, reinforcing bar |  |
| `METAL_SOLID_GENERIC` | Metal, solid | -6168.2 -679.0 6.7 |
| `OBJ_FABRIC_CLOTH` | Object, cloth | -6950.5 3686.5 6.1 |
| `OBJ_PLASTIC_TRANSPARENT` | Object, plastic, transparent | -2912.7 3882.0 26.2 |
| `OBJ_STONE` | Object, stone | -2879.3 -5034.9 -0.7 |
| `OBJ_TRASH` | Object, rubbish | -2612.4 514.6 2.7 |
| `OBJ_TV_SCREEN` | Object, TV screen |  |
| `STRUCT_BRICK` | Building, brick | 2089.5 1480.3 4.8 |
| `STRUCT_CONCRETE` | Building, concrete | 1639.0 -928.0 2.3 |
| `STRUCT_FIBREGLASS_TRANSPARENT` | Building, fibreglass, transparent |  |
| `VFX_METAL_SPIKES` | Effect, metal spikes |  |
| `WOOD_SOLID_GENERIC` | Wood, solid | -3978.3 1784.4 2.2 |

## Plants

| Name | What it is | A place |
|---|---|---|
| `VEG_CACTUS` | Plant, cactus |  |
| `VEG_TREE_TRUNK` | Plant, tree trunk | -1808.2 -1976.3 4.3 |
| `VEG_TREE_TRUNK_BARK` | Plant, tree trunk, bark | -4821.5 4642.1 4.2 |
| `VEG_TREE_TRUNK_PALM` | Plant, palm trunk |  |

## Vehicles

| Name | What it is | A place |
|---|---|---|
| `VEH_BODY_METAL` | Vehicle, bodywork | -6004.0 3306.6 47.9 |
| `VEH_BODY_VINYL_WINDOW` | Vehicle, plastic window |  |
| `VEH_GLASS_BULLETPROOF_CLEAR` | Vehicle, glass, bulletproof, clear |  |
| `VEH_GLASS_BULLETPROOF_OPAQUE` | Vehicle, glass, bulletproof, opaque |  |
| `VEH_GLASS_LAMINATED_CLEAR` | Vehicle, glass, laminated, clear |  |
| `VEH_GLASS_LAMINATED_OPAQUE` | Vehicle, glass, laminated, opaque |  |
| `VEH_GLASS_TEMPERED_CLEAR` | Vehicle, glass, tempered, clear |  |
| `VEH_GLASS_TEMPERED_OPAQUE` | Vehicle, glass, tempered, opaque |  |
| `VEH_WHEEL_HUB_METAL` | Vehicle, wheel hub | -6006.9 3302.9 49.5 |
| `VEH_WHEEL_TYRE` | Vehicle, tyre |  |

## Bodies

| Name | What it is | A place |
|---|---|---|
| `ANIMAL_DEFAULT` | Animal, usual | -2221.1 -2441.7 4.2 |
| `ANTLER_CENTRAL` | Antler, centre |  |
| `ANTLER_LEFT` | Antler, left |  |
| `ANTLER_RIGHT` | Antler, right |  |
| `CLAVICLE_LEFT` | Collarbone, left |  |
| `CLAVICLE_RIGHT` | Collarbone, right |  |
| `EAR_PINNA_LEFT` | Ear, left |  |
| `EAR_PINNA_RIGHT` | Ear, right |  |
| `FOOT_LEFT` | Foot, left |  |
| `FOOT_RIGHT` | Foot, right |  |
| `HAND_LEFT` | Hand, left | 99.8 -1626.3 4.0 |
| `HAND_RIGHT` | Hand, right |  |
| `HEAD` | Head |  |
| `LOWER_ARM_LEFT` | Forearm, left |  |
| `LOWER_ARM_RIGHT` | Forearm, right |  |
| `NECK` | Neck |  |
| `PELVIS` | Pelvis |  |
| `SHIN_LEFT` | Shin, left |  |
| `SHIN_RIGHT` | Shin, right |  |
| `SPINE0` | Back, 1, lower |  |
| `SPINE1` | Back, 2 |  |
| `SPINE2` | Back, 3 |  |
| `SPINE3` | Back, 4, upper |  |
| `TAIL` | Tail | -425.5 1653.6 3.0 |
| `THIGH_LEFT` | Thigh, left |  |
| `THIGH_RIGHT` | Thigh, right |  |
| `UPPER_ARM_LEFT` | Upper arm, left |  |
| `UPPER_ARM_RIGHT` | Upper arm, right |  |

## Invisible

| Name | What it is | A place |
|---|---|---|
| `DEFAULT` | Usual | 2202.3 2172.3 0.7 |
| `PHYS_BASKETBALL_HOOP_BACKBOARD` | Invisible, basketball backboard |  |
| `PHYS_BASKETBALL_HOOP_BACKBOARD_PLASTIC` | Invisible, basketball backboard, plastic |  |
| `PHYS_BLOCKER` | Invisible, barrier |  |
| `PHYS_CAR_VOID` | Invisible, inside of a car |  |
| `PHYS_DYNAMIC_COVER_BOUND` | Invisible, moving cover |  |
| `PHYS_NO_FRICTION` | Invisible, without grip |  |
| `PHYS_NO_FRICTION_ELASTICITY` | Invisible, without grip, or bounce |  |
| `PHYS_PED_CAPSULE` | Invisible, character |  |
| `PHYS_VEH_STOP_BLOCK_CONCRETE` | Invisible, stops vehicles, concrete |  |
| `PHYS_VEH_STOP_BLOCK_WOOD` | Invisible, stops vehicles, wood | -3793.0 2956.3 30.1 |
