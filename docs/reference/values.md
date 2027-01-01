# Values for functions

The 1,209 values that some functions choose from: how a character fights, what it is afraid of, the crimes the police notices, the look of a point on the map. They come from the tables of the game, so it really has them,
but they have not all been tried one by one. These functions say nothing when a value is unknown to the game. One without a known name goes by its number.

## Motion states

For [ForcePedMotionState](natives/PED/ForcePedMotionState.md).

```lua
ForcePedMotionState(PlayerPedId(), 'MOTIONSTATE_CROUCH_JOG', 0)
```

| Value | What it is |
|---|---|
| `MOTIONSTATE_CROUCH_JOG` | Crouched, jogging |
| `MOTIONSTATE_CROUCH_RUN` | Crouched, running |
| `MOTIONSTATE_CROUCH_JOGSTART` | Crouched, starting to jog |
| `MOTIONSTATE_CROUCH_RUNSTART` | Crouched, starting to run |
| `MOTIONSTATE_CROUCH_WALKSTART` | Crouched, starting to walk |
| `MOTIONSTATE_CROUCH_IDLE` | Crouched, still |
| `MOTIONSTATE_CROUCH_JOGSTOP` | Crouched, stopping after a jog |
| `MOTIONSTATE_CROUCH_RUNSTOP` | Crouched, stopping after a run |
| `MOTIONSTATE_CROUCH_WALKSTOP` | Crouched, stopping after a walk |
| `MOTIONSTATE_CROUCH_WALK` | Crouched, walking |
| `MOTIONSTATE_INVEHICLE` | In a vehicle |
| `MOTIONSTATE_PRONE_JOG` | Lying flat, jogging |
| `MOTIONSTATE_PRONE_RUN` | Lying flat, running |
| `MOTIONSTATE_PRONE_JOGSTART` | Lying flat, starting to jog |
| `MOTIONSTATE_PRONE_RUNSTART` | Lying flat, starting to run |
| `MOTIONSTATE_PRONE_WALKSTART` | Lying flat, starting to walk |
| `MOTIONSTATE_PRONE_IDLE` | Lying flat, still |
| `MOTIONSTATE_PRONE_JOGSTOP` | Lying flat, stopping after a jog |
| `MOTIONSTATE_PRONE_RUNSTOP` | Lying flat, stopping after a run |
| `MOTIONSTATE_PRONE_WALKSTOP` | Lying flat, stopping after a walk |
| `MOTIONSTATE_PRONE_WALK` | Lying flat, walking |
| `MOTIONSTATE_NONE` | No state |
| `MOTIONSTATE_ONMOUNT` | On a mount |
| `MOTIONSTATE_JOG` | On foot, jogging |
| `MOTIONSTATE_RUN` | On foot, running |
| `MOTIONSTATE_SPRINT` | On foot, sprinting |
| `MOTIONSTATE_JOGSTART` | On foot, starting to jog |
| `MOTIONSTATE_RUNSTART` | On foot, starting to run |
| `MOTIONSTATE_SPRINTSTART` | On foot, starting to sprint |
| `MOTIONSTATE_WALKSTART` | On foot, starting to walk |
| `MOTIONSTATE_IDLE` | On foot, still |
| `MOTIONSTATE_JOGSTOP` | On foot, stopping after a jog |
| `MOTIONSTATE_RUNSTOP` | On foot, stopping after a run |
| `MOTIONSTATE_SPRINTSTOP` | On foot, stopping after a sprint |
| `MOTIONSTATE_WALKSTOP` | On foot, stopping after a walk |
| `MOTIONSTATE_WALK` | On foot, walking |
| `MOTIONSTATE_ACTIONCROUCH_JOG` | Ready to fight, crouched, jogging |
| `MOTIONSTATE_ACTIONCROUCH_RUN` | Ready to fight, crouched, running |
| `MOTIONSTATE_ACTIONCROUCH_JOGSTART` | Ready to fight, crouched, starting to jog |
| `MOTIONSTATE_ACTIONCROUCH_RUNSTART` | Ready to fight, crouched, starting to run |
| `MOTIONSTATE_ACTIONCROUCH_WALKSTART` | Ready to fight, crouched, starting to walk |
| `MOTIONSTATE_ACTIONCROUCH_IDLE` | Ready to fight, crouched, still |
| `MOTIONSTATE_ACTIONCROUCH_JOGSTOP` | Ready to fight, crouched, stopping after a jog |
| `MOTIONSTATE_ACTIONCROUCH_RUNSTOP` | Ready to fight, crouched, stopping after a run |
| `MOTIONSTATE_ACTIONCROUCH_WALKSTOP` | Ready to fight, crouched, stopping after a walk |
| `MOTIONSTATE_ACTIONCROUCH_WALK` | Ready to fight, crouched, walking |
| `MOTIONSTATE_ACTIONMODE_JOG` | Ready to fight, jogging |
| `MOTIONSTATE_ACTIONMODE_RUN` | Ready to fight, running |
| `MOTIONSTATE_ACTIONMODE_JOGSTART` | Ready to fight, starting to jog |
| `MOTIONSTATE_ACTIONMODE_RUNSTART` | Ready to fight, starting to run |
| `MOTIONSTATE_ACTIONMODE_WALKSTART` | Ready to fight, starting to walk |
| `MOTIONSTATE_ACTIONMODE_IDLE` | Ready to fight, still |
| `MOTIONSTATE_ACTIONMODE_JOGSTOP` | Ready to fight, stopping after a jog |
| `MOTIONSTATE_ACTIONMODE_RUNSTOP` | Ready to fight, stopping after a run |
| `MOTIONSTATE_ACTIONMODE_WALKSTOP` | Ready to fight, stopping after a walk |
| `MOTIONSTATE_ACTIONMODE_WALK` | Ready to fight, walking |
| `MOTIONSTATE_STRAFING` | Sidestepping |
| `MOTIONSTATE_SWIMMING_TREADWATER` | Swimming, treading water |
| `MOTIONSTATE_DIVING_IDLE` | Under water, still |
| `MOTIONSTATE_DIVING_SWIM` | Under water, swimming |
| `0x0c0d91a4` | Unknown state |
| `0x0ec17e58` | Unknown state |
| `0x1d9ac84f` | Unknown state |
| `0x2514c8f0` | Unknown state |
| `0x535e6a5e` | Unknown state |
| `0x6a75668e` | Unknown state |
| `0x98cd1ea7` | Unknown state |
| `0xabc9ce74` | Unknown state |
| `0xb283e4e4` | Unknown state |
| `0xcb033dbf` | Unknown state |
| `0xe9576e31` | Unknown state |

## Ways of shooting

For [SetPedFiringPattern](natives/PED/SetPedFiringPattern.md).

```lua
SetPedFiringPattern(ped, 'FIRING_PATTERN_AGGRO_BURST')
```

| Value | What it is |
|---|---|
| `FIRING_PATTERN_AGGRO_BURST` | Aggro burst |
| `FIRING_PATTERN_ANIM_DRIVEN` | Anim driven |
| `AUTO_MULTI_BURST` | Auto multi burst |
| `FIRING_PATTERN_BUDDY_BURST_FIRE_PISTOL` | Buddy burst fire pistol |
| `FIRING_PATTERN_BUDDY_THREE_SHOT_BURST` | Buddy three shot burst |
| `FIRING_PATTERN_BURST_FIRE` | Burst fire |
| `FIRING_PATTERN_BURST_FIRE_DRIVEBY` | Burst fire driveby |
| `FIRING_PATTERN_BURST_FIRE_HELI` | Burst fire heli |
| `FIRING_PATTERN_BURST_FIRE_IN_COVER` | Burst fire in cover |
| `BURST_FIRE_LONGARM_AGGRO` | Burst fire longarm aggro |
| `FIRING_PATTERN_BURST_FIRE_MG` | Burst fire mg |
| `FIRING_PATTERN_BURST_FIRE_PISTOL` | Burst fire pistol |
| `BURST_FIRE_PISTOL_AGGRO` | Burst fire pistol aggro |
| `FIRING_PATTERN_BURST_FIRE_PUMPSHOTGUN` | Burst fire pumpshotgun |
| `FIRING_PATTERN_BURST_FIRE_RIFLE_SINGLE_SHOT` | Burst fire rifle single shot |
| `FIRING_PATTERN_BURST_FIRE_RIFLE_THREE_SHOT_BURST` | Burst fire rifle three shot burst |
| `FIRING_PATTERN_BURST_FIRE_SMG` | Burst fire smg |
| `FIRING_PATTERN_BURST_SINGLE_SHOT` | Burst single shot |
| `FIRING_PATTERN_DELAY_FIRE_BY_ONE_SEC` | Delay fire by one sec |
| `FIRING_PATTERN_DUEL` | Duel |
| `FIRING_PATTERN_EX_CONFEDERATES` | Ex confederates |
| `FIRING_PATTERN_EX_CONFEDERATES_COMBAT` | Ex confederates combat |
| `FIRING_PATTERN_EXTRA_SLOW_SHOT` | Extra slow shot |
| `FIRING_PATTERN_FROM_GROUND` | From ground |
| `FIRING_PATTERN_FULL_AUTO` | Full auto |
| `FULL_AUTO_ENTIRE_CLIP` | Full auto entire clip |
| `FIRING_PATTERN_FULL_AUTO_LONGARM` | Full auto longarm |
| `FIRING_PATTERN_FULL_AUTO_OVERRIDE` | Full auto override |
| `FIRING_PATTERN_FULL_AUTO_RIFLE` | Full auto rifle |
| `FIRING_PATTERN_FULL_AUTO_SHORTARM` | Full auto shortarm |
| `FIRING_PATTERN_FULL_AUTO_TURRET` | Full auto turret |
| `GANG_AUTOMATIC_BURST_FIRE` | Gang automatic burst fire |
| `GANG_AUTOMATIC_BURST_FIRE_SUPPRESSED` | Gang automatic burst fire suppressed |
| `GANG_BURST_FIRE` | Gang burst fire |
| `GANG_LONGARM_BURST_FIRE` | Gang longarm burst fire |
| `GANG_LONGARM_BURST_FIRE_SUPPRESSED` | Gang longarm burst fire suppressed |
| `GANG_SHORTARM_BURST_FIRE` | Gang shortarm burst fire |
| `GANG_SHORTARM_BURST_FIRE_SUPPRESSED` | Gang shortarm burst fire suppressed |
| `INJURED_LONGARM_BURST_FIRE` | Injured longarm burst fire |
| `INJURED_SHORTARM_BURST_FIRE` | Injured shortarm burst fire |
| `LAW_AUTOMATIC_BURST_FIRE` | Law automatic burst fire |
| `LAW_AUTOMATIC_BURST_FIRE_SUPPRESSED` | Law automatic burst fire suppressed |
| `LAW_BEAT_BURST_FIRE` | Law beat burst fire |
| `LAW_LONGARM_BURST_FIRE` | Law longarm burst fire |
| `LAW_LONGARM_BURST_FIRE_AUTOMATIC` | Law longarm burst fire automatic |
| `LAW_LONGARM_BURST_FIRE_SUPPRESSED` | Law longarm burst fire suppressed |
| `LAW_NOOSE_BURST_FIRE` | Law noose burst fire |
| `LAW_NOOSE_BURST_FIRE_HELI` | Law noose burst fire heli |
| `LAW_NOOSE_BURST_FIRE_HIGH_INTENSITY` | Law noose burst fire high intensity |
| `LAW_SHORTARM_BURST_FIRE` | Law shortarm burst fire |
| `LAW_SHORTARM_BURST_FIRE_SUPPRESSED` | Law shortarm burst fire suppressed |
| `LAW_TACTICAL_BURST_FIRE` | Law tactical burst fire |
| `LONG_AUTOMATIC_BURSTS_3_5` | Long automatic bursts 3 5 |
| `MULTI` | Multi |
| `FIRING_PATTERN_POST_PURSUIT_LONGARM` | Post pursuit longarm |
| `FIRING_PATTERN_POST_PURSUIT_SHORTARM` | Post pursuit shortarm |
| `FIRING_PATTERN_PURSUIT_LONGARM` | Pursuit longarm |
| `FIRING_PATTERN_PURSUIT_SHORTARM` | Pursuit shortarm |
| `FIRING_PATTERN_SWAT_FULL_AUTO_LONGARM` | SWAT, full auto, long gun |
| `SEMI_AUTO_MULTI_BURST` | Semi auto multi burst |
| `FIRING_PATTERN_SET_AGGRESSIVE` | Set aggressive |
| `FIRING_PATTERN_SET_DEFAULT` | Set default |
| `FIRING_PATTERN_SET_PASSIVE` | Set passive |
| `FIRING_PATTERN_SINGLE_SHOT` | Single shot |
| `FIRING_PATTERN_SLOW_SHOT` | Slow shot |
| `FIRING_PATTERN_SLOW_SHOT_IN_COVER` | Slow shot in cover |
| `FIRING_PATTERN_STUN_GUN_SHOOTING` | Stun gun shooting |
| `FIRING_PATTERN_TACTICAL_FULL_AUTO_LONGARM` | Tactical full auto longarm |
| `TIMELINE` | Timeline |
| `TIMELINE_BLINDFIRE` | Timeline blindfire |
| `TIMELINE_BURST` | Timeline burst |
| `TIMELINE_CIVILIAN_FIRING_PATTERN` | Timeline civilian firing pattern |
| `TIMELINE_LONGARM_RUN_BLINDFIRE_FIRING_PATTERN` | Timeline longarm run blindfire firing pattern |
| `TIMELINE_SHORTARM_RUN_BLINDFIRE_FIRING_PATTERN` | Timeline shortarm run blindfire firing pattern |
| `TIMELINE_SLOW_BURST_FIRE` | Timeline slow burst fire |
| `TIMELINE_SLOW_TWO_SHOTS` | Timeline slow two shots |

## Moods

For [PedEmotionalPresetLocoMotion](natives/PED/PedEmotionalPresetLocoMotion.md).

```lua
RequestPedEmotionalPreset(ped, 'default_agitated')
while not HasPedEmotionalPresetLoaded(ped, 'default_agitated') do Wait(0) end
PedEmotionalPresetLocoMotion(ped, 'default_agitated', 0, 10000)
```

| Value | What it is |
|---|---|
| `default_agitated` | Agitated |
| `agitated` | Agitated, other version |
| `default_angry` | Angry |
| `default_brave` | Brave |
| `default_cautious` | Cautious |
| `default_curious` | Curious |
| `default_excited` | Excited |
| `default_exhausted` | Exhausted |
| `default_furious` | Furious |
| `default_nervous` | Nervous |
| `default_panic` | Panicking |
| `default_sad` | Sad |
| `default_scared` | Scared |
| `scared` | Scared, other version |
| `default_shocked` | Shocked |
| `default_tired` | Tired |
| `0x028ac852` | Unknown mood |
| `0x059745a3` | Unknown mood |
| `0x0878882f` | Unknown mood |
| `0x0b4139e1` | Unknown mood |
| `0x0ec080b4` | Unknown mood |
| `0x1824d3d8` | Unknown mood |
| `0x19c7f482` | Unknown mood |
| `0x3d296b91` | Unknown mood |
| `0x40b8ad0e` | Unknown mood |
| `0x441cff7b` | Unknown mood |
| `0x470c320d` | Unknown mood |
| `0x4acbe627` | Unknown mood |
| `0x502ba9e6` | Unknown mood |
| `0x5bbfbb05` | Unknown mood |
| `0x5e95a4ef` | Unknown mood |
| `0x63efccdd` | Unknown mood |
| `0x6411b6dc` | Unknown mood |
| `0x689f9161` | Unknown mood |
| `0x69ec8fc9` | Unknown mood |
| `0x6c32c10e` | Unknown mood |
| `0x6e7a5cb7` | Unknown mood |
| `0x6fc7f387` | Unknown mood |
| `0x76c31ac2` | Unknown mood |
| `0x7fed21f1` | Unknown mood |
| `0x8124aefa` | Unknown mood |
| `0x823a2fd5` | Unknown mood |
| `0x8ec1b4d8` | Unknown mood |
| `0x9353055c` | Unknown mood |
| `0x939cd907` | Unknown mood |
| `0x9aae26f6` | Unknown mood |
| `0x9d81fedb` | Unknown mood |
| `0xa16a51d0` | Unknown mood |
| `0xaa4dd298` | Unknown mood |
| `0xb6b86a2f` | Unknown mood |
| `0xb8ccd2b5` | Unknown mood |
| `0xb9077603` | Unknown mood |
| `0xb92ad11b` | Unknown mood |
| `0xbde712a2` | Unknown mood |
| `0xbff5d01d` | Unknown mood |
| `0xc3e47520` | Unknown mood |
| `0xd79d18f3` | Unknown mood |
| `0xd7b5370a` | Unknown mood |
| `0xd99d55f3` | Unknown mood |
| `0xda535903` | Unknown mood |
| `0xf360fb43` | Unknown mood |
| `0xfd81e3c2` | Unknown mood |

## Personalities

For [SetPedPersonality](natives/PED/SetPedPersonality.md).

```lua
SetPedPersonality(ped, 'gang_3amclub')
```

| Value | What it is |
|---|---|
| `gang_3amclub` | 3 AM Club gang |
| `biker` | Biker |
| `BODY_BUILDER` | Bodybuilder |
| `gym_bro` | Bodybuilder |
| `Bouncer` | Bouncer |
| `GANG_CASHCITY` | Cash City gang |
| `chicken` | Chicken |
| `coastguard` | Coastguard |
| `Construction` | Construction worker |
| `convince_legends_ped` | Convince Legends mission |
| `Criminal` | Criminal |
| `corpse` | Dead body |
| `dirty_cop` | Dirty cop |
| `gang_fap` | FAP gang |
| `gang_finalchapter` | Final Chapter gang |
| `gang_guardia` | Guardia gang |
| `player_jason` | Jason |
| `JELLYFISH` | Jellyfish |
| `gang_kingfishers` | Kingfishers gang |
| `gang_koltandassoc` | Kolt and associates |
| `gang_polillanegra` | La Polilla Negra gang |
| `player_lucia` | Lucia |
| `gang_m7mara` | M7 Mara gang |
| `gang_mafia` | Mafia |
| `military` | Military |
| `noose` | NOOSE |
| `GEN_POP` | Ordinary people |
| `gang_ptt` | PTT gang |
| `Fishing` | People fishing |
| `gang_san4san` | San 4 San gang |
| `Service` | Service workers |
| `shark` | Shark |
| `Tourist` | Tourist |
| `STANDARD_ALLIGATOR` | Usual alligator |
| `STANDARD_ANIMAL` | Usual animal |
| `standard_bird` | Usual bird |
| `STANDARD_DOG` | Usual dog |
| `STANDARD_HORSE` | Usual horse |
| `standard_ped` | Usual passer-by |
| `0x20a90f50` | Aggressive, fights like "Aggressive passer-by, average fighter" |
| `0x3562d5b5` | Aggressive, fights like "Aggressive passer-by, average fighter" |
| `0x4742d2c4` | Aggressive, fights like "Aggressive passer-by, average fighter" |
| `0xe9244112` | Aggressive, fights like "Aggressive passer-by, average fighter" |
| `0x66c3e3cf` | Aggressive, fights like "Aggressive passer-by, average fighter", Pool shark's |
| `0x1b6bb0d5` | Aggressive, fights like "Aggressive passer-by, strong fighter" |
| `0x5ac06731` | Aggressive, fights like "Aggressive passer-by, strong fighter" |
| `0xb15d6450` | Aggressive, fights like "Aggressive passer-by, strong fighter" |
| `0xd1c99cae` | Aggressive, fights like "Aggressive passer-by, weak fighter" |
| `0x026cd426` | Aggressive, fights like "Aggressive passer-by" |
| `0x0396bfef` | Aggressive, fights like "Aggressive passer-by" |
| `0x155b36bf` | Aggressive, fights like "Aggressive passer-by" |
| `0x25174a10` | Aggressive, fights like "Aggressive passer-by" |
| `0x27872a54` | Aggressive, fights like "Aggressive passer-by" |
| `0x2ae7e60a` | Aggressive, fights like "Aggressive passer-by" |
| `0x314d8e88` | Aggressive, fights like "Aggressive passer-by" |
| `0x394e9fd7` | Aggressive, fights like "Aggressive passer-by" |
| `0x3edd3b17` | Aggressive, fights like "Aggressive passer-by" |
| `0x40f1aa09` | Aggressive, fights like "Aggressive passer-by" |
| `0x43fcfc17` | Aggressive, fights like "Aggressive passer-by" |
| `0x48ae5213` | Aggressive, fights like "Aggressive passer-by" |
| `0x4cb13df7` | Aggressive, fights like "Aggressive passer-by" |
| `0x54b38316` | Aggressive, fights like "Aggressive passer-by" |
| `0x5666611a` | Aggressive, fights like "Aggressive passer-by" |
| `0x5e230689` | Aggressive, fights like "Aggressive passer-by" |
| `0x63443de9` | Aggressive, fights like "Aggressive passer-by" |
| `0x6b5710da` | Aggressive, fights like "Aggressive passer-by" |
| `0x74206131` | Aggressive, fights like "Aggressive passer-by" |
| `0x7702f409` | Aggressive, fights like "Aggressive passer-by" |
| `0x78ac9534` | Aggressive, fights like "Aggressive passer-by" |
| `0x7a70c86e` | Aggressive, fights like "Aggressive passer-by" |
| `0x83e35bcf` | Aggressive, fights like "Aggressive passer-by" |
| `0x94084e7e` | Aggressive, fights like "Aggressive passer-by" |
| `0x9c510638` | Aggressive, fights like "Aggressive passer-by" |
| `0xa08cad2d` | Aggressive, fights like "Aggressive passer-by" |
| `0xa3b16ffe` | Aggressive, fights like "Aggressive passer-by" |
| `0xaedee560` | Aggressive, fights like "Aggressive passer-by" |
| `0xafa8d089` | Aggressive, fights like "Aggressive passer-by" |
| `0xb0e350e8` | Aggressive, fights like "Aggressive passer-by" |
| `0xb3f2df2c` | Aggressive, fights like "Aggressive passer-by" |
| `0xb477f162` | Aggressive, fights like "Aggressive passer-by" |
| `0xb4888d4e` | Aggressive, fights like "Aggressive passer-by" |
| `0xb91c52f7` | Aggressive, fights like "Aggressive passer-by" |
| `0xc8305a34` | Aggressive, fights like "Aggressive passer-by" |
| `0xc856e82b` | Aggressive, fights like "Aggressive passer-by" |
| `0xd5e34883` | Aggressive, fights like "Aggressive passer-by" |
| `0xd9972b90` | Aggressive, fights like "Aggressive passer-by" |
| `0xddace76f` | Aggressive, fights like "Aggressive passer-by" |
| `0xe0009524` | Aggressive, fights like "Aggressive passer-by" |
| `0xe2a555fc` | Aggressive, fights like "Aggressive passer-by" |
| `0xc325170f` | Aggressive, fights like "Aggressive passer-by", Andy's |
| `0x2eba07e6` | Aggressive, fights like "Aggressive passer-by", At the cash machine's |
| `0x53348fdf` | Aggressive, fights like "Aggressive passer-by", Boobie's |
| `0xe11510bf` | Aggressive, fights like "Aggressive passer-by", Cordite Brown's |
| `0xce3cd974` | Aggressive, fights like "Aggressive passer-by", DJ TipDollaz's |
| `0x182155fc` | Aggressive, fights like "Aggressive passer-by", Hammer Lady's |
| `0xc94b8606` | Aggressive, fights like "Aggressive passer-by", Squats at the gym's |
| `0x36d051ed` | Aggressive, fights like "Aggressive passer-by", Street scene's |
| `0x6498c116` | Aggressive, fights like "Aggressive passer-by", Street scene's |
| `0x491dfbd4` | Aggressive, fights like "Army" |
| `0xdec9d4d1` | Aggressive, fights like "Army", Kevin Kueh's |
| `0xbbedadc5` | Aggressive, fights like "Army", Liz Jackson's |
| `0x3f56a187` | Aggressive, fights like "Army", Vinny Capsik's |
| `0x9af43706` | Aggressive, fights like "Bodybuilder", Francisco Delgado's |
| `0x8b02bfe5` | Aggressive, fights like "Bodybuilder", Kordell Grant's |
| `0x9e50a4a8` | Aggressive, fights like "Bodybuilder", Nate's |
| `0x18a19757` | Aggressive, fights like "Bouncer" |
| `0x809e5461` | Aggressive, fights like "Criminal" |
| `0x85d5b61a` | Aggressive, fights like "Criminal" |
| `0xccafe535` | Aggressive, fights like "Criminal" |
| `0x97e95706` | Aggressive, fights like "FAP" |
| `0x7b4502d5` | Aggressive, fights like "Gang, Final Chapter" |
| `0x03e053ab` | Aggressive, fights like "Gang, average" |
| `0x27e21e2d` | Aggressive, fights like "Gang, strong" |
| `0x142f7535` | Aggressive, fights like "Gang, usual" |
| `0x4f2f64a0` | Aggressive, fights like "Gang, usual" |
| `0x8890e9db` | Aggressive, fights like "Gang, usual" |
| `0x8cc1b429` | Aggressive, fights like "Gang, usual" |
| `0x952376ce` | Aggressive, fights like "Gang, usual" |
| `0x98c087bf` | Aggressive, fights like "Gang, usual" |
| `0xa57fad17` | Aggressive, fights like "Gang, usual" |
| `0xe1124b3a` | Aggressive, fights like "Gang, usual" |
| `0xfa23db81` | Aggressive, fights like "Gang, usual" |
| `0xb07f67e5` | Aggressive, fights like "Gang, weak" |
| `0x1c609880` | Aggressive, fights like "Guard, amateur" |
| `0xa238978b` | Aggressive, fights like "Guard, amateur" |
| `0x24cd26af` | Aggressive, fights like "Guard, professional" |
| `0xd175bdfb` | Aggressive, fights like "Guard, professional" |
| `0xe68f2312` | Aggressive, fights like "Guard, tactical", "Buddy...?"'s |
| `0xe09d9a5c` | Aggressive, fights like "Guardia" |
| `0xb5c8aee5` | Aggressive, fights like "Guard" |
| `0x1fe4d6ce` | Aggressive, fights like "Hothead, strong" |
| `0x6d4c6224` | Aggressive, fights like "Hothead, strong" |
| `0x755af29e` | Aggressive, fights like "Hothead, strong" |
| `0x8ba1ff3a` | Aggressive, fights like "Hothead, strong" |
| `0x8e04254d` | Aggressive, fights like "Hothead, strong" |
| `0xa0f1040e` | Aggressive, fights like "Hothead, strong" |
| `0xce299000` | Aggressive, fights like "Hothead, strong" |
| `0xd7d94b8e` | Aggressive, fights like "Hothead, strong" |
| `0x4ff207f0` | Aggressive, fights like "Hothead, strong", Kyle as a monster's |
| `0x05fd8459` | Aggressive, fights like "Hothead, untrained" |
| `0x094e9938` | Aggressive, fights like "Hothead, untrained" |
| `0x4174db30` | Aggressive, fights like "Hothead, untrained" |
| `0x75ae91f2` | Aggressive, fights like "Hothead, untrained" |
| `0xb02b3947` | Aggressive, fights like "Hothead, untrained" |
| `0xbc67bd4a` | Aggressive, fights like "Hothead, untrained" |
| `0xcdc3d712` | Aggressive, fights like "Hothead, untrained" |
| `0x9c498375` | Aggressive, fights like "Hothead, untrained", Joey Rackett's |
| `0x449ecea3` | Aggressive, fights like "Kingfishers" |
| `0xa5b225a6` | Aggressive, fights like "Kingfishers" |
| `0x522c0585` | Aggressive, fights like "Kolt and Associates", Random encounter's |
| `0x3bf82aee` | Aggressive, fights like "M7 Mara" |
| `0xe5e59944` | Aggressive, fights like "PTT", Shop robbery's |
| `0x08755292` | Aggressive, fights like "Polilla Negra" |
| `0x7bf2af21` | Aggressive, fights like "San4San", Ambush out of a vehicle's |
| `0x1889e64b` | Aggressive, fights like "Shady character" |
| `0x5d1a38f7` | Aggressive, fights like "Shady character" |
| `0xec25ff79` | Aggressive, fights like "Shady character" |
| `0x4f58f1dd` | Aggressive, fights like "Shady character", "Thrillbillies"'s |
| `0x0829e9e4` | Aggressive, fights like "Shover" |
| `0x0e4e9465` | Aggressive, fights like "Shover" |
| `0x39780cfb` | Aggressive, fights like "Shover" |
| `0x5abf4613` | Aggressive, fights like "Shover" |
| `0x7de824f5` | Aggressive, fights like "Shover" |
| `0x90b9635f` | Aggressive, fights like "Shover" |
| `0xa28b7727` | Aggressive, fights like "Shover" |
| `0xb25e8efd` | Aggressive, fights like "Shover" |
| `0xfc6d0b74` | Aggressive, fights like "Shover" |
| `0x92096e34` | Aggressive, fights like "Shover", Drunk looking for a fight's |
| `0xb852f94d` | Aggressive, fights like "Shover", Jermaine Dukes's |
| `0xe4473648` | Aggressive, fights like "Shover", Pricilla's |
| `0xfd8dea5d` | Aggressive, fights like "Shover", Wax's |
| `0xe8114a52` | Aggressive, fights like "Trigger-happy shopkeeper" |
| `0x41c1b6d8` | Aggressive, fights like "Usual" |
| `0x2ad600b4` | Artists and hipsters |
| `0x4d9c3af9` | Bar and outdoor staff |
| `0xf0bc9566` | Bohemian entrepreneurs |
| `0x120dcaea` | City rednecks |
| `0xb1f454a4` | Costumed fighters |
| `0x08dba0f8` | DJs |
| `0xc254e0af` | Dancers |
| `0x096391f3` | Dog, fights like "Animal" |
| `0x1c7fd128` | Dog, fights like "Animal" |
| `0x2670b9e4` | Dog, fights like "Animal" |
| `0x69a93b22` | Dog, fights like "Animal" |
| `0x7ef21838` | Dog, fights like "Animal" |
| `0xae257f33` | Dog, fights like "Animal" |
| `0xcbeac6ef` | Dog, fights like "Animal" |
| `0xd1c62278` | Dog, fights like "Animal" |
| `0x6df3a263` | Drug addicts |
| `0x671a40a7` | Executives |
| `0xf6751ef9` | Fashionable people |
| `0x1b8e6286` | Firefighters |
| `0x0eb7b412` | Glamorous tourists |
| `0x20d652b8` | High rollers |
| `0x766d350e` | Homeless people |
| `0x07c73408` | Horse, fights like "Animal" |
| `0x7ea26372` | Inmates |
| `0xc2bf5be2` | Meth addicts |
| `0xf31dc77c` | Motocross riders |
| `0x3d523aec` | Mud park party-goers |
| `0xea0b2b34` | Paramedics |
| `0x6ca5fec4` | People in discoveries and puzzles |
| `0xfcf1e305` | People on a night out |
| `0xdc04422b` | Petty criminals |
| `0x2b161c68` | Player, fights like "Jason, played by the game", Jason's |
| `0x5cf82c83` | Player, fights like "Jason" |
| `0xff31a8c6` | Player, fights like "Lucia, played by the game", Lucia's |
| `0x94700fd3` | Player, fights like "Lucia", Arcade game's |
| `0x1c6c4d26` | Player, fights like "The player" |
| `0x48c58e62` | Player, fights like "The player" |
| `0x57b170a9` | Player, fights like "The player" |
| `0x92b86c1c` | Player, fights like "The player" |
| `0xde5ec5da` | Player, fights like "The player" |
| `0x78e6a0b7` | Police, fights like "Dirty cop" |
| `0x491e75b3` | Police, fights like "Police on patrol, out of shape" |
| `0x0ac3a7be` | Police, fights like "Police on patrol" |
| `0x768cde1b` | Police, fights like "Police" |
| `0x94d5b205` | Police, fights like "Police" |
| `0xa4af7c32` | Police, fights like "Police" |
| `0xa455a0f1` | Police, fights like "SWAT" |
| `0x0bed3868` | Police, fights like "Tactical police" |
| `0x4fe4c69b` | Ride drivers |
| `0x099df089` | Shop staff |
| `0x6844780a` | Sporty people |
| `0xc74e267b` | Story characters |
| `0x0b1b6f81` | Story extras |
| `0x5c1b4355` | Sugar babies |
| `0x1dc53df5` | Sugar daddies |
| `0x1a5e6a6f` | Swimmers |
| `0x82bba511` | Timid, fights like "Criminal" |
| `0x322d1e8f` | Timid, fights like "Guard" |
| `0x49997008` | Timid, fights like "Hothead, strong" |
| `0x87b68797` | Timid, fights like "Mafia" |
| `0x0d3de9bc` | Timid, fights like "Shy" |
| `0x12f71d30` | Timid, fights like "Shy" |
| `0x18bc332b` | Timid, fights like "Shy" |
| `0x230fd1bd` | Timid, fights like "Shy" |
| `0x282b445d` | Timid, fights like "Shy" |
| `0x2995bcc5` | Timid, fights like "Shy" |
| `0x2de13c99` | Timid, fights like "Shy" |
| `0x307d463c` | Timid, fights like "Shy" |
| `0x398be75d` | Timid, fights like "Shy" |
| `0x40287bbb` | Timid, fights like "Shy" |
| `0x441e75da` | Timid, fights like "Shy" |
| `0x48324e58` | Timid, fights like "Shy" |
| `0x49e18bd5` | Timid, fights like "Shy" |
| `0x4a15c8a2` | Timid, fights like "Shy" |
| `0x4c3137d5` | Timid, fights like "Shy" |
| `0x51da1b59` | Timid, fights like "Shy" |
| `0x5d5762b3` | Timid, fights like "Shy" |
| `0x5f5305fe` | Timid, fights like "Shy" |
| `0x62d17406` | Timid, fights like "Shy" |
| `0x65dd08c8` | Timid, fights like "Shy" |
| `0x674a4a31` | Timid, fights like "Shy" |
| `0x69c96a9e` | Timid, fights like "Shy" |
| `0x6a9834f8` | Timid, fights like "Shy" |
| `0x6e69c84c` | Timid, fights like "Shy" |
| `0x78ea4287` | Timid, fights like "Shy" |
| `0x7a747380` | Timid, fights like "Shy" |
| `0x8aabc490` | Timid, fights like "Shy" |
| `0x9a99322b` | Timid, fights like "Shy" |
| `0x9b2be369` | Timid, fights like "Shy" |
| `0xb8da16a9` | Timid, fights like "Shy" |
| `0xc075212c` | Timid, fights like "Shy" |
| `0xc1fea3f9` | Timid, fights like "Shy" |
| `0xcc0d89cf` | Timid, fights like "Shy" |
| `0xcd18ddf6` | Timid, fights like "Shy" |
| `0xcd1b3616` | Timid, fights like "Shy" |
| `0xd0b27fa4` | Timid, fights like "Shy" |
| `0xd1532503` | Timid, fights like "Shy" |
| `0xda48fc58` | Timid, fights like "Shy" |
| `0xe26b1202` | Timid, fights like "Shy" |
| `0xe6dadc41` | Timid, fights like "Shy" |
| `0xec21e481` | Timid, fights like "Shy" |
| `0x3851d828` | Timid, fights like "Shy", Bud's |
| `0xa96482bd` | Timid, fights like "Shy", DJ Pretzel's |
| `0x0f018b6b` | Timid, fights like "Shy", Maryam Ansari's |
| `0x1e0d121b` | Timid, fights like "Shy", Street scene's |
| `0x77b1d64b` | Timid, fights like "Shy", Street scene's |
| `0x72e9301a` | Timid, fights like "Usual" |
| `0xf03cd918` | Timid, fights like "Usual" |
| `0x6935eded` | Timid, fights like "Usual", "Bad Driver!"'s |
| `0x19e3b4fb` | Uniformed staff |
| `0x97ba9f34` | Unnamed |
| `0x3b366d22` | Unnamed, Bikini's |
| `0xf5e7d1cd` | Unnamed, Rock musician's |
| `0x062fcf2e` | Unnamed, Shane's |
| `0xf681ccbe` | Unnamed, White T-shirt and shorts's |
| `0x6e698e83` | Unnamed, fights like "Aggressive passer-by" |
| `0x7435a81c` | Unnamed, fights like "Aggressive passer-by" |
| `0xc8fd279f` | Unnamed, fights like "Aggressive passer-by" |
| `0x2273a893` | Unnamed, fights like "Animal" |
| `0x35dae49b` | Unnamed, fights like "Animal" |
| `0x3d53eaf9` | Unnamed, fights like "Animal" |
| `0x419b7ec9` | Unnamed, fights like "Animal" |
| `0x4c8ef534` | Unnamed, fights like "Animal" |
| `0x516bb225` | Unnamed, fights like "Animal" |
| `0x53d68d3a` | Unnamed, fights like "Animal" |
| `0x6fc9c080` | Unnamed, fights like "Animal" |
| `0xa47dafd4` | Unnamed, fights like "Animal" |
| `0xdf31c374` | Unnamed, fights like "Animal" |
| `0xdf822072` | Unnamed, fights like "Animal" |
| `0x4d66234d` | Unnamed, fights like "Criminal" |
| `0x04b6765c` | Unnamed, fights like "Hothead, strong" |
| `0xc721d1e4` | Unnamed, fights like "Shady character", Drunk on a tractor's |
| `0x086183cd` | Unnamed, fights like "Shouter" |
| `0x0de17906` | Unnamed, fights like "Shouter" |
| `0x252318ca` | Unnamed, fights like "Shouter" |
| `0x2a08639e` | Unnamed, fights like "Shouter" |
| `0x36dd55ad` | Unnamed, fights like "Shouter" |
| `0x36f440c4` | Unnamed, fights like "Shouter" |
| `0x38b4842d` | Unnamed, fights like "Shouter" |
| `0x3b282e1f` | Unnamed, fights like "Shouter" |
| `0x43909d4a` | Unnamed, fights like "Shouter" |
| `0x48214424` | Unnamed, fights like "Shouter" |
| `0x4d3ea224` | Unnamed, fights like "Shouter" |
| `0x7c22d11a` | Unnamed, fights like "Shouter" |
| `0x81ac5c6e` | Unnamed, fights like "Shouter" |
| `0x89318c33` | Unnamed, fights like "Shouter" |
| `0x94d10b3d` | Unnamed, fights like "Shouter" |
| `0x964fb59a` | Unnamed, fights like "Shouter" |
| `0xbaf8bd5e` | Unnamed, fights like "Shouter" |
| `0xc0821af3` | Unnamed, fights like "Shouter" |
| `0xc60b1c82` | Unnamed, fights like "Shouter" |
| `0xca412506` | Unnamed, fights like "Shouter" |
| `0xd0089109` | Unnamed, fights like "Shouter" |
| `0xd2d5fb26` | Unnamed, fights like "Shouter" |
| `0xd581b0e8` | Unnamed, fights like "Shouter" |
| `0xf5296be7` | Unnamed, fights like "Shouter" |
| `0xfb35b1fd` | Unnamed, fights like "Shouter" |
| `0x37018082` | Unnamed, fights like "Shouter", Broken-down car's |
| `0x8f78c1aa` | Unnamed, fights like "Shouter", Donnie Carter's |
| `0xf097a31d` | Unnamed, fights like "Shouter", Evelyn Andrews's |
| `0x052677bf` | Unnamed, fights like "Shouter", Handcuffed suspect's |
| `0xf3dc6720` | Unnamed, fights like "Shouter", Jada Watts's |
| `0xb679637d` | Unnamed, fights like "Shouter", Jimmy's |
| `0xe5b63ecf` | Unnamed, fights like "Shouter", Karim's |
| `0x8a3e7118` | Unnamed, fights like "Shouter", Lori Heder's |
| `0xc4a592c9` | Unnamed, fights like "Shouter", Omar Dawoud's |
| `0xa39d21fb` | Unnamed, fights like "Shouter", Outside a club's |
| `0xc6a6f807` | Unnamed, fights like "Shouter", Rosebud's |
| `0x351a4985` | Unnamed, fights like "Shouter", Street scene's |
| `0x9f221d6d` | Unnamed, fights like "Usual" |
| `0xc3845e94` | Unnamed, "Cash Injections"'s |
| `0xb7d44cb5` | Unnamed, "Twin Flames"'s |
| `0x7b45015e` | Unstable people |
| `0x798bb743` | Vice City posers |
| `0xc9c104dc` | Wealthy tourists |

## Reactions to events

For [SetDecisionMaker](natives/EVENT/SetDecisionMaker.md).

```lua
SetDecisionMaker(ped, 'aggressive')
```

| Value | What it is |
|---|---|
| `aggressive` | Aggressive |
| `alligator` | Alligator |
| `DOG` | Dog |
| `horse` | Horse |
| `JELLYFISH` | Jellyfish |
| `player` | Player |
| `law` | Police |
| `empty` | Reacts to nothing |
| `timid` | Timid |
| `default` | Usual |
| `0x25495140` | Unnamed |
| `0x3c81361c` | Unnamed |
| `0x3ca6a9bd` | Unnamed |
| `0x4e23263d` | Unnamed |
| `0x51742961` | Unnamed |
| `0x54766ae5` | Unnamed |
| `0x64e5380e` | Unnamed |
| `0x65bc5dae` | Unnamed |
| `0x7a6c13eb` | Unnamed |
| `0x8b214d16` | Unnamed |
| `0x8e65551e` | Unnamed |
| `0xa6c3c35e` | Unnamed |
| `0xa74dafcb` | Unnamed |
| `0xa82021e8` | Unnamed |
| `0xb73f1c72` | Unnamed |
| `0xfd7a110d` | Unnamed |

## Brawling styles

For [SetPedBrawlingStyle](natives/PED/SetPedBrawlingStyle.md).

```lua
SetPedBrawlingStyle(ped, 'BS_ALLIGATOR')
```

| Value | What it is |
|---|---|
| `BS_ALLIGATOR` | Alligator |
| `BS_ANIMAL` | Animal |
| `BS_ANIMAL_DEFAULT` | Animal, usual |
| `BS_BEAR` | Bear |
| `BS_GYM_BRO` | Bodybuilder |
| `BS_BOUNCER` | Bouncer |
| `BS_BOSS_COKEHEAD` | Cokehead boss |
| `BS_MALE_GANG_WEAK` | Gang member, man, weak |
| `BS_FEMALE_GANG_STRONG` | Gang member, woman, strong |
| `BS_FEMALE_GANG_WEAK` | Gang member, woman, weak |
| `BS_JASON` | Jason |
| `BS_LUCIA` | Lucia |
| `BS_PLAYER` | Player |
| `BS_BOSS_RAINA` | Raina |
| `BS_BOSS_SHACKFIGHT` | Shack fight boss |
| `BS_SHARK` | Shark |
| `BS_SNAKE` | Snake |
| `0x0e1858ac` | Arcade game, street fight, man |
| `0x2edcac85` | Arcade game, street fight, woman, Arcade game's |
| `0x9daa7ccb` | Big cat |
| `0xf406c995` | Big dog |
| `0x6e2e05e3` | Bush, Bush's |
| `0x74da4f19` | Coral snake, Eastern Coral Snake's |
| `0x9b87bb6b` | Large bird |
| `0xb0834096` | Medium-sized dog or coyote |
| `0xb82e781a` | Small animal |
| `0xb097b6d6` | Small bird |
| `0x66cd72e5` | Small dog |
| `0x0c7ca2d2` | Small snake |
| `0x67124c71` | Snapping turtle, Snapping Turtle's |
| `0x05041564` | Unnamed |
| `0x0e04fced` | Unnamed |
| `0x14ca226e` | Unnamed |
| `0x19b4f120` | Unnamed |
| `0x2fb4aca0` | Unnamed |
| `0x364e54a9` | Unnamed |
| `0x47062cea` | Unnamed |
| `0x4a749632` | Unnamed |
| `0x4f7e43f5` | Unnamed |
| `0x5ce37425` | Unnamed |
| `0x60468621` | Unnamed |
| `0x61ac5207` | Unnamed |
| `0x692d0ff6` | Unnamed |
| `0x6ed4ec8c` | Unnamed |
| `0x7193e883` | Unnamed |
| `0x8a992c97` | Unnamed |
| `0x8d632a2b` | Unnamed |
| `0x8ece36b4` | Unnamed |
| `0x998f5b01` | Unnamed |
| `0x99fe3947` | Unnamed |
| `0xab9c0e59` | Unnamed |
| `0xaddbd6ed` | Unnamed |
| `0xb0b44457` | Unnamed |
| `0xba894563` | Unnamed |
| `0xc95f2c59` | Unnamed |
| `0xd8f238fd` | Unnamed |
| `0xe9f2e0b4` | Unnamed |
| `0xef999993` | Unnamed |
| `0xf33c55b6` | Unnamed |
| `0xfa1ba09f` | Unnamed |
| `0x802c604d` | Usual |

## Combat styles

For [SetPedCombatStyle](natives/PED/SetPedCombatStyle.md).

```lua
SetPedCombatStyle(ped, 0x93e7e443)
```

| Value | What it is |
|---|---|
| `0x33938905` | Unnamed |
| `0x51eba42f` | Unnamed |
| `0x93e7e443` | Unnamed |

## Health settings

For [SetPedHealthConfig](natives/PED/SetPedHealthConfig.md).

```lua
SetPedHealthConfig(ped, 'HEALTH_ANIMAL_BEAR')
```

| Value | What it is |
|---|---|
| `HEALTH_ANIMAL_BEAR` | Animal, bear |
| `HEALTH_ANIMAL_CAT` | Animal, cat |
| `HEALTH_ANIMAL_COUGAR` | Animal, cougar |
| `HEALTH_ANIMAL_COYOTE` | Animal, coyote |
| `HEALTH_ANIMAL_DEER` | Animal, deer |
| `HEALTH_ANIMAL_DOG_LARGE` | Animal, dog, large |
| `HEALTH_ANIMAL_DOG_LARGE_HIGH` | Animal, dog, large, resistant |
| `HEALTH_ANIMAL_DOG_MEDIUM` | Animal, dog, medium |
| `HEALTH_ANIMAL_DOG_MEDIUM_HIGH` | Animal, dog, medium, resistant |
| `HEALTH_ANIMAL_DOG_SMALL` | Animal, dog, small |
| `HEALTH_ANIMAL_DOG_SMALL_HIGH` | Animal, dog, small, resistant |
| `HEALTH_ANIMAL_FOX` | Animal, fox |
| `HEALTH_ANIMAL_MAMMAL_MEDIUM_LARGE` | Animal, mammal, fairly large |
| `HEALTH_ANIMAL_MAMMAL_MEDIUM_SMALL` | Animal, mammal, fairly small |
| `HEALTH_ANIMAL_MAMMAL_LARGE` | Animal, mammal, large |
| `HEALTH_ANIMAL_MAMMAL_MEDIUM` | Animal, mammal, medium |
| `HEALTH_ANIMAL_MAMMAL_SMALL` | Animal, mammal, small |
| `HEALTH_ANIMAL_MAMMAL_EXTRA_LARGE` | Animal, mammal, very large |
| `HEALTH_ANIMAL_ORCA` | Animal, orca |
| `HEALTH_ANIMAL_TIGER` | Animal, tiger |
| `HEALTH_ANIMAL_WHALE_HUMPBACK` | Animal, whale, humpback |
| `HEALTH_ANIMAL_WHALE_SPERM` | Animal, whale, sperm |
| `HEALTH_ANIMAL_WOLF` | Animal, wolf |
| `HEALTH_X_PLAYER` | Another version, player |
| `HEALTH_BILLIONAIRE_HOUSE_ATTACK_AMBUSHER` | Billionaire, house attack |
| `HEALTH_BILLIONAIRE_PICKUP_DIRTY_COPS` | Billionaire, pickup, dirty cops |
| `HEALTH_CANT_BE_DOWNED_GAME_TEST` | Cannot be put on the ground, game test |
| `FLAMMABLE` | Catches fire easily |
| `HEALTH_DAMAGE_GAME_TEST` | Damage, game test |
| `HEALTH_DONKEY` | Donkey |
| `HEALTH_DRUNK_GUARD` | Drunk, guard |
| `HEALTH_ENEMY_EASY` | Enemy, easy |
| `HEALTH_ENEMY_HARD` | Enemy, hard |
| `HEALTH_ENEMY_HARDER` | Enemy, harder |
| `HEALTH_ENEMY_MEDIUM` | Enemy, medium |
| `HEALTH_ENEMY_EASIEST` | Enemy, very easy |
| `HEALTH_ENEMY_HARDEST` | Enemy, very hard |
| `HEALTH_GANG_COMPANION` | Gang, companion |
| `HEALTH_MELEE_GAME_TEST` | Hand-to-hand, game test |
| `HEALTH_HUGE_ANIMAL` | Huge, animal |
| `HEALTH_HUGE_WATER_ANIMAL` | Huge, water, animal |
| `HEALTH_SP_HORSE` | In the story, horse |
| `HEALTH_SP_PLAYER` | In the story, player |
| `HEALTH_JOHN` | John |
| `HEALTH_LARGE_ANIMAL` | Large, animal |
| `HEALTH_LARGE_LEGENDARY_ANIMAL` | Large, legendary, animal |
| `HEALTH_LARGE_WATER_ANIMAL` | Large, water, animal |
| `HEALTH_LEGENDARY_GATOR` | Legendary, alligator |
| `HEALTH_LEGENDARY_GATOR_GOLFCOURSE` | Legendary, alligator, golf course |
| `HEALTH_MEDIUM_ANIMAL` | Medium, animal |
| `HEALTH_MEDIUM_LEGENDARY_ANIMAL` | Medium, legendary, animal |
| `HEALTH_LAW_EASY` | Police, easy |
| `HEALTH_LAW_HARD` | Police, hard |
| `HEALTH_LAW_MEDIUM` | Police, medium |
| `HEALTH_LAW_SHERIFF` | Police, sheriff |
| `HEALTH_SMALL_ANIMAL` | Small, animal |
| `HEALTH_STANDARD_PED` | Usual passer-by |
| `HEALTH_STANDARD_BIRD` | Usual, bird |
| `HEALTH_STANDARD_SNAKE` | Usual, snake |
| `HEALTH_XLARGE_LEGENDARY_ANIMAL` | Very large, legendary, animal |
| `HEALTH_EXTRA_LARGE_WATER_ANIMAL` | Very large, water, animal |
| `HEALTH_VERY_SMALL_ANIMAL` | Very small, animal |
| `HEALTH_WATER_ANIMAL` | Water, animal |

## Armour

For [SetArmourProfile](natives/PED/SetArmourProfile.md).

```lua
SetArmourProfile(ped, 'LIGHT_ARMOUR')
```

| Value | What it is |
|---|---|
| `LIGHT_ARMOUR` | Light armour |
| `STANDARD_PLAYER_ARMOUR` | Usual armour of the player |

## Crimes

For [SuppressCrimeThisFrame](natives/LAW/SuppressCrimeThisFrame.md).

```lua
SuppressCrimeThisFrame(PlayerPedId(), 'CRIME_ARSON', 0, 0)
```

| Value | What it is |
|---|---|
| `CRIME_ARSON` | Arson |
| `CRIME_ARSON_PED` | Arson ped |
| `CRIME_ARSON_PED_LAW` | Arson ped, against the police |
| `CRIME_ARSON_VEHICLE` | Arson vehicle |
| `CRIME_ARSON_VEHICLE_LAW` | Arson vehicle, against the police |
| `CRIME_ARSON_LAW` | Arson, against the police |
| `CRIME_ASSAULT` | Assault |
| `CRIME_ASSAULT_ANIMAL` | Assault animal |
| `CRIME_ASSAULT_ANIMAL_LAW` | Assault animal, against the police |
| `CRIME_ASSAULT_CORPSE` | Assault corpse |
| `CRIME_ASSAULT_CORPSE_LAW` | Assault corpse, against the police |
| `CRIME_ASSAULT_LAW` | Assault, against the police |
| `CRIME_BANK_ROBBERY` | Bank robbery |
| `CRIME_BANK_ROBBERY_SERIOUS` | Bank robbery serious |
| `CRIME_BURGLARY` | Burglary |
| `CRIME_BURGLARY_VEHICLE` | Burglary vehicle |
| `CRIME_BURGLARY_VEHICLE_LAW` | Burglary vehicle, against the police |
| `CRIME_BURGLARY_LAW` | Burglary, against the police |
| `CRIME_DANGEROUS_DRIVING` | Dangerous driving |
| `CRIME_DISTURBANCE` | Disturbance |
| `CRIME_EXCESSIVE_NOISE` | Excessive noise |
| `CRIME_EXPLOSION` | Explosion |
| `CRIME_HASSLE` | Hassle |
| `CRIME_HASSLE_LAW` | Hassle, against the police |
| `CRIME_HIT_AND_RUN` | Hit and run |
| `CRIME_HIT_AND_RUN_BICYCLE` | Hit and run bicycle |
| `CRIME_HIT_AND_RUN_LAW` | Hit and run, against the police |
| `CRIME_INTIMIDATION` | Intimidation |
| `CRIME_KIDNAPPING` | Kidnapping |
| `CRIME_KIDNAPPING_LAW` | Kidnapping, against the police |
| `CRIME_LOOTING` | Looting |
| `CRIME_MURDER` | Murder |
| `CRIME_MURDER_ANIMAL` | Murder animal |
| `CRIME_MURDER_ANIMAL_LAW` | Murder animal, against the police |
| `CRIME_MURDER_PLAYER` | Murder player, never used |
| `CRIME_MURDER_UNARMED` | Murder unarmed |
| `CRIME_MURDER_LAW` | Murder, against the police |
| `CRIME_RESIST_ARREST` | Resist arrest |
| `CRIME_ROBBERY` | Robbery |
| `CRIME_ROBBERY_MAJOR` | Robbery major |
| `CRIME_ROBBERY_MINOR` | Robbery minor |
| `CRIME_ROBBERY_SERIOUS` | Robbery serious |
| `CRIME_SHOPLIFTING` | Shoplifting |
| `CRIME_SUICIDE` | Suicide |
| `CRIME_THEFT` | Theft |
| `CRIME_THEFT_BICYCLE` | Theft bicycle, never used |
| `CRIME_THEFT_BOAT` | Theft boat |
| `CRIME_THEFT_BOAT_LAW` | Theft boat, against the police |
| `CRIME_THEFT_VEHICLE` | Theft vehicle |
| `CRIME_THEFT_VEHICLE_LAW` | Theft vehicle, against the police |
| `CRIME_THREATEN` | Threaten |
| `CRIME_THREATEN_LAW` | Threaten, against the police |
| `CRIME_TRESPASSING` | Trespassing |
| `CRIME_UNARMED_ASSAULT` | Unarmed assault |
| `CRIME_UNARMED_ASSAULT_LAW` | Unarmed assault, against the police |
| `CRIME_VANDALISM` | Vandalism |
| `CRIME_VANDALISM_VEHICLE` | Vandalism vehicle |
| `CRIME_VANDALISM_VEHICLE_LAW` | Vandalism vehicle, against the police |
| `CRIME_VEHICLE_DESTRUCTION` | Vehicle destruction |
| `CRIME_VEHICLE_DESTRUCTION_LAW` | Vehicle destruction, against the police |
| `0x29f4c455` | Assault |
| `0x5c282eb0` | Assault law |
| `0x41c74f50` | Bank robbery |
| `0x0d5074fa` | Explosion |
| `0x6f89dce7` | Explosion |
| `0xd149a561` | Explosion |
| `0x45db39d8` | Murder |
| `0xf00f266b` | Murder law |
| `0x75970c15` | Murder, never used |
| `0x05317b40` | Robbery |
| `0x7202687a` | Robbery |
| `0xae4ded47` | Robbery |
| `0xcbf6855b` | Robbery |
| `0x54b15062` | Theft vehicle |
| `0x56f0bbe4` | Theft vehicle |
| `0x58ff5fd1` | Theft vehicle |
| `0x6b981f4c` | Theft vehicle |
| `0x6dfb4083` | Theft vehicle |
| `0x8197cbb4` | Theft vehicle |
| `0x9f0e42e6` | Theft vehicle |
| `0xd6725bc7` | Theft vehicle |
| `0x2422389d` | Theft vehicle, never used |
| `0x6146892d` | Theft vehicle, never used |
| `0xb21f26e1` | Theft vehicle, never used |
| `0x49ecbcaf` | Threaten |
| `0x55c70507` | Trespass |
| `0x5c172fe7` | Trespass |
| `0xba4373bd` | Trespass |
| `0xed68b0d1` | Trespass |
| `0x041969b0` | Unnamed crime |
| `0x123b539f` | Unnamed crime |
| `0x12c1d589` | Unnamed crime |
| `0x1e2936df` | Unnamed crime |
| `0x201b821e` | Unnamed crime |
| `0x2b3988c7` | Unnamed crime |
| `0x4a2f4e5a` | Unnamed crime |
| `0x554bb8dd` | Unnamed crime |
| `0x647d2a5a` | Unnamed crime |
| `0x6629d2f4` | Unnamed crime |
| `0x68427ce7` | Unnamed crime |
| `0x82f7e4a2` | Unnamed crime |
| `0x85ba08fd` | Unnamed crime |
| `0x9569c546` | Unnamed crime |
| `0x971ea5af` | Unnamed crime |
| `0x9a949c79` | Unnamed crime |
| `0xa2ff1145` | Unnamed crime |
| `0xa753e60c` | Unnamed crime |
| `0xaf074f6d` | Unnamed crime |
| `0xb7968bd6` | Unnamed crime |
| `0xbd6a0aa3` | Unnamed crime |
| `0xbe3a5838` | Unnamed crime |
| `0xc9d0f8f3` | Unnamed crime |
| `0xcc996387` | Unnamed crime |
| `0xcce1ccbd` | Unnamed crime |
| `0xf4757c90` | Unnamed crime |
| `0xfcff7762` | Unnamed crime |
| `0x3a088b44` | Unnamed crime, never used |
| `0x4ccb3269` | Unnamed crime, never used |
| `0xfd8c38cb` | Unnamed crime, never used |
| `0x0e7c5c6e` | Vehicle destruction |

## Map icon styles

For [BlipAddForStyle](natives/MAP/BlipAddForStyle.md).

```lua
local blip = BlipAddForStyle('BLIP_STYLE_AMBIENT_ATM')
```

| Value | What it is |
|---|---|
| `BLIP_STYLE_AMBIENT_ATM` | ATM |
| `BLIP_STYLE_HEAT_CCTV_ACTIVE` | Active CCTV |
| `BLIP_STYLE_HEAT_APPEARANCE` | Appearance Heat |
| `BLIP_STYLE_ARCADE_TOPDOWN_PICKUP` | Arcade, item to pick up |
| `BLIP_STYLE_ARCADE_SURVIVOR_PICKUP` | Arcade, survivor, item to pick up |
| `BLIP_STYLE_AREA` | Area |
| `BLIP_STYLE_AMBIENT_BAG` | Bag |
| `BLIP_STYLE_AMBIENT_BAG_WEAPON` | Bag, weapon |
| `BLIP_STYLE_STORE_BAR` | Bar |
| `BLIP_STYLE_STORE_BAR_TANKARD` | Bar |
| `BLIP_STYLE_BASE_JUMP` | Base jump, white |
| `BLIP_STYLE_ACTIVITY_BASKETBALL` | Basketball |
| `BLIP_STYLE_AMBIENT_BELONGINGS` | Belongings |
| `BLIP_STYLE_BOAT_TOUR` | Boat tour, white |
| `BLIP_STYLE_MISSION_PAYMENT_APP` | BuckMe |
| `BLIP_STYLE_BUS_STOP` | Bus Stop |
| `BLIP_STYLE_ROBBERY_CCTV` | CCTV |
| `BLIP_STYLE_STORE_MOD_CAR` | Car Mod Shop |
| `BLIP_STYLE_CAR` | Car, friendly |
| `BLIP_STYLE_CENTER` | Centre |
| `BLIP_STYLE_STORE_MOD_BIKE_AMERICAN` | Chopper Mod Shop |
| `BLIP_STYLE_RADIUS` | Circle, objective |
| `BLIP_STYLE_STORE_CLOTHES` | Clothes Store |
| `BLIP_STYLE_HEAT_CCTV_CLOUD` | Cloud CCTV |
| `BLIP_STYLE_COLLECTIBLE` | Collectible |
| `BLIP_STYLE_COLLECTIBLE_CARD` | Collectible Cards |
| `BLIP_STYLE_COLLECTIBLE_KENTONS_TREASURE` | Collectible, Kentons, treasure |
| `BLIP_STYLE_COLLECTIBLE_UNDERWATER` | Collectible, underwater |
| `BLIP_STYLE_COLLECTIBLE_VINYL` | Collectible, vinyl record |
| `BLIP_STYLE_STORE_CONVENIENCE` | Convenience Store |
| `BLIP_STYLE_ACTIVITY_RACING_DEMOLITION` | Demolition Races |
| `BLIP_STYLE_VEHICLE_DESTROYED` | Destroyed Vehicle |
| `BLIP_STYLE_STORE_MOD_BIKE_OFFROAD` | Dirt Bike Mod Shop |
| `BLIP_STYLE_DOCK` | Dock |
| `BLIP_STYLE_STORE_MOD_CAR_DONK` | Donk Mod Shop |
| `BLIP_STYLE_COLLECTIBLE_DOUBLOONS` | Doubloons |
| `BLIP_STYLE_ACTIVITY_RACING_DRONE` | Drone Racing |
| `BLIP_STYLE_HEAT_DYEPACK` | Dye Pack |
| `BLIP_STYLE_STORE_ELECTRONICS` | Electronics Store |
| `BLIP_STYLE_ENEMY` | Enemy |
| `BLIP_STYLE_INCAPACITATED` | Enemy, unable to move |
| `BLIP_STYLE_STORE_OFFER` | Exclusive |
| `BLIP_STYLE_MISSION_EXPLORATION` | Exploration mission |
| `BLIP_STYLE_FERRY` | Ferry |
| `BLIP_STYLE_ACTIVITY_FISHING` | Fishing |
| `BLIP_STYLE_PSI_SPECIAL_ABILITY` | Focus |
| `BLIP_STYLE_PSI_SPECIAL_ABILITY_ADRENALINE` | Focus Overpowered |
| `BLIP_STYLE_ACTIVITY_AMERICAN_FOOTBALL` | Football |
| `BLIP_STYLE_FRIENDLY` | Friend, friendly |
| `BLIP_STYLE_GARAGE` | Garage |
| `BLIP_STYLE_ACTIVITY_GOLF` | Golf |
| `BLIP_STYLE_AMBIENT_GOLF` | Golf, ball |
| `BLIP_STYLE_GOLF_TEEOFF` | Golf, tee-off |
| `BLIP_STYLE_ACTIVITY_GUN_RANGE` | Gun Range |
| `BLIP_STYLE_STORE_GUN` | Gun Store |
| `BLIP_STYLE_ACTIVITY_GYM` | Gym |
| `BLIP_STYLE_PSI_HEALTH` | Health |
| `BLIP_STYLE_PSI_HEALTH_ADRENALINE` | Health Overpowered |
| `BLIP_STYLE_PSI_HEALTH_BUFFED` | Health, boosted |
| `BLIP_STYLE_HEAT_TRUNK` | Heat, car boot |
| `BLIP_STYLE_HELIPAD` | Helipad |
| `BLIP_STYLE_STORE_MOD_CAR_HOTROD` | Hot Rod Mod Shop |
| `BLIP_STYLE_HOTEL` | Hotel |
| `BLIP_STYLE_SAFEHOUSE` | House |
| `BLIP_STYLE_ACTIVITY_HUNTING` | Hunting Area |
| `BLIP_STYLE_HEAT_CCTV_INACTIVE` | Inactive CCTV |
| `BLIP_STYLE_INTERACTION_CIRCLE` | Interaction, circle |
| `BLIP_STYLE_INTERACTION_CIRCLE_DISABLED` | Interaction, circle, unavailable |
| `BLIP_STYLE_INVESTIGATION` | Investigation |
| `BLIP_STYLE_INVESTIGATION_ENEMY` | Investigation, enemy |
| `BLIP_STYLE_PICKUP` | Item to pick up |
| `BLIP_STYLE_LANDMARK` | Landmark, black |
| `BLIP_STYLE_STORE_LIQUOR` | Liquor Store |
| `BLIP_STYLE_LOCK` | Lock |
| `BLIP_STYLE_LOCK_UP` | Lock-up |
| `BLIP_STYLE_STORE_MOD_CAR_LOWRIDER` | Lowrider Mod Shop |
| `BLIP_STYLE_STORE_MOD_CAR_HIGHEND` | Luxury Mod Shop |
| `BLIP_STYLE_MAILBOX` | Mailbox |
| `BLIP_STYLE_LOCATION_MALIBU_CLUB` | Malibu, club, 1 |
| `BLIP_STYLE_ACTIVITY_MEDITATION` | Meditation |
| `BLIP_STYLE_COLLECTIBLE_METEORITE` | Meteorites |
| `BLIP_STYLE_MISSION` | Mission |
| `BLIP_STYLE_MISSION_RADIUS` | Mission area, circle, objective |
| `BLIP_STYLE_STORE_MOD_VEHICLE` | Mod Shop |
| `BLIP_STYLE_STORE_MOD_BIKE` | Motorcycle Mod Shop |
| `BLIP_STYLE_ACTIVITY_RACING_MC` | Mud Club Races |
| `BLIP_STYLE_STORE_MOD_CAR_MUSCLE` | Muscle Mod Shop |
| `BLIP_STYLE_ACTIVITY_RACING_MUSCLE` | Muscle Racing |
| `BLIP_STYLE_NEUTRAL` | Neutral |
| `BLIP_STYLE_NEW_ITEM` | New item, star |
| `BLIP_STYLE_ACTIVITY_NIGHTCLUB` | Nightclub |
| `BLIP_STYLE_COMPANION` | Objective |
| `BLIP_STYLE_OBJECTIVE` | Objective |
| `BLIP_STYLE_OBJECTIVE_MINOR` | Objective, secondary |
| `BLIP_STYLE_STORE_MOD_CAR_OFFROAD` | Off-Road Mod Shop |
| `BLIP_STYLE_ACTIVITY_RACING_OFFROAD` | Off-Road Racing |
| `BLIP_STYLE_RACING_CLASS_OFFROAD` | Off-Road Rating |
| `BLIP_STYLE_HEAT_OUTFIT` | Outfit Heat |
| `BLIP_STYLE_PSI_ADRENALINE` | Overpowered |
| `BLIP_STYLE_BUDDY` | Partner |
| `BLIP_STYLE_HEAT_PARTNER` | Partner Heat |
| `BLIP_STYLE_STORE_PAYNSPRAY` | Pay 'n' Spray |
| `BLIP_STYLE_STORE_GAS_STATION` | Petrol station |
| `BLIP_STYLE_PICKUP_WEAPON` | Pistol |
| `BLIP_STYLE_LOCATION` | Place, black |
| `BLIP_STYLE_HANGER` | Place, hangar |
| `BLIP_STYLE_PLAYER_BASE` | Player |
| `BLIP_STYLE_DEAD` | Player, dead |
| `BLIP_STYLE_PLAYER_OVERHEAD` | Player, seen from above, friendly |
| `BLIP_STYLE_PLAYER_VISIBLE` | Player, visible |
| `blip_style_cash_type_pocket` | Pocket Cash |
| `BLIP_STYLE_COP` | Police officer |
| `BLIP_STYLE_PROPERTY` | Property |
| `BLIP_STYLE_STORE_MOD_CAR_RACE` | Racing Mod Shop |
| `BLIP_STYLE_STORE_FOOD` | Restaurant |
| `BLIP_STYLE_ROBBERY_SAFE` | Robbery, safe |
| `BLIP_STYLE_AMBIENT_SAFEHOUSE` | Safehouse |
| `BLIP_STYLE_SECURITY_VAN` | Security Van |
| `BLIP_STYLE_STORE` | Shop |
| `BLIP_STYLE_STORE_MOD_CAR_VINYL` | Shop, car wraps |
| `BLIP_STYLE_MISSION_SIDE` | Side mission |
| `BLIP_STYLE_AMBIENT_ENTITY` | Something of the city, white |
| `BLIP_STYLE_PSI_SPECIAL_ABILITY_BUFFED` | Special, special ability, boosted |
| `BLIP_STYLE_MOD_SPECIALIST` | Specialist Mod Shop |
| `BLIP_STYLE_STORE_MOD_BIKE_RACING` | Sports Bike Mod Shop |
| `BLIP_STYLE_PSI_STAMINA` | Stamina |
| `BLIP_STYLE_PSI_STAMINA_ADRENALINE` | Stamina Overpowered |
| `BLIP_STYLE_PSI_STAMINA_BUFFED` | Stamina, boosted |
| `BLIP_STYLE_SAFEHOUSE_STASH` | Stash |
| `BLIP_STYLE_MISSION_STORY` | Story mission |
| `BLIP_STYLE_ACTIVITY_RACING_STREET` | Street Racing |
| `BLIP_STYLE_RACING_CLASS_STREET` | Street Rating |
| `BLIP_STYLE_STUNT_JUMP` | Stunt jumps |
| `BLIP_STYLE_STORE_FOOD_TAKEAWAY` | Takeout |
| `BLIP_STYLE_STORE_TATTOO` | Tattoo Parlor |
| `BLIP_STYLE_TAXI` | Taxi |
| `BLIP_STYLE_ACTIVITY_RACING_TRACK` | Track Racing |
| `BLIP_STYLE_TRAIN_STATION` | Train Station |
| `BLIP_STYLE_STORE_MOD_CAR_STREET` | Tuner Mod Shop |
| `BLIP_STYLE_VANTAGE_POINT` | Vantage point, point |
| `BLIP_STYLE_VEHICLE_BROKEN` | Vehicle |
| `BLIP_STYLE_VEHICLE_IMPOUNDED` | Vehicle |
| `BLIP_STYLE_HEAT_VEHICLE` | Vehicle Heat |
| `BLIP_STYLE_STORE_VEHICLE` | Vehicle shop |
| `BLIP_STYLE_STORE_MOD_CAR_VINTAGE` | Vintage Mod Shop |
| `BLIP_STYLE_WARNING_FLASH` | Warning, flashing, state, stun |
| `BLIP_STYLE_COLLECTIBLE_WATCH` | Watch |
| `BLIP_STYLE_WAYPOINT` | Waypoint |
| `BLIP_STYLE_HEAT_WEAPON` | Weapon Heat |
| `BLIP_STYLE_WARNING_GRENADE` | Weapon, warning, grenade |
| `default` | _ |
| `0xf2edb419` | Badge, bag |
| `0x89279a0e` | Bag |
| `0x21cc972f` | Cash |
| `0xcd9e909b` | Cash |
| `0x6cd4a9af` | Cash, stash |
| `0x1918ee45` | Counter |
| `0x50a12a3a` | Gang |
| `0xe87fc040` | Garage |
| `0x98448c8d` | Menu entry |
| `0xf9cbfff2` | Pistol |
| `0xf23c0999` | Room, planning |
| `0xf11dc66f` | Secret |
| `0x1985f6bb` | Speech bubble |
| `0xb9a2d20b` | Things to discover |
| `0x82e4ebb1` | Train station |
| `0x13a6eeb9` | Unnamed |
| `0x21ef9ae7` | Unnamed |
| `0x567f3ac3` | Unnamed |
| `0x5dc750a5` | Unnamed |
| `0x62b3f96f` | Unnamed |
| `0x7137b254` | Unnamed |
| `0x977eada5` | Unnamed |
| `0xa19a6223` | Unnamed |
| `0xaabcc7e7` | Unnamed |
| `0xafad93f0` | Unnamed |
| `0xba06d0c7` | Unnamed |
| `0xbc12fbed` | Unnamed |
| `0xe15d8cde` | Unnamed |
| `0xedf7d6cb` | Unnamed |
| `0xf41d8a37` | Unnamed |
| `0xfc76f7a8` | Unnamed |
| `0x2b45265c` | Unnamed, black |
| `0x3010c163` | Unnamed, black |
| `0x7df56650` | Unnamed, black |
| `0xc277c3a0` | Unnamed, black |
| `0xf4fc8f9a` | Unnamed, black |
| `0x11e99d5e` | Unnamed, enemy |
| `0xe3aca6aa` | Unnamed, enemy |
| `0x07b32846` | Unnamed, personal |
| `0x20ebcd31` | Unnamed, radar, police, blue |
| `0xdb747668` | Unnamed, radar, police, red |
| `0xbd72b07d` | Unnamed, state, disabled |
| `0xd2f0bf47` | Unnamed, white |
| `0xd6c488dd` | Unnamed, white |
| `0xdb06a0d3` | Unnamed, white |
| `0x07d256f7` | Vehicle |
| `0xd5287ecc` | Vehicle |
| `0xa7bf8ab9` | Weapon Locker |
| `0xec802823` | Weapon, warning, stun |

## Map icon changes

For [BlipAddModifier](natives/MAP/BlipAddModifier.md).

```lua
BlipAddModifier(blip, 'BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_CHRONOS')
```

| Value | What it is |
|---|---|
| `BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_CHRONOS` | Arcade, item to pick up, Chronos |
| `BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_ASSAULT` | Arcade, item to pick up, assault rifle |
| `BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_HEALTH` | Arcade, item to pick up, health |
| `BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_PISTOL` | Arcade, item to pick up, pistol |
| `BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_POWER` | Arcade, item to pick up, power |
| `BLIP_MODIFIER_ARCADE_TOPDOWN_PICKUP_SHOTGUN` | Arcade, item to pick up, shotgun |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_XP` | Arcade, survivor, item to pick up |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_ASSAULT` | Arcade, survivor, item to pick up, assault rifle |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_HEALTH` | Arcade, survivor, item to pick up, health |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_MEDKIT` | Arcade, survivor, item to pick up, medkit |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_PISTOL` | Arcade, survivor, item to pick up, pistol |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_SHOTGUN` | Arcade, survivor, item to pick up, shotgun |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_STAMINA` | Arcade, survivor, item to pick up, stamina |
| `BLIP_MODIFIER_AREA` | Area |
| `BLIP_MODIFIER_DEBUG` | Badge |
| `BLIP_MODIFIER_ATTENTION` | Badge, attention |
| `BLIP_MODIFIER_MISSION_COUNTER_1` | Badge, attention |
| `BLIP_MODIFIER_MISSION_COUNTER_2` | Badge, attention |
| `BLIP_MODIFIER_MISSION_COUNTER_3` | Badge, attention |
| `BLIP_MODIFIER_MISSION_COUNTER_4` | Badge, attention |
| `BLIP_MODIFIER_MISSION_COUNTER_5` | Badge, attention |
| `BLIP_MODIFIER_OVERLAY_MISSION` | Badge, attention |
| `BLIP_MODIFIER_OVERLAY_MISSION_SIDE` | Badge, attention |
| `BLIP_MODIFIER_VEHICLE_STOLEN` | Badge, attention |
| `BLIP_MODIFIER_OVERLAY_BAG` | Badge, bag |
| `BLIP_MODIFIER_CASH` | Badge, cash |
| `BLIP_MODIFIER_CLOCK` | Badge, clock |
| `BLIP_MODIFIER_COMPLETE` | Badge, complete |
| `BLIP_MODIFIER_OVERLAY_FENCE_DRUGS` | Badge, fence, drugs |
| `BLIP_MODIFIER_GANG` | Badge, gang |
| `BLIP_MODIFIER_OVERLAY_GROCERY_BAG` | Badge, groceries, bag |
| `BLIP_MODIFIER_OVERLAY_HUNTING` | Badge, hunting |
| `BLIP_MODIFIER_INVESTIGATION` | Badge, investigation |
| `BLIP_MODIFIER_OVERLAY_LIQUOR` | Badge, liquor |
| `BLIP_MODIFIER_LOCKED` | Badge, locked |
| `BLIP_MODIFIER_MISSION_LOCKED` | Badge, locked |
| `BLIP_MODIFIER_SAFEHOUSE_LOCKED` | Badge, locked |
| `BLIP_MODIFIER_PREP` | Badge, preparation |
| `BLIP_MODIFIER_OVERLAY_SAFEHOUSE` | Badge, safe house |
| `BLIP_MODIFIER_OVERLAY_SAFEHOUSE_REPAIR` | Badge, safe house, repair |
| `BLIP_MODIFIER_SECRET` | Badge, secret |
| `BLIP_MODIFIER_OVERLAY_STORE_OFFER` | Badge, shop, offer |
| `BLIP_MODIFIER_OVERLAY_MOD_SPECIALIST` | Badge, specialist |
| `BLIP_MODIFIER_TIME_OUT` | Badge, time |
| `BLIP_MODIFIER_OVERLAY_TOTE` | Badge, tote bag |
| `BLIP_MODIFIER_VEHICLE_BROKEN` | Badge, vehicle, broken |
| `BLIP_MODIFIER_VEHICLE_DESTROYED` | Badge, vehicle, destroyed |
| `BLIP_MODIFIER_VEHICLE_IMPOUNDED` | Badge, vehicle, impounded |
| `BLIP_MODIFIER_INTIMACY_ACTION` | Close moment with the partner, white |
| `BLIP_MODIFIER_CONCIERGE` | Concierge |
| `BLIP_MODIFIER_COUNTER_01` | Counter, 1 |
| `BLIP_MODIFIER_COUNTER_02` | Counter, 2 |
| `BLIP_MODIFIER_COUNTER_03` | Counter, 3 |
| `BLIP_MODIFIER_COUNTER_04` | Counter, 4 |
| `BLIP_MODIFIER_COUNTER_05` | Counter, 5 |
| `BLIP_MODIFIER_COUNTER_06` | Counter, 6 |
| `BLIP_MODIFIER_COUNTER_07` | Counter, 7 |
| `BLIP_MODIFIER_COUNTER_08` | Counter, 8 |
| `BLIP_MODIFIER_COUNTER_09` | Counter, 9 |
| `BLIP_MODIFIER_ENEMY` | Enemy |
| `BLIP_MODIFIER_MISSION_EXPLORATION` | Exploration mission |
| `BLIP_MODIFIER_FRIENDLY` | Friend, friendly |
| `BLIP_MODIFIER_GANG_FINAL_CHAPTER` | Gang, Final Chapter |
| `BLIP_MODIFIER_GANG_M7` | Gang, M7 Mara |
| `BLIP_MODIFIER_GANG_SAN4SAN` | Gang, San4San |
| `BLIP_MODIFIER_ARCADE_SURVIVOR_PICKUP_GEAR` | Gear |
| `BLIP_MODIFIER_GANG_GUARDIABROTHERS` | Guardia Brothers |
| `BLIP_MODIFIER_HIDDEN` | Hidden |
| `BLIP_MODIFIER_INVESTIGATION_ENEMY` | Investigation, enemy |
| `BLIP_MODIFIER_GANG_KINGFISHERS` | Kingfishers |
| `BLIP_MODIFIER_GANG_KOLTS` | Kolt & Associates |
| `BLIP_MODIFIER_GANG_POLLILANEGRA` | La Polilla Negra |
| `BLIP_MODIFIER_MISSION` | Mission |
| `BLIP_MODIFIER_OVERLAY_MISSION_D` | Mission badge |
| `BLIP_MODIFIER_COUNTER_1` | Number badge, 1 |
| `BLIP_MODIFIER_COUNTER_10` | Number badge, 10 |
| `BLIP_MODIFIER_COUNTER_11` | Number badge, 11 |
| `BLIP_MODIFIER_COUNTER_12` | Number badge, 12 |
| `BLIP_MODIFIER_COUNTER_13` | Number badge, 13 |
| `BLIP_MODIFIER_COUNTER_14` | Number badge, 14 |
| `BLIP_MODIFIER_COUNTER_15` | Number badge, 15 |
| `BLIP_MODIFIER_COUNTER_16` | Number badge, 16 |
| `BLIP_MODIFIER_COUNTER_17` | Number badge, 17 |
| `BLIP_MODIFIER_COUNTER_18` | Number badge, 18 |
| `BLIP_MODIFIER_COUNTER_19` | Number badge, 19 |
| `BLIP_MODIFIER_COUNTER_2` | Number badge, 2 |
| `BLIP_MODIFIER_COUNTER_20` | Number badge, 20 |
| `BLIP_MODIFIER_COUNTER_3` | Number badge, 3 |
| `BLIP_MODIFIER_COUNTER_4` | Number badge, 4 |
| `BLIP_MODIFIER_COUNTER_5` | Number badge, 5 |
| `BLIP_MODIFIER_COUNTER_6` | Number badge, 6 |
| `BLIP_MODIFIER_COUNTER_7` | Number badge, 7 |
| `BLIP_MODIFIER_COUNTER_8` | Number badge, 8 |
| `BLIP_MODIFIER_COUNTER_9` | Number badge, 9 |
| `BLIP_MODIFIER_OBJECTIVE` | Objective |
| `BLIP_MODIFIER_GANG_PTTY` | PTT Youngin$ |
| `BLIP_MODIFIER_INTIMACY_OPPORTUNITY` | Partner badge, hanging out |
| `BLIP_MODIFIER_PARTNER_HANGOUT` | Partner badge, hanging out |
| `BLIP_MODIFIER_GAS_STATION` | Petrol station |
| `BLIP_MODIFIER_PLAYER_VISIBLE` | Player, visible |
| `BLIP_MODIFIER_MISSION_SIDE` | Side mission, black |
| `BLIP_MODIFIER_SPECIAL` | Special |
| `BLIP_MODIFIER_MISSION_STORY` | Story mission |
| `BLIP_MODIFIER_TASK_TRACKER` | Task being followed |
| `BLIP_MODIFIER_UNAVAILABLE` | Unavailable, grey |
| `BLIP_MODIFIER_VEHICLE` | Vehicle |
| `0x5cb9a684` | Badge, cash |
| `0x72a03928` | Badge, cash |
| `0x9573ee81` | Badge, cash |
| `0x9ea8a46c` | Code, waypoint, badge |
| `0x2428ce06` | Unnamed |
| `0x52521b55` | Unnamed |
| `0x8d801be2` | Unnamed |
| `0xfed1b8d0` | Unnamed |
| `0x291894ad` | Unnamed, red |
| `0x589cbab2` | Unnamed, story mission |
| `0xda6ed3e2` | Unnamed, story mission |

## Trails on the ground

For [StartPetrolTrailDecals](natives/GRAPHICS/StartPetrolTrailDecals.md).

```lua
StartPetrolTrailDecals('acid', 1.0)
```

| Value | What it is |
|---|---|
| `acid` | Acid |
| `beer` | Beer |
| `blood` | Blood |
| `flour` | Flour |
| `grain` | Grain |
| `gunpowder` | Gunpowder |
| `moonshine` | Moonshine |
| `mud` | Mud |
| `oil` | Oil |
| `paint` | Paint |
| `petrol` | Petrol |
| `petrol_can` | Petrol can |
| `puddle` | Puddle |
| `sand` | Sand |
| `snow` | Snow |
| `sugar` | Sugar |
| `water` | Water |
| `0x11ac4f76` | Unknown liquid |
| `0x42bf1e3f` | Unknown liquid |
| `0x6b75455d` | Unknown liquid |
| `0x8dc9844b` | Unknown liquid |
| `0xa0e3da93` | Unknown liquid |
| `0xdb3ee04c` | Unknown liquid |
| `0xe85435fa` | Unknown liquid |

## 3D markers

For [DrawMarker](functions/DrawMarker.md).

```lua
DrawMarker('MARKERTYPE_ARROW', GetEntityCoords(PlayerPedId()), vector3(0.0, 0.0, 0.0), vector3(0.0, 0.0, 0.0), vector3(1.0, 1.0, 1.0), 255, 255, 255, 160)
```

| Value | What it is |
|---|---|
| `MARKERTYPE_ARROW` | Arrow |
| `MARKERTYPE_CYLINDER` | Cylinder fading upwards |
| `MARKERTYPE_RING` | Flat ring |

## Melee gestures

For [IsPedPerformingMeleeAction](natives/PED/IsPedPerformingMeleeAction.md).

```lua
print(IsPedPerformingMeleeAction(PlayerPedId(), 0, 0xfb71c8f7))
```

| Value | What it is |
|---|---|
| `0x120cefb7` | Unnamed gesture |
| `0x1bc6e722` | Unnamed gesture |
| `0x1e86ddce` | Unnamed gesture |
| `0x212d0ec9` | Unnamed gesture |
| `0x5e6ef69b` | Unnamed gesture |
| `0x6620bfa0` | Unnamed gesture |
| `0x66b67b72` | Unnamed gesture |
| `0x7be1df06` | Unnamed gesture |
| `0x7e6edce4` | Unnamed gesture |
| `0x7fd63035` | Unnamed gesture |
| `0xa116eaa1` | Unnamed gesture |
| `0xc5f147e9` | Unnamed gesture |
| `0xd664b88c` | Unnamed gesture |
| `0xd7cb37f0` | Unnamed gesture |
| `0xde2f724b` | Unnamed gesture |
| `0xe106e0d1` | Unnamed gesture |
| `0xf6701eb3` | Unnamed gesture |
| `0xfb71c8f7` | Unnamed gesture |

## Marks on a character

For [ApplyPedDamagePack](natives/PED/ApplyPedDamagePack.md).

```lua
ApplyPedDamagePack(ped, 0xe792cbae, 0.0, 1.0)
```

| Value | What it is |
|---|---|
| `0x40149aae` | Unnamed marks |
| `0x4fd8e7bf` | Unnamed marks |
| `0xd7d636e5` | Unnamed marks |
| `0xe792cbae` | Unnamed marks |

## Ways of saying a line

For [PlayPedAmbientSpeechNative](natives/AUDIO/PlayPedAmbientSpeechNative.md).

```lua
PlayPedAmbientSpeechNative(ped, { line = 'buddy_ch1_warning_reply', voice = 'Jason', profile = 'SPEECH_PARAMS_FORCE' })
```

| Value | What it is |
|---|---|
| `SPEECH_PARAMS_FORCE` | Always said |
| `SPEECH_PARAMS_FORCE_FRONTEND` | Always said, heard everywhere, like a radio |
| `SPEECH_PARAMS_ALLOW_REPEAT` | Can be said again right away |
| `SPEECH_PARAMS_BEAT` | The one the game takes when none is given |
| `SPEECH_PARAMS_STANDARD` | Usual |
| `SPEECH_PARAMS_STANDARD_SHORT_LOAD` | Usual, without waiting long for the sound |

## Sounds to silence, kind by kind

For [RequestAudioScene](natives/AUDIO/RequestAudioScene.md).

```lua
-- once, when your script starts: three sets at most
local set = RequestAudioSceneSet(0xEF7F5871)
local scene = RequestAudioScene(set, 0x497D1DCA)
-- to silence it: 1.0 cuts it, 0.5 halves it
StartAudioScene(scene)
SetAudioSceneVariable(scene, 0xE865CDE8, 1.0)
-- to hear it again
StopAudioScene(scene)
```

| Value | What it is |
|---|---|
| `ambience` | Ambience: sea, wind, birds |
| `helicopters` | Helicopters only |
| `radio` | The vehicle radio |
| `world` | The whole world, except the radio |
| `vehicles` | Vehicles, helicopters included |
