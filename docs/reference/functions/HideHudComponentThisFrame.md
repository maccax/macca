---
name: HideHudComponentThisFrame
kind: function
category: HUD
status: stable
confidence: verified
---

# HideHudComponentThisFrame

Hides one HUD component for this tick.

```lua
HideHudComponentThisFrame(component: integer): void
```

## Parameters

- `component` (integer): the HUD component, from 0 (the root) to 124; the table below gives each number, its name and what it shows (34 minimap, 36 reticle, 37 wanted stars, 71 race countdown).

## Returns

No return value.

## Notes

Client only. Call it every tick; when no resource asks any more, the game shows the component again. The player's own settings are never changed. A number outside 0 to 124 is a Lua error. Hiding a component hides what it contains; cash and feeds are split into several components. A feed message already on screen may expire while hidden.

## Example

```lua
-- no wanted stars for ten seconds
CreateThread(function()
    local till = GetGameTimer() + 10000
    while GetGameTimer() < till do
        HideHudComponentThisFrame(37)
        Wait(0)
    end
end)
```

## HUD components

Hiding a component hides what it contains. The cash and the feeds are split into several components: hide each. "Checked in game" components were seen hidden and shown again; the others come from the game's data.

| Number | Component | What it shows | Checked in game |
|---:|---|---|---|
| 0 | `ROOT` | The whole display |  |
| 1 | `ACTIVE_WEAPON` | Weapon in hand |  |
| 2 | `AMMO` | Ammunition |  |
| 3 | `CASH_PARENT` | cash (with 4) | yes |
| 4 | `CASH_TOPMOST_PARENT` | cash (with 3) | yes |
| 5 | `CASH` | Cash on hand |  |
| 6 | `CASH_TOPMOST` | Cash on hand, top layer |  |
| 7 | `CASH_BANKED` | Money in the bank |  |
| 8 | `CASH_BANKED_TOPMOST` | Money in the bank, top layer |  |
| 9 | `CASH_LOOTED` | Stolen money |  |
| 10 | `CASH_LOOTED_TOPMOST` | Stolen money, top layer |  |
| 11 | `CASH_TRACK_TOKEN` | Track tokens |  |
| 12 | `CASH_TRACK_TOKEN_TOPMOST` | Track tokens, top layer |  |
| 13 | `CASH_STASH` | Stash money |  |
| 14 | `CASH_STASH_TOPMOST` | Stash money, top layer |  |
| 15 | `CASH_STRIPCLUB` | Money at the strip club |  |
| 16 | `CASH_STRIPCLUB_TOPMOST` | Money at the strip club, top layer |  |
| 17 | `CASH_ROBBERY` | Robbery takings |  |
| 18 | `CASH_ROBBERY_TOPMOST` | Robbery takings, top layer |  |
| 19 | `CASH_NIGHTCLUB` | Money at the nightclub |  |
| 20 | `CASH_NIGHTCLUB_TOPMOST` | Money at the nightclub, top layer |  |
| 21 | `CASH_SOCIAL_MEDIA` | Social media earnings |  |
| 22 | `CASH_SOCIAL_MEDIA_TOPMOST` | Social media earnings, top layer |  |
| 23 | `FEED_CINEMATIC_TICKER` | Messages during a cutscene |  |
| 24 | `FEED_HELP` | Help messages |  |
| 25 | `FEED_LOCATION` | Place, message |  |
| 26 | `FEED_MISSION` | Mission messages |  |
| 27 | `FEED_SUBTITLES` | subtitles |  |
| 28 | `FEED_TICKER` | Message feed |  |
| 29 | `FEED_TOAST` | Notification |  |
| 30 | `FEED_TRANSACTION` | transaction feed |  |
| 31 | `FEED_TRANSPORTATION` | Transport messages |  |
| 32 | `FEED_SCORETIMER_MESSAGE` | score or timer message |  |
| 33 | `FEED_AREA_NAME` | District name |  |
| 34 | `RADAR` | minimap | yes |
| 35 | `POINTS_OF_INTEREST` | Points of interest |  |
| 36 | `RETICLE` | reticle |  |
| 37 | `WANTED` | wanted stars |  |
| 38 | `WEAPON_AND_AMMO` | Weapon and ammunition |  |
| 39 | `SCORETIMER` | score and timer |  |
| 40 | `OVERHEADS` | overheads above players |  |
| 41 | `OVERHEAD_NAME` | Name above a character |  |
| 42 | `OBJECTIVE` | Objective |  |
| 43 | `OBJECTIVE_MAP` | Objective, on the map |  |
| 44 | `CACHED_OBJECTIVE` | Objective kept in memory |  |
| 45 | `FEED_LHM_TOAST` | short notification |  |
| 46 | `QUICK_SELECT` | quick select |  |
| 47 | `FEED_SHARD` | shard message |  |
| 48 | `FEED_RETICLE` | Message near the crosshair |  |
| 49 | unknown |  |  |
| 50 | `PLAYER_CAMERA_MODE_UI` | camera mode UI |  |
| 51 | `HELPER_TEXT` | helper text |  |
| 52 | `FEED_MISSION_NAME` | Mission name |  |
| 53 | `TOP_DRAW_CASH` | cash, top layer |  |
| 54 | `MP_GENERIC_HUD` | generic multiplayer HUD |  |
| 55 | `HUD_MODULAR_BOTTOM_RIGHT_TIMERS` | race timers at the bottom right |  |
| 56 | `MINI_SCOREBOARD` | mini scoreboard |  |
| 57 | `RADAR_FORCESHOW_WARNING` | Minimap, warning |  |
| 58 | `HANDSLOTS` | hand slots |  |
| 59 | `PLAYER_STATUS` | player bars at the top left | yes |
| 60 | `PLAYER_SPECIAL_ABILITY` | Special ability |  |
| 61 | `CELLPHONE` | cellphone |  |
| 62 | `PLAYER_HEALTH` | health |  |
| 63 | `PLAYER_STAMINA` | stamina |  |
| 64 | `PLAYER_ARMOR` | armor |  |
| 65 | `NOTIFICATION_CENTER` | Notification centre |  |
| 66 | `NOTIFICATION_CENTER_SIMPLE` | Notification centre, simple version |  |
| 67 | `ITEM_BROWSING_CARD` | item browsing card |  |
| 68 | `PLAYER_VEHICLE` | vehicle card (with 95) | yes |
| 69 | `CHARACTER_SWITCH` | Character switch |  |
| 70 | `VEHICLE_TRACKER` | vehicle tracker |  |
| 71 | `RACE_COUNTDOWN` | race countdown (3, 2, 1, go) |  |
| 72 | `BLIP_INFO_CARD` | blip info card |  |
| 73 | `CASH_CHANGED` | cash change |  |
| 74 | `CASH_CHANGED_TOPMOST` | cash change, top layer |  |
| 75 | `UTILITY_BAR_HINT` | utility bar hint |  |
| 76 | `NOTIFICATION_BAR` | Notification bar |  |
| 77 | `IN_WORLD_INPUT_HINTS` | Button prompts in the world |  |
| 78 | `IN_WORLD_INPUT_HINTS_AND_PROMPT_PICKER` | Button prompts in the world, and choice of action |  |
| 79 | `QUICK_NAV_PROMPT` | Quick navigation prompt |  |
| 80 | `WASTED_BUSTED_FAILED` | Dead, arrested or mission failed |  |
| 81 | `WASTED_BUSTED_FAILED_UNDER_FADE` | Dead, arrested or mission failed, behind the fade |  |
| 82 | `FEED_TASK` | task feed |  |
| 83 | `TASKS_REMINDER` | tasks reminder |  |
| 84 | `PLAYER_VEHICLE_FUEL` | vehicle fuel |  |
| 85 | `HUD_MODULAR` | Modular display |  |
| 86 | `HUD_MODULAR_TOP_CENTRAL_ELEMENTS` | Modular display, top centre |  |
| 87 | `PLAYER_OXYGEN` | Oxygen |  |
| 88 | `COMPASS` | compass |  |
| 89 | `CENTRAL_FEED_MESSAGE` | Message in the centre |  |
| 90 | `PLAYER_VEHICLE_METERS` | Vehicle gauges |  |
| 91 | `DISCOVERY_PANEL` | discovery panel |  |
| 92 | `DIRECTION_INDICATOR` | Direction arrow |  |
| 93 | `PLAYER_MENU` | player menu |  |
| 94 | `PLAYER_MENU_TASKS_LIST_ITEM` | player menu task list item |  |
| 95 | `PLAYER_VEHICLE_INFO` | vehicle card (with 68) | yes |
| 96 | `PLAYER_HEAT_INFO` | Police heat, details |  |
| 97 | `MAP_TOOLTIP_CARD` | Map tooltip |  |
| 98 | `THREAT_RING` | Threat ring |  |
| 99 | `HUD_MICROGAMES` | Mini-games |  |
| 100 | `CCTV_INDICATOR` | Security camera indicator |  |
| 101 | `MISSION_COMPLETE_STINGER` | Mission passed |  |
| 102 | `PING_WHEEL` | ping wheel |  |
| 103 | `PARACHUTE_INDICATOR` | Parachute |  |
| 104 | `TEMPERAMENT_METER` | temperament meter |  |
| 105 | `RAMPAGE_ICON` | rampage icon |  |
| 106 | `ACTIVITY_HUB_STAT_INFO_PANEL` | Activity hub, statistics |  |
| 107 | `PICKER_STAT_INFO_PANEL` | Choice screen, statistics |  |
| 108 | `END_SCREEN_HELP_TEXT` | End screen, help |  |
| 109 | `HUD_STAT_INFO_PANEL` | Statistics panel |  |
| 110 | `BUSY_SPINNER` | busy spinner |  |
| 111 | `HUD_POI_TOOLTIP_CARD` | Point of interest, tooltip |  |
| 112 | `STICKY_TOOLTIP_CARD` | Tooltip that stays |  |
| 113 | `FEED_MISSION_SPACER` | Mission messages, space |  |
| 114 | `AI_ASSISTANT` | Assistant |  |
| 115 | `SOCIAL_MEDIA_LIVE_STREAM` | Live stream on social media |  |
| 116 | `RADAR_CLOCK` | clock above the minimap | yes |
| 117 | `MAP_CLOCK` | Map, clock |  |
| 118 | `MAP_WANTED` | Map, wanted stars |  |
| 119 | `MAP_PLAYER_HEAT_INFO` | Map, police heat |  |
| 120 | `MAP_CASH` | Map, cash on hand |  |
| 121 | `MAP_CASH_BANKED` | Map, money in the bank |  |
| 122 | `MAP_CASH_LOOTED` | Map, stolen money |  |
| 123 | `PERSISTENT_CENTER_DOT` | center dot |  |
| 124 | `ARCADE_MENUS` | Arcade games, menus |  |

See also: SetHudComponentHidden, DisplayRadar
