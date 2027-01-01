# Colours of the interface

The 322 colours of the menus, the phone and the display of the game, by the name that [GetColorFromName](natives/HUD/GetColorFromName.md) takes: a page or a drawing with the same colours as the game.

```lua
-- client: the colour of the wanted level
local red, green, blue, alpha = GetColorFromName('color_wanted')
print(red, green, blue, alpha)
```

## Plain colours

| Name | Where the game uses it | Colour |
|---|---|---|
| `color_black` | Black | `#111111` |
| `color_blue` | Blue | `#2099CD` |
| `color_blue_bright` | Bright blue | `#5DD5F0` |
| `color_blue_bright_dark` | Bright blue, darker | `#0066FF` |
| `color_blue_dark` | Dark blue | `#2F5C73` |
| `color_blue_light` | Light blue | `#AEDBF2` |
| `color_bronze` | Bronze | `#7F4F3A` |
| `color_gold` | Gold | `#7E6B29` |
| `color_gray` | Grey | `#888888` |
| `color_gray_dark` | Dark grey | `#404040` |
| `color_gray_light` | Light grey | `#ABABAB` |
| `color_gray_mid` | Medium grey | `#676767` |
| `color_gray_xdark` | Very dark grey | `#313131` |
| `color_gray_xlight` | Very light grey | `#C4C4C4` |
| `color_gray_xxdark` | Darkest grey | `#202020` |
| `color_gray_xxlight` | Lightest grey | `#E6E6E6` |
| `color_green` | Green | `#7ADD95` |
| `color_green_bright` | Bright green | `#00FF00` |
| `color_green_dark` | Dark green | `#006C4D` |
| `color_green_light` | Light green | `#B9E6B9` |
| `color_green_xlight` | Very light green | `#CDF4D3` |
| `color_greylight` | Light grey, another one | `#ABABAB` |
| `color_off_black` | Off-black | `#202020` |
| `color_orange` | Orange | `#F6A990` |
| `color_orange_dark` | Dark orange | `#7F4F3A` |
| `color_orange_light` | Light orange | `#FFCFBA` |
| `color_pure_black` | Pure black | `#000000` |
| `color_pure_white` | Pure white | `#FFFFFF` |
| `color_purple` | Purple | `#AA81DE` |
| `color_purple_dark` | Dark purple | `#432B4F` |
| `color_purple_light` | Light purple | `#D5B4DB` |
| `color_purple_xdark` | Very dark purple | `#20202C` |
| `color_red` | Red | `#D8303A` |
| `color_red_bright` | Bright red | `#FF0000` |
| `color_red_dark` | Dark red | `#7A1919` |
| `color_red_light` | Light red | `#F09999` |
| `color_red_xdark` | Very dark red | `#411313` |
| `color_silver` | Silver | `#888888` |
| `color_white` | White | `#F9F9F9` |
| `color_yellow` | Yellow | `#FFD464` |
| `color_yellow_bright` | Bright yellow | `#FFE600` |
| `color_yellow_dark` | Dark yellow | `#7E6B29` |
| `color_yellow_light` | Light yellow | `#FEEBA9` |
| `color_yellow_xdark` | Very dark yellow | `#413816` |

## Text

| Name | Where the game uses it | Colour |
|---|---|---|
| `color_text_credits_flash` | Text, credits, flash | `#FF66E1` |
| `color_text_credits_title` | Text, credits | `#FF8DA9` |
| `color_text_dark_emphasis_high` | Text, dark, emphasis, high | `#20202C` |
| `color_text_dark_emphasis_low` | Text, dark, emphasis, low | `#676767` |
| `color_text_dark_emphasis_medium` | Text, dark, emphasis, medium | `#404040` |
| `color_text_dark_emphasis_xhigh` | Text, dark, emphasis, very high | `#111111` |
| `color_text_light_emphasis_high` | Text, light, emphasis, high | `#E6E6E6` |
| `color_text_light_emphasis_low` | Text, light, emphasis, low | `#ABABAB` |
| `color_text_light_emphasis_medium` | Text, light, emphasis, medium | `#C4C4C4` |
| `color_text_light_emphasis_xhigh` | Text, light, emphasis, very high | `#F9F9F9` |

## Menus and states

| Name | Where the game uses it | Colour |
|---|---|---|
| `color_background_dark` | Background, dark | `#20202C` |
| `color_background_light` | Background, light | `#F9F9F9` |
| `color_background_xdark` | Background, very dark | `#111111` |
| `color_central_message_busted` | Centre message, busted | `#2099CD` |
| `color_central_message_default` | Centre message, usual | `#F9F9F9` |
| `color_central_message_failure` | Centre message, failure | `#D8303A` |
| `color_collectible` | Collectible | `#AA81DE` |
| `color_collectible_unique` | Collectible, unique | `#FFD464` |
| `color_contacts_app_secondary` | Contacts, phone app, second colour | `#34C759` |
| `color_currency_banked` | Money, in the bank | `#C284FF` |
| `color_currency_nightclub` | Money, nightclub | `#C87CFF` |
| `color_currency_pocket` | Money, cash in hand | `#77D777` |
| `color_currency_robbery` | Money, robbery | `#FF84B0` |
| `color_currency_social_media` | Money, social media | `#FEC119` |
| `color_currency_stash` | Money, stash | `#22E8CD` |
| `color_currency_stripclub` | Money, strip club | `#FF55A4` |
| `color_currency_track_tokens` | Money, empty part, tokens | `#5891C2` |
| `color_damage` | Damage | `#D8303A` |
| `color_default_text` | Usual, text | `#F9F9F9` |
| `color_dusty_neon_gradient_1` | Dusty neon, gradient, 1 | `#432B4F` |
| `color_dusty_neon_gradient_2` | Dusty neon, gradient, 2 | `#503359` |
| `color_dusty_neon_gradient_3` | Dusty neon, gradient, 3 | `#5F3C67` |
| `color_dusty_neon_gradient_4` | Dusty neon, gradient, 4 | `#915187` |
| `color_effect_drop_shadow` | Shadow | `#111111` |
| `color_effect_outline` | Outline | `#111111` |
| `color_enemy` | Enemy | `#D8303A` |
| `color_friendly` | Friendly | `#5ECDFF` |
| `color_heat` | Heat | `#7A1919` |
| `color_heat_inactive` | Heat, off | `#888888` |
| `color_input_control_background` | Button, background | `#313131` |
| `color_input_icon_warning` | Button, icon, warning | `#D8303A` |
| `color_list_item_icon_focus` | List, item, icon, selected | `#111111` |
| `color_list_item_icon_neutral` | List, item, icon, neutral | `#F9F9F9` |
| `color_mask` | Mask | `#000000` |
| `color_menu_bar` | Menu, bar | `#F9F9F9` |
| `color_menu_bar_maximum` | Menu, bar, maximum | `#9A9A9A` |
| `color_menu_bar_track` | Menu, bar, empty part | `#404040` |
| `color_menu_dimmed` | Menu, dimmed | `#ABABAB` |
| `color_menu_gray` | Menu, grey | `#888888` |
| `color_menu_gray_dark` | Menu, grey, dark | `#404040` |
| `color_menu_item` | Menu, item | `#F9F9F9` |
| `color_menu_item_disabled` | Menu, item, disabled | `#F9F9F9` |
| `color_menu_state_disabled` | Menu, state, disabled | `#F9F9F9` |
| `color_menu_text` | Menu, text | `#F9F9F9` |
| `color_menu_text_disabled` | Menu, text, disabled | `#F9F9F9` |
| `color_mission` | Mission | `#FD8AB4` |
| `color_mission_story` | Story mission | `#FF74A6` |
| `color_modal_background` | Window, background | `#000000` |
| `color_neutral` | Neutral | `#888888` |
| `color_os_gray_mid` | Phone system, grey, middle | `#C3C3CA` |
| `color_personal` | Personal | `#26F7DB` |
| `color_progress_tile_locked` | Progress, tile, locked | `#432B4F` |
| `color_prompt_gutter_background` | Prompt, background | `#ABABAB` |
| `color_prompt_neutral` | Prompt, neutral | `#F9F9F9` |
| `color_prompt_pressed` | Prompt, pressed | `#ABABAB` |
| `color_psi_icon_background` | Icon, background | `#404040` |
| `color_psi_overpower` | Overpowering | `#FFD464` |
| `color_read_overlay_background` | Read, overlay, background | `#20202C` |
| `color_relationship_0` | Relationship, 0 | `#646464` |
| `color_relationship_1` | Relationship, 1 | `#8E8FBC` |
| `color_relationship_2` | Relationship, 2 | `#AC7F9D` |
| `color_relationship_3` | Relationship, 3 | `#E65186` |
| `color_relationship_4` | Relationship, 4 | `#E60052` |
| `color_relationship_intimacy` | Relationship, intimacy | `#FF85A8` |
| `color_shop_icon_default` | Shop, icon, usual | `#FFFFFF` |
| `color_shop_icon_new` | Shop, icon, new | `#FFD464` |
| `color_shop_icon_personal` | Shop, icon, personal | `#26F7DB` |
| `color_shop_icon_unaffordable` | Shop, icon, too expensive | `#D8303A` |
| `color_shop_icon_warning` | Shop, icon, warning | `#FEB101` |
| `color_shop_value_unaffordable` | Shop, value, too expensive | `#676767` |
| `color_spotting` | Spotting | `#FEB101` |
| `color_star` | Star | `#7ADD95` |
| `color_state_disabled` | State, disabled | `#676767` |
| `color_state_failure` | State, failure | `#D8303A` |
| `color_state_focus` | State, selected | `#F9F9F9` |
| `color_state_focus_contacts_app` | State, selected, contacts, phone app | `#048738` |
| `color_state_focus_crypto_app` | State, selected, crypto, phone app | `#F923A6` |
| `color_state_focus_disabled` | State, selected, disabled | `#E6E6E6` |
| `color_state_focus_fitness_app` | State, selected, fitness, phone app | `#9FB1BA` |
| `color_state_focus_gallery_app` | State, selected, gallery, phone app | `#2A7EFC` |
| `color_state_focus_news_app` | State, selected, news, phone app | `#FF3A30` |
| `color_state_focus_payment_app` | State, selected, payment, phone app | `#2D0C57` |
| `color_state_hover` | State, pointed at | `#FD8AB4` |
| `color_state_hover_contacts_app` | State, pointed at, contacts, phone app | `#048738` |
| `color_state_hover_crypto_app` | State, pointed at, crypto, phone app | `#F923A6` |
| `color_state_hover_gallery_app` | State, pointed at, gallery, phone app | `#2A7EFC` |
| `color_state_hover_os_default` | State, pointed at, phone system, usual | `#F9F9F9` |
| `color_state_hover_payment_app` | State, pointed at, payment, phone app | `#2D0C57` |
| `color_state_hover_vehicle_management_app` | State, pointed at, vehicle management, phone app | `#F9F9F9` |
| `color_state_neutral` | State, neutral | `#111111` |
| `color_state_neutral_disabled` | State, neutral, disabled | `#313131` |
| `color_state_sold_property_purchase_app` | State, sold, property purchase, phone app | `#22E8CD` |
| `color_state_stun` | State, stun | `#5EC1FF` |
| `color_state_stun_clip` | State, stun | `#3091CA` |
| `color_state_warning` | State, warning | `#D8303A` |
| `color_state_warning_gallery_app` | State, warning, gallery, phone app | `#E42A20` |
| `color_state_warning_payment_app` | State, warning, payment, phone app | `#BC1A1A` |
| `color_state_warning_vehicle_management_app` | State, warning, vehicle management, phone app | `#E75858` |
| `color_store` | Shop | `#D9E6F9` |
| `color_store_item_new` | Shop, item, new | `#FFD464` |
| `color_store_vehicle` | Shop, vehicle | `#D9E6F9` |
| `color_stroke_dark` | Outline, dark | `#20202C` |
| `color_stroke_heat` | Outline, heat | `#20202C` |
| `color_stroke_light` | Outline, light | `#F9F9F9` |
| `color_stroke_light_disabled` | Outline, light, disabled | `#888888` |
| `color_task_default` | Task, usual | `#F9F9F9` |
| `color_task_personal` | Task, personal | `#26F7DB` |
| `color_theme_accent_primary` | Theme, accent, main colour | `#FD8AB4` |
| `color_theme_accent_primary_disabled` | Theme, accent, main colour, disabled | `#C4C4C4` |
| `color_theme_accent_primary_phone_default` | Theme, accent, main colour, phone, usual | `#111111` |
| `color_theme_accent_secondary` | Theme, accent, second colour | `#F9F9F9` |
| `color_theme_accent_secondary_disabled` | Theme, accent, second colour, disabled | `#C4C4C4` |
| `color_theme_accent_secondary_phone_default` | Theme, accent, second colour, phone, usual | `#F9F9F9` |
| `color_theme_accent_tertiary_disabled` | Theme, accent, third colour, disabled | `#676767` |
| `color_tint_default` | Usual | `#FFFFFF` |
| `color_trophy_bronze` | Trophy, bronze | `#AB5215` |
| `color_trophy_gold` | Trophy, gold | `#FAB708` |
| `color_trophy_silver` | Trophy, silver | `#959595` |
| `color_tulip_needles_default` | Usual | `#DC0711` |
| `color_value_crypto_negative` | Value, crypto, negative | `#FF3538` |
| `color_value_crypto_positive` | Value, crypto, positive | `#7AF339` |
| `color_value_fitness_cardio` | Value, fitness, cardio | `#75EAD5` |
| `color_value_fitness_cardio_target` | Value, fitness, cardio, target | `#476A64` |
| `color_value_fitness_default` | Value, fitness, usual | `#F9F9F9` |
| `color_value_fitness_focus` | Value, fitness, selected | `#A588FF` |
| `color_value_fitness_focus_target` | Value, fitness, selected, target | `#554D70` |
| `color_value_fitness_negative_target` | Value, fitness, negative, target | `#703838` |
| `color_value_fitness_radial_background` | Value, fitness, background | `#181B1C` |
| `color_value_fitness_strength` | Value, fitness, strength | `#F4ADC6` |
| `color_value_fitness_strength_target` | Value, fitness, strength, target | `#6C4C57` |
| `color_value_fitness_target` | Value, fitness, target | `#FFFFFF` |
| `color_value_fitness_target_stroke` | Value, fitness, target, outline | `#000000` |
| `color_value_negative` | Value, negative | `#D8303A` |
| `color_value_neutral` | Value, neutral | `#F9F9F9` |
| `color_value_perfect` | Value | `#FFD464` |
| `color_value_positive` | Value, positive | `#7ADD95` |
| `color_value_warning` | Value, warning | `#F09999` |

## Gauges, map and wanted level

| Name | Where the game uses it | Colour |
|---|---|---|
| `color_meter_armor` | Gauge, armour | `#01A2FC` |
| `color_meter_armor_track` | Gauge, armour, empty part | `#00283F` |
| `color_meter_background` | Gauge, background | `#111111` |
| `color_meter_damage` | Gauge, damage | `#D8303A` |
| `color_meter_disabled_default` | Gauge, disabled, usual | `#111111` |
| `color_meter_fill_default` | Gauge, full part, usual | `#F9F9F9` |
| `color_meter_fill_vehicle_boost` | Gauge, full part, vehicle, boost | `#5DD5F0` |
| `color_meter_fill_vehicle_empty` | Gauge, full part, vehicle, empty | `#7A1919` |
| `color_meter_fill_vehicle_high` | Gauge, full part, vehicle, high | `#49AC59` |
| `color_meter_fill_vehicle_low` | Gauge, full part, vehicle, low | `#F14F51` |
| `color_meter_fill_vehicle_medium` | Gauge, full part, vehicle, medium | `#FEB101` |
| `color_meter_health` | Gauge, health | `#F4ADC6` |
| `color_meter_health_refill` | Gauge, health, refilling | `#FFE0EB` |
| `color_meter_health_track` | Gauge, health, empty part | `#8B727B` |
| `color_meter_low` | Gauge, low | `#D8303A` |
| `color_meter_low_track` | Gauge, low, empty part | `#7A1919` |
| `color_meter_oxygen` | Gauge, oxygen | `#75EAD5` |
| `color_meter_oxygen_track` | Gauge, oxygen, empty part | `#386E79` |
| `color_meter_special_ability` | Gauge, special ability | `#A588FF` |
| `color_meter_special_ability_refill` | Gauge, special ability, refilling | `#EEE9FF` |
| `color_meter_special_ability_track` | Gauge, special ability, empty part | `#645C7E` |
| `color_meter_stamina` | Gauge, stamina | `#75EAD5` |
| `color_meter_stamina_refill` | Gauge, stamina, refilling | `#E9FFFB` |
| `color_meter_stamina_track` | Gauge, stamina, empty part | `#386E79` |
| `color_meter_track_default` | Gauge, empty part, usual | `#676767` |
| `color_meter_track_disabled` | Gauge, empty part, disabled | `#313131` |
| `color_meter_track_microgame` | Gauge, empty part, mini-game | `#8B727B` |
| `color_meter_track_neutral` | Gauge, empty part, neutral | `#202020` |
| `color_objective` | Objective | `#FF74A6` |
| `color_objective_secondary` | Objective, second colour | `#FFFFFF` |
| `color_objective_text` | Objective, text | `#F9F9F9` |
| `color_radar_police_blue` | Radar, police, blue | `#0066FF` |
| `color_radar_police_blue_dark` | Radar, police, blue, dark | `#003A91` |
| `color_radar_police_red` | Radar, police, red | `#D8303A` |
| `color_radar_police_red_dark` | Radar, police, red, dark | `#7B1B21` |
| `color_reticle_buddy` | Crosshair | `#26F7DB` |
| `color_reticle_critical_hit` | Crosshair | `#FFF72E` |
| `color_reticle_dead` | Crosshair, dead | `#888888` |
| `color_reticle_default` | Crosshair, usual | `#FFFFFF` |
| `color_reticle_enemy` | Crosshair, enemy | `#FF0000` |
| `color_reticle_fatally_wounded` | Crosshair, fatally wounded | `#AF1E3B` |
| `color_reticle_friendly` | Crosshair, friendly | `#5ECDFF` |
| `color_reticle_lock_on_acquiring` | Crosshair, target lock | `#FEB101` |
| `color_reticle_lock_on_locked` | Crosshair, target lock, locked | `#FF0000` |
| `color_reticle_lock_on_not_locked` | Crosshair, target lock, not locked | `#2EB95A` |
| `color_reticle_shot` | Crosshair, shooting | `#F9F9F9` |
| `color_reticle_sport_ball` | Crosshair | `#FD8AB4` |
| `color_wanted` | Wanted level | `#D8303A` |
| `color_wanted_star_active` | Wanted level, star, on | `#FFFFFF` |
| `color_wanted_star_background` | Wanted level, star, background | `#20202C` |
| `color_wanted_star_heat` | Wanted level, star, heat | `#7A1919` |
| `color_wanted_star_inactive` | Wanted level, star, off | `#888888` |
| `color_wanted_star_outline` | Wanted level, star, outline | `#20202C` |
| `color_weapon_unique` | Unique | `#FFD464` |

## Phone and computer

| Name | Where the game uses it | Colour |
|---|---|---|
| `color_app_contacts_background` | Phone app, contacts, background | `#E6E6E6` |
| `color_app_contacts_primary` | Phone app, contacts, main colour | `#048738` |
| `color_app_crypto_gradient` | Phone app, crypto, gradient | `#190527` |
| `color_app_crypto_green` | Phone app, crypto, green | `#7AF339` |
| `color_app_crypto_primary` | Phone app, crypto, main colour | `#F923A6` |
| `color_app_crypto_primary_background` | Phone app, crypto, main colour, background | `#2E0832` |
| `color_app_crypto_red` | Phone app, crypto, red | `#FF3538` |
| `color_app_crypto_secondary` | Phone app, crypto, second colour | `#E574CB` |
| `color_app_dating_green` | Phone app, dating, green | `#43FFB0` |
| `color_app_dating_primary` | Phone app, dating, main colour | `#F6519E` |
| `color_app_dating_secondary` | Phone app, dating, second colour | `#FE737A` |
| `color_app_dating_tertiary` | Phone app, dating, third colour | `#FFEEF2` |
| `color_app_fitness_amber` | Phone app, fitness, amber | `#FF8A00` |
| `color_app_fitness_green` | Phone app, fitness, green | `#54AA66` |
| `color_app_fitness_primary` | Phone app, fitness, main colour | `#9FB1BA` |
| `color_app_fitness_primary_background` | Phone app, fitness, main colour, background | `#000000` |
| `color_app_fitness_red` | Phone app, fitness, red | `#FF4343` |
| `color_app_fitness_secondary_background` | Phone app, fitness, second colour, background | `#181B1C` |
| `color_app_fitness_tab_background` | Phone app, fitness, tab, background | `#111111` |
| `color_app_payment_black` | Phone app, payment, black | `#111111` |
| `color_app_payment_blue` | Phone app, payment, blue | `#C6FAF6` |
| `color_app_payment_gold` | Phone app, payment, gold | `#FDD361` |
| `color_app_payment_green` | Phone app, payment, green | `#CDF4D3` |
| `color_app_payment_primary` | Phone app, payment, main colour | `#6E1ED3` |
| `color_app_payment_secondary` | Phone app, payment, second colour | `#D4BCF2` |
| `color_app_payment_silver` | Phone app, payment, silver | `#B8D0DB` |
| `color_app_payment_tertiary` | Phone app, payment, third colour | `#EEE7F7` |
| `color_app_property_purchase_primary` | Phone app, property purchase, main colour | `#FF5693` |
| `color_app_property_purchase_secondary` | Phone app, property purchase, second colour | `#31294C` |
| `color_app_property_purchase_tertiary` | Phone app, property purchase, third colour | `#FF84B0` |
| `color_app_taxi_primary` | Phone app, taxi, main colour | `#FF5693` |
| `color_app_taxi_primary_background` | Phone app, taxi, main colour, background | `#181E36` |
| `color_app_taxi_secondary_background` | Phone app, taxi, second colour, background | `#30354B` |
| `color_app_text_messenger_accent_primary` | Phone app, messages, accent, main colour | `#2572E6` |
| `color_app_text_messenger_background` | Phone app, messages, background | `#E6E6E6` |
| `color_app_text_messenger_message_bubble_focus` | Phone app, messages, message, bubble, selected | `#FEEBA9` |
| `color_app_text_messenger_message_bubble_incoming` | Phone app, messages, message, bubble, received | `#F9F9F9` |
| `color_app_text_messenger_message_bubble_outgoing` | Phone app, messages, message, bubble, sent | `#CFE2FF` |
| `color_app_text_messenger_message_text` | Phone app, messages, message, text | `#111111` |
| `color_app_text_messenger_primary` | Phone app, messages, main colour | `#2572E6` |
| `color_app_text_messenger_secondary` | Phone app, messages, second colour | `#0053D0` |
| `color_app_text_messenger_tertiary` | Phone app, messages, third colour | `#CFE2FF` |
| `color_app_vehicle_management_background` | Phone app, vehicle management, background | `#20202C` |
| `color_app_vehicle_management_background_disabled` | Phone app, vehicle management, background, disabled | `#0F0F1A` |
| `color_app_vehicle_management_background_secondary` | Phone app, vehicle management, background, second colour | `#282834` |
| `color_arcade_tj_button_underline_background` | Arcade game, button, underline, background | `#444444` |
| `color_arcade_tj_text_primary` | Arcade game, text, main colour | `#FFFFFF` |
| `color_arcade_tj_text_secondary` | Arcade game, text, second colour | `#00FBFF` |
| `color_arcade_tl_text_primary` | Arcade game, text, main colour | `#FFFFFF` |
| `color_arcade_tl_text_secondary` | Arcade game, text, second colour | `#000000` |
| `color_excon_login_0` | Login screen, 0 | `#111111` |
| `color_excon_login_1` | Login screen, 1 | `#F9F9F9` |
| `color_excon_login_2` | Login screen, 2 | `#78C479` |
| `color_news_app_background` | News, phone app, background | `#F9F9F9` |
| `color_news_app_primary` | News, phone app, main colour | `#E03230` |
| `color_news_app_secondary` | News, phone app, second colour | `#FF3A30` |
| `color_phone_app_navigation_bar_background` | Phone, phone app, navigation, bar, background | `#F9F9F9` |
| `color_phone_background_default` | Phone, background, usual | `#C4C4C4` |
| `color_phone_card_background` | Phone, card, background | `#F9F9F9` |
| `color_phone_os_blue` | Phone, phone system, blue | `#2A7EFC` |
| `color_phone_os_gray_dark` | Phone, phone system, grey, dark | `#404040` |
| `color_phone_os_gray_light` | Phone, phone system, grey, light | `#F2F2F7` |
| `color_phone_os_gray_mid` | Phone, phone system, grey, middle | `#C3C3CA` |
| `color_phone_os_red` | Phone, phone system, red | `#E42A20` |
| `color_phone_os_red_dark` | Phone, phone system, red, dark | `#BC1A1A` |
| `color_phone_os_red_light` | Phone, phone system, red, light | `#E75858` |
| `color_phone_tab_focus` | Phone, tab, selected | `#111111` |
| `color_phone_tab_icon` | Phone, tab, icon | `#111111` |
| `color_theme_app_crypto_accent_primary` | Theme, phone app, crypto, accent, main colour | `#F923A6` |
| `color_theme_app_crypto_accent_secondary` | Theme, phone app, crypto, accent, second colour | `#E574CB` |
| `color_theme_app_dating_accent_primary` | Theme, phone app, dating, accent, main colour | `#FFEEF2` |
| `color_theme_app_fitness_accent_primary` | Theme, phone app, fitness, accent, main colour | `#9FB1BA` |
| `color_theme_app_gallery_accent_primary` | Theme, phone app, gallery, accent, main colour | `#2A7EFC` |
| `color_theme_app_payment_accent_primary` | Theme, phone app, payment, accent, main colour | `#6E1ED3` |
| `color_theme_app_payment_blocked` | Theme, phone app, payment, blocked | `#E42A20` |
| `color_theme_app_phone_settings_accent_primary` | Theme, phone app, phone, accent, main colour | `#2A7EFC` |
| `color_theme_app_vehicle_management_accent_primary` | Theme, phone app, vehicle management, accent, main colour | `#22E8CD` |
