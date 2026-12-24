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
| 0 | `ROOT` |  |  |
| 1 | `ACTIVE_WEAPON` |  |  |
| 2 | `AMMO` |  |  |
| 3 | `CASH_PARENT` | cash (with 4) | yes |
| 4 | `CASH_TOPMOST_PARENT` | cash (with 3) | yes |
| 5 | `CASH` |  |  |
| 6 | `CASH_TOPMOST` |  |  |
| 7 | `CASH_BANKED` |  |  |
| 8 | `CASH_BANKED_TOPMOST` |  |  |
| 9 | `CASH_LOOTED` |  |  |
| 10 | `CASH_LOOTED_TOPMOST` |  |  |
| 11 | `CASH_TRACK_TOKEN` |  |  |
| 12 | `CASH_TRACK_TOKEN_TOPMOST` |  |  |
| 13 | `CASH_STASH` |  |  |
| 14 | `CASH_STASH_TOPMOST` |  |  |
| 15 | `CASH_STRIPCLUB` |  |  |
| 16 | `CASH_STRIPCLUB_TOPMOST` |  |  |
| 17 | `CASH_ROBBERY` |  |  |
| 18 | `CASH_ROBBERY_TOPMOST` |  |  |
| 19 | `CASH_NIGHTCLUB` |  |  |
| 20 | `CASH_NIGHTCLUB_TOPMOST` |  |  |
| 21 | `CASH_SOCIAL_MEDIA` |  |  |
| 22 | `CASH_SOCIAL_MEDIA_TOPMOST` |  |  |
| 23 | `FEED_CINEMATIC_TICKER` |  |  |
| 24 | `FEED_HELP` |  |  |
| 25 | `FEED_LOCATION` |  |  |
| 26 | `FEED_MISSION` |  |  |
| 27 | `FEED_SUBTITLES` | subtitles |  |
| 28 | `FEED_TICKER` |  |  |
| 29 | `FEED_TOAST` |  |  |
| 30 | `FEED_TRANSACTION` | transaction feed |  |
| 31 | `FEED_TRANSPORTATION` |  |  |
| 32 | `FEED_SCORETIMER_MESSAGE` | score or timer message |  |
| 33 | `FEED_AREA_NAME` |  |  |
| 34 | `RADAR` | minimap | yes |
| 35 | `POINTS_OF_INTEREST` |  |  |
| 36 | `RETICLE` | reticle |  |
| 37 | `WANTED` | wanted stars |  |
| 38 | `WEAPON_AND_AMMO` |  |  |
| 39 | `SCORETIMER` | score and timer |  |
| 40 | `OVERHEADS` | overheads above players |  |
| 41 | `OVERHEAD_NAME` |  |  |
| 42 | `OBJECTIVE` |  |  |
| 43 | `OBJECTIVE_MAP` |  |  |
| 44 | `CACHED_OBJECTIVE` |  |  |
| 45 | `FEED_LHM_TOAST` | short notification |  |
| 46 | `QUICK_SELECT` | quick select |  |
| 47 | `FEED_SHARD` | shard message |  |
| 48 | `FEED_RETICLE` |  |  |
| 49 | unknown |  |  |
| 50 | `PLAYER_CAMERA_MODE_UI` | camera mode UI |  |
| 51 | `HELPER_TEXT` | helper text |  |
| 52 | `FEED_MISSION_NAME` |  |  |
| 53 | `TOP_DRAW_CASH` | cash, top layer |  |
| 54 | `MP_GENERIC_HUD` | generic multiplayer HUD |  |
| 55 | `HUD_MODULAR_BOTTOM_RIGHT_TIMERS` | race timers at the bottom right |  |
| 56 | `MINI_SCOREBOARD` | mini scoreboard |  |
| 57 | `RADAR_FORCESHOW_WARNING` |  |  |
| 58 | `HANDSLOTS` | hand slots |  |
| 59 | `PLAYER_STATUS` | player bars at the top left | yes |
| 60 | `PLAYER_SPECIAL_ABILITY` |  |  |
| 61 | `CELLPHONE` | cellphone |  |
| 62 | `PLAYER_HEALTH` | health |  |
| 63 | `PLAYER_STAMINA` | stamina |  |
| 64 | `PLAYER_ARMOR` | armor |  |
| 65 | `NOTIFICATION_CENTER` |  |  |
| 66 | `NOTIFICATION_CENTER_SIMPLE` |  |  |
| 67 | `ITEM_BROWSING_CARD` | item browsing card |  |
| 68 | `PLAYER_VEHICLE` | vehicle card (with 95) | yes |
| 69 | `CHARACTER_SWITCH` |  |  |
| 70 | `VEHICLE_TRACKER` | vehicle tracker |  |
| 71 | `RACE_COUNTDOWN` | race countdown (3, 2, 1, go) |  |
| 72 | `BLIP_INFO_CARD` | blip info card |  |
| 73 | `CASH_CHANGED` | cash change |  |
| 74 | `CASH_CHANGED_TOPMOST` | cash change, top layer |  |
| 75 | `UTILITY_BAR_HINT` | utility bar hint |  |
| 76 | `NOTIFICATION_BAR` |  |  |
| 77 | `IN_WORLD_INPUT_HINTS` |  |  |
| 78 | `IN_WORLD_INPUT_HINTS_AND_PROMPT_PICKER` |  |  |
| 79 | `QUICK_NAV_PROMPT` |  |  |
| 80 | `WASTED_BUSTED_FAILED` |  |  |
| 81 | `WASTED_BUSTED_FAILED_UNDER_FADE` |  |  |
| 82 | `FEED_TASK` | task feed |  |
| 83 | `TASKS_REMINDER` | tasks reminder |  |
| 84 | `PLAYER_VEHICLE_FUEL` | vehicle fuel |  |
| 85 | `HUD_MODULAR` |  |  |
| 86 | `HUD_MODULAR_TOP_CENTRAL_ELEMENTS` |  |  |
| 87 | `PLAYER_OXYGEN` |  |  |
| 88 | `COMPASS` | compass |  |
| 89 | `CENTRAL_FEED_MESSAGE` |  |  |
| 90 | `PLAYER_VEHICLE_METERS` |  |  |
| 91 | `DISCOVERY_PANEL` | discovery panel |  |
| 92 | `DIRECTION_INDICATOR` |  |  |
| 93 | `PLAYER_MENU` | player menu |  |
| 94 | `PLAYER_MENU_TASKS_LIST_ITEM` | player menu task list item |  |
| 95 | `PLAYER_VEHICLE_INFO` | vehicle card (with 68) | yes |
| 96 | `PLAYER_HEAT_INFO` |  |  |
| 97 | `MAP_TOOLTIP_CARD` |  |  |
| 98 | `THREAT_RING` |  |  |
| 99 | `HUD_MICROGAMES` |  |  |
| 100 | `CCTV_INDICATOR` |  |  |
| 101 | `MISSION_COMPLETE_STINGER` |  |  |
| 102 | `PING_WHEEL` | ping wheel |  |
| 103 | `PARACHUTE_INDICATOR` |  |  |
| 104 | `TEMPERAMENT_METER` | temperament meter |  |
| 105 | `RAMPAGE_ICON` | rampage icon |  |
| 106 | `ACTIVITY_HUB_STAT_INFO_PANEL` |  |  |
| 107 | `PICKER_STAT_INFO_PANEL` |  |  |
| 108 | `END_SCREEN_HELP_TEXT` |  |  |
| 109 | `HUD_STAT_INFO_PANEL` |  |  |
| 110 | `BUSY_SPINNER` | busy spinner |  |
| 111 | `HUD_POI_TOOLTIP_CARD` |  |  |
| 112 | `STICKY_TOOLTIP_CARD` |  |  |
| 113 | `FEED_MISSION_SPACER` |  |  |
| 114 | `AI_ASSISTANT` |  |  |
| 115 | `SOCIAL_MEDIA_LIVE_STREAM` |  |  |
| 116 | `RADAR_CLOCK` | clock above the minimap | yes |
| 117 | `MAP_CLOCK` |  |  |
| 118 | `MAP_WANTED` |  |  |
| 119 | `MAP_PLAYER_HEAT_INFO` |  |  |
| 120 | `MAP_CASH` |  |  |
| 121 | `MAP_CASH_BANKED` |  |  |
| 122 | `MAP_CASH_LOOTED` |  |  |
| 123 | `PERSISTENT_CENTER_DOT` | center dot |  |
| 124 | `ARCADE_MENUS` |  |  |

See also: SetHudComponentHidden, DisplayRadar
