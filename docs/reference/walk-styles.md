# Ways of moving

The 111 ways of walking and running of the game, by the name that [SetPedDesiredLocoMotionType](natives/PED/SetPedDesiredLocoMotionType.md) takes. Every man and every woman has those
marked "Everyone"; Jason and Lucia have some of their own. The speeds are in metres per second, measured in the game. Load it first: one the model does not have never loads.

```lua
-- client: I limp for ten seconds
CreateThread(function()
    local ped = PlayerPedId()
    RequestMotionTypeAsset('injured_left_leg', ped)
    while not HasMotionTypeAssetLoaded('injured_left_leg', ped) do Wait(0) end
    SetPedDesiredLocoMotionType(ped, 'injured_left_leg')
    Wait(10000)
    ClearPedDesiredLocoMotionType(ped)
end)
```

## Moods

| Name | What it is | Who has it | Walking | Running |
|---|---|---|---|---|
| `agitated` | Agitated | Everyone | 1.7 | 6.9 |
| `angry` | Angry | Everyone | 1.7 | 6.9 |
| `anxious` | Anxious | Everyone | 1.7 | 6.6 |
| `brave` | Brave | Everyone | 1.6 | 6.3 |
| `casual` | Casual | Everyone | 1.6 | 6.9 |
| `cautious` | Cautious | Everyone | 1.7 | 6.8 |
| `cocky` | Cocky | Everyone | 1.7 | 7.1 |
| `curious` | Curious | Everyone | 1.8 | 7.0 |
| `excited` | Excited | Everyone | 1.7 | 7.0 |
| `furious` | Furious | Everyone | 1.8 | 7.0 |
| `nervous` | Nervous | Everyone | 1.7 | 7.0 |
| `normal` | Normal | Everyone | 1.6 | 7.0 |
| `on_edge` | On edge | Everyone | 1.8 | 7.0 |
| `panic` | Panicking | Everyone | 1.7 | 7.0 |
| `relaxed` | Relaxed | Jason, Lucia | 1.9 | 7.2 |
| `relieved` | Relieved | Everyone | 1.7 | 7.0 |
| `scared` | Scared | Everyone | 1.5 | 7.0 |
| `sexy` | Sexy | Lucia | 1.7 | 7.0 |
| `shocked` | Shocked | Women | 1.7 | 7.0 |
| `uneasy` | Uneasy | Everyone | 1.7 | 7.0 |
| `unenthused` | Unenthused | Jason, Lucia | 1.8 | 7.2 |
| `wtf` | Stunned by what they see | Everyone | 1.7 | 7.0 |

## Drunk or on drugs

| Name | What it is | Who has it | Walking | Running |
|---|---|---|---|---|
| `angry_low_drunk` | Tipsy and angry | Everyone | 1.3 | 4.0 |
| `angry_med_drunk` | Drunk and angry | Everyone | 1.3 | 4.2 |
| `drugged` | On drugs | Jason, Lucia | 1.3 | 3.9 |
| `generic_high_drunk` | Very drunk | Everyone | 1.3 | 4.3 |
| `generic_low_drunk` | Tipsy | Everyone | 1.3 | 4.4 |
| `generic_med_drunk` | Drunk | Everyone | 1.3 | 4.3 |
| `happy_low_drunk` | Tipsy and happy | Everyone | 1.3 | 4.3 |
| `happy_med_drunk` | Drunk and happy | Everyone | 1.3 | 4.0 |
| `sleepy_low_drunk` | Tipsy and sleepy | Women | 1.3 | 4.4 |
| `sleepy_med_drunk` | Drunk and sleepy | Everyone | 1.3 | 4.1 |

## Injured

| Name | What it is | Who has it | Walking | Running |
|---|---|---|---|---|
| `dazed` | Dazed | Everyone | 1.2 | 3.6 |
| `downed` | Wounded on the ground | Everyone | 1.7 | 7.0 |
| `injured_generic` | Injured | Everyone | 1.6 | 7.0 |
| `injured_left_leg` | Limping, left leg | Everyone | 1.4 | 3.9 |
| `injured_prone` | Injured, crawling | Jason | 1.8 | 7.2 |
| `injured_right_leg` | Limping, right leg | Everyone | 1.4 | 4.0 |
| `mortally_injured_back` | Dying, hit in the back | Everyone |  |  |
| `mortally_injured_chest` | Dying, hit in the chest | Everyone |  |  |
| `mortally_injured_stomach` | Dying, hit in the stomach | Everyone |  |  |
| `on_fire` | On fire | Everyone | 1.6 | 3.2 |
| `semiconscious_gut` | Half conscious, hit in the stomach | Everyone | 1.7 | 7.0 |
| `semiconscious_head` | Half conscious, hit in the head | Everyone | 1.6 | 7.1 |
| `semiconscious_left_arm` | Half conscious, hit in the left arm | Everyone | 1.8 | 7.1 |
| `semiconscious_left_leg` | Half conscious, hit in the left leg | Everyone | 1.7 | 7.1 |
| `semiconscious_right_arm` | Half conscious, hit in the right arm | Everyone | 1.6 | 7.1 |
| `semiconscious_right_leg` | Half conscious, hit in the right leg | Everyone | 1.7 | 7.1 |
| `semiconscious_torso` | Half conscious, hit in the chest | Everyone | 1.6 | 6.8 |

## Actions

| Name | What it is | Who has it | Walking | Running |
|---|---|---|---|---|
| `arrested` | Under arrest | Everyone | 1.7 | 6.7 |
| `buddy_ready` | On the alert, with a partner | Everyone | 1.6 | 7.0 |
| `combat` | In combat | Everyone | 1.7 | 7.1 |
| `combat_suppressive` | In combat, covering fire | Everyone | 1.7 | 7.0 |
| `crouch` | Crouched | Everyone | 1.6 | 6.8 |
| `dye_pack` | Covered in dye | Everyone | 1.6 | 4.4 |
| `dye_pack_low` | Covered in dye, second version | Everyone |  |  |
| `dye_pack_upper` | Covered in dye, upper body | Everyone | 1.7 | 6.9 |
| `freefall` | Free fall | Everyone |  |  |
| `hand_holding_upper` | Holding hands, upper body | Everyone |  |  |
| `high_heels_upper` | In high heels, upper body | Lucia |  |  |
| `ifm` | Influencer | Jason, women |  |  |
| `jack_hammer` | With a jackhammer | Everyone | 1.1 | 7.1 |
| `jogger` | Jogger | Everyone | 1.7 | 6.8 |
| `longarm_2h` | Carrying a long gun | Everyone |  |  |
| `mission_nightclub` | Nightclub, as in the mission | Jason | 1.8 | 7.2 |
| `prone` | Crawling | Everyone | 1.7 | 6.9 |
| `prone_upper` | Crawling, upper body | Everyone |  |  |
| `pushing_car_back` | Pushing a car from behind | Everyone |  |  |
| `pushing_car_front` | Pushing a car from the front | Everyone |  |  |
| `pushing_vehicle` | Pushing a vehicle | Everyone | 1.9 | 2.4 |
| `ready` | On the alert | Everyone | 1.7 | 7.0 |
| `ready_upper` | On the alert, upper body | Everyone |  |  |
| `shortarm_1h` | Carrying a handgun | Everyone |  |  |
| `shortarm_2h_smg` | Carrying a submachine gun | Everyone |  |  |
| `stealth` | Sneaking | Everyone | 1.3 | 7.1 |
| `stealth_upper` | Sneaking, upper body | Everyone |  |  |

## Builds

| Name | What it is | Who has it | Walking | Running |
|---|---|---|---|---|
| `heavy` | Heavy | Everyone | 1.6 | 7.0 |
| `muscle` | Muscular | Everyone | 1.7 | 7.0 |
| `short` | Short | Everyone | 1.7 | 7.0 |
| `tall` | Tall | Everyone | 1.7 | 7.0 |
| `thin` | Thin | Everyone | 1.6 | 6.9 |

## Kinds of ground

| Name | What it is | Who has it | Walking | Running |
|---|---|---|---|---|
| `loco_step_up_upper` | Stepping up, upper body | Everyone | 1.7 | 7.0 |
| `sliding` | Sliding | Everyone | 1.3 | 2.0 |
| `stairs` | On stairs | Everyone | 1.7 | 7.0 |
| `uneven` | On uneven ground | Everyone | 1.5 | 4.0 |
| `unsteady_stationary` | On unsteady ground | Everyone | 1.7 | 7.0 |
| `wade_deep` | In deep water | Everyone | 1.7 | 7.1 |
| `wade_shallow` | In shallow water | Everyone |  |  |
| `wade_upper` | In water, upper body | Everyone |  |  |

## Animals

Tried on fourteen of them; another one may have them too.

| Name | What it is | Seen on |
|---|---|---|
| `agitated` | Agitated | Holstein Bull |
| `air` | In the air | Mutated American Herring Gull |
| `alerted` | Alert | Adult American Alligator, American Shorthair, Cubalaya Hen, Mutated American Herring Gull, Northern Coyote, Whitetail Buck |
| `charging` | Charging | American Yorkshire Pig, Wild Boar |
| `defensive` | On the defensive | Northern Coyote |
| `downed` | Wounded on the ground | American Quarter Horse, American Yorkshire Pig, Boxer, Holstein Bull, Leonida Bobcat, Northern Coyote, Whitetail Buck, Wild Boar |
| `drying` | Shaking dry | Northern Coyote |
| `getup` | Getting up | Adult American Alligator, Adult Green Iguana, American Quarter Horse, American Shorthair, American Yorkshire Pig, Boxer, Cubalaya Hen, Holstein Bull, Leonida Bobcat, Northern Coyote, Northern Raccoon, Whitetail Buck, Wild Boar |
| `happy` | Happy | Boxer, Northern Coyote |
| `injured` | Injured | American Quarter Horse, American Yorkshire Pig, Boxer, Holstein Bull, Leonida Bobcat, Northern Coyote, Whitetail Buck, Wild Boar |
| `land` | On the ground | Cubalaya Hen, Mutated American Herring Gull |
| `lying` | Lying down | Adult American Alligator |
| `normal` | Normal | Adult Green Iguana, American Quarter Horse, American Shorthair, American Yorkshire Pig, Boxer, Holstein Bull, Leonida Bobcat, Northern Coyote, Northern Raccoon, Whitetail Buck, Wild Boar |
| `offensive` | Attacking | Adult American Alligator, Northern Coyote |
| `pooping` | Pooping | American Yorkshire Pig, Wild Boar |
| `sad` | Sad | Boxer |
| `sit` | Sitting | American Shorthair, Northern Coyote |
| `sniff` | Sniffing | Northern Coyote |
| `standing` | Standing | Adult American Alligator |
| `surface` | Swimming at the surface | Adult American Alligator, Adult Green Iguana, American Quarter Horse, American Shorthair, American Yorkshire Pig, Leonida Bobcat, Mutated American Herring Gull, Northern Coyote, Northern Raccoon, Whitetail Buck, Wild Boar |
| `surface_offensive` | Attacking at the surface | Adult American Alligator |
| `surface_rest` | Resting on the water | Mutated American Herring Gull |
| `underwater` | Under water | Leonida Manatee, Tiger Shark |
| `wading` | Wading | American Quarter Horse |
| `writhe` | Writhing in pain | American Quarter Horse, American Yorkshire Pig, Holstein Bull, Leonida Bobcat, Northern Coyote, Whitetail Buck, Wild Boar |
