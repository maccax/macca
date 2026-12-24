# Pictures of the game

The 877 pictures that a script can draw with [DrawSpriteUv](natives/DRAW/DrawSpriteUv.md), each with its dictionary, which [RequestStreamedTxd](natives/DRAW/RequestStreamedTxd.md) loads. The
1,216 icons of [map-icons.md](map-icons.md) are drawn the same way: their dictionary is `blips`. The size is in pixels, and gives the shape.

```lua
-- client: the car of the map, in the middle of the screen
CreateThread(function()
    RequestStreamedTxd('blips')
    while not HasStreamedTxdLoaded('blips') do Wait(0) end
    local height = 0.1
    while true do
        DrawSpriteUv('blips', 'blip_car', 0.5, 0.5, height / GetAspectRatio(), height, 0.0, 255, 255, 255, 255, 0.0, 0.0, 1.0, 1.0)
        Wait(0)
    end
end)
```

## Menus and settings

| Name | Dictionary | What it is | Size |
|---|---|---|---|
| `background_informative_msg_2` | `boot_flow` | Background, message, 2 | 1024 × 2048 |
| `background_language` | `boot_flow` | Background, language | 2048 × 1024 |
| `background_legal_notices` | `boot_flow` | Background, legal notices | 2048 × 1024 |
| `background_legal_rsg` | `boot_flow` | Background, legal notice | 2048 × 1024 |
| `background_qr_sign_in` | `boot_flow` | Background, sign-in | 2048 × 1024 |
| `background_settings` | `boot_flow` | Background, settings | 2048 × 1024 |
| `background_warning` | `boot_flow` | Background, warning | 2048 × 1024 |
| `boot_arrow` | `boot_flow` | Arrow | 64 × 64 |
| `boot_devices` | `boot_flow` | Devices | 128 × 64 |
| `hud_adjust_compass` | `boot_flow` | Compass position | 1024 × 128 |
| `hud_adjust_minimap` | `boot_flow` | Minimap position | 512 × 512 |
| `initial_interaction_logo` | `boot_flow` | Title screen logo | 416 × 384 |
| `menu_arrow` | `boot_flow` | Arrow | 64 × 64 |
| `menu_item_de` | `boot_flow` | Language button, German | 960 × 128 |
| `menu_item_de_selected` | `boot_flow` | Language button, German, selected | 960 × 128 |
| `menu_item_en` | `boot_flow` | Language button, English | 960 × 128 |
| `menu_item_en_selected` | `boot_flow` | Language button, English, selected | 960 × 128 |
| `menu_item_es` | `boot_flow` | Language button, Spanish | 960 × 128 |
| `menu_item_es_selected` | `boot_flow` | Language button, Spanish, selected | 960 × 128 |
| `menu_item_fr` | `boot_flow` | Language button, French | 960 × 128 |
| `menu_item_fr_selected` | `boot_flow` | Language button, French, selected | 960 × 128 |
| `menu_item_it` | `boot_flow` | Language button, Italian | 960 × 128 |
| `menu_item_it_selected` | `boot_flow` | Language button, Italian, selected | 960 × 128 |
| `menu_item_jp` | `boot_flow` | Language button, Japanese | 960 × 128 |
| `menu_item_jp_selected` | `boot_flow` | Language button, Japanese, selected | 960 × 128 |
| `menu_item_ko` | `boot_flow` | Language button, Korean | 960 × 128 |
| `menu_item_ko_selected` | `boot_flow` | Language button, Korean, selected | 960 × 128 |
| `menu_item_mx` | `boot_flow` | Language button, Spanish, Mexico | 960 × 128 |
| `menu_item_mx_selected` | `boot_flow` | Language button, Spanish, Mexico, selected | 960 × 128 |
| `menu_item_pl` | `boot_flow` | Language button, Polish | 960 × 128 |
| `menu_item_pl_selected` | `boot_flow` | Language button, Polish, selected | 960 × 128 |
| `menu_item_pt` | `boot_flow` | Language button, Portuguese | 960 × 128 |
| `menu_item_pt_selected` | `boot_flow` | Language button, Portuguese, selected | 960 × 128 |
| `menu_item_ru` | `boot_flow` | Language button, Russian | 960 × 128 |
| `menu_item_ru_selected` | `boot_flow` | Language button, Russian, selected | 960 × 128 |
| `menu_item_zh-hans` | `boot_flow` | Language button, Chinese, simplified | 960 × 128 |
| `menu_item_zh-hans_selected` | `boot_flow` | Language button, Chinese, simplified, selected | 960 × 128 |
| `menu_item_zh-hant` | `boot_flow` | Language button, Chinese, traditional | 960 × 128 |
| `menu_item_zh-hant_selected` | `boot_flow` | Language button, Chinese, traditional, selected | 960 × 128 |
| `priority_message_image` | `boot_flow` | Important message | 1024 × 2048 |
| `qr_code_refresh` | `boot_flow` | QR code, refresh | 512 × 512 |
| `qrcode` | `boot_flow` | QR code | 512 × 512 |
| `sc_logo_full` | `boot_flow` | Account logo | 512 × 512 |
| `alert_halo` | `controls_core` | Alert halo | 48 × 48 |
| `arrow` | `controls_core` | Arrow | 32 × 32 |
| `check` | `controls_core` | Tick | 32 × 32 |
| `checkbox_cross` | `controls_core` | Crossed box | 64 × 64 |
| `checkbox_tick` | `controls_core` | Ticked box | 64 × 64 |
| `confirm_arrow` | `controls_core` | Confirm arrow | 32 × 64 |
| `cross` | `controls_core` | Cross | 32 × 32 |
| `headset_disabled` | `controls_core` | Headset, unavailable | 32 × 32 |
| `headset_off` | `controls_core` | Headset, off | 32 × 32 |
| `headset_on` | `controls_core` | Headset, on | 32 × 32 |
| `lock` | `controls_core` | Padlock | 64 × 64 |
| `meter_nub_fitness` | `controls_core` | Gauge marker | 64 × 32 |
| `slider_nub` | `controls_core` | Slider handle | 12 × 44 |
| `star` | `controls_core` | Star | 128 × 128 |
| `stepper` | `controls_core` | Stepper | 32 × 64 |
| `tab_group_overflow` | `controls_core` | Row of tabs | 1816 × 64 |
| `generic_movie_icf` | `generic_movie` | Common screen, piece 207 | 64 × 64 |
| `generic_movie_iff` | `generic_movie` | Common screen, piece 255 | 64 × 64 |
| `background_hdr` | `hdr_sdr_calibration` | HDR calibration, back | 512 × 468 |
| `foreground_hdr` | `hdr_sdr_calibration` | HDR calibration, front | 512 × 468 |
| `reference_hdr` | `hdr_sdr_calibration` | HDR calibration, reference | 2560 × 1440 |
| `reference_hdr_dark` | `hdr_sdr_calibration` | HDR calibration, dark reference | 2560 × 1440 |
| `loading_screen_spinner_i1` | `loading_screen_spinner` | Loading screen, piece 1 | 32 × 32 |
| `index_activities` | `pausemenu_textures` | Pause menu, activities | 64 × 64 |
| `index_activities_focus` | `pausemenu_textures` | Pause menu, activities, selected | 64 × 64 |
| `index_brief` | `pausemenu_textures` | Pause menu, briefing | 64 × 64 |
| `index_brief_focus` | `pausemenu_textures` | Pause menu, briefing, selected | 64 × 64 |
| `index_counties` | `pausemenu_textures` | Pause menu, counties | 64 × 64 |
| `index_counties_focus` | `pausemenu_textures` | Pause menu, counties, selected | 64 × 64 |
| `index_discoveries` | `pausemenu_textures` | Pause menu, discoveries | 64 × 64 |
| `index_discoveries_focus` | `pausemenu_textures` | Pause menu, discoveries, selected | 64 × 64 |
| `index_game` | `pausemenu_textures` | Pause menu, game | 64 × 64 |
| `index_game_focus` | `pausemenu_textures` | Pause menu, game, selected | 64 × 64 |
| `index_gamepad` | `pausemenu_textures` | Pause menu, controller | 64 × 64 |
| `index_gamepad_focus` | `pausemenu_textures` | Pause menu, controller, selected | 64 × 64 |
| `index_gangs` | `pausemenu_textures` | Pause menu, gangs | 64 × 64 |
| `index_gangs_focus` | `pausemenu_textures` | Pause menu, gangs, selected | 64 × 64 |
| `index_gtaplus` | `pausemenu_textures` | Pause menu, subscription | 64 × 64 |
| `index_gtaplus_focus` | `pausemenu_textures` | Pause menu, subscription, selected | 64 × 64 |
| `index_help` | `pausemenu_textures` | Pause menu, help | 64 × 64 |
| `index_help_focus` | `pausemenu_textures` | Pause menu, help, selected | 64 × 64 |
| `index_location` | `pausemenu_textures` | Pause menu, location | 64 × 64 |
| `index_location_focus` | `pausemenu_textures` | Pause menu, location, selected | 64 × 64 |
| `index_map` | `pausemenu_textures` | Pause menu, map | 64 × 64 |
| `index_map_focus` | `pausemenu_textures` | Pause menu, map, selected | 64 × 64 |
| `index_offers` | `pausemenu_textures` | Pause menu, offers | 64 × 64 |
| `index_offers_focus` | `pausemenu_textures` | Pause menu, offers, selected | 64 × 64 |
| `index_options_main` | `pausemenu_textures` | Pause menu, options | 260 × 256 |
| `index_personal` | `pausemenu_textures` | Pause menu, personal | 64 × 64 |
| `index_personal_focus` | `pausemenu_textures` | Pause menu, personal, selected | 64 × 64 |
| `index_photomode` | `pausemenu_textures` | Pause menu, photo mode | 64 × 64 |
| `index_photomode_focus` | `pausemenu_textures` | Pause menu, photo mode, selected | 64 × 64 |
| `index_progress` | `pausemenu_textures` | Pause menu, progress | 64 × 64 |
| `index_progress_focus` | `pausemenu_textures` | Pause menu, progress, selected | 64 × 64 |
| `index_public_service` | `pausemenu_textures` | Pause menu, public services | 64 × 64 |
| `index_public_services_focus` | `pausemenu_textures` | Pause menu, public services, selected | 64 × 64 |
| `index_quit` | `pausemenu_textures` | Pause menu, quit | 64 × 64 |
| `index_quit_focus` | `pausemenu_textures` | Pause menu, quit, selected | 64 × 64 |
| `index_racing` | `pausemenu_textures` | Pause menu, racing | 64 × 64 |
| `index_racing_focus` | `pausemenu_textures` | Pause menu, racing, selected | 64 × 64 |
| `index_retail` | `pausemenu_textures` | Pause menu, shops | 64 × 64 |
| `index_retail_focus` | `pausemenu_textures` | Pause menu, shops, selected | 64 × 64 |
| `index_settings` | `pausemenu_textures` | Pause menu, settings | 64 × 64 |
| `index_settings_focus` | `pausemenu_textures` | Pause menu, settings, selected | 64 × 64 |
| `index_task_log` | `pausemenu_textures` | Pause menu, task log | 64 × 64 |
| `index_task_log_focus` | `pausemenu_textures` | Pause menu, task log, selected | 64 × 64 |
| `lock` | `pausemenu_textures` | Padlock | 64 × 64 |
| `selection_arrow_left` | `pausemenu_textures` | Arrow, left | 64 × 64 |
| `selection_arrow_right` | `pausemenu_textures` | Arrow, right | 64 × 64 |
| `busy_spinner` | `persistent_assets` | Loading circle | 64 × 64 |
| `qrcode_logo` | `persistent_assets` | QR code with a logo | 512 × 512 |
| `settings_menu_display_allies_color_01` | `setting_visual_simulations` | Setting preview, display, allies colour, 1 | 1024 × 512 |
| `settings_menu_display_awareness_effect_intensity_01` | `setting_visual_simulations` | Setting preview, display, strength of awareness effects, 1 | 1024 × 512 |
| `settings_menu_display_colorblind_hunting_trails_01` | `setting_visual_simulations` | Setting preview, display, hunting trails, colour blindness, 1 | 1024 × 512 |
| `settings_menu_display_colorblind_hunting_trails_02` | `setting_visual_simulations` | Setting preview, display, hunting trails, colour blindness, 2 | 1024 × 512 |
| `settings_menu_display_high_contrast_shaders_01` | `setting_visual_simulations` | Setting preview, display, high contrast, 1 | 1024 × 512 |
| `settings_menu_display_hit_effect_intensity_01` | `setting_visual_simulations` | Setting preview, display, strength of hit effects, 1 | 1024 × 512 |
| `settings_menu_display_interactive_color_01` | `setting_visual_simulations` | Setting preview, display, interactive objects colour, 1 | 1024 × 512 |
| `settings_menu_display_player_color_01` | `setting_visual_simulations` | Setting preview, display, player colour, 1 | 1024 × 512 |
| `settings_menu_display_status_effect_intensity_01` | `setting_visual_simulations` | Setting preview, display, strength of state effects, 1 | 1024 × 512 |
| `settings_menu_display_threat_color_01` | `setting_visual_simulations` | Setting preview, display, enemies colour, 1 | 1024 × 512 |
| `settings_menu_ui_altimeter_01` | `setting_visual_simulations` | Setting preview, altimeter, 1 | 1024 × 512 |
| `settings_menu_ui_ammo_01` | `setting_visual_simulations` | Setting preview, ammunition, 1 | 1024 × 512 |
| `settings_menu_ui_area_discovery_01` | `setting_visual_simulations` | Setting preview, new area, 1 | 1024 × 512 |
| `settings_menu_ui_area_street_names_01` | `setting_visual_simulations` | Setting preview, area and street names, 1 | 1024 × 512 |
| `settings_menu_ui_bottom_right_prompts_01` | `setting_visual_simulations` | Setting preview, prompts, bottom right, 1 | 1024 × 512 |
| `settings_menu_ui_central_message_01` | `setting_visual_simulations` | Setting preview, centre message, 1 | 1024 × 512 |
| `settings_menu_ui_compass_01` | `setting_visual_simulations` | Setting preview, compass, 1 | 1024 × 512 |
| `settings_menu_ui_criminal_profile_01` | `setting_visual_simulations` | Setting preview, criminal profile, 1 | 1024 × 512 |
| `settings_menu_ui_damage_region_highlights_01` | `setting_visual_simulations` | Setting preview, damaged areas, 1 | 1024 × 512 |
| `settings_menu_ui_damage_region_highlights_02` | `setting_visual_simulations` | Setting preview, damaged areas, 2 | 1024 × 512 |
| `settings_menu_ui_door_markers_01` | `setting_visual_simulations` | Setting preview, door markers, 1 | 1024 × 512 |
| `settings_menu_ui_door_markers_02` | `setting_visual_simulations` | Setting preview, door markers, 2 | 1024 × 512 |
| `settings_menu_ui_door_markers_03` | `setting_visual_simulations` | Setting preview, door markers, 3 | 1024 × 512 |
| `settings_menu_ui_gps_route_01` | `setting_visual_simulations` | Setting preview, GPS route, 1 | 1024 × 512 |
| `settings_menu_ui_gps_turn_indicator_01` | `setting_visual_simulations` | Setting preview, GPS turns, 1 | 1024 × 512 |
| `settings_menu_ui_gps_turn_indicator_02` | `setting_visual_simulations` | Setting preview, GPS turns, 2 | 1024 × 512 |
| `settings_menu_ui_gps_turn_indicator_04` | `setting_visual_simulations` | Setting preview, GPS turns, 4 | 1024 × 512 |
| `settings_menu_ui_heat_indicators_01` | `setting_visual_simulations` | Setting preview, police attention, 1 | 1024 × 512 |
| `settings_menu_ui_help_text_01` | `setting_visual_simulations` | Setting preview, help text, 1 | 1024 × 512 |
| `settings_menu_ui_interaction_markers_01` | `setting_visual_simulations` | Setting preview, interaction markers, 1 | 1024 × 512 |
| `settings_menu_ui_inworld_blip_size_01` | `setting_visual_simulations` | Setting preview, size of icons in the world, 1 | 1024 × 512 |
| `settings_menu_ui_inworld_blip_size_02` | `setting_visual_simulations` | Setting preview, size of icons in the world, 2 | 1024 × 512 |
| `settings_menu_ui_inworld_markers_01` | `setting_visual_simulations` | Setting preview, markers in the world, 1 | 1024 × 512 |
| `settings_menu_ui_inworld_markers_02` | `setting_visual_simulations` | Setting preview, markers in the world, 2 | 1024 × 512 |
| `settings_menu_ui_inworld_markers_03` | `setting_visual_simulations` | Setting preview, markers in the world, 3 | 1024 × 512 |
| `settings_menu_ui_inworld_prompts_01` | `setting_visual_simulations` | Setting preview, prompts in the world, 1 | 1024 × 512 |
| `settings_menu_ui_map_blip_size_01` | `setting_visual_simulations` | Setting preview, size of map icons, 1 | 1024 × 512 |
| `settings_menu_ui_map_blip_size_02` | `setting_visual_simulations` | Setting preview, size of map icons, 2 | 1024 × 512 |
| `settings_menu_ui_mini_map_01` | `setting_visual_simulations` | Setting preview, minimap, 1 | 1024 × 512 |
| `settings_menu_ui_mini_scoreboard_01` | `setting_visual_simulations` | Setting preview, small scoreboard, 1 | 1024 × 512 |
| `settings_menu_ui_minigame_01` | `setting_visual_simulations` | Setting preview, mini-game, 1 | 1024 × 512 |
| `settings_menu_ui_minimap_blip_size_01` | `setting_visual_simulations` | Setting preview, size of minimap icons, 1 | 1024 × 512 |
| `settings_menu_ui_minimap_blip_size_02` | `setting_visual_simulations` | Setting preview, size of minimap icons, 2 | 1024 × 512 |
| `settings_menu_ui_minimap_size_01` | `setting_visual_simulations` | Setting preview, minimap size, 1 | 1024 × 512 |
| `settings_menu_ui_minimap_size_02` | `setting_visual_simulations` | Setting preview, minimap size, 2 | 1024 × 512 |
| `settings_menu_ui_mission_update_01` | `setting_visual_simulations` | Setting preview, mission update, 1 | 1024 × 512 |
| `settings_menu_ui_money_01` | `setting_visual_simulations` | Setting preview, money, 1 | 1024 × 512 |
| `settings_menu_ui_objective_01` | `setting_visual_simulations` | Setting preview, objective, 1 | 1024 × 512 |
| `settings_menu_ui_persistent_center_dot_01` | `setting_visual_simulations` | Setting preview, centre dot, 1 | 1024 × 512 |
| `settings_menu_ui_phone_notifications_01` | `setting_visual_simulations` | Setting preview, phone messages, 1 | 1024 × 512 |
| `settings_menu_ui_player_status_01` | `setting_visual_simulations` | Setting preview, Player's state, 1 | 1024 × 512 |
| `settings_menu_ui_progress_notifications_01` | `setting_visual_simulations` | Setting preview, progress messages, 1 | 1024 × 512 |
| `settings_menu_ui_projectile_path_01` | `setting_visual_simulations` | Setting preview, throwing path, 1 | 1024 × 512 |
| `settings_menu_ui_projectile_path_02` | `setting_visual_simulations` | Setting preview, throwing path, 2 | 1024 × 512 |
| `settings_menu_ui_prompt_visibility_01` | `setting_visual_simulations` | Setting preview, prompts, 1 | 1024 × 512 |
| `settings_menu_ui_relationship_01` | `setting_visual_simulations` | Setting preview, relationship, 1 | 1024 × 512 |
| `settings_menu_ui_reticle_messages_01` | `setting_visual_simulations` | Setting preview, crosshair messages, 1 | 1024 × 512 |
| `settings_menu_ui_reticle_shape_01` | `setting_visual_simulations` | Setting preview, crosshair shape, 1 | 1024 × 512 |
| `settings_menu_ui_reticle_shape_02` | `setting_visual_simulations` | Setting preview, crosshair shape, 2 | 1024 × 512 |
| `settings_menu_ui_reticle_shape_03` | `setting_visual_simulations` | Setting preview, crosshair shape, 3 | 1024 × 512 |
| `settings_menu_ui_reticle_shape_04` | `setting_visual_simulations` | Setting preview, crosshair shape, 4 | 1024 × 512 |
| `settings_menu_ui_reticle_size_01` | `setting_visual_simulations` | Setting preview, crosshair size, 1 | 1024 × 512 |
| `settings_menu_ui_reticle_size_02` | `setting_visual_simulations` | Setting preview, crosshair size, 2 | 1024 × 512 |
| `settings_menu_ui_threat_indicator_01` | `setting_visual_simulations` | Setting preview, threat indicator, 1 | 1024 × 512 |
| `settings_menu_ui_timer_stats_01` | `setting_visual_simulations` | Setting preview, timer, 1 | 1024 × 512 |
| `settings_menu_ui_vehicle_status_01` | `setting_visual_simulations` | Setting preview, vehicle state, 1 | 1024 × 512 |
| `settings_menu_ui_wanted_stars_01` | `setting_visual_simulations` | Setting preview, wanted level, 1 | 1024 × 512 |
| `settings_menu_ui_weapon_preview_01` | `setting_visual_simulations` | Setting preview, weapon preview, 1 | 1024 × 512 |

## Map

| Name | Dictionary | What it is | Size |
|---|---|---|---|
| `blip_i5f` | `blip` | Map icon, piece 95 | 16 × 16 |
| `blip_i64` | `blip` | Map icon, piece 100 | 64 × 64 |
| `blip_i6a` | `blip` | Map icon, piece 106 | 32 × 32 |
| `blip_i6b` | `blip` | Map icon, piece 107 | 32 × 32 |
| `blip_i6d` | `blip` | Map icon, piece 109 | 32 × 32 |
| `blip_i6e` | `blip` | Map icon, piece 110 | 32 × 32 |
| `blip_i70` | `blip` | Map icon, piece 112 | 32 × 32 |
| `blip_i71` | `blip` | Map icon, piece 113 | 32 × 32 |
| `blip_i73` | `blip` | Map icon, piece 115 | 32 × 32 |
| `blip_i74` | `blip` | Map icon, piece 116 | 32 × 32 |
| `blip_i76` | `blip` | Map icon, piece 118 | 32 × 32 |
| `blip_i77` | `blip` | Map icon, piece 119 | 32 × 32 |
| `blip_i79` | `blip` | Map icon, piece 121 | 32 × 32 |
| `blip_i7a` | `blip` | Map icon, piece 122 | 32 × 32 |
| `blip_i7c` | `blip` | Map icon, piece 124 | 32 × 32 |
| `blip_i7d` | `blip` | Map icon, piece 125 | 32 × 32 |
| `blip_i7f` | `blip` | Map icon, piece 127 | 32 × 32 |
| `blip_i80` | `blip` | Map icon, piece 128 | 32 × 32 |
| `map_scripted_movie_i145` | `map_scripted_movie` | Map, piece 325 | 64 × 64 |
| `map_scripted_movie_i366` | `map_scripted_movie` | Map, piece 870 | 128 × 128 |
| `map_scripted_movie_icf` | `map_scripted_movie` | Map, piece 207 | 64 × 64 |
| `area_oval` | `minimap_graphics` | Round area on the minimap | 512 × 512 |
| `area_rect` | `minimap_graphics` | Square area on the minimap | 512 × 512 |
| `blank_white` | `minimap_graphics` | Plain white | 4 × 4 |
| `filter_activities` | `pausemenu_map` | Map filter, activities | 64 × 64 |
| `filter_activities_fishing` | `pausemenu_map` | Map filter, activities, fishing | 64 × 64 |
| `filter_activities_fitness` | `pausemenu_map` | Map filter, activities, fitness | 64 × 64 |
| `filter_activities_hunting` | `pausemenu_map` | Map filter, activities, hunting | 64 × 64 |
| `filter_activities_minigolf` | `pausemenu_map` | Map filter, activities, minigolf | 64 × 64 |
| `filter_activities_mudclub` | `pausemenu_map` | Map filter, activities, Mud Club | 64 × 64 |
| `filter_activities_neutral` | `pausemenu_map` | Map filter, activities, off | 64 × 64 |
| `filter_activities_nightlife` | `pausemenu_map` | Map filter, activities, nightlife | 64 × 64 |
| `filter_activities_pool` | `pausemenu_map` | Map filter, activities, pool | 64 × 64 |
| `filter_customization` | `pausemenu_map` | Map filter, customization | 64 × 64 |
| `filter_customization_neutral` | `pausemenu_map` | Map filter, customization, off | 64 × 64 |
| `filter_exploration` | `pausemenu_map` | Map filter, exploration | 64 × 64 |
| `filter_exploration_base_jumps` | `pausemenu_map` | Map filter, exploration, base jumps | 64 × 64 |
| `filter_exploration_basketball` | `pausemenu_map` | Map filter, exploration, basketball | 64 × 64 |
| `filter_exploration_knife_flights` | `pausemenu_map` | Map filter, exploration, knife flights | 64 × 64 |
| `filter_exploration_landmark` | `pausemenu_map` | Map filter, exploration, landmark | 64 × 64 |
| `filter_exploration_neutral` | `pausemenu_map` | Map filter, exploration, off | 64 × 64 |
| `filter_exploration_photo` | `pausemenu_map` | Map filter, exploration, photo | 64 × 64 |
| `filter_exploration_stunt_jumps` | `pausemenu_map` | Map filter, exploration, stunt jumps | 64 × 64 |
| `filter_exploration_task` | `pausemenu_map` | Map filter, exploration, task | 64 × 64 |
| `filter_exploration_under_bridge` | `pausemenu_map` | Map filter, exploration, under a bridge | 64 × 64 |
| `filter_mission_main` | `pausemenu_map` | Map filter, main mission | 64 × 64 |
| `filter_mission_side` | `pausemenu_map` | Map filter, side mission | 64 × 64 |
| `filter_opportunities` | `pausemenu_map` | Map filter, opportunities | 64 × 64 |
| `filter_opportunities_cash` | `pausemenu_map` | Map filter, opportunities, cash | 64 × 64 |
| `filter_opportunities_contacts` | `pausemenu_map` | Map filter, opportunities, contacts | 64 × 64 |
| `filter_opportunities_drugs` | `pausemenu_map` | Map filter, opportunities, drugs | 64 × 64 |
| `filter_opportunities_gangs` | `pausemenu_map` | Map filter, opportunities, gangs | 64 × 64 |
| `filter_opportunities_hint` | `pausemenu_map` | Map filter, opportunities, hint | 64 × 64 |
| `filter_opportunities_jewelry` | `pausemenu_map` | Map filter, opportunities, jewellery | 64 × 64 |
| `filter_opportunities_lockup` | `pausemenu_map` | Map filter, opportunities, lock-up | 64 × 64 |
| `filter_opportunities_neutral` | `pausemenu_map` | Map filter, opportunities, off | 64 × 64 |
| `filter_opportunities_races` | `pausemenu_map` | Map filter, opportunities, races | 64 × 64 |
| `filter_personal` | `pausemenu_map` | Map filter, personal | 64 × 64 |
| `filter_personal_neutral` | `pausemenu_map` | Map filter, personal, off | 64 × 64 |
| `filter_shop` | `pausemenu_map` | Map filter, shop | 64 × 64 |
| `filter_shop_atm` | `pausemenu_map` | Map filter, shop, cash machine | 64 × 64 |
| `filter_shop_bank` | `pausemenu_map` | Map filter, shop, bank | 64 × 64 |
| `filter_shop_clothing` | `pausemenu_map` | Map filter, shop, clothes | 64 × 64 |
| `filter_shop_food` | `pausemenu_map` | Map filter, shop, food | 64 × 64 |
| `filter_shop_food_neutral` | `pausemenu_map` | Map filter, shop, food, off | 64 × 64 |
| `filter_shop_groceries` | `pausemenu_map` | Map filter, shop, groceries | 64 × 64 |
| `filter_shop_hair` | `pausemenu_map` | Map filter, shop, hair salon | 64 × 64 |
| `filter_shop_jewelry` | `pausemenu_map` | Map filter, shop, jewellery | 64 × 64 |
| `filter_shop_mall` | `pausemenu_map` | Map filter, shop, shopping mall | 64 × 64 |
| `filter_shop_pawn` | `pausemenu_map` | Map filter, shop, pawn shop | 64 × 64 |
| `filter_shop_tattoo` | `pausemenu_map` | Map filter, shop, tattoo | 64 × 64 |
| `filter_shop_weapons` | `pausemenu_map` | Map filter, shop, weapons | 64 × 64 |
| `filter_story` | `pausemenu_map` | Map filter, story | 64 × 64 |
| `filter_story_neutral` | `pausemenu_map` | Map filter, story, off | 64 × 64 |
| `filter_tasks` | `pausemenu_map` | Map filter, tasks | 64 × 64 |
| `filter_tasks_neutral` | `pausemenu_map` | Map filter, tasks, off | 64 × 64 |
| `filter_transport` | `pausemenu_map` | Map filter, transport | 64 × 64 |
| `filter_transport_neutral` | `pausemenu_map` | Map filter, transport, off | 64 × 64 |
| `filter_vehicle_car_wash` | `pausemenu_map` | Map filter, vehicle, car wash | 64 × 64 |
| `filter_vehicle_dealership` | `pausemenu_map` | Map filter, vehicle, dealership | 64 × 64 |
| `filter_vehicle_gas` | `pausemenu_map` | Map filter, vehicle, gas station | 64 × 64 |
| `filter_vehicle_impound` | `pausemenu_map` | Map filter, vehicle, impound | 64 × 64 |
| `filter_vehicle_mod` | `pausemenu_map` | Map filter, vehicle, garage | 64 × 64 |
| `filter_vehicle_paynspray` | `pausemenu_map` | Map filter, vehicle, Pay 'n' Spray | 64 × 64 |
| `filter_vehicles` | `pausemenu_map` | Map filter, vehicles | 64 × 64 |
| `filter_vehicles_neutral` | `pausemenu_map` | Map filter, vehicles, off | 64 × 64 |
| `filter_weapons` | `pausemenu_map` | Map filter, weapons | 64 × 64 |
| `filter_weapons_neutral` | `pausemenu_map` | Map filter, weapons, off | 64 × 64 |

## On-screen info

| Name | Dictionary | What it is | Size |
|---|---|---|---|
| `controller_test_i11` | `controller_test` | Controller test, piece 17 | 32 × 32 |
| `controller_test_i14` | `controller_test` | Controller test, piece 20 | 32 × 32 |
| `controller_test_i19` | `controller_test` | Controller test, piece 25 | 64 × 64 |
| `controller_test_i1b` | `controller_test` | Controller test, piece 27 | 64 × 64 |
| `controller_test_i1e` | `controller_test` | Controller test, piece 30 | 64 × 64 |
| `controller_test_i21` | `controller_test` | Controller test, piece 33 | 64 × 64 |
| `controller_test_i24` | `controller_test` | Controller test, piece 36 | 64 × 64 |
| `controller_test_i27` | `controller_test` | Controller test, piece 39 | 32 × 32 |
| `controller_test_i2a` | `controller_test` | Controller test, piece 42 | 32 × 32 |
| `controller_test_i2d` | `controller_test` | Controller test, piece 45 | 32 × 32 |
| `controller_test_i30` | `controller_test` | Controller test, piece 48 | 32 × 32 |
| `controller_test_i33` | `controller_test` | Controller test, piece 51 | 32 × 32 |
| `controller_test_i36` | `controller_test` | Controller test, piece 54 | 32 × 32 |
| `controller_test_id` | `controller_test` | Controller test, piece 13 | 64 × 64 |
| `drone_overlay_i1` | `drone_overlay` | Drone view, piece 1 | 32 × 32 |
| `drone_overlay_i2` | `drone_overlay` | Drone view, piece 2 | 128 × 16 |
| `drone_overlay_i6` | `drone_overlay` | Drone view, piece 6 | 64 × 16 |
| `drone_overlay_i7` | `drone_overlay` | Drone view, piece 7 | 32 × 8 |
| `drone_overlay_ic` | `drone_overlay` | Drone view, piece 12 | 64 × 512 |
| `hud_i153` | `hud` | On-screen info, piece 339 | 64 × 64 |
| `hud_i2ac` | `hud` | On-screen info, piece 684 | 64 × 64 |
| `hud_i67d` | `hud` | On-screen info, piece 1661 | 64 × 64 |
| `hud_i680` | `hud` | On-screen info, piece 1664 | 64 × 32 |
| `hud_i686` | `hud` | On-screen info, piece 1670 | 64 × 32 |
| `hud_i689` | `hud` | On-screen info, piece 1673 | 256 × 32 |
| `hud_i68c` | `hud` | On-screen info, piece 1676 | 256 × 32 |
| `hud_i692` | `hud` | On-screen info, piece 1682 | 256 × 32 |
| `hud_i696` | `hud` | On-screen info, piece 1686 | 256 × 4 |
| `hud_i8b3` | `hud` | On-screen info, piece 2227 | 64 × 64 |
| `hud_i8d0` | `hud` | On-screen info, piece 2256 | 64 × 64 |
| `hud_i8d3` | `hud` | On-screen info, piece 2259 | 128 × 128 |
| `hud_i8d6` | `hud` | On-screen info, piece 2262 | 128 × 128 |
| `hud_iae0` | `hud` | On-screen info, piece 2784 | 128 × 128 |
| `trophy` | `hud_modular` | Trophy | 64 × 64 |
| `player_status_cash_bag` | `hud_textures` | Player's state, bag of cash | 64 × 64 |
| `player_status_danger` | `hud_textures` | Player's state, danger | 64 × 64 |
| `player_status_drug_bag` | `hud_textures` | Player's state, bag of drugs | 64 × 64 |
| `player_status_fuel` | `hud_textures` | Player's state, fuel | 128 × 128 |
| `player_status_health` | `hud_textures` | Player's state, health | 64 × 64 |
| `player_status_jewelry_bag` | `hud_textures` | Player's state, bag of jewels | 64 × 64 |
| `player_status_lungs` | `hud_textures` | Player's state, lungs | 64 × 64 |
| `player_status_overpowered_background_glow` | `hud_textures` | Player's state, glow | 64 × 64 |
| `player_status_oxygen` | `hud_textures` | Player's state, oxygen | 64 × 64 |
| `player_status_special_ability` | `hud_textures` | Player's state, special ability | 64 × 64 |
| `player_status_stamina` | `hud_textures` | Player's state, stamina | 64 × 64 |
| `player_status_vehicle` | `hud_textures` | Player's state, vehicle | 128 × 128 |
| `prompt_status_health` | `hud_textures` | State, small icon, health | 32 × 32 |
| `prompt_status_special_ability` | `hud_textures` | State, small icon, special ability | 32 × 32 |
| `prompt_status_stamina` | `hud_textures` | State, small icon, stamina | 32 × 32 |
| `prompt_status_vehicle` | `hud_textures` | State, small icon, vehicle | 32 × 32 |

## Dashboards, in pieces

| Name | Dictionary | What it is | Size |
|---|---|---|---|
| `analog_instruments_i1` | `analog_instruments` | Dashboard, needle gauges, piece 1 | 512 × 512 |
| `analog_instruments_i1b` | `analog_instruments` | Dashboard, needle gauges, piece 27 | 512 × 64 |
| `analog_instruments_i29` | `analog_instruments` | Dashboard, needle gauges, piece 41 | 256 × 32 |
| `analog_instruments_i2a` | `analog_instruments` | Dashboard, needle gauges, piece 42 | 256 × 32 |
| `analog_instruments_i2b` | `analog_instruments` | Dashboard, needle gauges, piece 43 | 64 × 64 |
| `analog_instruments_i33` | `analog_instruments` | Dashboard, needle gauges, piece 51 | 16 × 64 |
| `analog_instruments_i3c` | `analog_instruments` | Dashboard, needle gauges, piece 60 | 256 × 16 |
| `generic_instruments_i1` | `generic_instruments` | Dashboard, piece 1 | 256 × 8 |
| `generic_instruments_i101` | `generic_instruments` | Dashboard, piece 257 | 16 × 16 |
| `generic_instruments_i104` | `generic_instruments` | Dashboard, piece 260 | 16 × 16 |
| `generic_instruments_i107` | `generic_instruments` | Dashboard, piece 263 | 16 × 16 |
| `generic_instruments_i10a` | `generic_instruments` | Dashboard, piece 266 | 16 × 16 |
| `generic_instruments_i10d` | `generic_instruments` | Dashboard, piece 269 | 16 × 16 |
| `generic_instruments_i110` | `generic_instruments` | Dashboard, piece 272 | 8 × 16 |
| `generic_instruments_i112` | `generic_instruments` | Dashboard, piece 274 | 8 × 16 |
| `generic_instruments_i114` | `generic_instruments` | Dashboard, piece 276 | 8 × 16 |
| `generic_instruments_i116` | `generic_instruments` | Dashboard, piece 278 | 8 × 16 |
| `generic_instruments_i118` | `generic_instruments` | Dashboard, piece 280 | 8 × 16 |
| `generic_instruments_i11a` | `generic_instruments` | Dashboard, piece 282 | 8 × 16 |
| `generic_instruments_i11c` | `generic_instruments` | Dashboard, piece 284 | 8 × 16 |
| `generic_instruments_i11e` | `generic_instruments` | Dashboard, piece 286 | 8 × 16 |
| `generic_instruments_i120` | `generic_instruments` | Dashboard, piece 288 | 8 × 16 |
| `generic_instruments_i122` | `generic_instruments` | Dashboard, piece 290 | 8 × 16 |
| `generic_instruments_i12c` | `generic_instruments` | Dashboard, piece 300 | 32 × 32 |
| `generic_instruments_i12f` | `generic_instruments` | Dashboard, piece 303 | 16 × 64 |
| `generic_instruments_i137` | `generic_instruments` | Dashboard, piece 311 | 16 × 32 |
| `generic_instruments_i13a` | `generic_instruments` | Dashboard, piece 314 | 512 × 64 |
| `generic_instruments_i148` | `generic_instruments` | Dashboard, piece 328 | 256 × 32 |
| `generic_instruments_i149` | `generic_instruments` | Dashboard, piece 329 | 256 × 32 |
| `generic_instruments_i150` | `generic_instruments` | Dashboard, piece 336 | 16 × 16 |
| `generic_instruments_i152` | `generic_instruments` | Dashboard, piece 338 | 16 × 16 |
| `generic_instruments_i154` | `generic_instruments` | Dashboard, piece 340 | 16 × 16 |
| `generic_instruments_i156` | `generic_instruments` | Dashboard, piece 342 | 16 × 16 |
| `generic_instruments_i158` | `generic_instruments` | Dashboard, piece 344 | 16 × 16 |
| `generic_instruments_i15a` | `generic_instruments` | Dashboard, piece 346 | 16 × 16 |
| `generic_instruments_i15c` | `generic_instruments` | Dashboard, piece 348 | 16 × 16 |
| `generic_instruments_i15e` | `generic_instruments` | Dashboard, piece 350 | 16 × 16 |
| `generic_instruments_i160` | `generic_instruments` | Dashboard, piece 352 | 16 × 16 |
| `generic_instruments_i162` | `generic_instruments` | Dashboard, piece 354 | 16 × 16 |
| `generic_instruments_i166` | `generic_instruments` | Dashboard, piece 358 | 256 × 16 |
| `generic_instruments_i2` | `generic_instruments` | Dashboard, piece 2 | 256 × 8 |
| `generic_instruments_i3` | `generic_instruments` | Dashboard, piece 3 | 512 × 128 |
| `generic_instruments_i4` | `generic_instruments` | Dashboard, piece 4 | 512 × 256 |
| `generic_instruments_i7` | `generic_instruments` | Dashboard, piece 7 | 1024 × 256 |
| `generic_instruments_i7f` | `generic_instruments` | Dashboard, piece 127 | 16 × 16 |
| `generic_instruments_i82` | `generic_instruments` | Dashboard, piece 130 | 16 × 16 |
| `generic_instruments_i85` | `generic_instruments` | Dashboard, piece 133 | 16 × 16 |
| `generic_instruments_i88` | `generic_instruments` | Dashboard, piece 136 | 16 × 16 |
| `generic_instruments_i8b` | `generic_instruments` | Dashboard, piece 139 | 1024 × 256 |
| `generic_instruments_i9b` | `generic_instruments` | Dashboard, piece 155 | 16 × 16 |
| `generic_instruments_i9e` | `generic_instruments` | Dashboard, piece 158 | 16 × 16 |
| `generic_instruments_ia1` | `generic_instruments` | Dashboard, piece 161 | 16 × 16 |
| `generic_instruments_ia4` | `generic_instruments` | Dashboard, piece 164 | 16 × 16 |
| `generic_instruments_ia8` | `generic_instruments` | Dashboard, piece 168 | 16 × 16 |
| `generic_instruments_iab` | `generic_instruments` | Dashboard, piece 171 | 16 × 16 |
| `generic_instruments_iae` | `generic_instruments` | Dashboard, piece 174 | 32 × 32 |
| `generic_instruments_iaf` | `generic_instruments` | Dashboard, piece 175 | 64 × 64 |
| `generic_instruments_ib0` | `generic_instruments` | Dashboard, piece 176 | 32 × 32 |
| `generic_instruments_ib3` | `generic_instruments` | Dashboard, piece 179 | 512 × 64 |
| `generic_instruments_ic0` | `generic_instruments` | Dashboard, piece 192 | 64 × 8 |
| `generic_instruments_ic5` | `generic_instruments` | Dashboard, piece 197 | 128 × 8 |
| `generic_instruments_ica` | `generic_instruments` | Dashboard, piece 202 | 16 × 16 |
| `generic_instruments_icd` | `generic_instruments` | Dashboard, piece 205 | 16 × 16 |
| `generic_instruments_id0` | `generic_instruments` | Dashboard, piece 208 | 16 × 16 |
| `generic_instruments_id3` | `generic_instruments` | Dashboard, piece 211 | 16 × 16 |
| `generic_instruments_ida` | `generic_instruments` | Dashboard, piece 218 | 16 × 16 |
| `generic_instruments_idd` | `generic_instruments` | Dashboard, piece 221 | 16 × 16 |
| `generic_instruments_ie0` | `generic_instruments` | Dashboard, piece 224 | 16 × 16 |
| `generic_instruments_ie3` | `generic_instruments` | Dashboard, piece 227 | 16 × 16 |
| `generic_instruments_ie6` | `generic_instruments` | Dashboard, piece 230 | 16 × 16 |
| `generic_instruments_ie9` | `generic_instruments` | Dashboard, piece 233 | 16 × 16 |
| `generic_instruments_iec` | `generic_instruments` | Dashboard, piece 236 | 16 × 16 |
| `generic_instruments_ief` | `generic_instruments` | Dashboard, piece 239 | 16 × 16 |
| `generic_instruments_if2` | `generic_instruments` | Dashboard, piece 242 | 16 × 16 |
| `generic_instruments_if5` | `generic_instruments` | Dashboard, piece 245 | 16 × 16 |
| `generic_instruments_if8` | `generic_instruments` | Dashboard, piece 248 | 16 × 16 |
| `generic_instruments_ifb` | `generic_instruments` | Dashboard, piece 251 | 16 × 16 |
| `generic_instruments_ife` | `generic_instruments` | Dashboard, piece 254 | 16 × 16 |
| `vit_aircraft_set_1_i12` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 18 | 32 × 64 |
| `vit_aircraft_set_1_i13` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 19 | 128 × 128 |
| `vit_aircraft_set_1_i16` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 22 | 16 × 16 |
| `vit_aircraft_set_1_i19` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 25 | 64 × 32 |
| `vit_aircraft_set_1_i1c` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 28 | 16 × 512 |
| `vit_aircraft_set_1_i2` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 2 | 8 × 64 |
| `vit_aircraft_set_1_i23` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 35 | 8 × 8 |
| `vit_aircraft_set_1_i26` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 38 | 4 × 64 |
| `vit_aircraft_set_1_i2a` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 42 | 32 × 64 |
| `vit_aircraft_set_1_i2e` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 46 | 8 × 64 |
| `vit_aircraft_set_1_i32` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 50 | 8 × 64 |
| `vit_aircraft_set_1_i36` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 54 | 4 × 32 |
| `vit_aircraft_set_1_i8` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 8 | 256 × 256 |
| `vit_aircraft_set_1_ib` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 11 | 128 × 128 |
| `vit_aircraft_set_1_ie` | `vit_aircraft_set_1` | Dashboard, aircraft, piece 14 | 128 × 128 |
| `vit_aircraft_set_2_i10` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 16 | 128 × 256 |
| `vit_aircraft_set_2_i13` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 19 | 128 × 128 |
| `vit_aircraft_set_2_i16` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 22 | 128 × 128 |
| `vit_aircraft_set_2_i1a` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 26 | 32 × 64 |
| `vit_aircraft_set_2_i1b` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 27 | 128 × 128 |
| `vit_aircraft_set_2_i1e` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 30 | 16 × 16 |
| `vit_aircraft_set_2_i2` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 2 | 8 × 64 |
| `vit_aircraft_set_2_i21` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 33 | 64 × 32 |
| `vit_aircraft_set_2_i24` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 36 | 16 × 512 |
| `vit_aircraft_set_2_i28` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 40 | 4 × 64 |
| `vit_aircraft_set_2_i2c` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 44 | 4 × 32 |
| `vit_aircraft_set_2_i30` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 48 | 4 × 32 |
| `vit_aircraft_set_2_i34` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 52 | 16 × 128 |
| `vit_aircraft_set_2_i3b` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 59 | 8 × 8 |
| `vit_aircraft_set_2_i3e` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 62 | 8 × 32 |
| `vit_aircraft_set_2_i44` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 68 | 8 × 128 |
| `vit_aircraft_set_2_i47` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 71 | 8 × 128 |
| `vit_aircraft_set_2_i7` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 7 | 4 × 32 |
| `vit_aircraft_set_2_ib` | `vit_aircraft_set_2` | Dashboard, aircraft, piece 11 | 32 × 64 |
| `vit_aircraft_set_3_i13` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 19 | 16 × 128 |
| `vit_aircraft_set_3_i1d` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 29 | 8 × 8 |
| `vit_aircraft_set_3_i2` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 2 | 4 × 64 |
| `vit_aircraft_set_3_i20` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 32 | 8 × 32 |
| `vit_aircraft_set_3_i25` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 37 | 4 × 32 |
| `vit_aircraft_set_3_i29` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 41 | 8 × 128 |
| `vit_aircraft_set_3_i2c` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 44 | 8 × 128 |
| `vit_aircraft_set_3_i31` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 49 | 32 × 64 |
| `vit_aircraft_set_3_i32` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 50 | 128 × 128 |
| `vit_aircraft_set_3_i35` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 53 | 16 × 16 |
| `vit_aircraft_set_3_i38` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 56 | 64 × 32 |
| `vit_aircraft_set_3_i3b` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 59 | 16 × 512 |
| `vit_aircraft_set_3_i7` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 7 | 4 × 32 |
| `vit_aircraft_set_3_ib` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 11 | 4 × 32 |
| `vit_aircraft_set_3_if` | `vit_aircraft_set_3` | Dashboard, aircraft, piece 15 | 4 × 32 |
| `vit_aircraft_set_4_i12` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 18 | 128 × 128 |
| `vit_aircraft_set_4_i16` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 22 | 64 × 64 |
| `vit_aircraft_set_4_i17` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 23 | 256 × 256 |
| `vit_aircraft_set_4_i1a` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 26 | 16 × 16 |
| `vit_aircraft_set_4_i1d` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 29 | 64 × 64 |
| `vit_aircraft_set_4_i2` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 2 | 4 × 64 |
| `vit_aircraft_set_4_i20` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 32 | 16 × 512 |
| `vit_aircraft_set_4_i24` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 36 | 4 × 32 |
| `vit_aircraft_set_4_i28` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 40 | 4 × 32 |
| `vit_aircraft_set_4_i2c` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 44 | 16 × 128 |
| `vit_aircraft_set_4_i36` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 54 | 8 × 8 |
| `vit_aircraft_set_4_i39` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 57 | 8 × 32 |
| `vit_aircraft_set_4_i3e` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 62 | 4 × 32 |
| `vit_aircraft_set_4_i42` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 66 | 8 × 128 |
| `vit_aircraft_set_4_i45` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 69 | 8 × 128 |
| `vit_aircraft_set_4_i7` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 7 | 4 × 32 |
| `vit_aircraft_set_4_ic` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 12 | 128 × 256 |
| `vit_aircraft_set_4_if` | `vit_aircraft_set_4` | Dashboard, aircraft, piece 15 | 128 × 128 |
| `vit_boat_generic_instruments_i1` | `vit_boat_generic_instruments` | Dashboard, boat, piece 1 | 16 × 64 |
| `vit_boat_generic_instruments_i10` | `vit_boat_generic_instruments` | Dashboard, boat, piece 16 | 16 × 32 |
| `vit_boat_generic_instruments_i12` | `vit_boat_generic_instruments` | Dashboard, boat, piece 18 | 16 × 32 |
| `vit_boat_generic_instruments_i14` | `vit_boat_generic_instruments` | Dashboard, boat, piece 20 | 16 × 32 |
| `vit_boat_generic_instruments_i16` | `vit_boat_generic_instruments` | Dashboard, boat, piece 22 | 16 × 32 |
| `vit_boat_generic_instruments_i18` | `vit_boat_generic_instruments` | Dashboard, boat, piece 24 | 16 × 32 |
| `vit_boat_generic_instruments_i1a` | `vit_boat_generic_instruments` | Dashboard, boat, piece 26 | 8 × 8 |
| `vit_boat_generic_instruments_i20` | `vit_boat_generic_instruments` | Dashboard, boat, piece 32 | 64 × 256 |
| `vit_boat_generic_instruments_i23` | `vit_boat_generic_instruments` | Dashboard, boat, piece 35 | 64 × 256 |
| `vit_boat_generic_instruments_i2b` | `vit_boat_generic_instruments` | Dashboard, boat, piece 43 | 256 × 256 |
| `vit_boat_generic_instruments_i2e` | `vit_boat_generic_instruments` | Dashboard, boat, piece 46 | 256 × 256 |
| `vit_boat_generic_instruments_i34` | `vit_boat_generic_instruments` | Dashboard, boat, piece 52 | 512 × 32 |
| `vit_boat_generic_instruments_i6` | `vit_boat_generic_instruments` | Dashboard, boat, piece 6 | 16 × 32 |
| `vit_boat_generic_instruments_i8` | `vit_boat_generic_instruments` | Dashboard, boat, piece 8 | 8 × 32 |
| `vit_boat_generic_instruments_ia` | `vit_boat_generic_instruments` | Dashboard, boat, piece 10 | 16 × 32 |
| `vit_boat_generic_instruments_ic` | `vit_boat_generic_instruments` | Dashboard, boat, piece 12 | 16 × 32 |
| `vit_boat_generic_instruments_ie` | `vit_boat_generic_instruments` | Dashboard, boat, piece 14 | 16 × 32 |
| `vit_buzzard_i1` | `vit_buzzard` | Dashboard, Buzzard, piece 1 | 32 × 32 |
| `vit_buzzard_i10` | `vit_buzzard` | Dashboard, Buzzard, piece 16 | 32 × 32 |
| `vit_buzzard_i13` | `vit_buzzard` | Dashboard, Buzzard, piece 19 | 32 × 32 |
| `vit_buzzard_i16` | `vit_buzzard` | Dashboard, Buzzard, piece 22 | 32 × 32 |
| `vit_buzzard_i19` | `vit_buzzard` | Dashboard, Buzzard, piece 25 | 32 × 32 |
| `vit_buzzard_i1c` | `vit_buzzard` | Dashboard, Buzzard, piece 28 | 32 × 32 |
| `vit_buzzard_i1f` | `vit_buzzard` | Dashboard, Buzzard, piece 31 | 32 × 32 |
| `vit_buzzard_i22` | `vit_buzzard` | Dashboard, Buzzard, piece 34 | 32 × 32 |
| `vit_buzzard_i25` | `vit_buzzard` | Dashboard, Buzzard, piece 37 | 64 × 64 |
| `vit_buzzard_i2a` | `vit_buzzard` | Dashboard, Buzzard, piece 42 | 16 × 128 |
| `vit_buzzard_i2e` | `vit_buzzard` | Dashboard, Buzzard, piece 46 | 8 × 128 |
| `vit_buzzard_i32` | `vit_buzzard` | Dashboard, Buzzard, piece 50 | 8 × 64 |
| `vit_buzzard_i36` | `vit_buzzard` | Dashboard, Buzzard, piece 54 | 8 × 64 |
| `vit_buzzard_i3a` | `vit_buzzard` | Dashboard, Buzzard, piece 58 | 256 × 128 |
| `vit_buzzard_i4` | `vit_buzzard` | Dashboard, Buzzard, piece 4 | 32 × 32 |
| `vit_buzzard_i7` | `vit_buzzard` | Dashboard, Buzzard, piece 7 | 32 × 32 |
| `vit_buzzard_ia` | `vit_buzzard` | Dashboard, Buzzard, piece 10 | 32 × 32 |
| `vit_buzzard_id` | `vit_buzzard` | Dashboard, Buzzard, piece 13 | 32 × 32 |
| `vit_decades_30s_i2` | `vit_decades_30s` | Dashboard, 1930s car, piece 2 | 8 × 32 |
| `vit_decades_30s_i6` | `vit_decades_30s` | Dashboard, 1930s car, piece 6 | 16 × 64 |
| `vit_decades_30s_ia` | `vit_decades_30s` | Dashboard, 1930s car, piece 10 | 16 × 128 |
| `vit_decades_30s_ie` | `vit_decades_30s` | Dashboard, 1930s car, piece 14 | 8 × 128 |
| `vit_decades_50s_i10` | `vit_decades_50s` | Dashboard, 1950s car, piece 16 | 16 × 64 |
| `vit_decades_50s_i14` | `vit_decades_50s` | Dashboard, 1950s car, piece 20 | 16 × 128 |
| `vit_decades_50s_i19` | `vit_decades_50s` | Dashboard, 1950s car, piece 25 | 16 × 128 |
| `vit_decades_50s_i2` | `vit_decades_50s` | Dashboard, 1950s car, piece 2 | 8 × 32 |
| `vit_decades_50s_i6` | `vit_decades_50s` | Dashboard, 1950s car, piece 6 | 128 × 32 |
| `vit_decades_50s_ic` | `vit_decades_50s` | Dashboard, 1950s car, piece 12 | 8 × 16 |
| `vit_decades_60s_i11` | `vit_decades_60s` | Dashboard, 1960s car, piece 17 | 4 × 128 |
| `vit_decades_60s_i1b` | `vit_decades_60s` | Dashboard, 1960s car, piece 27 | 4 × 128 |
| `vit_decades_60s_i2` | `vit_decades_60s` | Dashboard, 1960s car, piece 2 | 4 × 64 |
| `vit_decades_60s_i7` | `vit_decades_60s` | Dashboard, 1960s car, piece 7 | 4 × 64 |
| `vit_decades_70s_i2` | `vit_decades_70s` | Dashboard, 1970s car, piece 2 | 4 × 32 |
| `vit_decades_70s_i8` | `vit_decades_70s` | Dashboard, 1970s car, piece 8 | 8 × 32 |
| `vit_decades_90s_10s_set_1_i1b` | `vit_decades_90s_10s_set_1` | Dashboard, 1990s to 2010s car, piece 27 | 8 × 64 |
| `vit_decades_90s_10s_set_1_i24` | `vit_decades_90s_10s_set_1` | Dashboard, 1990s to 2010s car, piece 36 | 8 × 128 |
| `vit_decades_90s_10s_set_1_i3` | `vit_decades_90s_10s_set_1` | Dashboard, 1990s to 2010s car, piece 3 | 8 × 64 |
| `vit_decades_90s_10s_set_1_ia` | `vit_decades_90s_10s_set_1` | Dashboard, 1990s to 2010s car, piece 10 | 8 × 128 |
| `vit_decades_90s_10s_set_2_i11` | `vit_decades_90s_10s_set_2` | Dashboard, 1990s to 2010s car, piece 17 | 8 × 64 |
| `vit_decades_90s_10s_set_2_i18` | `vit_decades_90s_10s_set_2` | Dashboard, 1990s to 2010s car, piece 24 | 8 × 128 |
| `vit_decades_90s_10s_set_2_i2` | `vit_decades_90s_10s_set_2` | Dashboard, 1990s to 2010s car, piece 2 | 8 × 64 |
| `vit_decades_90s_10s_set_2_id` | `vit_decades_90s_10s_set_2` | Dashboard, 1990s to 2010s car, piece 13 | 8 × 128 |
| `vit_high_end_cars_set_1_i11` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 17 | 16 × 16 |
| `vit_high_end_cars_set_1_i14` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 20 | 16 × 16 |
| `vit_high_end_cars_set_1_i17` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 23 | 16 × 16 |
| `vit_high_end_cars_set_1_i1a` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 26 | 16 × 16 |
| `vit_high_end_cars_set_1_i1d` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 29 | 16 × 16 |
| `vit_high_end_cars_set_1_i2` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 2 | 16 × 16 |
| `vit_high_end_cars_set_1_i20` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 32 | 16 × 16 |
| `vit_high_end_cars_set_1_i23` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 35 | 64 × 64 |
| `vit_high_end_cars_set_1_i25` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 37 | 64 × 64 |
| `vit_high_end_cars_set_1_i27` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 39 | 64 × 64 |
| `vit_high_end_cars_set_1_i29` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 41 | 64 × 64 |
| `vit_high_end_cars_set_1_i2b` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 43 | 64 × 64 |
| `vit_high_end_cars_set_1_i2d` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 45 | 64 × 64 |
| `vit_high_end_cars_set_1_i2f` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 47 | 64 × 64 |
| `vit_high_end_cars_set_1_i31` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 49 | 64 × 64 |
| `vit_high_end_cars_set_1_i33` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 51 | 64 × 64 |
| `vit_high_end_cars_set_1_i35` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 53 | 64 × 64 |
| `vit_high_end_cars_set_1_i37` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 55 | 64 × 64 |
| `vit_high_end_cars_set_1_i39` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 57 | 64 × 64 |
| `vit_high_end_cars_set_1_i3b` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 59 | 64 × 64 |
| `vit_high_end_cars_set_1_i3e` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 62 | 64 × 64 |
| `vit_high_end_cars_set_1_i40` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 64 | 64 × 64 |
| `vit_high_end_cars_set_1_i42` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 66 | 64 × 64 |
| `vit_high_end_cars_set_1_i44` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 68 | 64 × 64 |
| `vit_high_end_cars_set_1_i46` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 70 | 64 × 64 |
| `vit_high_end_cars_set_1_i48` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 72 | 64 × 64 |
| `vit_high_end_cars_set_1_i4a` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 74 | 64 × 64 |
| `vit_high_end_cars_set_1_i4c` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 76 | 64 × 64 |
| `vit_high_end_cars_set_1_i4e` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 78 | 64 × 64 |
| `vit_high_end_cars_set_1_i5` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 5 | 16 × 16 |
| `vit_high_end_cars_set_1_i50` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 80 | 64 × 64 |
| `vit_high_end_cars_set_1_i54` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 84 | 256 × 256 |
| `vit_high_end_cars_set_1_i56` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 86 | 32 × 128 |
| `vit_high_end_cars_set_1_i61` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 97 | 1024 × 512 |
| `vit_high_end_cars_set_1_i6f` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 111 | 256 × 256 |
| `vit_high_end_cars_set_1_i8` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 8 | 16 × 16 |
| `vit_high_end_cars_set_1_ib` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 11 | 16 × 16 |
| `vit_high_end_cars_set_1_ie` | `vit_high_end_cars_set_1` | Dashboard, luxury car, piece 14 | 16 × 16 |
| `vit_high_end_cars_set_2_i11` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 17 | 16 × 16 |
| `vit_high_end_cars_set_2_i14` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 20 | 16 × 16 |
| `vit_high_end_cars_set_2_i17` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 23 | 16 × 16 |
| `vit_high_end_cars_set_2_i1a` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 26 | 16 × 16 |
| `vit_high_end_cars_set_2_i1d` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 29 | 16 × 16 |
| `vit_high_end_cars_set_2_i2` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 2 | 16 × 16 |
| `vit_high_end_cars_set_2_i20` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 32 | 16 × 16 |
| `vit_high_end_cars_set_2_i23` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 35 | 64 × 64 |
| `vit_high_end_cars_set_2_i26` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 38 | 64 × 64 |
| `vit_high_end_cars_set_2_i28` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 40 | 64 × 64 |
| `vit_high_end_cars_set_2_i2a` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 42 | 64 × 64 |
| `vit_high_end_cars_set_2_i2c` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 44 | 64 × 64 |
| `vit_high_end_cars_set_2_i2e` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 46 | 64 × 64 |
| `vit_high_end_cars_set_2_i30` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 48 | 64 × 64 |
| `vit_high_end_cars_set_2_i32` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 50 | 64 × 64 |
| `vit_high_end_cars_set_2_i34` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 52 | 64 × 64 |
| `vit_high_end_cars_set_2_i36` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 54 | 64 × 64 |
| `vit_high_end_cars_set_2_i38` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 56 | 64 × 64 |
| `vit_high_end_cars_set_2_i3a` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 58 | 64 × 64 |
| `vit_high_end_cars_set_2_i3c` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 60 | 64 × 64 |
| `vit_high_end_cars_set_2_i40` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 64 | 256 × 64 |
| `vit_high_end_cars_set_2_i4e` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 78 | 128 × 32 |
| `vit_high_end_cars_set_2_i5` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 5 | 16 × 16 |
| `vit_high_end_cars_set_2_i8` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 8 | 16 × 16 |
| `vit_high_end_cars_set_2_ib` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 11 | 16 × 16 |
| `vit_high_end_cars_set_2_ie` | `vit_high_end_cars_set_2` | Dashboard, luxury car, piece 14 | 16 × 16 |
| `vit_high_end_cars_set_3_i11` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 17 | 16 × 16 |
| `vit_high_end_cars_set_3_i14` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 20 | 16 × 16 |
| `vit_high_end_cars_set_3_i17` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 23 | 16 × 16 |
| `vit_high_end_cars_set_3_i1a` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 26 | 64 × 128 |
| `vit_high_end_cars_set_3_i1e` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 30 | 64 × 128 |
| `vit_high_end_cars_set_3_i2` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 2 | 16 × 16 |
| `vit_high_end_cars_set_3_i21` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 33 | 64 × 128 |
| `vit_high_end_cars_set_3_i24` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 36 | 64 × 128 |
| `vit_high_end_cars_set_3_i27` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 39 | 64 × 128 |
| `vit_high_end_cars_set_3_i2a` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 42 | 64 × 128 |
| `vit_high_end_cars_set_3_i2d` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 45 | 64 × 128 |
| `vit_high_end_cars_set_3_i30` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 48 | 64 × 128 |
| `vit_high_end_cars_set_3_i33` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 51 | 64 × 128 |
| `vit_high_end_cars_set_3_i36` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 54 | 64 × 128 |
| `vit_high_end_cars_set_3_i39` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 57 | 64 × 128 |
| `vit_high_end_cars_set_3_i3c` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 60 | 64 × 128 |
| `vit_high_end_cars_set_3_i3f` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 63 | 64 × 128 |
| `vit_high_end_cars_set_3_i43` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 67 | 128 × 128 |
| `vit_high_end_cars_set_3_i45` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 69 | 128 × 128 |
| `vit_high_end_cars_set_3_i47` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 71 | 128 × 128 |
| `vit_high_end_cars_set_3_i49` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 73 | 128 × 128 |
| `vit_high_end_cars_set_3_i4b` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 75 | 128 × 128 |
| `vit_high_end_cars_set_3_i4d` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 77 | 128 × 128 |
| `vit_high_end_cars_set_3_i4f` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 79 | 128 × 128 |
| `vit_high_end_cars_set_3_i5` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 5 | 16 × 16 |
| `vit_high_end_cars_set_3_i51` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 81 | 128 × 128 |
| `vit_high_end_cars_set_3_i53` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 83 | 128 × 128 |
| `vit_high_end_cars_set_3_i55` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 85 | 128 × 128 |
| `vit_high_end_cars_set_3_i59` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 89 | 512 × 512 |
| `vit_high_end_cars_set_3_i5d` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 93 | 32 × 128 |
| `vit_high_end_cars_set_3_i8` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 8 | 16 × 16 |
| `vit_high_end_cars_set_3_ib` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 11 | 16 × 16 |
| `vit_high_end_cars_set_3_ie` | `vit_high_end_cars_set_3` | Dashboard, luxury car, piece 14 | 16 × 16 |
| `vit_high_end_cars_set_4_i11` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 17 | 16 × 16 |
| `vit_high_end_cars_set_4_i14` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 20 | 16 × 16 |
| `vit_high_end_cars_set_4_i17` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 23 | 16 × 16 |
| `vit_high_end_cars_set_4_i1a` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 26 | 16 × 16 |
| `vit_high_end_cars_set_4_i1d` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 29 | 64 × 64 |
| `vit_high_end_cars_set_4_i2` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 2 | 16 × 16 |
| `vit_high_end_cars_set_4_i20` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 32 | 64 × 64 |
| `vit_high_end_cars_set_4_i22` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 34 | 64 × 64 |
| `vit_high_end_cars_set_4_i24` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 36 | 64 × 64 |
| `vit_high_end_cars_set_4_i26` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 38 | 64 × 64 |
| `vit_high_end_cars_set_4_i28` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 40 | 64 × 64 |
| `vit_high_end_cars_set_4_i2a` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 42 | 64 × 64 |
| `vit_high_end_cars_set_4_i2c` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 44 | 64 × 64 |
| `vit_high_end_cars_set_4_i2e` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 46 | 64 × 64 |
| `vit_high_end_cars_set_4_i30` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 48 | 64 × 64 |
| `vit_high_end_cars_set_4_i35` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 53 | 32 × 32 |
| `vit_high_end_cars_set_4_i37` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 55 | 32 × 32 |
| `vit_high_end_cars_set_4_i39` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 57 | 32 × 32 |
| `vit_high_end_cars_set_4_i3b` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 59 | 32 × 32 |
| `vit_high_end_cars_set_4_i3d` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 61 | 32 × 32 |
| `vit_high_end_cars_set_4_i3f` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 63 | 32 × 32 |
| `vit_high_end_cars_set_4_i41` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 65 | 32 × 32 |
| `vit_high_end_cars_set_4_i43` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 67 | 32 × 32 |
| `vit_high_end_cars_set_4_i45` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 69 | 32 × 32 |
| `vit_high_end_cars_set_4_i47` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 71 | 32 × 32 |
| `vit_high_end_cars_set_4_i49` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 73 | 32 × 32 |
| `vit_high_end_cars_set_4_i4b` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 75 | 32 × 32 |
| `vit_high_end_cars_set_4_i4f` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 79 | 256 × 32 |
| `vit_high_end_cars_set_4_i5` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 5 | 16 × 16 |
| `vit_high_end_cars_set_4_i57` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 87 | 512 × 256 |
| `vit_high_end_cars_set_4_i5a` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 90 | 32 × 256 |
| `vit_high_end_cars_set_4_i8` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 8 | 16 × 16 |
| `vit_high_end_cars_set_4_ib` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 11 | 16 × 16 |
| `vit_high_end_cars_set_4_ie` | `vit_high_end_cars_set_4` | Dashboard, luxury car, piece 14 | 16 × 16 |
| `vit_high_end_cars_set_5_i11` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 17 | 16 × 16 |
| `vit_high_end_cars_set_5_i14` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 20 | 16 × 16 |
| `vit_high_end_cars_set_5_i17` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 23 | 16 × 16 |
| `vit_high_end_cars_set_5_i1b` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 27 | 256 × 64 |
| `vit_high_end_cars_set_5_i2` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 2 | 16 × 16 |
| `vit_high_end_cars_set_5_i25` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 37 | 32 × 32 |
| `vit_high_end_cars_set_5_i27` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 39 | 32 × 32 |
| `vit_high_end_cars_set_5_i29` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 41 | 32 × 32 |
| `vit_high_end_cars_set_5_i2b` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 43 | 32 × 32 |
| `vit_high_end_cars_set_5_i2d` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 45 | 32 × 32 |
| `vit_high_end_cars_set_5_i2f` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 47 | 32 × 32 |
| `vit_high_end_cars_set_5_i31` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 49 | 32 × 32 |
| `vit_high_end_cars_set_5_i34` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 52 | 32 × 32 |
| `vit_high_end_cars_set_5_i36` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 54 | 32 × 32 |
| `vit_high_end_cars_set_5_i38` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 56 | 32 × 32 |
| `vit_high_end_cars_set_5_i3a` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 58 | 32 × 32 |
| `vit_high_end_cars_set_5_i3c` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 60 | 32 × 32 |
| `vit_high_end_cars_set_5_i3e` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 62 | 32 × 32 |
| `vit_high_end_cars_set_5_i42` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 66 | 32 × 256 |
| `vit_high_end_cars_set_5_i5` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 5 | 16 × 16 |
| `vit_high_end_cars_set_5_i8` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 8 | 16 × 16 |
| `vit_high_end_cars_set_5_ib` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 11 | 16 × 16 |
| `vit_high_end_cars_set_5_ie` | `vit_high_end_cars_set_5` | Dashboard, luxury car, piece 14 | 16 × 16 |
| `vit_high_end_cars_set_6_i12` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 18 | 16 × 16 |
| `vit_high_end_cars_set_6_i15` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 21 | 16 × 16 |
| `vit_high_end_cars_set_6_i18` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 24 | 16 × 16 |
| `vit_high_end_cars_set_6_i1b` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 27 | 16 × 16 |
| `vit_high_end_cars_set_6_i1e` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 30 | 16 × 16 |
| `vit_high_end_cars_set_6_i2` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 2 | 16 × 16 |
| `vit_high_end_cars_set_6_i21` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 33 | 64 × 32 |
| `vit_high_end_cars_set_6_i23` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 35 | 64 × 32 |
| `vit_high_end_cars_set_6_i25` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 37 | 64 × 32 |
| `vit_high_end_cars_set_6_i27` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 39 | 64 × 32 |
| `vit_high_end_cars_set_6_i29` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 41 | 64 × 32 |
| `vit_high_end_cars_set_6_i2b` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 43 | 64 × 32 |
| `vit_high_end_cars_set_6_i2d` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 45 | 64 × 32 |
| `vit_high_end_cars_set_6_i2f` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 47 | 64 × 32 |
| `vit_high_end_cars_set_6_i31` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 49 | 64 × 32 |
| `vit_high_end_cars_set_6_i33` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 51 | 64 × 32 |
| `vit_high_end_cars_set_6_i35` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 53 | 64 × 32 |
| `vit_high_end_cars_set_6_i37` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 55 | 64 × 32 |
| `vit_high_end_cars_set_6_i39` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 57 | 64 × 32 |
| `vit_high_end_cars_set_6_i3c` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 60 | 256 × 256 |
| `vit_high_end_cars_set_6_i6` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 6 | 16 × 16 |
| `vit_high_end_cars_set_6_i66` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 102 | 128 × 128 |
| `vit_high_end_cars_set_6_i6f` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 111 | 128 × 128 |
| `vit_high_end_cars_set_6_i9` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 9 | 16 × 16 |
| `vit_high_end_cars_set_6_ic` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 12 | 16 × 16 |
| `vit_high_end_cars_set_6_if` | `vit_high_end_cars_set_6` | Dashboard, luxury car, piece 15 | 16 × 16 |
| `vit_montagne_i12` | `vit_montagne` | Dashboard, Montagne, piece 18 | 32 × 32 |
| `vit_montagne_i15` | `vit_montagne` | Dashboard, Montagne, piece 21 | 32 × 16 |
| `vit_montagne_i19` | `vit_montagne` | Dashboard, Montagne, piece 25 | 16 × 256 |
| `vit_montagne_i1e` | `vit_montagne` | Dashboard, Montagne, piece 30 | 256 × 256 |
| `vit_montagne_i20` | `vit_montagne` | Dashboard, Montagne, piece 32 | 32 × 32 |
| `vit_montagne_i23` | `vit_montagne` | Dashboard, Montagne, piece 35 | 32 × 16 |
| `vit_montagne_i26` | `vit_montagne` | Dashboard, Montagne, piece 38 | 32 × 32 |
| `vit_montagne_i29` | `vit_montagne` | Dashboard, Montagne, piece 41 | 32 × 32 |
| `vit_montagne_i2c` | `vit_montagne` | Dashboard, Montagne, piece 44 | 32 × 16 |
| `vit_montagne_i3` | `vit_montagne` | Dashboard, Montagne, piece 3 | 512 × 512 |
| `vit_montagne_i30` | `vit_montagne` | Dashboard, Montagne, piece 48 | 256 × 32 |
| `vit_montagne_i31` | `vit_montagne` | Dashboard, Montagne, piece 49 | 256 × 32 |
| `vit_montagne_i32` | `vit_montagne` | Dashboard, Montagne, piece 50 | 64 × 64 |
| `vit_montagne_i38` | `vit_montagne` | Dashboard, Montagne, piece 56 | 128 × 32 |
| `vit_montagne_i3d` | `vit_montagne` | Dashboard, Montagne, piece 61 | 1024 × 512 |
| `vit_montagne_i3f` | `vit_montagne` | Dashboard, Montagne, piece 63 | 16 × 64 |
| `vit_montagne_i46` | `vit_montagne` | Dashboard, Montagne, piece 70 | 512 × 64 |
| `vit_montagne_i5` | `vit_montagne` | Dashboard, Montagne, piece 5 | 256 × 512 |
| `vit_montagne_ia` | `vit_montagne` | Dashboard, Montagne, piece 10 | 256 × 256 |
| `vit_montagne_ic` | `vit_montagne` | Dashboard, Montagne, piece 12 | 32 × 32 |
| `vit_montagne_if` | `vit_montagne` | Dashboard, Montagne, piece 15 | 32 × 32 |
| `vit_motorcycle_digital_analog_i1` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 1 | 256 × 128 |
| `vit_motorcycle_digital_analog_i14` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 20 | 32 × 64 |
| `vit_motorcycle_digital_analog_i16` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 22 | 32 × 64 |
| `vit_motorcycle_digital_analog_i18` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 24 | 32 × 64 |
| `vit_motorcycle_digital_analog_i1a` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 26 | 32 × 64 |
| `vit_motorcycle_digital_analog_i1c` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 28 | 32 × 64 |
| `vit_motorcycle_digital_analog_i1e` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 30 | 32 × 64 |
| `vit_motorcycle_digital_analog_i20` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 32 | 32 × 64 |
| `vit_motorcycle_digital_analog_i22` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 34 | 32 × 64 |
| `vit_motorcycle_digital_analog_i24` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 36 | 32 × 64 |
| `vit_motorcycle_digital_analog_i26` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 38 | 32 × 64 |
| `vit_motorcycle_digital_analog_i28` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 40 | 32 × 64 |
| `vit_motorcycle_digital_analog_i6` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 6 | 256 × 16 |
| `vit_motorcycle_digital_analog_ic` | `vit_motorcycle_digital_analog` | Dashboard, motorcycle, piece 12 | 256 × 8 |
| `vit_motorcycle_lcd_i11` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 17 | 128 × 128 |
| `vit_motorcycle_lcd_i13` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 19 | 128 × 128 |
| `vit_motorcycle_lcd_i15` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 21 | 128 × 128 |
| `vit_motorcycle_lcd_i17` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 23 | 128 × 128 |
| `vit_motorcycle_lcd_i19` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 25 | 128 × 128 |
| `vit_motorcycle_lcd_i1b` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 27 | 128 × 128 |
| `vit_motorcycle_lcd_i1d` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 29 | 128 × 128 |
| `vit_motorcycle_lcd_i1f` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 31 | 128 × 128 |
| `vit_motorcycle_lcd_i2` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 2 | 256 × 128 |
| `vit_motorcycle_lcd_i21` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 33 | 128 × 128 |
| `vit_motorcycle_lcd_i26` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 38 | 1024 × 256 |
| `vit_motorcycle_lcd_i3d` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 61 | 32 × 64 |
| `vit_motorcycle_lcd_i3f` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 63 | 32 × 64 |
| `vit_motorcycle_lcd_i41` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 65 | 32 × 64 |
| `vit_motorcycle_lcd_i43` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 67 | 32 × 64 |
| `vit_motorcycle_lcd_i45` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 69 | 32 × 64 |
| `vit_motorcycle_lcd_i47` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 71 | 32 × 64 |
| `vit_motorcycle_lcd_i49` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 73 | 32 × 64 |
| `vit_motorcycle_lcd_i4b` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 75 | 32 × 64 |
| `vit_motorcycle_lcd_i4d` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 77 | 32 × 64 |
| `vit_motorcycle_lcd_i4f` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 79 | 32 × 64 |
| `vit_motorcycle_lcd_i51` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 81 | 32 × 64 |
| `vit_motorcycle_lcd_i56` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 86 | 64 × 128 |
| `vit_motorcycle_lcd_i63` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 99 | 1024 × 128 |
| `vit_motorcycle_lcd_ic` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 12 | 128 × 128 |
| `vit_motorcycle_lcd_if` | `vit_motorcycle_lcd` | Dashboard, motorcycle, piece 15 | 128 × 128 |
| `vit_motorcycle_lcd_horizontal_i10` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 16 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_i13` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 19 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_i16` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 22 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_i19` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 25 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_i1c` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 28 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i1e` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 30 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i2` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 2 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_i20` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 32 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i22` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 34 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i24` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 36 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i26` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 38 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i28` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 40 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i2a` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 42 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i2c` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 44 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i2e` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 46 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i30` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 48 | 64 × 32 |
| `vit_motorcycle_lcd_horizontal_i33` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 51 | 512 × 256 |
| `vit_motorcycle_lcd_horizontal_i5d` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 93 | 128 × 128 |
| `vit_motorcycle_lcd_horizontal_i6` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 6 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_i65` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 101 | 128 × 128 |
| `vit_motorcycle_lcd_horizontal_i7` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 7 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_ia` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 10 | 16 × 16 |
| `vit_motorcycle_lcd_horizontal_id` | `vit_motorcycle_lcd_horizontal` | Dashboard, motorcycle, piece 13 | 16 × 16 |
| `vit_motorcycle_tft_i10` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 16 | 16 × 16 |
| `vit_motorcycle_tft_i13` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 19 | 16 × 16 |
| `vit_motorcycle_tft_i16` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 22 | 16 × 16 |
| `vit_motorcycle_tft_i19` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 25 | 32 × 32 |
| `vit_motorcycle_tft_i1b` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 27 | 32 × 32 |
| `vit_motorcycle_tft_i1d` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 29 | 32 × 32 |
| `vit_motorcycle_tft_i1f` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 31 | 32 × 32 |
| `vit_motorcycle_tft_i2` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 2 | 16 × 16 |
| `vit_motorcycle_tft_i21` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 33 | 32 × 32 |
| `vit_motorcycle_tft_i23` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 35 | 32 × 32 |
| `vit_motorcycle_tft_i25` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 37 | 32 × 32 |
| `vit_motorcycle_tft_i27` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 39 | 32 × 32 |
| `vit_motorcycle_tft_i29` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 41 | 32 × 32 |
| `vit_motorcycle_tft_i2b` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 43 | 32 × 32 |
| `vit_motorcycle_tft_i2d` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 45 | 32 × 32 |
| `vit_motorcycle_tft_i32` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 50 | 8 × 128 |
| `vit_motorcycle_tft_i3c` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 60 | 8 × 128 |
| `vit_motorcycle_tft_i46` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 70 | 64 × 64 |
| `vit_motorcycle_tft_i48` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 72 | 64 × 64 |
| `vit_motorcycle_tft_i4a` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 74 | 64 × 64 |
| `vit_motorcycle_tft_i4c` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 76 | 64 × 64 |
| `vit_motorcycle_tft_i4e` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 78 | 64 × 64 |
| `vit_motorcycle_tft_i50` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 80 | 64 × 64 |
| `vit_motorcycle_tft_i52` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 82 | 64 × 64 |
| `vit_motorcycle_tft_i54` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 84 | 64 × 64 |
| `vit_motorcycle_tft_i56` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 86 | 64 × 64 |
| `vit_motorcycle_tft_i58` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 88 | 64 × 64 |
| `vit_motorcycle_tft_i5d` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 93 | 1024 × 256 |
| `vit_motorcycle_tft_i6` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 6 | 16 × 16 |
| `vit_motorcycle_tft_i7` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 7 | 16 × 16 |
| `vit_motorcycle_tft_i7f` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 127 | 128 × 64 |
| `vit_motorcycle_tft_i80` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 128 | 128 × 64 |
| `vit_motorcycle_tft_i83` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 131 | 128 × 64 |
| `vit_motorcycle_tft_i86` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 134 | 128 × 64 |
| `vit_motorcycle_tft_i88` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 136 | 128 × 64 |
| `vit_motorcycle_tft_i8a` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 138 | 128 × 64 |
| `vit_motorcycle_tft_i8c` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 140 | 128 × 64 |
| `vit_motorcycle_tft_i8e` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 142 | 128 × 64 |
| `vit_motorcycle_tft_i90` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 144 | 128 × 64 |
| `vit_motorcycle_tft_i93` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 147 | 128 × 64 |
| `vit_motorcycle_tft_i96` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 150 | 128 × 64 |
| `vit_motorcycle_tft_i9a` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 154 | 256 × 16 |
| `vit_motorcycle_tft_ia` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 10 | 16 × 16 |
| `vit_motorcycle_tft_ia4` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 164 | 1024 × 256 |
| `vit_motorcycle_tft_id` | `vit_motorcycle_tft` | Dashboard, motorcycle, piece 13 | 16 × 16 |
| `vit_schutzen_i12` | `vit_schutzen` | Dashboard, Schutzen, piece 18 | 16 × 16 |
| `vit_schutzen_i15` | `vit_schutzen` | Dashboard, Schutzen, piece 21 | 16 × 16 |
| `vit_schutzen_i18` | `vit_schutzen` | Dashboard, Schutzen, piece 24 | 16 × 16 |
| `vit_schutzen_i1b` | `vit_schutzen` | Dashboard, Schutzen, piece 27 | 16 × 16 |
| `vit_schutzen_i1e` | `vit_schutzen` | Dashboard, Schutzen, piece 30 | 64 × 64 |
| `vit_schutzen_i2` | `vit_schutzen` | Dashboard, Schutzen, piece 2 | 16 × 16 |
| `vit_schutzen_i20` | `vit_schutzen` | Dashboard, Schutzen, piece 32 | 64 × 64 |
| `vit_schutzen_i22` | `vit_schutzen` | Dashboard, Schutzen, piece 34 | 64 × 64 |
| `vit_schutzen_i24` | `vit_schutzen` | Dashboard, Schutzen, piece 36 | 64 × 64 |
| `vit_schutzen_i27` | `vit_schutzen` | Dashboard, Schutzen, piece 39 | 128 × 64 |
| `vit_schutzen_i38` | `vit_schutzen` | Dashboard, Schutzen, piece 56 | 32 × 256 |
| `vit_schutzen_i3e` | `vit_schutzen` | Dashboard, Schutzen, piece 62 | 32 × 64 |
| `vit_schutzen_i40` | `vit_schutzen` | Dashboard, Schutzen, piece 64 | 32 × 64 |
| `vit_schutzen_i42` | `vit_schutzen` | Dashboard, Schutzen, piece 66 | 32 × 64 |
| `vit_schutzen_i44` | `vit_schutzen` | Dashboard, Schutzen, piece 68 | 32 × 64 |
| `vit_schutzen_i46` | `vit_schutzen` | Dashboard, Schutzen, piece 70 | 32 × 64 |
| `vit_schutzen_i48` | `vit_schutzen` | Dashboard, Schutzen, piece 72 | 32 × 64 |
| `vit_schutzen_i4a` | `vit_schutzen` | Dashboard, Schutzen, piece 74 | 32 × 64 |
| `vit_schutzen_i4c` | `vit_schutzen` | Dashboard, Schutzen, piece 76 | 32 × 64 |
| `vit_schutzen_i4e` | `vit_schutzen` | Dashboard, Schutzen, piece 78 | 32 × 64 |
| `vit_schutzen_i50` | `vit_schutzen` | Dashboard, Schutzen, piece 80 | 32 × 64 |
| `vit_schutzen_i6` | `vit_schutzen` | Dashboard, Schutzen, piece 6 | 16 × 16 |
| `vit_schutzen_i9` | `vit_schutzen` | Dashboard, Schutzen, piece 9 | 16 × 16 |
| `vit_schutzen_ic` | `vit_schutzen` | Dashboard, Schutzen, piece 12 | 16 × 16 |
| `vit_schutzen_if` | `vit_schutzen` | Dashboard, Schutzen, piece 15 | 16 × 16 |
| `vit_trucks_set_1_i13` | `vit_trucks_set_1` | Dashboard, truck, piece 19 | 8 × 128 |
| `vit_trucks_set_1_i18` | `vit_trucks_set_1` | Dashboard, truck, piece 24 | 8 × 64 |
| `vit_trucks_set_1_i1c` | `vit_trucks_set_1` | Dashboard, truck, piece 28 | 8 × 128 |
| `vit_trucks_set_1_i20` | `vit_trucks_set_1` | Dashboard, truck, piece 32 | 8 × 32 |
| `vit_trucks_set_1_i24` | `vit_trucks_set_1` | Dashboard, truck, piece 36 | 8 × 64 |
| `vit_trucks_set_1_i28` | `vit_trucks_set_1` | Dashboard, truck, piece 40 | 8 × 128 |
| `vit_trucks_set_1_i5` | `vit_trucks_set_1` | Dashboard, truck, piece 5 | 8 × 64 |
| `vit_trucks_set_1_ia` | `vit_trucks_set_1` | Dashboard, truck, piece 10 | 8 × 32 |
| `vit_trucks_set_2_i14` | `vit_trucks_set_2` | Dashboard, truck, piece 20 | 8 × 32 |
| `vit_trucks_set_2_i1b` | `vit_trucks_set_2` | Dashboard, truck, piece 27 | 8 × 64 |
| `vit_trucks_set_2_i2` | `vit_trucks_set_2` | Dashboard, truck, piece 2 | 8 × 64 |
| `vit_trucks_set_2_i20` | `vit_trucks_set_2` | Dashboard, truck, piece 32 | 8 × 128 |
| `vit_trucks_set_2_id` | `vit_trucks_set_2` | Dashboard, truck, piece 13 | 8 × 128 |
| `vit_tulip_i10` | `vit_tulip` | Dashboard, Tulip, piece 16 | 128 × 128 |
| `vit_tulip_i13` | `vit_tulip` | Dashboard, Tulip, piece 19 | 16 × 64 |
| `vit_tulip_i2` | `vit_tulip` | Dashboard, Tulip, piece 2 | 256 × 16 |
| `vit_tulip_i6` | `vit_tulip` | Dashboard, Tulip, piece 6 | 32 × 32 |
| `vit_tulip_ia` | `vit_tulip` | Dashboard, Tulip, piece 10 | 128 × 128 |
| `vit_tulip_id` | `vit_tulip` | Dashboard, Tulip, piece 13 | 128 × 128 |
