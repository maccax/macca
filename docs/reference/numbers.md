# Numbers for functions

What the numbers of some functions mean: 972 of them, for the settings of a character, how it fights, how it drives, the doors of a car. They come from the lists of the game itself, and are those of the game: the
ones of the previous game do something else here. The sentence says what the name in the game means; few of them have been seen in the game yet. Where the page says so, add several together.

## Parts of the display

For [SetHudComponentHidden](functions/SetHudComponentHidden.md).

```lua
SetHudComponentHidden(0, true)
```

| Number | What it does | Name in the game |
|---|---|---|
| 0 | The whole display | `ROOT` |
| 1 | Weapon in hand | `ACTIVE_WEAPON` |
| 2 | Ammunition | `AMMO` |
| 3 | Cash, whole block | `CASH_PARENT` |
| 4 | Cash, whole block, top layer | `CASH_TOPMOST_PARENT` |
| 5 | Cash on hand | `CASH` |
| 6 | Cash on hand, top layer | `CASH_TOPMOST` |
| 7 | Money in the bank | `CASH_BANKED` |
| 8 | Money in the bank, top layer | `CASH_BANKED_TOPMOST` |
| 9 | Stolen money | `CASH_LOOTED` |
| 10 | Stolen money, top layer | `CASH_LOOTED_TOPMOST` |
| 11 | Track tokens | `CASH_TRACK_TOKEN` |
| 12 | Track tokens, top layer | `CASH_TRACK_TOKEN_TOPMOST` |
| 13 | Stash money | `CASH_STASH` |
| 14 | Stash money, top layer | `CASH_STASH_TOPMOST` |
| 15 | Money at the strip club | `CASH_STRIPCLUB` |
| 16 | Money at the strip club, top layer | `CASH_STRIPCLUB_TOPMOST` |
| 17 | Robbery takings | `CASH_ROBBERY` |
| 18 | Robbery takings, top layer | `CASH_ROBBERY_TOPMOST` |
| 19 | Money at the nightclub | `CASH_NIGHTCLUB` |
| 20 | Money at the nightclub, top layer | `CASH_NIGHTCLUB_TOPMOST` |
| 21 | Social media earnings | `CASH_SOCIAL_MEDIA` |
| 22 | Social media earnings, top layer | `CASH_SOCIAL_MEDIA_TOPMOST` |
| 23 | Messages during a cutscene | `FEED_CINEMATIC_TICKER` |
| 24 | Help messages | `FEED_HELP` |
| 25 | Place, message | `FEED_LOCATION` |
| 26 | Mission messages | `FEED_MISSION` |
| 27 | Subtitles | `FEED_SUBTITLES` |
| 28 | Message feed | `FEED_TICKER` |
| 29 | Notification | `FEED_TOAST` |
| 30 | Purchases and payments | `FEED_TRANSACTION` |
| 31 | Transport messages | `FEED_TRANSPORTATION` |
| 32 | Score and timer message | `FEED_SCORETIMER_MESSAGE` |
| 33 | District name | `FEED_AREA_NAME` |
| 34 | Minimap | `RADAR` |
| 35 | Points of interest | `POINTS_OF_INTEREST` |
| 36 | Crosshair | `RETICLE` |
| 37 | Wanted stars | `WANTED` |
| 38 | Weapon and ammunition | `WEAPON_AND_AMMO` |
| 39 | Score and timer | `SCORETIMER` |
| 40 | Marks above characters | `OVERHEADS` |
| 41 | Name above a character | `OVERHEAD_NAME` |
| 42 | Objective | `OBJECTIVE` |
| 43 | Objective, on the map | `OBJECTIVE_MAP` |
| 44 | Objective kept in memory | `CACHED_OBJECTIVE` |
| 45 | Short notification | `FEED_LHM_TOAST` |
| 46 | Quick select | `QUICK_SELECT` |
| 47 | Large message across the screen | `FEED_SHARD` |
| 48 | Message near the crosshair | `FEED_RETICLE` |
| 50 | Camera mode | `PLAYER_CAMERA_MODE_UI` |
| 51 | Helper text | `HELPER_TEXT` |
| 52 | Mission name | `FEED_MISSION_NAME` |
| 53 | Cash, very top layer | `TOP_DRAW_CASH` |
| 54 | Multiplayer display | `MP_GENERIC_HUD` |
| 55 | Timers at the bottom right | `HUD_MODULAR_BOTTOM_RIGHT_TIMERS` |
| 56 | Small scoreboard | `MINI_SCOREBOARD` |
| 57 | Minimap, warning | `RADAR_FORCESHOW_WARNING` |
| 58 | Hand slots | `HANDSLOTS` |
| 59 | Player's gauges, top left | `PLAYER_STATUS` |
| 60 | Special ability | `PLAYER_SPECIAL_ABILITY` |
| 61 | Phone | `CELLPHONE` |
| 62 | Health | `PLAYER_HEALTH` |
| 63 | Stamina | `PLAYER_STAMINA` |
| 64 | Armour | `PLAYER_ARMOR` |
| 65 | Notification centre | `NOTIFICATION_CENTER` |
| 66 | Notification centre, simple version | `NOTIFICATION_CENTER_SIMPLE` |
| 67 | Card of an item you look at | `ITEM_BROWSING_CARD` |
| 68 | Vehicle card | `PLAYER_VEHICLE` |
| 69 | Character switch | `CHARACTER_SWITCH` |
| 70 | Vehicle tracker | `VEHICLE_TRACKER` |
| 71 | Race countdown (3, 2, 1) | `RACE_COUNTDOWN` |
| 72 | Card of a map icon | `BLIP_INFO_CARD` |
| 73 | Cash gained or lost | `CASH_CHANGED` |
| 74 | Cash gained or lost, top layer | `CASH_CHANGED_TOPMOST` |
| 75 | Utility bar, hint | `UTILITY_BAR_HINT` |
| 76 | Notification bar | `NOTIFICATION_BAR` |
| 77 | Button prompts in the world | `IN_WORLD_INPUT_HINTS` |
| 78 | Button prompts in the world, and choice of action | `IN_WORLD_INPUT_HINTS_AND_PROMPT_PICKER` |
| 79 | Quick navigation prompt | `QUICK_NAV_PROMPT` |
| 80 | Dead, arrested or mission failed | `WASTED_BUSTED_FAILED` |
| 81 | Dead, arrested or mission failed, behind the fade | `WASTED_BUSTED_FAILED_UNDER_FADE` |
| 82 | Tasks, messages | `FEED_TASK` |
| 83 | Tasks, reminder | `TASKS_REMINDER` |
| 84 | Vehicle fuel | `PLAYER_VEHICLE_FUEL` |
| 85 | Modular display | `HUD_MODULAR` |
| 86 | Modular display, top centre | `HUD_MODULAR_TOP_CENTRAL_ELEMENTS` |
| 87 | Oxygen | `PLAYER_OXYGEN` |
| 88 | Compass | `COMPASS` |
| 89 | Message in the centre | `CENTRAL_FEED_MESSAGE` |
| 90 | Vehicle gauges | `PLAYER_VEHICLE_METERS` |
| 91 | Discovery panel | `DISCOVERY_PANEL` |
| 92 | Direction arrow | `DIRECTION_INDICATOR` |
| 93 | Player menu | `PLAYER_MENU` |
| 94 | Player menu, task in the list | `PLAYER_MENU_TASKS_LIST_ITEM` |
| 95 | Vehicle card, details | `PLAYER_VEHICLE_INFO` |
| 96 | Police heat, details | `PLAYER_HEAT_INFO` |
| 97 | Map tooltip | `MAP_TOOLTIP_CARD` |
| 98 | Threat ring | `THREAT_RING` |
| 99 | Mini-games | `HUD_MICROGAMES` |
| 100 | Security camera indicator | `CCTV_INDICATOR` |
| 101 | Mission passed | `MISSION_COMPLETE_STINGER` |
| 102 | Ping wheel | `PING_WHEEL` |
| 103 | Parachute | `PARACHUTE_INDICATOR` |
| 104 | Temperament gauge | `TEMPERAMENT_METER` |
| 105 | Rampage icon | `RAMPAGE_ICON` |
| 106 | Activity hub, statistics | `ACTIVITY_HUB_STAT_INFO_PANEL` |
| 107 | Choice screen, statistics | `PICKER_STAT_INFO_PANEL` |
| 108 | End screen, help | `END_SCREEN_HELP_TEXT` |
| 109 | Statistics panel | `HUD_STAT_INFO_PANEL` |
| 110 | Loading wheel | `BUSY_SPINNER` |
| 111 | Point of interest, tooltip | `HUD_POI_TOOLTIP_CARD` |
| 112 | Tooltip that stays | `STICKY_TOOLTIP_CARD` |
| 113 | Mission messages, space | `FEED_MISSION_SPACER` |
| 114 | Assistant | `AI_ASSISTANT` |
| 115 | Live stream on social media | `SOCIAL_MEDIA_LIVE_STREAM` |
| 116 | Clock above the minimap | `RADAR_CLOCK` |
| 117 | Map, clock | `MAP_CLOCK` |
| 118 | Map, wanted stars | `MAP_WANTED` |
| 119 | Map, police heat | `MAP_PLAYER_HEAT_INFO` |
| 120 | Map, cash on hand | `MAP_CASH` |
| 121 | Map, money in the bank | `MAP_CASH_BANKED` |
| 122 | Map, stolen money | `MAP_CASH_LOOTED` |
| 123 | Dot at the centre of the screen | `PERSISTENT_CENTER_DOT` |
| 124 | Arcade games, menus | `ARCADE_MENUS` |

## Settings of a character

For [SetPedConfigFlag](natives/PED/SetPedConfigFlag.md).

```lua
SetPedConfigFlag(ped, 1, true)
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Allow medics to provide care | `PCF_AllowMedicsToAttend` |
| 3 | Prevent being dragged out of a vehicle | `PCF_DontAllowToBeDraggedOutOfVehicle` |
| 5 | Has a bounty | `PCF_HasBounty` |
| 6 | Prevent ejection through the windscreen | `PCF_DisableExitThroughWindscreen` |
| 7 | Do not affect the wanted level | `PCF_DontInfluenceWantedLevel` |
| 8 | Disable target lock on passers-by | `PCF_DisableLockonToRandomPeds` |
| 9 | Allow locking onto friendly players | `PCF_AllowLockonToFriendlyPlayers` |
| 12 | Force aiming | `PCF_ForcedAim` |
| 13 | Guide the arm when opening a door | `PCF_OpenDoorArmIK` |
| 19 | Keep weapon holstered until firing | `PCF_KeepWeaponHolsteredUnlessFired` |
| 21 | Fall out of the vehicle on death | `PCF_FallsOutOfVehicleWhenKilled` |
| 22 | Leave a burning vehicle | `PCF_GetOutBurningVehicle` |
| 23 | Run from fires and explosions | `PCF_RunFromFiresAndExplosions` |
| 24 | Treat as a player for targeting | `PCF_TreatAsPlayerDuringTargeting` |
| 25 | Disable melee combat | `PCF_DisableMelee` |
| 26 | Suppress reactions to melee hits | `PCF_DisableMeleeHitReactions` |
| 27 | Requisition a vehicle instead of forcibly removing its driver | `PCF_WillCommandeerRatherThanJack` |
| 28 | Face left in cover | `PCF_ForcePedToFaceLeftInCover` |
| 29 | Face right in cover | `PCF_ForcePedToFaceRightInCover` |
| 30 | Prevent turning in cover | `PCF_BlockPedFromTurningInCover` |
| 31 | Keep the relationship group after cleanup | `PCF_KeepRelationshipGroupAfterCleanUp` |
| 32 | Suppress reactions to being pulled out of a vehicle | `PCF_PreventPedFromReactingToBeingJacked` |
| 33 | Allow attacking allies | `PCF_CanAttackFriendly` |
| 34 | Allow pulling any player out of a vehicle | `PCF_WillJackAnyPlayer` |
| 36 | Prevent climbing ladders | `PCF_DisableLadderClimbing` |
| 37 | Allow ragdoll in an overturned vehicle | `PCF_CanActivateRagdollWhenVehicleUpsideDown` |
| 38 | Always respond to cries for help | `PCF_AlwaysRespondToCriesForHelp` |
| 39 | Prevent blood pools | `PCF_DisableBloodPoolCreation` |
| 41 | Avoid entering vehicles in the player's group | `PCF_DontEnterVehiclesInPlayersGroup` |
| 42 | Block all melee taunts | `PCF_PreventAllMeleeTaunts` |
| 43 | Always spot approaching vehicles | `PCF_AlwaysSeeApproachingVehicles` |
| 44 | Allow the player to interrupt entry or exit | `PCF_AllowPlayerToInterruptVehicleEntryExit` |
| 45 | Attack law enforcement only if the player is wanted | `PCF_OnlyAttackLawIfPlayerIsWanted` |
| 46 | Prevent the person who pulled me out from getting in | `PCF_PedsJackingMeDontGetIn` |
| 47 | Ignore animation interruptions | `PCF_PedIgnoresAnimInterruptEvents` |
| 48 | In custody | `PCF_IsInCustody` |
| 49 | Use standard thresholds for bump reactions | `PCF_ForceStandardBumpReactionThresholds` |
| 50 | Police attack only if the player is wanted | `PCF_LawWillOnlyAttackIfPlayerIsWanted` |
| 51 | Prevent automatic switch to the driver's seat | `PCF_PreventAutoShuffleToDriversSeat` |
| 52 | Use kinematic mode when stationary | `PCF_UseKinematicModeWhenStationary` |
| 53 | Stay idle by default on foot | `PCF_DoNothingWhenOnFootByDefault` |
| 54 | Do not reactivate ragdoll on contact with a person after death | `PCF_DontReactivateRagdollOnPedCollisionWhenDead` |
| 55 | Do not activate ragdoll on vehicle impact after death | `PCF_DontActivateRagdollOnVehicleCollisionWhenDead` |
| 56 | Has been in armed combat | `PCF_HasBeenInArmedCombat` |
| 57 | Nobody steers around this character | `PCF_Avoidance_Ignored_by_All` |
| 58 | Use a specified group seat | `PCF_ForcedToUseSpecificGroupSeatIndex` |
| 59 | Suppress explosion reactions | `PCF_DisableExplosionReactions` |
| 60 | Stay in cover | `PCF_ForcedToStayInCover` |
| 61 | Generate sound events | `PCF_GeneratesSoundEvents` |
| 62 | Allow targeting inside a vehicle | `PCF_AllowToBeTargetedInAVehicle` |
| 63 | Wait for a clear direct exit | `PCF_WaitForDirectEntryPointToBeFreeWhenExiting` |
| 64 | Exit the vehicle with a single press | `PCF_OnlyRequireOnePressToExitVehicle` |
| 65 | Force exit into free fall | `PCF_ForceExitToSkyDive` |
| 66 | Block exit into free fall | `PCF_DisableExitToSkyDive` |
| 67 | Disable pedestrian avoidance | `PCF_DisablePedAvoidance` |
| 69 | Prevent panic in vehicles | `PCF_DisablePanicInVehicle` |
| 70 | Allow detaching a trailer | `PCF_AllowedToDetachTrailer` |
| 72 | Leave the engine running when exiting | `PCF_LeaveEngineOnWhenExitingVehicles` |
| 73 | Disable texting animations | `PCF_PhoneDisableTextingAnimations` |
| 74 | Disable phone call animations | `PCF_PhoneDisableTalkingAnimations` |
| 75 | Disable phone camera animations | `PCF_PhoneDisableCameraAnimations` |
| 76 | Allow using nearby cover | `PCF_AllowNearbyCoverUsage` |
| 77 | Allow police to attack a player who is not wanted | `PCF_CanAttackNonWantedPlayerAsLaw` |
| 78 | Allow AI to drive with the player in the back | `PCF_AICanDrivePlayerAsRearPassenger` |
| 79 | Allow injured movement for a mission character | `PCF_AllowMissionPedToUseInjuredMovement` |
| 80 | Avoid lower priority seats | `PCF_PreventUsingLowerPrioritySeats` |
| 81 | Teleport to the leader's vehicle | `PCF_TeleportToLeaderVehicle` |
| 82 | Hide the police officer's map icon | `PCF_DontBlipCop` |
| 83 | Kill when trapped | `PCF_KillWhenTrapped` |
| 84 | Avoid tear gas | `PCF_AvoidTearGas` |
| 85 | Only use the assigned seat when boarding a helicopter in a group | `PCF_OnlyUseForcedSeatWhenEnteringHeliInGroup` |
| 86 | Charge now | `PCF_ShouldChargeNow` |
| 89 | Throw a smoke grenade now | `PCF_ShouldThrowSmokeGrenadeNow` |
| 90 | Prevent jumping out of vehicles after the leader | `PCF_DisableJumpingFromVehiclesAfterLeader` |
| 92 | Automatic doors ignore this character | `PCF_IgnoredByAutoOpenDoors` |
| 94 | Fall on slight contact with the player | `PCF_ActivateRagdollFromMinorPlayerContact` |
| 96 | Do not behave as law enforcement | `PCF_DontBehaveLikeLaw` |
| 97 | Prevent police from investigating a body | `PCF_DisablePoliceInvestigatingBody` |
| 98 | Disable talking to this character | `PCF_DisableTalkTo` |
| 99 | Hide the map icon | `PCF_DontBlip` |
| 100 | Ignore leg positioning limits | `PCF_IgnoreLegIkRestrictions` |
| 103 | Prevent pulling players out of vehicles | `PCF_NotAllowedToJackAnyPlayers` |
| 105 | Prevent takedowns | `PCF_CannotBeTakenDown` |
| 106 | Die from a single shot | `PCF_OneShotWillKillPed` |
| 108 | Prevent the player from automatically holstering weapons | `PCF_DisablePlayerAutoHolster` |
| 113 | Cannot witness crimes | `PCF_CantWitnessCrimes` |
| 117 | Force bleeding | `PCF_ForceBleeding` |
| 120 | Enable companion AI analysis | `PCF_EnableCompanionAIAnalysis` |
| 121 | Enable companion AI support | `PCF_EnableCompanionAISupport` |
| 122 | Disable dragging a companion | `PCF_DisableCompanionDragging` |
| 123 | Request stealth movement | `PCF_RequestStealthMovement` |
| 125 | Prevent damage from being dragged | `PCF_DisableDragDamage` |
| 127 | Always leave the train on arrival | `PCF_AlwaysLeaveTrainUponArrival` |
| 131 | Prevent grappling by the player | `PCF_DisableGrappleByPlayer` |
| 132 | Prevent grappling by AI | `PCF_DisableGrappleByAi` |
| 135 | Disable evasive steps | `PCF_DisableEvasiveStep` |
| 137 | Allow ally revival | `PCF_EnableAllyRevive` |
| 142 | Ducking in a vehicle | `PCF_IsDuckingInVehicle` |
| 144 | Keep the body in the world | `PCF_CorpseIsPersistent` |
| 145 | Force melee damage | `PCF_ForceMeleeDamage` |
| 164 | Give a mission character the default ambient task | `PCF_GiveAmbientDefaultTaskIfMissionPed` |
| 165 | Disable counterattacks | `PCF_DisableCounterAttacks` |
| 168 | Avoid confronting criminals | `PCF_DontConfrontCriminal` |
| 169 | Prevent picking up items | `PCF_DisablePickups` |
| 174 | Prevent switching melee targets | `PCF_DisableMeleeTargetSwitch` |
| 175 | Ready to be intimidated | `PCF_ReadyToBeIntimidated` |
| 176 | Disable AI weapon blocking | `PCF_DisableAIWeaponBlocking` |
| 180 | Keep tasks after cleanup | `PCF_KeepTasksAfterCleanUp` |
| 181 | Allow minor reactions during missions | `PCF_AllowMinorReactionsAsMissionPed` |
| 182 | Force death inside the car | `PCF_ForceDieInCar` |
| 183 | Hostile to the player | `PCF_PedIsEnemyToPlayer` |
| 184 | Skip scenario exit clearance checks | `PCF_NeverDoScenarioExitProbeChecks` |
| 185 | Skip scenario navigation checks | `PCF_NeverDoScenarioNavChecks` |
| 186 | Exit the scenario normally at the next script command | `PCF_ForcePlayNormalScenarioExitOnNextScriptCommand` |
| 187 | Exit the scenario immediately at the next script command | `PCF_ForcePlayImmediateScenarioExitOnNextScriptCommand` |
| 188 | Flee the scenario at the next script command | `PCF_ForcePlayFleeScenarioExitOnNextScriptCommand` |
| 192 | Block events caused by bodies | `PCF_BlockDeadBodyEvents` |
| 193 | Do not attack a player who is not wanted | `PCF_DontAttackPlayerWithoutWantedLevel` |
| 196 | Prevent cowering while in cover | `PCF_BlockCoweringInCover` |
| 197 | Prevent changing weapons | `PCF_BlockWeaponSwitching` |
| 198 | Stop firing on impact | `PCF_StopWeaponFiringOnImpact` |
| 201 | Steer around pedestrians | `PCF_SteersAroundPeds` |
| 202 | Steer around vehicles | `PCF_SteersAroundVehicles` |
| 203 | Body blocks paths after death | `PCF_BlocksPathingWhenDead` |
| 205 | Allow looking toward nearby activity | `PCF_CanAmbientHeadtrack` |
| 207 | Reset the last vehicle on exit | `PCF_ResetLastVehicleOnVehicleExit` |
| 209 | Disable critical hits | `PCF_NoCriticalHits` |
| 210 | Use only upper-body damage animations | `PCF_UpperBodyDamageAnimsOnly` |
| 211 | Can drown in water | `PCF_DrownsInWater` |
| 212 | Die immediately when swimming | `PCF_DiesInstantlyWhenSwimming` |
| 213 | Drown in a sinking vehicle | `PCF_DrownsInSinkingVehicle` |
| 214 | Disable blocking with a weapon | `PCF_DisableWeaponBlocking` |
| 215 | Stay in the car during a hijacking | `PCF_StayInCarOnJack` |
| 216 | Can be shot inside a vehicle | `PCF_CanBeShotInVehicle` |
| 219 | Allow player lock-on even if friendly | `PCF_AllowPlayerLockOnIfFriendly` |
| 220 | Allow targeting without line of sight | `PCF_TargettableWithNoLos` |
| 222 | Never leave the group | `PCF_NeverLeavesGroup` |
| 223 | Stay out of the leader's vehicle | `PCF_DontEnterLeadersVehicle` |
| 225 | Stay on the boat after the mission | `PCF_WillRemainOnBoatAfterMissionEnds` |
| 229 | Disable evasive dives | `PCF_DisableEvasiveDives` |
| 232 | Treat disliked characters as enemies in combat | `PCF_TreatDislikeAsHateWhenInCombat` |
| 233 | Treat all non-allies as enemies in combat | `PCF_TreatNonFriendlyAsHateWhenInCombat` |
| 235 | Disable avoidance in traffic | `PCF_DisableInTrafficAvoidance` |
| 236 | Disable all avoidance | `PCF_DisableAllAvoidance` |
| 237 | Force interaction lock on the target | `PCF_ForceInteractionLockonOnTargetPed` |
| 241 | Disable interaction lock on the target | `PCF_DisableInteractionLockonOnTargetPed` |
| 242 | Prevent melee knockouts | `PCF_DisableMeleeKnockout` |
| 245 | Suppress graphic head injuries | `PCF_DisableHeadGore` |
| 246 | Suppress graphic limb injuries | `PCF_DisableLimbGore` |
| 253 | Do not look for transport to follow the leader | `PCF_DontFindTransportToFollowLeader` |
| 256 | Do not stop for trains | `PCF_DontStopForTrains` |
| 259 | Allow transitions to this vehicle | `PCF_EnableAsVehicleTransitionDestination` |
| 262 | Follow racing lines | `PCF_UseRacingLines` |
| 264 | Allow a mission character to be knocked out | `PCF_AllowMissionPedKnockOut` |
| 271 | Force injured movement | `PCF_ForceInjuredMovement` |
| 272 | Block lethal melee moves | `PCF_DisableLethalMeleeActions` |
| 273 | Disable all melee takedowns | `PCF_DisableAllMeleeTakedowns` |
| 284 | Do not back away when intimidated | `PCF_DisableIntimidationBackingAway` |
| 289 | Prevent escape during a robbery | `PCF_BlockRobberyInteractionEscape` |
| 292 | Allow interaction lock during combat | `PCF_AllowInCombatInteractionLockonOnTargetPed` |
| 294 | Ignore weapon wear | `PCF_IgnoreWeaponDegradation` |
| 295 | Force weapon fire on impact | `PCF_ForceWeaponFiringOnImpact` |
| 298 | Block vehicle transitions | `PCF_DisableVehicleTransitions` |
| 303 | Allow slipstreaming | `PCF_AllowSlipstream` |
| 310 | Allow losing accessories when hurt | `PCF_CanLosePropsOnDamage` |
| 314 | Suppress death effects | `PCF_SuppressDeathFX` |
| 315 | Ready to be robbed | `PCF_ReadyToBeRobbed` |
| 317 | Disable behavior for fatal injuries | `PCF_DisableFatallyWoundedBehaviour` |
| 322 | Prevent interaction with animals | `PCF_DisableInteractionWithAnimals` |
| 323 | Suppress the response to getting stuck | `PCF_DisableStuckResponse` |
| 332 | Offer an item when confronted by a robber | `PCF_ForceOfferItemOnReceivingRobberyInteraction` |
| 334 | Performing a gesture | `PCF_IsPerformingEmote` |
| 335 | Performing a gesture with a weapon | `PCF_IsPerformingWeaponEmote` |
| 346 | Kicking a door | `PCF_IsKickingDoor` |
| 347 | Allow forcing doors open during combat | `PCF_AllowDoorBargingUnderCombat` |
| 352 | Prevent intoxication from wearing off | `PCF_DisableDrunkDecay` |
| 356 | Prevent slowing to a lower gait | `PCF_DisableGaitReduction` |
| 359 | Always resist player robbery attempts | `PCF_AlwaysRejectPlayerRobberyAttempt` |
| 368 | Prevent forcing doors open | `PCF_DisableDoorBarge` |
| 369 | Disable the door interaction task | `PCF_DisableDoorInteractionTask` |
| 375 | Allow mission characters to flee | `PCF_AllowMissionPedToFlee` |
| 378 | Force a knockout | `PCF_ForcePedKnockOut` |
| 390 | Disable seated scenarios | `PCF_DisableSittingScenarios` |
| 391 | Disable rest scenarios | `PCF_DisableRestingScenarios` |
| 392 | Disable automatic rest scenarios | `PCF_DisableAutoRestingScenarios` |
| 396 | Allow interaction even with player controls disabled | `PCF_CanInteractWithPlayerEvenIfInputsDisabled` |
| 405 | Die instantly from an animal's melee attack | `PCF_DiesInstantlyToMeleeFromAnimals` |
| 416 | Allow robbery while injured | `PCF_AllowRobberyWhenInjured` |
| 423 | Prevent friendly animals from following | `PCF_DisableFriendlyAmbientAnimalFollowing` |
| 424 | Disable the reload multiplier | `PCF_DisableReloadMultiplier` |
| 427 | Prevent walking away | `PCF_DisableWalkAway` |
| 429 | Do not flee from dropped animals | `PCF_DontFleeFromDroppedAnimals` |
| 433 | Disable tactical analysis | `PCF_DisableTacticalAnalysis` |
| 439 | Use racing lines to follow the player | `PCF_UseRacingLinesToFollowPlayer` |
| 443 | Run to board when following the leader | `PCF_FollowLeaderRunToEnterTransport` |
| 444 | Player's body | `PCF_PlayerCorpse` |
| 447 | Do not create a combat map icon | `PCF_DontCreateCombatBlip` |
| 451 | Disable camera aim assistance | `PCF_DisableCameraAimAssist` |
| 463 | Never kill when trapped | `PCF_NeverKillWhenTrapped` |
| 464 | Allow attacks by allies | `PCF_CanBeAttackedByFriendlyPed` |
| 473 | Tranquilized | `PCF_IsTranquilized` |
| 476 | Disable injured movement | `PCF_DisableInjuredMovement` |
| 477 | Keep the limp body floating indefinitely | `PCF_RagdollFloatsIndefinitely` |
| 487 | Give ragdoll physics high priority | `PCF_HighPriorityRagdoll` |
| 492 | Disable camera aim assist on this character | `PCF_DisableCameraAimAssistOnThisPed` |
| 496 | Allow melee knockouts | `PCF_AllowMeleeKnockout` |
| 497 | Disable melee blocking | `PCF_DisableMeleeBlocking` |
| 520 | Show a map icon when nearby | `PCF_BlipOnProximity` |
| 521 | Prevent crash damage | `PCF_DisableCrashDamage` |
| 524 | Prevent sliding over the bonnet | `PCF_DisableBonnetSlide` |
| 527 | Disable jumping | `PCF_DisableJumping` |
| 528 | Disable climbing | `PCF_DisableClimbing` |
| 529 | Disable automatic jumps | `PCF_DisableAutoJumping` |
| 532 | Only allow climbing over obstacles | `PCF_ClimbOverOnly` |
| 533 | Disable dancing | `PCF_DisableDancing` |
| 534 | Force companion entry | `PCF_ForceBuddyEntry` |
| 540 | Provide unlimited stamina | `PCF_InfiniteStamina` |
| 544 | Force aiming at the head | `PCF_ForceAimAtHead` |
| 545 | Force the player to aim at the head | `PCF_ForcePlayerAimAtHead` |
| 546 | Leave the vehicle door open | `PCF_DontCloseVehicleDoor` |
| 547 | Disable ambient conversations | `PCF_DisableAmbientConversations` |
| 574 | Suppress the airborne event | `PCF_SuppressInAirEvent` |
| 580 | Entering cover | `PCF_IsEnteringCover` |
| 581 | Leaving cover | `PCF_IsExitingCover` |
| 591 | Ignore combat taunts | `PCF_IgnoreCombatTaunts` |
| 592 | Seek cover when the leader stops | `PCF_IfLeaderStopsSeekCover` |
| 602 | Force the player to fire | `PCF_ForcePlayerFiring` |
| 615 | Force back against a wall in cover | `PCF_ForceBackAgainstWallCover` |
| 618 | Enable ghost mode | `PCF_EnableGhostMode` |
| 621 | Sprint without using energy | `PCF_DontUseSprintEnergy` |
| 628 | Suppress the wall impact animation | `PCF_DisableWallHitAnimation` |
| 630 | Stop speech from moving the mouth | `PCF_DisableVoiceDrivenMouthMovement` |
| 631 | Suppress vehicle damage reactions | `PCF_DisableVehicleDamageReactions` |
| 633 | Disable controls for throwing carried objects | `PCF_DisableThrowCarriableInputs` |
| 634 | Disable talking | `PCF_DisableTalk` |
| 635 | Stop stamina recovery | `PCF_DisableStaminaRegen` |
| 638 | Disable secondary animation tasks | `PCF_DisableSecondaryAnimationTasks` |
| 640 | Prevent animals from targeting this character | `PCF_CannotBeTargetedByAnimals` |
| 642 | Prevent crouching in cover | `PCF_DisableCrouchWhileInCover` |
| 644 | Prevent ragdoll on collision during a jump | `PCF_DisableJumpRagdollOnCollision` |
| 646 | Disable parachuting | `PCF_DisableParachuting` |
| 648 | Disable the torch | `PCF_DisableFlashLight` |
| 649 | Disable combat audio | `PCF_DisableCombatAudio` |
| 650 | Disable ambient melee moves | `PCF_DisableAmbientMeleeMoves` |
| 651 | Allow special abilities in vehicles | `PCF_AllowSpecialAbilityInVehicle` |
| 660 | Prevent material collision damage | `PCF_DisableMaterialCollisionDamage` |
| 661 | Disable friendly lock-on in multiplayer | `PCF_DisableMPFriendlyLockon` |
| 668 | Disable dynamic player scenarios | `PCF_DisableDynamicPlayerScenarios` |
| 672 | Disable controls for dropping carried objects | `PCF_DisableDropCarriableInputs` |
| 681 | Disable ambient combat taunts | `PCF_DisableAmbientCombatTaunts` |
| 696 | Disable dialogue after a bump | `PCF_DisableBumpDialogue` |
| 712 | Hide player interaction lock-on prompts | `PCF_DisableInteractionLockonPromptsForPlayer` |
| 715 | Disable ambient prompts | `PCF_DisableAmbientPrompts` |
| 716 | Suppress reactions to possible explosions | `PCF_DisablePotentialBlastReactions` |
| 717 | Silence friendly reactions to gunfire | `PCF_DisableFriendlyGunReactAudio` |
| 719 | Disable action mode | `PCF_DisableActionMode` |
| 722 | Block weapon reactions unless dead | `PCF_BlockWeaponReactionsUnlessDead` |
| 724 | Disable player lock-on | `PCF_DisablePlayerLockon` |
| 729 | Intimidated | `PCF_IsIntimidated` |
| 730 | Use kinematic physics | `PCF_UseKinematicPhysics` |
| 734 | Prevent fleeing after intimidation | `PCF_PreventFleeFromIntimidatedTask` |
| 737 | Block weapon fire | `PCF_BlockWeaponFire` |
| 738 | Disable door interaction | `PCF_DisableDoorInteraction` |
| 741 | Prevent companion entry | `PCF_BlockBuddyEntry` |
| 742 | Hide the dance prompt | `PCF_DisableDancingPrompt` |
| 752 | Prevent revival | `PCF_DisablePedRevival` |
| 772 | Prevent the player from taking cover | `PCF_DisablePlayerTakeCover` |
| 774 | Force sliding down ladders | `PCF_ForceLadderSlide` |
| 786 | Disable bleeding | `PCF_DisablePedBleeding` |
| 824 | Racing | `PCF_IsRacing` |
| 826 | Disable aiming during robbery | `PCF_DisableRobberyAiming` |
| 867 | Suppress reactions to projectile hits | `PCF_DisableProjectileHitReactions` |
| 897 | Disable target tagging | `PCF_DisableTargetTagging` |
| 945 | Allow fish out of water | `PCF_FishAllowedOutOfWater` |
| 983 | Prevent seeing | `PCF_CannotSee` |
| 999 | Hide prompts to close doors | `PCF_DisableDoorClosePrompts` |
| 1035 | Suppress reactions in vehicles | `PCF_BlockInVehicleReactions` |
| 1040 | Disable vehicle landing gear | `PCF_DisableVehicleLandingGear` |
| 1058 | Disable interaction lock from a vehicle on this character | `PCF_DisableInteractionLockonOnTargetPedFromVehicle` |
| 1061 | Block influence spheres | `PCF_BlockInfluenceSpheres` |
| 1086 | Prevent quick draws | `PCF_DisableQuickDraw` |
| 1104 | Ignore water currents | `PCF_IgnoreWaterCurrent` |

## How a character fights

For [SetPedCombatAttributes](natives/PED/SetPedCombatAttributes.md).

```lua
SetPedCombatAttributes(ped, 2, true)
```

| Number | What it does | Name in the game |
|---|---|---|
| 2 | Allow aerial dogfights | `AllowDogFighting` |
| 3 | Allow shooting a one-handed weapon out of a hand | `EnableShootOneHandedGunOutOfHand` |
| 5 | Allow avoiding off-road routes in a chase | `AllowedToAvoidOffroadDuringVehicleChase` |
| 6 | Always equip the best weapon | `AlwaysEquipBestWeapon` |
| 7 | Always fight | `AlwaysFight` |
| 8 | Always flee | `AlwaysFlee` |
| 10 | Fire blindly from cover | `BlindFireInCover` |
| 13 | Allow arrests | `CanArrest` |
| 15 | Allow being overwhelmed | `CanBeOverwhelmed` |
| 16 | Allow charging | `CanCharge` |
| 17 | Chase the target on foot | `CanChaseTargetOnFoot` |
| 18 | Fight as a lone helicopter pilot | `CanCombatAsLoneHeliPilot` |
| 19 | Allow commandeering vehicles | `CanCommandeerVehicles` |
| 20 | Allow cruising and blocking in a vehicle | `CanCruiseAndBlockInVehicle` |
| 21 | Allow evasive manoeuvres in helicopter combat | `CanEvadeInHeliCombat` |
| 22 | Allow executing the target | `CanExecuteTarget` |
| 23 | Fight armed opponents while unarmed | `CanFightArmedPedsWhenNotArmed` |
| 24 | Allow ignoring the penalty for blocked sight | `CanIgnoreBlockedLosWeighting` |
| 25 | Allow investigation | `CanInvestigate` |
| 27 | See submerged characters | `CanSeeUnderwaterPeds` |
| 28 | Shoot without a clear line of sight | `CanShootWithoutLos` |
| 29 | Allow taunting from a vehicle | `CanTauntInVehicle` |
| 31 | Allow radio use | `CanUseRadio` |
| 33 | Clear the main defence area on arrival | `ClearPrimaryDefensiveAreaWhenReached` |
| 37 | Do not switch from pursuit to blocking | `DisableBlockFromPursueDuringVehicleChase` |
| 38 | Suppress reactions to bullets | `DisableBulletReactions` |
| 40 | Disable adjustments to the cover arc | `DisableCoverArcAdjustments` |
| 41 | Do not cruise ahead while blocking a vehicle | `DisableCruiseInFrontDuringBlockDuringVehicleChase` |
| 42 | Disable entry reactions | `DisableEntryReactions` |
| 43 | Prevent fleeing combat | `DisableFleeFromCombat` |
| 47 | Do not pin opponents down | `DisablePinDownOthers` |
| 48 | Prevent being pinned down | `DisablePinnedDown` |
| 49 | Do not pull alongside during a chase | `DisablePullAlongsideDuringVehicleChase` |
| 50 | Ignore a companion being shot | `DisableReactToBuddyShot` |
| 53 | Disable secondary targets | `DisableSecondaryTarget` |
| 55 | Disable shooting guns out of hands | `DisableShootGunOutOfHand` |
| 56 | Do not shoot the last gun out of a hand | `DisableShootLastGunOutOfHand` |
| 58 | Disable spinout manoeuvres during a chase | `DisableSpinOutDuringVehicleChase` |
| 59 | Reject tactical positions without clear sight | `DisableTacticalPointsWithoutClearLos` |
| 60 | Keep the same target during a vehicle pursuit | `DisableTargetChangesDuringVehiclePursuit` |
| 61 | Shoot from a moving vehicle | `DoDrivebys` |
| 63 | Use tactical positions while defending | `EnableTacticalPointsWhenDefensive` |
| 64 | Flee if the vehicle is damaged | `FleeIfVehicleDamaged` |
| 65 | Flee while in a vehicle | `FleeWhilstInVehicle` |
| 68 | Force sideways movement | `ForceStrafe` |
| 72 | Simply follow the vehicle | `JustFollowVehicle` |
| 75 | Allow leaving vehicles | `LeaveVehicles` |
| 76 | Keep a minimum distance from the target | `MaintainMinDistanceToTarget` |
| 77 | Reach the location before looking for cover | `MoveToLocationBeforeCoverSearch` |
| 78 | Engage on reaching the defence area | `OpenCombatWhenDefensiveAreaIsReached` |
| 79 | Use perfect accuracy | `PerfectAccuracy` |
| 80 | Allow charging beyond the defence area | `PermitChargeBeyondDefensiveArea` |
| 81 | Prefer aerial combat when flying | `PreferAirCombatWhenInAircraft` |
| 85 | Prefer melee combat | `PreferMelee` |
| 86 | Prefer targets other than aircraft | `PreferNonAircraftTargets` |
| 87 | Avoid tackling when possible | `PreferNotToTackle` |
| 89 | Stop if the target flees the defence area | `QuitWhenTargetFleesDefensiveArea` |
| 90 | Stop if the target flees the fight | `QuitWhenTargetFleesInteractionFight` |
| 93 | Aim only on the current side of the vehicle | `RestrictInVehicleAimingToCurrentSide` |
| 96 | Advance if no cover is found | `SwitchToAdvanceIfCantFindCover` |
| 97 | Switch to defence in cover | `SwitchToDefensiveIfInCover` |
| 98 | Take position by the vehicle after a chase | `TakePositionAtVehicleAfterPursuit` |
| 99 | Treat the character as in combat | `TreatAsInCombat` |
| 102 | Use cover | `UseCover` |
| 106 | Apply enemy accuracy scaling | `UseEnemyAccuracyScaling` |
| 111 | Adjust firing rate to proximity | `UseProximityFiringRate` |
| 113 | Check for allies in the line of fire with a swept sphere | `UseSweptSphereFriendlyBlockingDetection` |
| 115 | Use a vehicle | `UseVehicle` |
| 116 | Attack with a vehicle | `UseVehicleAttack` |
| 117 | Attack with vehicles equipped with mounted guns | `UseVehicleAttackIfVehicleHasMountedGuns` |
| 118 | Drag injured characters to safety | `WillDragInjuredPedsToSafety` |
| 120 | Prevent helicopters from fleeing gunfire | `DisableHeliFleeFromGunshots` |
| 122 | Flee if the target injures a passenger | `FleeIfAnyPassengerDamagedByTarget` |
| 123 | Wait for a siege before fleeing | `WaitToFleeUntilSiege` |
| 124 | Wait for a breach before fleeing | `WaitToFleeUntilBreach` |
| 125 | Allow shooting tyres from a moving vehicle | `ForceAllowDrivebyShootTires` |
| 126 | Do not shoot at targets on foot during a drive-by | `DisableDrivebyTargetOnFoot` |
| 127 | Allow shooting from boats | `CanShootFromBoat` |
| 134 | Pick up better weapons | `AllowPickupBetterWeapons` |
| 135 | Disable vehicle pursuit | `DisableVehiclePursuit` |
| 140 | Flee rapid gunfire in a helicopter | `HeliFleeFromRapidGunShots` |
| 141 | Stand ground without a melee weapon against an opponent with one | `DisableFleeFromMeleeArmedTargetIfNotMeleeArmed` |
| 143 | Keep speed when passing through doors | `DisableMovingThroughDoorwaySpeedAdjustment` |
| 144 | Allow ambient boat owners to flee | `AllowFleeAsAmbientBoatOwner` |
| 145 | Let ambient characters flee if the target is in another interior | `FleeIfAmbientAndInDifferentInteriorThanTarget` |
| 150 | Flee if the rotor emits smoke | `FleeIfRotorSmoking` |
| 151 | Block blind fire from cover | `BlockBlindFireInCover` |
| 152 | Allow close-range drive-bys at low speed | `ForceAllowLowSpeedCloseRangeDrivebys` |
| 154 | Suppress victory behavior after a failed vehicle extraction | `DisableVictoryAfterFailedPullTargetFromVehicle` |
| 158 | Use attack helicopter tactics | `UseAttackHeliBehaviours` |
| 160 | Allow drive-by fire at a target on a moving train | `ForceAllowTargetOnMovingTrainDrivebys` |
| 161 | Become intimidated when disarmed | `IntimidatedWhenDisarmed` |

## Combat figures

For [SetCombatFloat](natives/PED/SetCombatFloat.md).

```lua
SetCombatFloat(ped, 1, 1.0)
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Aim offset modifier | `AccuracyOffsetModifier` |
| 2 | Attack window distance for cover | `AttackWindowDistanceForCover` |
| 3 | Car speed multiplier | `AutomobileSpeedModifier` |
| 4 | Bullet impact detection range | `BulletImpactDetectionRange` |
| 6 | Bullet impact detection range in vehicles | `BulletImpactDetectionRangeVehicles` |
| 7 | Chance of reacting to a bullet | `BulletReactionChance` |
| 8 | Chance that the last fighter flees | `ChanceOfLastManFleeFromCombat` |
| 11 | Time a recent charge still counts as active | `ConsiderRecentChargeAsActiveTimeout` |
| 12 | Chance of dropping a weapon when shot | `DisarmWhenShotChance` |
| 15 | Vehicle chase distance for a target on foot | `DistanceToChaseOnFootTargetUsingVehicle` |
| 17 | Chance of finishing off the target | `ExecuteTargetChance` |
| 18 | Chance of finishing off the target during reload | `ExecuteTargetFromReloadChance` |
| 19 | Maximum distance to finish off a target | `ExecuteTargetMaxDistance` |
| 20 | Fighting proficiency | `FightProficiency` |
| 21 | Helicopter speed modifier | `HeliSpeedModifier` |
| 22 | Angle to break a homing rocket lock | `HomingRocketBreakLockAngle` |
| 23 | Close-range angle to break rocket lock | `HomingRocketBreakLockAngleClose` |
| 24 | Close-range distance for breaking rocket lock | `HomingRocketBreakLockCloseDistance` |
| 25 | Homing rocket turn rate modifier | `HomingRocketTurnRateModifier` |
| 26 | Initial forced firing duration | `InitialForceFireDuration` |
| 30 | Maximum shooting distance | `MaxShootingDistance` |
| 32 | Maximum weapon pickup distance | `MaxWeaponPickupDistance` |
| 35 | Minimum target distance for the last fighter to flee | `MinDistanceFromTargetForLastManFlee` |
| 40 | Minimum interval between charges at the same target | `MinTimeBetweenChargesAtSameTarget` |
| 41 | Minimum interval between projectile throws | `MinTimeBetweenProjectileThrows` |
| 42 | Minimum interval between charges by one character | `MinTimeForSamePedToChargeAgain` |
| 43 | Minimum combat time before charging | `MinTimeInCombatBeforeCharge` |
| 44 | Minimum distance from target | `MinimumDistanceToTarget` |
| 48 | Heavy suppression threshold | `PinnedDownHeavilySuppressedAmount` |
| 49 | Heavy suppression duration | `PinnedDownHeavilySuppressedTime` |
| 50 | Moderate suppression threshold | `PinnedDownModeratelySuppressedAmount` |
| 51 | Moderate suppression duration | `PinnedDownModeratelySuppressedTime` |
| 52 | Suppression threshold for taking cover | `PinnedDownTakeCoverAmount` |
| 53 | Chance of successfully shooting out a tyre | `ShootOutTireSuccessChance` |
| 55 | Distance to start firing while stationary | `StartStandAndFireDistance` |
| 56 | Time between aggressive chase manoeuvres | `TimeBetweenAggressiveMovesDuringVehicleChase` |
| 57 | Time between peeks from cover | `TimeBetweenPeeks` |
| 59 | Time to shoot at an injured target | `TimeToShootAtInjuredTarget` |
| 61 | Charge trigger time at long range | `TriggerChargeTime_Far` |
| 62 | Charge trigger time at close range | `TriggerChargeTime_Near` |
| 63 | Escape threshold for secondary vehicle damage | `VehicleAncillaryDamageFleeThrehold` |
| 64 | Escape threshold for critical vehicle damage | `VehicleCriticalDamageFleeThrehold` |
| 65 | Escape threshold for minor vehicle damage | `VehicleMinorDamageFleeThrehold` |
| 66 | Weapon accuracy | `WeaponAccuracy` |
| 67 | Chance of picking up a weapon | `WeaponPickupChance` |
| 69 | Chance of stumbling under fire | `StumbleOnShotAtChance` |
| 71 | Chance of drawing a melee weapon when attacked up close | `EscalateToMeleeWeaponWhenMeleeAttackedChance` |
| 74 | Maximum shooting distance from a moving vehicle | `MaxDrivebyShootingDistance` |
| 76 | Chance of drawing a melee weapon when losing | `EscalateToMeleeWeaponWhenLosingFightChance` |
| 77 | Chance of drawing a weapon when an ally falls | `EscalateToWeaponTargetDownedAllyChance` |
| 79 | Maximum aiming offset from target allowed for firing | `MaxDistanceFromAimAtPointToTargetToAllowFiring` |
| 80 | Chance of drawing a blunt melee weapon against an unarmed target | `EscalateToNonBladeMeleeWeaponAgainstUnarmedTargetChance` |
| 81 | Chance of firing blindly | `BlindFireChance` |
| 82 | Chance of drawing a gun if pulling the target out takes too long | `EscalateToGunPullTargetFromVehicleTimedOutChance` |
| 83 | Chance of drawing a gun after failing to pull the target out | `EscalateToGunFailedPullTargetFromVehicleChance` |

## What no longer makes it fall

For [SetRagdollBlockingFlags](natives/PED/SetRagdollBlockingFlags.md). Add several together.

```lua
SetRagdollBlockingFlags(ped, 1)
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Block ragdoll from bullet hits | `RBF_BULLET_IMPACT` |
| 2 | Block ragdoll from vehicle hits | `RBF_VEHICLE_IMPACT` |
| 4 | Block ragdoll from fire | `RBF_FIRE` |
| 8 | Block ragdoll from electric shocks | `RBF_ELECTROCUTION` |
| 16 | Block ragdoll from player impacts | `RBF_PLAYER_IMPACT` |
| 32 | Block ragdoll from explosions | `RBF_EXPLOSION` |
| 64 | Block ragdoll from object impacts | `RBF_IMPACT_OBJECT` |
| 128 | Block ragdoll from melee hits | `RBF_MELEE` |
| 256 | Block ragdoll from rubber bullets | `RBF_RUBBER_BULLET` |
| 512 | Block ragdoll while falling | `RBF_FALLING` |
| 1024 | Block ragdoll from water jets | `RBF_WATER_JET` |
| 2048 | Block ragdoll from drowning | `RBF_DROWNING` |
| 4096 | Allow ragdoll blocking for dead characters | `RBF_ALLOW_BLOCK_DEAD_PED` |
| 8192 | Block ragdoll when bumped by the player | `RBF_PLAYER_BUMP` |
| 16384 | Block ragdoll from a tumbling player | `RBF_PLAYER_RAGDOLL_BUMP` |
| 32768 | Block ragdoll from a tumbling character | `RBF_PED_RAGDOLL_BUMP` |
| 65536 | Block ragdoll when grabbing a vehicle | `RBF_VEHICLE_GRAB` |
| 131072 | Block ragdoll from smoke grenades | `RBF_SMOKE_GRENADE` |

## What a character reacts to

For [IsPedRespondingToEvent](natives/PED/IsPedRespondingToEvent.md).

```lua
print(IsPedRespondingToEvent(ped, 1))
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Disliked character | `EVENT_ACQUAINTANCE_PED_DISLIKE` |
| 2 | Hated character | `EVENT_ACQUAINTANCE_PED_HATE` |
| 3 | Liked character | `EVENT_ACQUAINTANCE_PED_LIKE` |
| 4 | Respected character | `EVENT_ACQUAINTANCE_PED_RESPECT` |
| 5 | Wanted character | `EVENT_ACQUAINTANCE_PED_WANTED` |
| 6 | Disguised character | `EVENT_ACQUAINTANCE_PED_DISGUISE` |
| 7 | Thief recognized | `EVENT_ACQUAINTANCE_PED_THIEF` |
| 9 | Interaction | `EVENT_INTERACTION` |
| 10 | Interaction action | `EVENT_INTERACTION_ACTION` |
| 11 | Someone is planting an explosive | `EVENT_SHOCKING_PED_PLANTING_EXPLOSIVE` |
| 12 | Explosive in place | `EVENT_SHOCKING_PLANTED_EXPLOSIVE` |
| 13 | Animal spots prey | `EVENT_ANIMAL_DETECTED_PREY` |
| 14 | Animal spots a predator | `EVENT_ANIMAL_DETECTED_PREDATOR` |
| 15 | Animal detects a threat | `EVENT_ANIMAL_DETECTED_THREAT` |
| 16 | Animal detects a train | `EVENT_ANIMAL_DETECTED_TRAIN` |
| 17 | Animal responds to a threat | `EVENT_ANIMAL_RESPONDED_TO_THREAT` |
| 19 | Animal provoked | `EVENT_ANIMAL_PROVOKED` |
| 22 | Call for backup | `EVENT_CALL_FOR_BACKUP` |
| 23 | Request cover | `EVENT_CALL_FOR_COVER` |
| 25 | Climb a ladder along the route | `EVENT_CLIMB_LADDER_ON_ROUTE` |
| 27 | Combat taunt | `EVENT_COMBAT_TAUNT` |
| 29 | Police car being stolen | `EVENT_COP_CAR_BEING_STOLEN` |
| 30 | Crime confirmed | `EVENT_CRIME_CONFIRMED` |
| 31 | Crime reported | `EVENT_CRIME_REPORTED` |
| 32 | Damage | `EVENT_DAMAGE` |
| 33 | Death | `EVENT_DEATH` |
| 35 | Dragged out of car | `EVENT_DRAGGED_OUT_CAR` |
| 37 | Entity disarmed | `EVENT_ENTITY_DISARMED` |
| 39 | Explosion | `EVENT_EXPLOSION` |
| 40 | Explosion heard | `EVENT_EXPLOSION_HEARD` |
| 41 | Fire nearby | `EVENT_FIRE_NEARBY` |
| 42 | Clear tasks | `EVENT_FLUSH_TASKS` |
| 44 | Leave the water | `EVENT_GET_OUT_OF_WATER` |
| 45 | Assign a task to a character | `EVENT_GIVE_PED_TASK` |
| 46 | Clear character tasks | `EVENT_CLEAR_PED_TASKS` |
| 47 | Gun pointed at someone | `EVENT_GUN_AIMED_AT` |
| 49 | Help a nearby friend | `EVENT_HELP_AMBIENT_FRIEND` |
| 51 | Injured person calls for help | `EVENT_INJURED_CRY_FOR_HELP` |
| 53 | Injured driver | `EVENT_INJURED_DRIVER` |
| 54 | Injured owner | `EVENT_INJURED_OWNER` |
| 55 | Call for help during a crime | `EVENT_CRIME_CRY_FOR_HELP` |
| 56 | Airborne | `EVENT_IN_AIR` |
| 57 | In water | `EVENT_IN_WATER` |
| 58 | Knocked unconscious | `EVENT_KNOCKEDOUT` |
| 63 | Leader takes the wheel | `EVENT_LEADER_ENTERED_CAR_AS_DRIVER` |
| 64 | Leader takes cover | `EVENT_LEADER_ENTERED_COVER` |
| 65 | Leader leaves the driver's seat | `EVENT_LEADER_EXITED_CAR_AS_DRIVER` |
| 66 | Leader holsters a weapon | `EVENT_LEADER_HOLSTERED_WEAPON` |
| 67 | Leader leaves cover | `EVENT_LEADER_LEFT_COVER` |
| 68 | Leader draws a weapon | `EVENT_LEADER_UNHOLSTERED_WEAPON` |
| 69 | Melee action | `EVENT_MELEE_ACTION` |
| 71 | Must leave boat | `EVENT_MUST_LEAVE_BOAT` |
| 72 | New task | `EVENT_NEW_TASK` |
| 74 | Collision with an object | `EVENT_OBJECT_COLLISION` |
| 75 | On fire | `EVENT_ON_FIRE` |
| 78 | Catch an item | `EVENT_CATCH_ITEM` |
| 79 | Open a door | `EVENT_OPEN_DOOR` |
| 80 | Locked door | `EVENT_LOCKED_DOOR` |
| 83 | Vehicle waiting for someone to move | `EVENT_VEHICLE_WAITING_ON_PED_TO_MOVE_AWAY` |
| 84 | Two characters collide | `EVENT_PED_COLLISION_WITH_PED` |
| 85 | Character collides with player | `EVENT_PED_COLLISION_WITH_PLAYER` |
| 86 | Someone enters this vehicle | `EVENT_PED_ENTERED_MY_VEHICLE` |
| 87 | Someone tries to take this vehicle | `EVENT_PED_JACKING_MY_VEHICLE` |
| 88 | Character on a vehicle roof | `EVENT_PED_ON_VEHICLE_ROOF` |
| 89 | Persistent character appears | `EVENT_PERSCHAR_PED_SPAWNED` |
| 90 | Pick up a portable object | `EVENT_PICKUP_CARRIABLE` |
| 92 | Player antagonizes a character | `EVENT_PLAYER_ANTAGONIZED_PED` |
| 94 | Player greets a character | `EVENT_PLAYER_GREETED_PED` |
| 97 | Interaction transition | `EVENT_INTERACTION_TRANSITION` |
| 99 | Player triggers a prompt | `EVENT_PLAYER_PROMPT_TRIGGERED` |
| 100 | Character collects an item | `EVENT_PED_COLLECTED_PICKUP` |
| 102 | Player bumps into a character | `EVENT_PLAYER_COLLISION_WITH_PED` |
| 109 | Player on a rooftop | `EVENT_PLAYER_ON_ROOFTOP` |
| 112 | Player robs a character | `EVENT_PLAYER_ROBBED_PED` |
| 113 | Someone may walk into the character | `EVENT_POTENTIAL_BE_WALKED_INTO` |
| 114 | Possible blast | `EVENT_POTENTIAL_BLAST` |
| 115 | Risk of getting run over | `EVENT_POTENTIAL_GET_RUN_OVER` |
| 116 | Risk of walking into fire | `EVENT_POTENTIAL_WALK_INTO_FIRE` |
| 117 | Risk of walking into an object | `EVENT_POTENTIAL_WALK_INTO_OBJECT` |
| 118 | Risk of walking into a vehicle | `EVENT_POTENTIAL_WALK_INTO_VEHICLE` |
| 119 | Providing cover | `EVENT_PROVIDING_COVER` |
| 121 | Character run over | `EVENT_RAN_OVER_PED` |
| 122 | Reaction to victory | `EVENT_REACTION_COMBAT_VICTORY` |
| 123 | Investigation of a threat | `EVENT_REACTION_INVESTIGATE_THREAT` |
| 124 | Revived | `EVENT_REVIVED` |
| 125 | Script command | `EVENT_SCRIPT_COMMAND` |
| 126 | Audible reaction | `EVENT_SHOCKING_AUDIBLE_REACTION` |
| 127 | Alarming encounter | `EVENT_SHOCKING_BEAT_ALARMING` |
| 128 | Amusing encounter | `EVENT_SHOCKING_BEAT_AMUSING` |
| 129 | Dangerous encounter | `EVENT_SHOCKING_BEAT_DANGEROUS` |
| 130 | Disturbance draws attention | `EVENT_SHOCKING_DISTURBANCE` |
| 131 | Disturbing encounter | `EVENT_SHOCKING_BEAT_DISTURBING` |
| 136 | Surprising encounter | `EVENT_SHOCKING_BEAT_SURPRISING` |
| 137 | Terrifying encounter | `EVENT_SHOCKING_BEAT_TERRIFYING` |
| 138 | Car alarm | `EVENT_SHOCKING_CAR_ALARM` |
| 139 | Pursuit | `EVENT_SHOCKING_PURSUIT` |
| 140 | Car crash | `EVENT_SHOCKING_CAR_CRASH` |
| 142 | Bicycle crash | `EVENT_SHOCKING_BICYCLE_CRASH` |
| 143 | Attempted breach | `EVENT_SHOCKING_BREACH_ATTEMPT` |
| 144 | Multi-car pileup | `EVENT_SHOCKING_CAR_PILE_UP` |
| 146 | Crime scene | `EVENT_SHOCKING_CRIME_SCENE` |
| 147 | Dangerous animal | `EVENT_SHOCKING_DANGEROUS_ANIMAL` |
| 148 | Dead body | `EVENT_SHOCKING_DEAD_BODY` |
| 149 | Barking guard dog | `EVENT_SHOCKING_GUARD_DOG_BARKING` |
| 151 | Door forced open | `EVENT_SHOCKING_DOOR_BARGED_OPEN` |
| 152 | Broken door | `EVENT_SHOCKING_DOOR_BROKEN` |
| 153 | Driving on the pavement | `EVENT_SHOCKING_DRIVING_ON_PAVEMENT` |
| 154 | Bicycle on the pavement | `EVENT_SHOCKING_BICYCLE_ON_PAVEMENT` |
| 155 | Engine revs | `EVENT_SHOCKING_ENGINE_REVVED` |
| 156 | Entry into an interior | `EVENT_SHOCKING_ENTERED_INTERIOR` |
| 159 | Mask put on | `EVENT_SHOCKING_EQUIPPED_MASK` |
| 160 | Explosion draws attention | `EVENT_SHOCKING_EXPLOSION` |
| 161 | Fire draws attention | `EVENT_SHOCKING_FIRE` |
| 162 | Fishing line cast | `EVENT_SHOCKING_FISHING_CAST` |
| 163 | Fleeing character | `EVENT_SHOCKING_FLEEING_PED` |
| 164 | Fleeing vehicle | `EVENT_SHOCKING_FLEEING_VEHICLE` |
| 165 | Shot fired | `EVENT_SHOT_FIRED` |
| 166 | Helicopter overhead | `EVENT_SHOCKING_HELICOPTER_OVERHEAD` |
| 167 | Character takes cover | `EVENT_SHOCKING_PED_ENTERED_COVER` |
| 168 | Character falling | `EVENT_SHOCKING_PED_FALLING` |
| 169 | Character jumps | `EVENT_SHOCKING_PED_JUMP` |
| 170 | Player lands | `EVENT_SHOCKING_PLAYER_LAND` |
| 171 | Player climbs | `EVENT_SHOCKING_PLAYER_CLIMB` |
| 172 | Player bumps into someone | `EVENT_SHOCKING_PED_KNOCKED_INTO_BY_PLAYER` |
| 173 | Character knocked out | `EVENT_SHOCKING_PED_KNOCKED_OUT` |
| 174 | Character leaps onto a vehicle | `EVENT_SHOCKING_PED_LEAPT_TO_TRANSPORT` |
| 175 | Hijacking | `EVENT_SHOCKING_HIJACKING` |
| 176 | Horn sounds | `EVENT_SHOCKING_HORN_SOUNDED` |
| 180 | Inside a dangerous vehicle | `EVENT_SHOCKING_IN_DANGEROUS_VEHICLE` |
| 181 | Injured character | `EVENT_SHOCKING_INJURED_PED` |
| 182 | Police arrest a suspect | `EVENT_SHOCKING_LAW_ARRESTING_CRIMINAL` |
| 183 | Lock picked | `EVENT_SHOCKING_LOCK_PICKED` |
| 185 | Reckless driver | `EVENT_SHOCKING_MAD_DRIVER` |
| 186 | Extremely reckless driver | `EVENT_SHOCKING_MAD_DRIVER_EXTREME` |
| 187 | Reckless cyclist | `EVENT_SHOCKING_MAD_DRIVER_BICYCLE` |
| 188 | Melee fight | `EVENT_SHOCKING_MELEE_FIGHT` |
| 189 | Item stolen | `EVENT_SHOCKING_ITEM_STOLEN` |
| 192 | Mugging | `EVENT_SHOCKING_MUGGING` |
| 196 | Multiple people killed | `EVENT_SHOCKING_MULTIKILL` |
| 198 | Cry of pain | `EVENT_SHOCKING_PAIN_VOCALIZATION` |
| 199 | Person run over | `EVENT_SHOCKING_PED_RUN_OVER` |
| 200 | Character screams | `EVENT_SHOCKING_PED_SCREAMED` |
| 201 | Character shot | `EVENT_SHOCKING_PED_SHOT` |
| 203 | Plane flies past | `EVENT_SHOCKING_PLANE_FLY_BY` |
| 204 | Player arrives | `EVENT_SHOCKING_PLAYER_ARRIVAL` |
| 205 | Player harassment | `EVENT_SHOCKING_PLAYER_GRIEFING` |
| 206 | Player resting | `EVENT_SHOCKING_PLAYER_RESTING` |
| 207 | Player running | `EVENT_SHOCKING_PLAYER_RUNNING` |
| 208 | Player crouching | `EVENT_SHOCKING_PLAYER_CROUCHING` |
| 209 | Player lying prone | `EVENT_SHOCKING_PLAYER_PRONE` |
| 210 | Player inside a restricted region | `EVENT_SHOCKING_PLAYER_WITHIN_LOCKDOWN_REGION` |
| 211 | Blast danger draws attention | `EVENT_SHOCKING_POTENTIAL_BLAST` |
| 212 | Property damage | `EVENT_SHOCKING_PROPERTY_DAMAGE` |
| 213 | Low reaction test | `EVENT_SHOCKING_REACTION_TEST_LOW` |
| 214 | Medium reaction test | `EVENT_SHOCKING_REACTION_TEST_MEDIUM` |
| 215 | High reaction test | `EVENT_SHOCKING_REACTION_TEST_HIGH` |
| 216 | Stampede | `EVENT_SHOCKING_RUNNING_STAMPEDE` |
| 217 | Car theft witnessed | `EVENT_SHOCKING_SEEN_CAR_STOLEN` |
| 218 | Confrontation witnessed | `EVENT_SHOCKING_SEEN_CONFRONTATION` |
| 219 | Gang fight witnessed | `EVENT_SHOCKING_SEEN_GANG_FIGHT` |
| 220 | Insult witnessed | `EVENT_SHOCKING_SEEN_INSULT` |
| 221 | Melee action witnessed | `EVENT_SHOCKING_SEEN_MELEE_ACTION` |
| 224 | Abandoned vehicle | `EVENT_SHOCKING_ABANDONED_VEHICLE` |
| 226 | Killing witnessed | `EVENT_SHOCKING_SEEN_PED_KILLED` |
| 227 | Looting witnessed | `EVENT_SHOCKING_SEEN_PED_LOOTED` |
| 228 | Robbery witnessed | `EVENT_SHOCKING_SEEN_PED_ROBBED` |
| 229 | Intimidation witnessed | `EVENT_SHOCKING_SEEN_PED_INTIMIDATED` |
| 231 | Vehicle seen being towed | `EVENT_SHOCKING_SEEN_VEHICLE_TOWED` |
| 233 | Armed threat witnessed | `EVENT_SHOCKING_SEEN_WEAPON_THREAT` |
| 234 | Submerged vehicle | `EVENT_SHOCKING_SUBMERGED_VEHICLE` |
| 235 | Window smashed | `EVENT_SHOCKING_WINDOW_SMASHED` |
| 236 | Shop robbed | `EVENT_SHOCKING_SHOP_ROBBED` |
| 237 | Siren | `EVENT_SHOCKING_SIREN` |
| 238 | Speech | `EVENT_SHOCKING_SPEECH` |
| 239 | Unusual outfit | `EVENT_SHOCKING_STRANGE_OUTFIT` |
| 242 | Trespassing | `EVENT_SHOCKING_TRESPASSING` |
| 243 | Unconscious character | `EVENT_SHOCKING_UNCONSCIOUS_PED` |
| 244 | Visible reaction | `EVENT_SHOCKING_VISIBLE_REACTION` |
| 245 | Visible weapon | `EVENT_SHOCKING_VISIBLE_WEAPON` |
| 246 | Visible lit explosive | `EVENT_SHOCKING_VISIBLE_LIT_EXPLOSIVE` |
| 247 | Weapon drawn | `EVENT_SHOCKING_WEAPON_DRAWN` |
| 248 | Witness calls police | `EVENT_SHOCKING_WITNESS_CALL_FOR_LAW` |
| 249 | Witness makes a report | `EVENT_SHOCKING_WITNESS_REPORTING` |
| 251 | Bait dropped | `EVENT_SHOCKING_BAIT_DROPPED` |
| 252 | Player duel | `EVENT_SHOCKING_PLAYER_DUEL` |
| 253 | Crime witnessed | `EVENT_CRIME_WITNESSED` |
| 254 | Possible crime | `EVENT_POTENTIAL_CRIME` |
| 255 | Possible threat approaching | `EVENT_POTENTIAL_THREAT_APPROACHING` |
| 256 | Armed character approaching | `EVENT_ARMED_PED_APPROACHING` |
| 259 | Bullet impact | `EVENT_SHOT_FIRED_BULLET_IMPACT` |
| 260 | Bullet passes close by | `EVENT_SHOT_FIRED_WHIZZED_BY` |
| 262 | Ally targeted | `EVENT_FRIENDLY_AIMED_AT` |
| 264 | Target position shouted | `EVENT_SHOUT_TARGET_POSITION` |
| 266 | Stuck in midair | `EVENT_STUCK_IN_AIR` |
| 269 | Unidentified character | `EVENT_UNIDENTIFIED_PED` |
| 270 | Vehicle collision | `EVENT_VEHICLE_COLLISION` |
| 271 | Weapon damage to a vehicle | `EVENT_VEHICLE_DAMAGE_WEAPON` |
| 272 | Vehicle on fire | `EVENT_VEHICLE_ON_FIRE` |
| 274 | Disturbance | `EVENT_DISTURBANCE` |
| 275 | Entity damaged | `EVENT_ENTITY_DAMAGED` |
| 276 | Entity broken | `EVENT_ENTITY_BROKEN` |
| 277 | Entity destroyed | `EVENT_ENTITY_DESTROYED` |
| 278 | Character created | `EVENT_PED_CREATED` |
| 279 | Character destroyed | `EVENT_PED_DESTROYED` |
| 280 | Vehicle created | `EVENT_VEHICLE_CREATED` |
| 281 | Vehicle destroyed | `EVENT_VEHICLE_DESTROYED` |
| 282 | Inside a gunfight area | `EVENT_WITHIN_GUN_COMBAT_AREA` |
| 283 | Inside a police response area | `EVENT_WITHIN_LAW_RESPONSE_AREA` |
| 284 | Player cannot enter vehicle | `EVENT_PLAYER_UNABLE_TO_ENTER_VEHICLE` |
| 285 | Forced scenario action | `EVENT_SCENARIO_FORCE_ACTION` |
| 286 | Stat changed | `EVENT_STAT_VALUE_CHANGED` |
| 288 | Stunt jump | `EVENT_STUNT_JUMP` |
| 289 | Entity explosion | `EVENT_ENTITY_EXPLOSION` |
| 291 | Entity interaction completed | `EVENT_ENTITY_INTERACTION_COMPLETE` |
| 295 | Getting up | `EVENT_GET_UP` |
| 296 | Looting | `EVENT_LOOT` |
| 297 | Loot validation failed | `EVENT_LOOT_VALIDATION_FAIL` |
| 301 | Carry state updated | `EVENT_CARRIABLE_UPDATE_CARRY_STATE` |
| 302 | Inventory item picked up | `EVENT_INVENTORY_ITEM_PICKED_UP` |
| 303 | Inventory item removed | `EVENT_INVENTORY_ITEM_REMOVED` |
| 306 | Conversation begins | `EVENT_START_CONVERSATION` |
| 307 | Conversation ends | `EVENT_STOP_CONVERSATION` |
| 308 | Intended target missed | `EVENT_MISS_INTENDED_TARGET` |
| 309 | Calm a character | `EVENT_CALM_PED` |
| 311 | Player teleported for debugging | `EVENT_PLAYER_DEBUG_TELEPORTED` |
| 314 | Collectible appears | `EVENT_PICKUP_SPAWNED` |
| 316 | Waiting for interaction | `EVENT_WAIT_FOR_INTERACTION` |
| 317 | Challenge reward | `EVENT_CHALLENGE_REWARD` |
| 318 | Object interaction | `EVENT_OBJECT_INTERACTION` |
| 319 | Container interaction | `EVENT_CONTAINER_INTERACTION` |
| 323 | Collision with a body heard | `EVENT_HEARD_DEAD_PED_COLLISION` |
| 324 | Recovery after knockout | `EVENT_RECOVER_AFTER_KNOCKOUT` |
| 326 | Terrified person spotted | `EVENT_SEEN_TERRIFIED_PED` |
| 327 | Revive an entity | `EVENT_REVIVE_ENTITY` |
| 331 | Challenge objective completed | `EVENT_CHALLENGE_GOAL_COMPLETE` |
| 332 | Challenge objective updated | `EVENT_CHALLENGE_GOAL_UPDATE` |
| 334 | Character enters a vehicle | `EVENT_PED_ENTERED_TRANSPORT` |
| 342 | Player revived | `EVENT_SHOCKING_PLAYER_REVIVED` |
| 349 | Interaction with an owned entity | `EVENT_OWNED_ENTITY_INTERACTION` |
| 354 | Acquaintance spotted | `EVENT_ACQUAINTANCE_PED_SPOTTED` |
| 397 | Item dropped | `EVENT_ITEM_DROPPED` |
| 404 | Melee rampage | `EVENT_SHOCKING_MELEE_RAMPAGE` |
| 423 | Character arrested | `EVENT_PED_ARRESTED` |
| 431 | Blocked vehicle | `EVENT_SHOCKING_BLOCKED_VEHICLE` |
| 436 | Risk of running someone over | `EVENT_POTENTIAL_RUN_OVER_PED` |
| 438 | Conversation state changed | `EVENT_CONVERSATION_STATE_CHANGED` |
| 440 | Unusual vehicle | `EVENT_SHOCKING_STRANGE_VEHICLE` |
| 446 | Interaction with an entity | `EVENT_ENTITY_INTERACTION_EVENT` |
| 449 | Dangerous driver | `EVENT_SHOCKING_DANGEROUS_DRIVER` |
| 450 | Player in the street | `EVENT_SHOCKING_PLAYER_IN_STREET` |
| 457 | Scripted door interaction | `EVENT_SCRIPT_DOOR_INTERACTION` |
| 458 | Door interaction task | `EVENT_DOOR_INTERACTION_TASK` |
| 484 | Player character changed | `EVENT_PLAYER_PED_CHANGED` |
| 487 | Dirty player character | `EVENT_SHOCKING_PLAYER_DIRTY` |
| 507 | Vehicle stuck | `EVENT_VEHICLE_STUCK` |
| 520 | Vehicle racing | `EVENT_VEHICLE_RACING` |
| 544 | Object dropped | `EVENT_OBJECT_DROP` |
| 547 | Weapon holstered | `EVENT_SHOCKING_WEAPON_HOLSTERED` |
| 549 | Climb started | `EVENT_CLIMB_STARTED` |
| 550 | Climb ended | `EVENT_CLIMB_ENDED` |
| 551 | Scripted melee action | `EVENT_SCRIPT_MELEE_ACTION` |
| 578 | Entity interaction minigame | `EVENT_ENTITY_INTERACTION_MINIGAME` |
| 585 | Vehicle race | `EVENT_VEHICLE_RACE` |
| 609 | Memory | `EVENT_MEMORY` |
| 628 | Animal interaction | `EVENT_ANIMAL_INTERACTION` |
| 650 | Weapon state changed | `EVENT_WEAPON_STATE_CHANGED` |
| 654 | Vehicle weapon fired | `EVENT_SHOCKING_VEHICLE_WEAPON_USED` |
| 660 | Panic | `EVENT_SHOCKING_PANIC` |
| 690 | Broken light | `EVENT_SHOCKING_LIGHT_BROKEN` |
| 694 | Flare | `EVENT_FLARE` |
| 698 | Player damages an entity | `EVENT_ENTITY_DAMAGED_BY_PLAYER` |

## Group formations

For [SetGroupFormation](natives/PED/SetGroupFormation.md).

```lua
SetGroupFormation(group, 0)
```

| Number | What it does | Name in the game |
|---|---|---|
| 0 | Loose formation | `FORMATION_LOOSE` |
| 1 | Surround and face inward | `FORMATION_SURROUND_FACING_INWARDS` |
| 2 | Surround and face forward | `FORMATION_SURROUND_FACING_AHEAD` |
| 3 | Stand side by side | `FORMATION_LINE_ABREAST` |
| 4 | Arrowhead formation | `FORMATION_ARROWHEAD` |
| 5 | V formation | `FORMATION_V` |
| 7 | Follow in single file | `FORMATION_FOLLOW_IN_LINE` |
| 8 | Single formation | `FORMATION_SINGLE` |
| 9 | Custom formation | `FORMATION_CUSTOM` |
| 10 | Coordinate fire | `FORMATION_COORDINATED_FIRING` |
| 11 | Move two by two | `FORMATION_TWO_BY_TWO` |
| 13 | Form pairs | `FORMATION_PAIRED` |
| 14 | Companion formation | `FORMATION_BUDDY` |

## Relations between groups

For [SetRelationshipBetweenGroups](natives/GROUP/SetRelationshipBetweenGroups.md).

```lua
SetRelationshipBetweenGroups(0, GetHashKey('FIRST_GROUP'), GetHashKey('SECOND_GROUP'))
```

| Number | What it does | Name in the game |
|---|---|---|
| 0 | No relationship | `ACQUAINTANCE_TYPE_PED_NONE` |
| 1 | Respect the other group | `ACQUAINTANCE_TYPE_PED_RESPECT` |
| 2 | Like the other group | `ACQUAINTANCE_TYPE_PED_LIKE` |
| 3 | Ignore the other group | `ACQUAINTANCE_TYPE_PED_IGNORE` |
| 4 | Dislike the other group | `ACQUAINTANCE_TYPE_PED_DISLIKE` |
| 5 | Treat the other group as hostile | `ACQUAINTANCE_TYPE_PED_HATE` |

## Ways of driving

For [TaskVehicleDriveWander](natives/TASK/TaskVehicleDriveWander.md). Add several together.

```lua
TaskVehicleDriveWander(ped, vehicle, 20.0, 1)
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Stop for cars | `DF_StopForCars` |
| 2 | Stop for pedestrians | `DF_StopForPeds` |
| 4 | Steer around cars | `DF_SteerForCars` |
| 16 | Steer around pedestrians | `DF_SteerForPeds` |
| 32 | Steer around objects | `DF_SteerForObjects` |
| 128 | Stop at traffic lights | `DF_StopAtLights` |
| 256 | Allow leaving the road to avoid obstacles | `DF_GoOffRoadWhenAvoiding` |
| 512 | Allow driving into oncoming traffic | `DF_DriveIntoOncomingTraffic` |
| 1024 | Drive in reverse | `DF_DriveInReverse` |
| 8192 | Do not slow down at the destination | `DF_DontSlowDownAtTargetPosition` |
| 131072 | Keep the task active after arrival | `DF_DontTerminateTaskWhenAchieved` |
| 262144 | Use the target position instead of the entity | `DF_TargetPositionOverridesEntity` |
| 524288 | Use shortcuts | `DF_UseShortCutLinks` |
| 2097152 | Avoid the target coordinates | `DF_AvoidTargetCoors` |
| 16777216 | Taxi the plane on the ground | `DF_PlaneTaxiMode` |
| 268435456 | Avoid turns | `DF_AvoidTurns` |
| 536870912 | Extend the route by wandering | `DF_ExtendRouteWithWanderResults` |
| 1073741824 | Join the road in the direction of traffic | `DF_ForceJoinInRoadDirection` |

## Limits of a car chase

For [SetTaskVehicleChaseBehaviorFlag](natives/TASK/SetTaskVehicleChaseBehaviorFlag.md). Add several together.

```lua
SetTaskVehicleChaseBehaviorFlag(ped, 1, true)
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Prevent blocking the target | `BF_CantBlock` |
| 2 | Prevent switching from pursuit to blocking | `BF_CantBlockFromPursue` |
| 4 | Prevent pursuit | `BF_CantPursue` |
| 8 | Prevent ramming | `BF_CantRam` |
| 16 | Prevent spinning the target out | `BF_CantSpinOut` |
| 32 | Prevent aggressive manoeuvres | `BF_CantMakeAggressiveMove` |
| 64 | Do not cruise ahead while blocking | `BF_CantCruiseInFrontDuringBlock` |
| 128 | Ram repeatedly | `BF_UseContinuousRam` |
| 256 | Do not pull alongside | `BF_CantPullAlongside` |
| 512 | Do not pull alongside at the front | `BF_CantPullAlongsideInfront` |
| 1024 | Prevent racing | `BF_CantRace` |

## Ways of getting in a vehicle

For [TaskEnterVehicle](natives/TASK/TaskEnterVehicle.md). Add several together.

```lua
TaskEnterVehicle(ped, vehicle, -1, -1, 1.0, 1)
```

| Number | What it does | Name in the game |
|---|---|---|
| 1 | Resume if interrupted | `ResumeIfInterupted` |
| 2 | Only open the door | `JustOpenDoor` |
| 4 | Pull the occupant out if the seat is taken | `JackIfOccupied` |
| 8 | Move instantly without the usual transition | `Warp` |
| 16 | Do not wait for the car to stop | `DontWaitForCarToStop` |
| 32 | Leave the door open | `DontCloseDoor` |
| 64 | Move instantly if the door is blocked | `WarpIfDoorBlocked` |
| 128 | Jump out | `JumpOut` |
| 256 | Avoid automatic teleportation if the door is blocked | `DontDefaultWarpIfDoorBlocked` |
| 512 | Prefer entering on the left | `PreferLeftEntry` |
| 1024 | Prefer entering on the right | `PreferRightEntry` |
| 2048 | Only pull out the occupant | `JustPullPedOut` |
| 4096 | Use a direct entry only | `UseDirectEntryOnly` |
| 8192 | Move instantly if the path between seats is blocked | `WarpIfShuffleLinkIsBlocked` |
| 16384 | Do not eject anyone | `DontJackAnyone` |
| 32768 | Wait until nobody blocks entry | `WaitForEntryToBeClearOfPeds` |
| 131072 | Leave the seat onto the vehicle | `ExitSeatOntoVehicle` |
| 262144 | Shoot at the target character | `WillShootAtTargetPed` |
| 16777216 | Get off the vehicle | `GetOffVehicle` |
| 67108864 | Aim on exit | `ExitToAim` |
| 2147483648 | Prefer direct entry | `PreferDirectEntry` |

## Settings of a vehicle

For [SetTransportConfigFlag](natives/AITRANSPORT/SetTransportConfigFlag.md).

```lua
SetTransportConfigFlag(vehicle, 23, true)
```

| Number | What it does | Name in the game |
|---|---|---|
| 23 | Allow this vehicle as a transition destination | `TCF_CanBeTransitionDestination` |
| 27 | Block player entry | `TCF_BlockPlayerEnter` |
| 77 | Mark as a personal vehicle | `TCF_IsPersonalVehicle` |

## Vehicle doors

For [SetVehicleDoorOpen](natives/VEHICLE/SetVehicleDoorOpen.md).

```lua
SetVehicleDoorOpen(vehicle, 0, false, false)
```

| Number | What it does | Name in the game |
|---|---|---|
| 0 | Front door on driver side | `VDI_DriverSideFront` |
| 1 | Rear door on driver side | `VDI_DriverSideRear` |
| 2 | Front door on passenger side | `VDI_PassengerSideFront` |
| 3 | Rear door on passenger side | `VDI_PassengerSideRear` |
| 4 | Hood | `VDI_Bonnet` |
| 5 | Trunk | `VDI_Boot` |
| 6 | Middle door on driver side | `VDI_DriverSideMiddle` |
| 7 | Middle door 1 on driver side | `VDI_DriverSideMiddle1` |
| 8 | Middle door 2 on driver side | `VDI_DriverSideMiddle2` |
| 9 | Middle door on passenger side | `VDI_PassengerSideMiddle` |
| 10 | Middle door 1 on passenger side | `VDI_PassengerSideMiddle1` |
| 11 | Middle door 2 on passenger side | `VDI_PassengerSideMiddle2` |
| 12 | Weapon bay door | `VDI_WeaponDoor` |
| 13 | Hatch | `VDI_Hatch` |
| 14 | Interior door | `VDI_InteriorDoor` |
| 16 | Second rear door on driver side | `VDI_DriverSideRear2` |
| 17 | Second rear door on passenger side | `VDI_PassengerSideRear2` |
| 18 | Second front door on driver side | `VDI_DriverSideFront2` |
| 19 | Second front door on passenger side | `VDI_PassengerSideFront2` |
| 20 | Extra door 1 | `VDI_DoorExtra1` |
| 21 | Extra door 2 | `VDI_DoorExtra2` |
| 22 | Extra door 3 | `VDI_DoorExtra3` |
| 23 | Extra door 4 | `VDI_DoorExtra4` |
| 24 | Extra door 5 | `VDI_DoorExtra5` |
| 25 | Extra door 6 | `VDI_DoorExtra6` |
| 26 | Extra door 7 | `VDI_DoorExtra7` |
| 27 | Extra door 8 | `VDI_DoorExtra8` |

## Vehicle windows

For [SmashVehicleWindow](natives/VEHICLE/SmashVehicleWindow.md).

```lua
SmashVehicleWindow(vehicle, 0)
```

| Number | What it does | Name in the game |
|---|---|---|
| 0 | Windshield | `VEH_EXT_WINDSCREEN` |
| 1 | Rear windscreen | `VEH_EXT_WINDSCREEN_R` |
| 2 | Front left window | `VEH_EXT_WINDOW_LF` |
| 3 | Front right window | `VEH_EXT_WINDOW_RF` |
| 4 | Rear left window | `VEH_EXT_WINDOW_LR` |
| 5 | Rear right window | `VEH_EXT_WINDOW_RR` |
| 6 | Middle left window | `VEH_EXT_WINDOW_LM` |
| 7 | Middle right window | `VEH_EXT_WINDOW_RM` |

## Settings of a spot on the map

For [SetScenarioPointFlag](natives/TASK/SetScenarioPointFlag.md).

```lua
SetScenarioPointFlag(point, 2, true)
```

| Number | What it does | Name in the game |
|---|---|---|
| 2 | Drives aggressively | `AggressiveVehicleDriving` |
| 10 | An event nearby starts an argument | `EventsInRadiusTriggerDisputes` |
| 11 | An event nearby is taken as a threat | `EventsInRadiusTriggerThreatResponse` |
| 12 | Used from further away | `ExtendedRange` |
| 13 | Filled first | `HighPriority` |
| 16 | Does not mind someone lingering nearby | `IgnoreLoitering` |
| 17 | Not limited by the number of people around | `IgnoreMaxInRange` |
| 18 | Ignores a threat out of sight | `IgnoreThreatsIfLosNotClear` |
| 20 | Used in any weather | `IgnoreWeatherRestrictions` |
| 21 | In the water | `InWater` |
| 23 | Lands on arrival | `LandVehicleOnArrival` |
| 26 | Filled again only after you have left | `NoRespawnUntilStreamedOut` |
| 27 | Nobody appears here | `NoSpawn` |
| 28 | Vehicle at any distance | `NoVehicleSpawnMaxDistance` |
| 29 | Only when you are in the same interior | `OnlySpawnInSameInterior` |
| 30 | Opens the door | `OpenDoor` |
| 32 | Exact duration | `PreciseUseTime` |
| 33 | Collisions back on when it ends | `ResetNoCollisionOnCleanUp` |
| 35 | Used from close by only | `ShortRange` |
| 36 | Reacts without leaving the spot | `StationaryReactions` |
| 39 | Defends the spot | `TerritorialScenario` |
| 42 | With a searchlight | `UseSearchlight` |
| 43 | Arrives front first | `UseVehicleFrontForArrival` |
