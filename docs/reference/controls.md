# Controls

The game knows 858 controls. 564 have a known name, checked against the hash the game uses. Pass the name, in any case, to
`IsControlPressed`, `DisableControlAction`, `GetControlNormal` and the other functions that take a control. A key or a button is bound to several controls,
depending on what the player is doing.

```lua
if IsControlJustPressed(0, 'input_jump') then print('jump') end
```

The first argument is the control group: 0 for the player, 2 for the menus.

625 controls come with their button on a controller, in the default layout: a player can change it. `LS` and `RS` are the sticks, pressed;
`LS_X`, `LS_Y`, `RS_X` and `RS_Y` the same sticks, moved. An empty box: the game does not say. On a keyboard, let the player choose the key: `RegisterKeyMapping`.

## On foot and everywhere

| Name | Hash | Controller | In the game |
|---|---|---|---|
| `input_next_camera` | 0x7F8D09B8 | X | Camera |
| `input_prev_camera` | 0x098C0832 | LB |  |
| `input_switch_camera` | 0x9EFB5650 | Y |  |
| `input_look_lr` | 0xA987235F | RS_X |  |
| `input_look_ud` | 0xD2047988 | RS_Y | Look |
| `input_look_up_only` | 0xC0651D40 | RS_Y |  |
| `input_look_down_only` | 0x8ED92E16 | RS_Y |  |
| `input_look_left_only` | 0x08F8BC6D | RS_X |  |
| `input_look_right_only` | 0xA1EB1353 | RS_X |  |
| `input_select_next_wheel` | 0x77E56FB3 | RB |  |
| `input_select_item_wheel` | 0x1F6D95E5 | RB + DPAD_DOWN |  |
| `input_emotes_favorite` | 0xA835261B |  |  |
| `input_emotes_manage` | 0x7E75F4DC |  |  |
| `input_emotes_slot_nav_next` | 0xCBB12F87 |  |  |
| `input_select_next_weapon` | 0xD0842EDF |  |  |
| `input_select_prev_weapon` | 0xF78D7337 |  |  |
| `input_skip_sequence` | 0x1257E930 | A | Skip |
| `input_skip_cutscene` | 0xCDC4E4E9 | A | Skip |
| `input_character_wheel` | 0x972F8D1E |  |  |
| `input_switch_character` | 0x970EED9E | RB |  |
| `input_show_switch_character` | 0xF72F6DE8 | DPAD_RIGHT |  |
| `input_sprint` | 0x8FFC75D6 | A | Run |
| `input_jump` | 0xD9D0E1C0 | X | Jump / Climb |
| `input_enter` | 0xCEFD9220 | Y | Loadout |
| `input_attack` | 0x07CE1E61 | RT | Shoot |
| `input_aim` | 0xF84FA74F | LT | Aim / Interact |
| `input_draw_weapon` | 0x9469BE68 | RT |  |
| `input_look_behind` | 0x9959A6F0 |  |  |
| `input_phone` | 0x4CF871D0 | DPAD_UP | Cellphone |
| `input_special_ability` | 0xCEE12B50 |  |  |
| `input_special_ability_action` | 0x1ECA87D4 | RB |  |
| `input_ambient_inspect` | 0x465E9946 | RS |  |
| `input_ping` | 0x16639D00 | RS |  |
| `input_ping_sp` | 0x094A0D55 | RS |  |
| `input_move_lr` | 0x4D8FB4C1 | LS_X | Move left/right |
| `input_move_ud` | 0xFDA83190 | LS_Y |  |
| `input_move_up_only` | 0x8FD015D8 | LS_Y |  |
| `input_move_down_only` | 0xD27782E3 | LS_Y |  |
| `input_move_left_only` | 0x7065027D | LS_X |  |
| `input_move_right_only` | 0xB4E465B4 | LS_X |  |
| `input_duck` | 0xDB096B85 | LS | Crouch |
| `input_toggle_holster` | 0xB238FE0B | LB |  |
| `input_open_wheel_menu` | 0xAC4BD4F1 | LB |  |
| `input_open_vehicle_trunk_menu` | 0x16B3B441 | LB |  |
| `input_pickup` | 0xE6360A8E | LB | Pick up item |
| `input_ignite` | 0xC75C27B0 | Y |  |
| `input_sniper_zoom` | 0x7ABC6A66 | LS_Y |  |
| `input_sniper_zoom_in_only` | 0xA5BDCD3C | LS_UP |  |
| `input_sniper_zoom_out_only` | 0x430593AA | LS_DOWN |  |
| `input_sniper_zoom_in_secondary` | 0x6BE9C207 | DPAD_UP | Zoom |
| `input_sniper_zoom_out_secondary` | 0x8A7B8833 | DPAD_DOWN |  |
| `input_toggle_weapon_scope` | 0x3076E97C | DPAD_UP | Toggle Scope |
| `input_tag_target` | 0x953B1C10 | DPAD_RIGHT | Tag |
| `input_cover` | 0xDE794E3E | RB | Cover |
| `input_cover_aim` | 0x16F0C00F | RB |  |
| `input_cover_transition` | 0x750C8010 | X |  |
| `input_reload` | 0xE30CD707 | B |  |
| `input_talk` | 0x7DCA9C75 | DPAD_RIGHT |  |
| `input_detonate` | 0x73846677 | DPAD_RIGHT | Detonate sticky bombs |
| `input_hud_special` | 0x580C4473 |  |  |
| `input_arrest` | 0xA4F1006B |  |  |
| `input_accurate_aim` | 0x406ADFAE |  |  |
| `input_switch_shoulder` | 0x827E9EE8 | DPAD_LEFT | Switch Shoulder |
| `input_iron_sight` | 0x841240A9 |  |  |
| `input_aim_in_air` | 0xD8F73058 |  |  |
| `input_switch_firing_mode` | 0xEED15F18 | DPAD_RIGHT |  |
| `input_context` | 0xB73BCA77 | DPAD_RIGHT |  |
| `input_context_secondary` | 0xF19BE385 | DPAD_LEFT |  |
| `input_weapon_special` | 0x733901F3 | DPAD_UP |  |
| `input_weapon_special_two` | 0x50BA1A77 | DPAD_RIGHT |  |
| `input_dive` | 0x06052D11 | RB | Dive |
| `input_drop_weapon` | 0x7DBCD016 | DPAD_DOWN |  |
| `input_drop_ammo` | 0x4E42696E | B |  |
| `input_weapon_sub_action` | 0x2B3CB3D5 | RB | Pour |
| `input_focus_cam` | 0xE72B43F4 | RS | Look |
| `input_inspect_zoom` | 0x53296B75 | RT | Zoom |
| `input_inspect_lr` | 0x1788C283 | LS_X | Rotate |
| `input_inspect_ud` | 0xF9781997 | LS_Y |  |
| `input_dynamic_scenario` | 0x2EAB0795 |  | Rest |
| `input_player_menu` | 0x80F28E95 | DPAD_LEFT | Radio |
| `input_open_emote_wheel` | 0xE2B557A3 | RB |  |
| `input_emote_group_link` | 0x1C826362 | LB |  |
| `input_emote_group_link_horse` | 0x4FD1C57B |  |  |
| `input_reveal_hud` | 0xCF8A4ECA | DPAD_DOWN |  |
| `input_select_radar_mode` | 0x0F39B3D4 | DPAD_DOWN |  |
| `input_maintain_radar_mode` | 0x548B5C3F | DPAD_DOWN |  |
| `input_simple_radar` | 0x5FEF1B6D |  |  |
| `input_expand_radar` | 0xCF0B11DE |  |  |
| `input_regular_radar` | 0x51AA7A35 | VIEW | View On Map |
| `input_toggle_hand_hold` | 0x462CDB2C | RT | Hold Hands |
| `input_surrender` | 0xDB8D69B8 | RB |  |
| `input_stop_leading_animal` | 0x7914A3DD |  |  |
| `input_animal_play_dead` | 0x81639BEE |  |  |
| `input_context_a` | 0x5181713D | A |  |
| `input_context_b` | 0x3B24C470 | B |  |
| `input_context_x` | 0xE3BF959B | X | Execute |
| `input_context_y` | 0xD51B784F | Y | Look At Killer |
| `input_context_lt` | 0xC13A6564 | LT |  |
| `input_context_rt` | 0x07B8BEAF | RT |  |
| `input_context_action` | 0xB28318C0 | A |  |
| `input_melee_attack` | 0xB2F377E8 | B | Punch / Kick |
| `input_melee_attack_light` | 0x215BD5F2 | B |  |
| `input_melee_attack_heavy` | 0x72C288E6 | B |  |
| `input_melee_fire` | 0x80C76958 | RT |  |
| `input_melee_block` | 0xB5EEEFB7 | X |  |
| `input_melee_counter` | 0xEF3A81B7 | X |  |
| `input_melee_grapple` | 0x2277FAE9 | RT | Grapple |
| `input_melee_grapple_release` | 0xDC348A49 | RT |  |
| `input_melee_grapple_auto_grab` | 0x931F4D4D | RT |  |
| `input_melee_grapple_attack` | 0xADEAF48C | B |  |
| `input_melee_grapple_turn` | 0x74DBAFDD | LS |  |
| `input_stunt_jump_cancel_cinematic_camera` | 0xA5B72E59 | RS |  |
| `input_select_weapon_unarmed` | 0x1F6EEB0F |  |  |
| `input_select_weapon_melee` | 0x109E6852 |  |  |
| `input_select_weapon_handgun` | 0x184960E3 |  |  |
| `input_select_weapon_shotgun` | 0x76D3EA05 |  |  |
| `input_select_weapon_smg` | 0xCEF1BB48 |  |  |
| `input_select_weapon_auto_rifle` | 0x05EEA9D0 |  |  |
| `input_select_weapon_sniper` | 0x96C61FDF |  |  |
| `input_select_weapon_heavy` | 0x3D1675C3 |  |  |
| `input_select_weapon_special` | 0xC41ECEF8 |  |  |
| `input_save_replay_clip` | 0x5B3AF9E3 |  |  |
| `input_special_ability_pc` | 0x52E60A8B |  |  |
| `input_quit` | 0x8E90C7BB | B |  |
| `input_document_page_next` | 0xC97792B7 | DPAD_LEFT |  |
| `input_document_page_prev` | 0x20190AB4 | DPAD_RIGHT |  |
| `input_document_scroll` | 0xAC70F311 | RS_Y |  |
| `input_document_scroll_up_only` | 0x3D0C19EC |  |  |
| `input_document_scroll_down_only` | 0xD72F3E29 |  |  |
| `input_prev_weapon` | 0xCC1075A7 |  |  |
| `input_next_weapon` | 0xFD0F0C2C |  |  |
| `input_sniper_zoom_in` | 0xE4568AA1 |  |  |
| `input_sniper_zoom_out` | 0xE40CE39E |  |  |
| `input_sniper_zoom_in_alternate` | 0x3A9897C1 |  |  |
| `input_sniper_zoom_out_alternate` | 0xBC820489 |  |  |
| `input_interact_lockon` | 0xF8982F00 | LT | Interact |
| `input_interact_lockon_toggle` | 0x2C94F83E |  |  |
| `input_interact_lockon_veh` | 0x468911EE | DPAD_UP |  |
| `input_interact_lockon_neg` | 0x26A18F47 | B |  |
| `input_interact_lockon_pos` | 0xF63A17F9 | X |  |
| `input_interact_lockon_neg_alternate` | 0xCC849F51 | RS |  |
| `input_interact_lockon_rob` | 0x9FA5AD07 | Y |  |
| `input_interact_lockon_y` | 0x09A92B8B | Y |  |
| `input_interact_lockon_a` | 0xD10A3A36 | A |  |
| `input_interact_neg` | 0x424BD2D2 | B |  |
| `input_interact_pos` | 0xF6BB7378 | X |  |
| `input_interact_option1` | 0x760A9C6F | DPAD_UP |  |
| `input_interact_option2` | 0x84543902 | DPAD_DOWN |  |
| `input_interact_lockon_track_animal` | 0xE2473BF0 | B |  |
| `input_interact_lockon_target_info` | 0x31219490 | RB | Show Info |
| `input_interact_lockon_study_binoculars` | 0xB3F388BC | RB |  |
| `input_interact_wild_animal` | 0x89F3D2E0 |  |  |
| `input_interact_middle_finger` | 0x0EA7F792 | RB |  |
| `input_emote_action` | 0x13C42BB2 | LT |  |
| `input_emote_taunt` | 0x470DC190 | B |  |
| `input_emote_greet` | 0x72BAD5AA | X |  |
| `input_emote_comm` | 0x661857B3 | A |  |
| `input_emote_dance` | 0xF311100C | Y |  |
| `input_emote_twirl_gun_hold` | 0x04FB8191 |  |  |
| `input_emote_twirl_gun_var_a` | 0x6990BDDF |  |  |
| `input_emote_twirl_gun_var_b` | 0x52D29063 |  |  |
| `input_emote_twirl_gun_var_c` | 0xBC2AE312 |  |  |
| `input_emote_twirl_gun_var_d` | 0xAE69478F |  |  |
| `input_enter_cheat_code` | 0x7BF65AC8 |  |  |
| `input_mp_text_chat_all` | 0x9720FCEE |  |  |
| `input_mp_text_chat_team` | 0x9098AD9D |  |  |
| `input_mp_text_chat_friends` | 0x7098AC73 |  |  |
| `input_mp_text_chat_crew` | 0x8142FA92 |  |  |
| `input_push_to_talk` | 0x4BC9DABB |  |  |
| `input_drop` | 0xD2928083 | X |  |
| `input_pickup_carriable` | 0xEB2AC491 | X | Drag |
| `input_pickup_carriable2` | 0xBE8593AF | X |  |
| `input_place_carriable_onto_parent` | 0x7D326951 |  |  |
| `input_pickup_carriable_from_parent` | 0xA1202C7B |  |  |
| `input_mercy_kill` | 0x956C2A0E |  |  |
| `input_revive` | 0x43F2959C | A |  |
| `input_hogtie` | 0xD9C50532 | B |  |
| `input_carriable_suicide` | 0x6E9734E8 |  |  |
| `input_carriable_break_free` | 0x295175BF | X |  |
| `input_interact_hit_carriable` | 0x0522B243 | B |  |
| `input_loot` | 0x41AC83D1 | Y |  |
| `input_loot2` | 0x399C6619 | Y |  |
| `input_loot3` | 0x27D1C284 | X |  |
| `input_loot_ammo` | 0xC23D7B9E |  |  |
| `input_loot_alive_component` | 0xFF8109D8 |  |  |
| `input_feed_interact` | 0xA8E3F467 | VIEW |  |
| `input_shop_buy` | 0xDFF812F9 | Y |  |
| `input_shop_sell` | 0x6D1319BE | DPAD_RIGHT |  |
| `input_shop_special` | 0xEA150E72 | X |  |
| `input_shop_bounty` | 0xD3ECF82F | B |  |
| `input_shop_inspect` | 0x5E723D8C |  |  |
| `input_shop_change_currency` | 0x90FA19AB | RT |  |
| `input_prompt_page_next` | 0x8CF90A9D | RB |  |
| `input_pc_free_look` | 0x8AAA0AD4 |  |  |
| `input_scripted_fly_ud` | 0xAEB4B1DE | LS_Y |  |
| `input_scripted_fly_lr` | 0xF1111E4A | LS_X |  |
| `input_scripted_fly_zup` | 0x639B9FC9 | LT |  |
| `input_scripted_fly_zdown` | 0x9C5E030C | RT |  |
| `input_dive_ascend` | 0x1A0D4342 | X | Surface |
| `input_dance` | 0x2F342465 | RT | Dance |
| `input_dance_flourish` | 0x207C4592 | X | Flourish |
| `input_hud_quick_select_quick_use_rdown` | 0xCA856CEC | A |  |
| `input_race_respawn` | 0xA5FD8EC5 | VIEW | Reset |
| `input_race_quit` | 0xD6D48982 | Y | Quit |
| `input_weapon_special_three` | 0x1C69712E | DPAD_LEFT |  |
| `input_shove` | 0xFEDBB790 | B | Shove |
| `input_count` | 0x8EDFFB30 |  |  |

## In a vehicle

| Name | Hash | Controller | In the game |
|---|---|---|---|
| `input_veh_toggle_holster` | 0x09ADD391 | LB |  |
| `input_veh_move_lr` | 0xF1E2852C | LS_X | Rotate Base |
| `input_veh_move_ud` | 0x8A81C00C | LS_Y | Raise / Lower |
| `input_veh_move_up_only` | 0xDEBD7EF6 |  |  |
| `input_veh_move_down_only` | 0x16D73E1D |  |  |
| `input_veh_move_left_only` | 0x9DF54706 | LS_X |  |
| `input_veh_move_right_only` | 0x97A8FD98 | LS_X |  |
| `input_veh_gun_lr` | 0xB6F3E4FE | RS_X |  |
| `input_veh_gun_ud` | 0x482560EE | RS_Y |  |
| `input_veh_aim` | 0xD7CAFCEF | LB |  |
| `input_veh_attack` | 0xF4330038 | RB | Fire Mounted Weapon |
| `input_veh_reload` | 0xE3B41DAE | B |  |
| `input_veh_accelerate` | 0x5B9FD4E2 | RT | Speed |
| `input_veh_brake` | 0x6E1F639B | LT | Brake / Reverse |
| `input_veh_duck` | 0x5B3690F2 | X |  |
| `input_veh_headlight` | 0xF1301666 | DPAD_RIGHT |  |
| `input_veh_exit` | 0xFEFAB9B4 | Y |  |
| `input_veh_handbrake` | 0x65D24C98 | A |  |
| `input_veh_handbrake_alt` | 0xCE668FED | RB |  |
| `input_veh_autodrive_toggle` | 0x3D028483 | X |  |
| `input_veh_next_radio` | 0x22E0F7E7 | DPAD_LEFT |  |
| `input_veh_prev_radio` | 0x9785CE13 |  |  |
| `input_veh_next_radio_track` | 0xF7FA2DDC |  |  |
| `input_veh_prev_radio_track` | 0x0A94C4FF |  |  |
| `input_veh_horn` | 0x63A0D258 | LS | Horn |
| `input_veh_fly_throttle_up` | 0x7232BAB3 | RT |  |
| `input_veh_fly_throttle_down` | 0x084DFF95 | LT |  |
| `input_veh_plane_throttle_up` | 0x0A51C67E | RT |  |
| `input_veh_plane_throttle_down` | 0x658C5D4E | LT |  |
| `input_veh_fly_yaw_left` | 0x31589AD1 | X |  |
| `input_veh_fly_yaw_right` | 0xBD143FC6 | B |  |
| `input_veh_plane_yaw_left` | 0xA8D423C5 | X |  |
| `input_veh_plane_yaw_right` | 0x74906321 | B |  |
| `input_veh_passenger_aim` | 0xEE2804D0 | LT |  |
| `input_veh_passenger_attack` | 0x27AD4433 | RT |  |
| `input_veh_stunt_ud` | 0x4AA1560E | RS_Y |  |
| `input_veh_select_next_weapon` | 0x889A626F | DPAD_RIGHT |  |
| `input_veh_select_prev_weapon` | 0x0C97BAC7 |  |  |
| `input_veh_roof` | 0x3E7CF9A4 | DPAD_RIGHT |  |
| `input_veh_jump` | 0xAA56B926 | X |  |
| `input_veh_grappling_hook` | 0xB985AA5E | DPAD_RIGHT |  |
| `input_veh_shuffle` | 0xC7083798 | DPAD_LEFT | Switch Seats |
| `input_veh_traversal` | 0x739D6261 | X |  |
| `input_veh_transition` | 0xC2B9058A | X | Jump |
| `input_veh_drop_projectile` | 0xC61611E6 | A |  |
| `input_veh_mouse_control_override` | 0x39CCABD5 |  |  |
| `input_veh_quick_ability_tap` | 0x3E6AACF1 | LS | Landing Gear |
| `input_vehicle_melee` | 0x3E99917E | B |  |
| `input_veh_detach` | 0xB006F331 | B | Detach |
| `input_veh_smash_window` | 0x7B247722 | B |  |
| `input_veh_rappel` | 0xF3C8C00A | Y |  |
| `input_veh_fly_roll_lr` | 0x3C8AB570 | LS_X |  |
| `input_veh_fly_roll_left_only` | 0x56F84EA0 | LS_X |  |
| `input_veh_fly_roll_right_only` | 0x876B3361 | LS_X |  |
| `input_veh_fly_pitch_ud` | 0xE67E1E57 | LS_Y |  |
| `input_veh_fly_pitch_up_only` | 0x6280BA1A | LS_Y |  |
| `input_veh_fly_pitch_down_only` | 0x0F4E369F | LS_Y |  |
| `input_veh_plane_pitch_ud` | 0x236F4A70 | LS_Y |  |
| `input_veh_plane_pitch_up_only` | 0x6A924FAF | LS_Y |  |
| `input_veh_plane_pitch_down_only` | 0x2B48AC23 | LS_Y |  |
| `input_veh_fly_attack` | 0x1D71D7AA | RB |  |
| `input_veh_plane_aim` | 0x14543465 | LB |  |
| `input_veh_plane_attack` | 0xE61EDB7C | RB |  |
| `input_veh_fly_select_next_weapon` | 0x24E94299 | DPAD_RIGHT |  |
| `input_veh_fly_select_prev_weapon` | 0xC0D874E5 |  |  |
| `input_veh_fly_select_target_left` | 0x307FC4C1 | LB |  |
| `input_veh_fly_select_target_right` | 0x52F25C96 | RB |  |
| `input_veh_fly_vertical_flight_mode` | 0xE3238029 | DPAD_RIGHT |  |
| `input_veh_fly_attack_camera` | 0x2FBA3F0B |  |  |
| `input_veh_fly_mouse_control_override` | 0x6C9810A5 |  |  |
| `input_veh_sub_mouse_control_override` | 0x2CAF327E |  |  |
| `input_veh_sub_turn_lr` | 0x627C4619 |  |  |
| `input_veh_sub_turn_left_only` | 0x44E7E093 |  |  |
| `input_veh_sub_turn_right_only` | 0xE78A5A3C |  |  |
| `input_veh_sub_pitch_ud` | 0x469CE271 |  |  |
| `input_veh_sub_pitch_up_only` | 0xF9EF072A |  |  |
| `input_veh_sub_pitch_down_only` | 0xBA2D22AA |  |  |
| `input_veh_sub_throttle_up` | 0xD28C446F |  |  |
| `input_veh_sub_throttle_down` | 0xF5B2CEFB |  |  |
| `input_veh_sub_ascend` | 0xD7991F74 |  |  |
| `input_veh_sub_descend` | 0x7D51DE24 |  |  |
| `input_veh_sub_turn_hard_left` | 0x64214D49 |  |  |
| `input_veh_sub_turn_hard_right` | 0xA44C0F83 |  |  |
| `input_veh_pushbike_pedal` | 0xFD8D64A7 | A |  |
| `input_veh_pushbike_pedal_alt` | 0x54A852AA |  |  |
| `input_veh_pushbike_sprint` | 0xF03EE151 | A |  |
| `input_veh_pushbike_sprint_alt` | 0x37CDD50F |  |  |
| `input_veh_pushbike_front_brake` | 0x585E942D | LT |  |
| `input_veh_pushbike_rear_brake` | 0xF8CBAFB5 | RT |  |
| `input_veh_pushbike_jump` | 0x904922CB | X |  |
| `input_veh_draft_move_ud` | 0x23595CEA |  |  |
| `input_veh_draft_turn_lr` | 0xA7DFAE8A |  |  |
| `input_veh_draft_move_up_only` | 0x29A5E51E |  |  |
| `input_veh_draft_move_down_only` | 0x25493EB3 |  |  |
| `input_veh_draft_turn_left_only` | 0x198AFC64 |  |  |
| `input_veh_draft_turn_right_only` | 0x5E371EA7 |  |  |
| `input_veh_draft_accelerate` | 0xE99D2B05 |  |  |
| `input_veh_draft_brake` | 0xD648E48D |  |  |
| `input_veh_draft_aim` | 0xBDD5830D |  |  |
| `input_veh_draft_attack` | 0xF40AB198 |  |  |
| `input_veh_draft_switch_drivers` | 0x70B87844 |  |  |
| `input_veh_boat_turn_lr` | 0xD8DFCAB3 | LS_X |  |
| `input_veh_boat_turn_left_only` | 0x5BED7C91 | LS_X |  |
| `input_veh_boat_turn_right_only` | 0xF9780DFB | LS_X |  |
| `input_veh_boat_accelerate` | 0xB341E812 | RT |  |
| `input_veh_oar_driven_boat_accelerate` | 0xABE6CA70 | A |  |
| `input_veh_oar_driven_boat_sprint` | 0x4989FC43 | A |  |
| `input_veh_boat_brake` | 0x428D5F39 | LT |  |
| `input_veh_boat_aim` | 0x92F5F01E | LB |  |
| `input_veh_boat_attack` | 0x6866FA3A | RB |  |
| `input_veh_car_turn_lr` | 0x3BD38D43 | LS_X |  |
| `input_veh_car_turn_left_only` | 0x07D1654C | LS_X |  |
| `input_veh_car_turn_right_only` | 0x6E3C3649 | LS_X |  |
| `input_veh_car_accelerate` | 0xB9F544B0 | RT |  |
| `input_veh_car_brake` | 0xD1887B3F | LT |  |
| `input_veh_car_aim` | 0x6777B840 | LB |  |
| `input_veh_car_attack` | 0x5572F386 | RB |  |
| `input_veh_car_boost` | 0x31CBD5FD | B |  |
| `input_veh_handcart_accelerate` | 0xFF3626FC |  |  |
| `input_veh_handcart_brake` | 0x2D79D80A |  |  |
| `input_parachute_deploy` | 0xEBF53058 | A | Parachute |
| `input_parachute_detach` | 0xFFBFF139 | Y | Detach Parachute |
| `input_parachute_turn_lr` | 0x8EC920BF | LS_X |  |
| `input_parachute_turn_left_only` | 0xC4CF3322 | LS_X |  |
| `input_parachute_turn_right_only` | 0x2BDBA378 | LS_X |  |
| `input_parachute_pitch_ud` | 0xF0526228 | LS_Y |  |
| `input_parachute_pitch_up_only` | 0x08BFEA69 | LS_Y |  |
| `input_parachute_pitch_down_only` | 0x7C3A4352 | LS_Y |  |
| `input_parachute_brake_left` | 0x272BD8BA | LT |  |
| `input_parachute_brake_right` | 0x948B3EA7 | RT |  |
| `input_parachute_smoke` | 0x2574FAB0 | A |  |
| `input_parachute_precision_landing` | 0xC675B8BD |  |  |
| `input_parachute_attack` | 0x66AB9127 | RB |  |
| `input_veh_drive_look` | 0xA2117C9A |  |  |
| `input_veh_drive_look2` | 0x55AC04E5 |  |  |
| `input_veh_slowmo_ud` | 0xF1F9CD26 | RS_Y |  |
| `input_veh_slowmo_up_only` | 0x2B981F4F | RS_UP |  |
| `input_veh_slowmo_down_only` | 0x642DE054 | RS_DOWN |  |
| `input_vehicle_reset` | 0xA1FDBCC0 | VIEW | Reset |

## In the menus

| Name | Hash | Controller | In the game |
|---|---|---|---|
| `input_radial_menu_nav_ud` | 0xBA60039F | RS_Y |  |
| `input_radial_menu_nav_lr` | 0x390948DC | RS_X |  |
| `input_radial_menu_slot_nav_next` | 0xE71F89B8 | RT |  |
| `input_radial_menu_slot_nav_prev` | 0x93D6723F | LT |  |
| `input_radial_menu_slot_nav_next_alternate` | 0x9E6A9358 |  |  |
| `input_radial_menu_slot_nav_prev_alternate` | 0xD33B28BE |  |  |
| `input_radial_menu_special` | 0x6333AF34 |  |  |
| `input_quick_select_inspect` | 0xF09866F3 |  |  |
| `input_quick_select_set_for_swap` | 0xD45EC04F |  |  |
| `input_quick_shortcut_abilities_menu` | 0x9CC7A1A4 |  |  |
| `input_quick_select_secondary_nav_next` | 0xF1421CF5 |  |  |
| `input_quick_select_secondary_nav_prev` | 0xD9F9F017 |  |  |
| `input_quick_select_toggle_shortcut_item` | 0xFA0B29CD |  |  |
| `input_quick_select_put_away_rod` | 0x253FEC09 |  |  |
| `input_quick_swap_weapon` | 0x55B98C7D |  |  |
| `input_quick_throw` | 0x6F59B6C1 |  |  |
| `input_quick_throw_aim` | 0x2BECBDEC | RB |  |
| `input_map` | 0xE31C6A41 |  |  |
| `input_cellphone_cancel` | 0xDD833287 |  |  |
| `input_frontend_down` | 0x05CA7C52 | DPAD_DOWN |  |
| `input_frontend_up` | 0x6319DB71 | DPAD_UP |  |
| `input_frontend_left` | 0xA65EBAB4 | DPAD_LEFT |  |
| `input_frontend_right` | 0xDEB34313 | DPAD_RIGHT |  |
| `input_frontend_rdown` | 0x5734A944 | A |  |
| `input_frontend_rup` | 0xD7DE6B1E | Y |  |
| `input_frontend_rleft` | 0x39336A4F | X |  |
| `input_frontend_rright` | 0x5B48F938 | B |  |
| `input_frontend_axis_x` | 0xFB56DD5B | LS_X |  |
| `input_frontend_axis_y` | 0x091178D0 | LS_Y |  |
| `input_frontend_scroll_axis_x` | 0x3224BC55 |  |  |
| `input_frontend_scroll_axis_y` | 0x21651AD6 |  |  |
| `input_frontend_right_axis_x` | 0x3D23549A | RS_X |  |
| `input_frontend_right_axis_y` | 0xEB4130DF | RS_Y |  |
| `input_frontend_pause` | 0xD82E0BD2 | MENU |  |
| `input_frontend_pause_alternate` | 0x4A903C11 |  |  |
| `input_frontend_accept` | 0xC7B5340A | A |  |
| `input_frontend_cancel` | 0x156F7119 | B |  |
| `input_frontend_x` | 0x6DB8C62F | X |  |
| `input_frontend_y` | 0x7C0162C0 | Y |  |
| `input_frontend_lb` | 0xE885EF16 | LB |  |
| `input_frontend_rb` | 0x17BEC168 | RB |  |
| `input_frontend_lt` | 0x51104035 | LT |  |
| `input_frontend_rt` | 0x6FED71BC | RT |  |
| `input_frontend_ls` | 0x43CDA5B0 | LS |  |
| `input_frontend_rs` | 0x7DA48D2A | RS |  |
| `input_frontend_leaderboard` | 0x9EDC8D65 | DPAD_LEFT |  |
| `input_frontend_social_club` | 0x064D1698 | VIEW |  |
| `input_frontend_social_club_secondary` | 0xBDB8D6F3 | RB |  |
| `input_frontend_delete` | 0x4AF4D473 | X |  |
| `input_frontend_endscreen_accept` | 0x3E32FCEE |  |  |
| `input_frontend_endscreen_expand` | 0xC79BDE9F |  |  |
| `input_frontend_select` | 0x171910DC | VIEW |  |
| `input_frontend_photo_mode` | 0x44CD301B | X |  |
| `input_frontend_nav_up` | 0x8CFFE0A1 | DPAD_UP / LS_UP |  |
| `input_frontend_nav_down` | 0x78114AB3 | DPAD_DOWN / LS_DOWN |  |
| `input_frontend_nav_left` | 0x877F1027 | DPAD_LEFT / LS_LEFT |  |
| `input_frontend_nav_right` | 0x08BD758C | DPAD_RIGHT / LS_RIGHT |  |
| `input_frontend_map_nav_up` | 0x125A70E5 | DPAD_UP |  |
| `input_frontend_map_nav_down` | 0xF8480EED | DPAD_DOWN |  |
| `input_frontend_map_nav_left` | 0xE0D75B00 | DPAD_LEFT |  |
| `input_frontend_map_nav_right` | 0x28725E5D | DPAD_RIGHT |  |
| `input_frontend_map_zoom` | 0x6B359A27 |  |  |
| `input_game_menu_accept` | 0x43DBF61F | A | Start |
| `input_game_menu_cancel` | 0x308588E6 | B | Exit |
| `input_game_menu_option` | 0xFBD7B3E6 | X |  |
| `input_game_menu_extra_option` | 0xD596CFB0 | Y |  |
| `input_game_menu_up` | 0x911CB09E | DPAD_UP |  |
| `input_game_menu_down` | 0x4403F97F | DPAD_DOWN |  |
| `input_game_menu_left` | 0xAD7FCC5B | DPAD_LEFT | Amount |
| `input_game_menu_right` | 0x65F9EC5B | DPAD_RIGHT |  |
| `input_game_menu_tab_left` | 0xCBD5B26E | LB |  |
| `input_game_menu_tab_right` | 0x110AD1D2 | RB |  |
| `input_game_menu_tab_left_secondary` | 0x26E9DC00 | LT |  |
| `input_game_menu_tab_right_secondary` | 0x8CC9CD42 | RT |  |
| `input_game_menu_scroll_forward` | 0x81457A1A |  |  |
| `input_game_menu_scroll_backward` | 0x9DA42644 |  |  |
| `input_game_menu_stick_up` | 0x9CA97399 | LS_UP |  |
| `input_game_menu_stick_down` | 0x63898D36 | LS_DOWN |  |
| `input_game_menu_stick_left` | 0x06C089D4 | LS_LEFT |  |
| `input_game_menu_stick_right` | 0x5BDBE841 | LS_RIGHT |  |
| `input_game_menu_right_stick_up` | 0xF0232A03 | RS_UP |  |
| `input_game_menu_right_stick_down` | 0xADB78673 | RS_DOWN |  |
| `input_game_menu_right_stick_left` | 0x71E38966 | RS_LEFT |  |
| `input_game_menu_right_stick_right` | 0xE1CECE4B | RS_RIGHT |  |
| `input_game_menu_ls` | 0xA8F6DE66 | LS |  |
| `input_game_menu_rs` | 0x89EA3FA5 | RS |  |
| `input_game_menu_right_axis_x` | 0x4685AA33 | RS_X |  |
| `input_game_menu_right_axis_y` | 0x60C65EB4 | RS_Y |  |
| `input_game_menu_left_axis_x` | 0xF431D57A | LS_X |  |
| `input_game_menu_left_axis_y` | 0x226EB1EF | LS_Y |  |
| `input_game_menu_select` | 0x85397EB5 | VIEW |  |
| `input_map_menu_accept` | 0x8DDDC16E | A |  |
| `input_map_menu_cancel` | 0xB28245D7 | B |  |
| `input_map_menu_option` | 0x65678015 | X |  |
| `input_map_menu_left` | 0xD0910414 | DPAD_LEFT |  |
| `input_map_menu_right` | 0x4CE9B3CB | DPAD_RIGHT |  |
| `input_map_menu_ls` | 0xE4FBD04E | LS |  |
| `input_map_menu_rs` | 0x11E590F1 | RS |  |
| `input_map_menu_select` | 0x701DE7C4 | VIEW |  |
| `input_map_poi` | 0x9BEE9213 | Y |  |
| `input_quick_equip_item` | 0x6070D032 | LB |  |
| `input_cursor_accept_double_click` | 0x1C559F2E |  |  |
| `input_cursor_accept_hold` | 0xE474F150 |  |  |
| `input_cursor_accept` | 0x9D2AEA88 |  |  |
| `input_cursor_cancel` | 0x27568539 |  |  |
| `input_cursor_cancel_double_click` | 0x9CB4ECCE |  |  |
| `input_cursor_cancel_hold` | 0xD7F70F36 |  |  |
| `input_cursor_x` | 0xD6C4ECDC |  |  |
| `input_cursor_y` | 0xE4130778 |  |  |
| `input_cursor_scroll_up` | 0x62800C92 |  |  |
| `input_cursor_scroll_down` | 0x8BDE7443 |  |  |
| `input_cursor_scroll_click` | 0x6AA8A71B |  |  |
| `input_cursor_scroll_double_click` | 0xE1B6ED6D |  |  |
| `input_cursor_scroll_hold` | 0x5484DBDD |  |  |
| `input_cursor_forward_click` | 0x11DBBAB9 |  |  |
| `input_cursor_forward_double_click` | 0x9805D715 |  |  |
| `input_cursor_forward_hold` | 0x7630C9A1 |  |  |
| `input_cursor_backward_click` | 0x9AF38793 |  |  |
| `input_cursor_backward_double_click` | 0xA14BA1FC |  |  |
| `input_cursor_backward_hold` | 0x01AA9FA1 |  |  |
| `input_quick_use_item` | 0xC1989F95 | DPAD_RIGHT | Heal |
| `input_frontend_keymapping_cancel` | 0x3E89055A |  |  |

## In a mini-game, a camera or a tool

| Name | Hash | Controller | In the game |
|---|---|---|---|
| `input_cinematic_slowmo` | 0x7A9093DE | RS_Y |  |
| `input_multiplayer_info` | 0xE8342FF2 | VIEW |  |
| `input_cinematic_cam` | 0x620A6C5E | MENU | Cinematic |
| `input_cinematic_cam_exit` | 0x293BF09C | DPAD_DOWN / LB | Exit Cinematic |
| `input_cinematic_cam_hold` | 0xD7E7B375 | RS |  |
| `input_cinematic_cam_change_shot` | 0xA6C67243 | RS |  |
| `input_cinematic_cam_ud` | 0x84574AE8 | RS_Y |  |
| `input_cinematic_cam_up_only` | 0xEFCFE6B7 | RS_Y |  |
| `input_cinematic_cam_down_only` | 0x23AE34A2 | RS_Y |  |
| `input_cinematic_cam_lr` | 0x6BC904FC | RS_X |  |
| `input_replay_start_stop_recording` | 0xDCA6978E |  |  |
| `input_replay_start_stop_recording_secondary` | 0x8991A70B |  |  |
| `input_replay_marker_delete` | 0xC7D2C51B |  |  |
| `input_replay_clip_delete` | 0xF6734E42 |  |  |
| `input_replay_pause` | 0x083137B2 |  |  |
| `input_replay_rewind` | 0xC1339A31 |  |  |
| `input_replay_ffwd` | 0x609A27E8 |  |  |
| `input_replay_newmarker` | 0xF7C6DA28 |  |  |
| `input_replay_record` | 0xAD9A9C7C |  |  |
| `input_replay_screenshot` | 0x567FAF34 |  |  |
| `input_replay_hidehud` | 0x7E479C7B |  |  |
| `input_replay_startpoint` | 0x5DAFACCF |  |  |
| `input_replay_endpoint` | 0x4EF75BBD |  |  |
| `input_replay_advance` | 0x323AA450 |  |  |
| `input_replay_back` | 0x088C7CD4 |  |  |
| `input_replay_tools` | 0x561A3387 |  |  |
| `input_replay_restart` | 0x81B8BC9D |  |  |
| `input_replay_showhotkey` | 0xEBA2A41E |  |  |
| `input_replay_cyclemarkerleft` | 0x5C220959 |  |  |
| `input_replay_cyclemarkerright` | 0xC69AE799 |  |  |
| `input_replay_fovincrease` | 0x5925A10D |  |  |
| `input_replay_fovdecrease` | 0x2B88D701 |  |  |
| `input_replay_cameraup` | 0x749EFF0C |  |  |
| `input_replay_cameradown` | 0xA1FE9E2A |  |  |
| `input_replay_save` | 0xEBC60685 |  |  |
| `input_replay_toggletime` | 0xE3FB91B3 |  |  |
| `input_replay_toggletips` | 0xC8A1DE20 |  |  |
| `input_replay_preview` | 0x58AC1355 |  |  |
| `input_replay_toggle_timeline` | 0xF8629909 |  |  |
| `input_replay_timeline_pickup_clip` | 0xD2454F90 |  |  |
| `input_replay_timeline_duplicate_clip` | 0x4146A033 |  |  |
| `input_replay_timeline_place_clip` | 0x60726F50 |  |  |
| `input_replay_ctrl` | 0xD88B47E7 |  |  |
| `input_replay_timeline_save` | 0x65D70E9D |  |  |
| `input_replay_preview_audio` | 0x79022218 |  |  |
| `input_multiplayer_info_players` | 0x9C68CE34 |  |  |
| `input_multiplayer_dead_respawn` | 0x18987353 | A |  |
| `input_multiplayer_dead_switch_respawn` | 0xB4F298BA | LB |  |
| `input_multiplayer_race_respawn` | 0x014CA044 | VIEW |  |
| `input_multiplayer_race_quit` | 0x5184D4DE | Y |  |
| `input_multiplayer_leaderboard_scroll_ud` | 0xA917D24B | RS_Y |  |
| `input_minigame_quit` | 0xE9094BA0 | B | Quit |
| `input_minigame_fishing_reset_cast` | 0xB40A9BDB | B |  |
| `input_minigame_fishing_release_fish` | 0xF14FD435 | B | Throw Back |
| `input_minigame_fishing_keep_fish` | 0x52C5C34A | A |  |
| `input_minigame_fishing_hook` | 0xA1CD103A | RT | Hook Fish |
| `input_minigame_fishing_left_axis_x` | 0x69B10623 | LS_X | Control |
| `input_minigame_fishing_left_axis_y` | 0x09BF4645 | LS_Y |  |
| `input_minigame_fishing_right_axis_x` | 0x4FD4E558 | RS_X |  |
| `input_minigame_fishing_right_axis_y` | 0x95F2F193 | RS_Y |  |
| `input_minigame_fishing_right_axis_down_only` | 0x64D04418 | RS_DOWN |  |
| `input_minigame_fishing_lean_left` | 0x0D4C3ABA | LT |  |
| `input_minigame_fishing_lean_right` | 0x05074A9B | RT |  |
| `input_minigame_fishing_quick_equip` | 0x25F525CD | Y |  |
| `input_minigame_fishing_reel_speed_up` | 0x2FA915F5 |  |  |
| `input_minigame_fishing_reel_speed_down` | 0xD7AF56A0 |  |  |
| `input_minigame_fishing_reel_speed_axis` | 0x49C73CB2 |  |  |
| `input_minigame_fishing_manual_reel_in` | 0xA303F462 | X |  |
| `input_minigame_fishing_manual_reel_out_modifer` | 0x33B2A8CC | A |  |
| `input_script_left_axis_x` | 0x1F8EEF84 | LS_X |  |
| `input_script_left_axis_y` | 0x5418D8AB | LS_Y |  |
| `input_script_right_axis_x` | 0xA6B769E9 | RS_X |  |
| `input_script_right_axis_y` | 0x27A5EBC0 | RS_Y |  |
| `input_script_rup` | 0x771D6E13 | Y |  |
| `input_script_rdown` | 0x37933367 | A |  |
| `input_script_rleft` | 0xA4DB0458 | X |  |
| `input_script_rright` | 0x22A3B800 | B |  |
| `input_script_lb` | 0xE624C062 | LB |  |
| `input_script_rb` | 0x91E9231C | RB |  |
| `input_script_lt` | 0x2B314A1E | LT |  |
| `input_script_rt` | 0x26E9CD17 | RT |  |
| `input_script_ls` | 0xAADDC975 | LS |  |
| `input_script_rs` | 0xD04E9FE2 | RS |  |
| `input_script_pad_up` | 0x0DC15ADD | DPAD_UP |  |
| `input_script_pad_down` | 0xB1DA5574 | DPAD_DOWN |  |
| `input_script_pad_left` | 0x1AF81D9E | DPAD_LEFT |  |
| `input_script_pad_right` | 0x82A9B758 | DPAD_RIGHT |  |
| `input_script_select` | 0xC8722109 | VIEW |  |
| `input_minigame_arcade_hunter_weapon_next` | 0x1AB24365 | RB |  |
| `input_minigame_arcade_twinshooter_reload` | 0x0722E90E | RB |  |
| `input_minigame_arcade_twinshooter_power` | 0xC02D8EB5 | LT |  |
| `input_minigame_arcade_twinshooter_weapon_next` | 0x0541FA94 | LB |  |
| `input_minigame_action` | 0xAABDB7DE | A |  |
| `input_minigame_arcade_survivor_sprint` | 0x81D9D978 | LS |  |
| `input_minigame_arcade_survivor_medkit` | 0x1CFAE93B |  |  |
| `input_minigame_arcade_pause` | 0x09F2184E | VIEW |  |

## Without a name yet

They work with their hash.

| Hash | Controller | In the game |
|---|---|---|
| 0x9E9C0EE4 | DPAD_RIGHT | Photo Studio |
| 0x1508B2AC | Y |  |
| 0x832D9210 | A |  |
| 0x4FA794DF | X |  |
| 0xB2869D28 | B |  |
| 0x9FB6CB2D | X | Call Vehicle |
| 0x5E2D66CD | LT |  |
| 0x1F65AE1C | RT |  |
| 0x36423803 | RB | Conceal Weapon |
| 0x59E9DC49 | DPAD_UP |  |
| 0x360F061B | DPAD_UP | Camera |
| 0x6340FADA | B | Remove Destination |
| 0x3A87B2D8 | DPAD_LEFT |  |
| 0x83809060 | B |  |
| 0x0B7BF12D | RS | Look |
| 0x779197FD | RT | Zoom |
| 0xCFD5FC77 | B |  |
| 0x3F6367B0 | Y |  |
| 0x6B4B1347 | A | Decrease Throw Speed |
| 0x0AE69619 | LS | Plant |
| 0xF1142FE4 | LS | Rest |
| 0x8A4F8936 | VIEW |  |
| 0x7D7CF35A | DPAD_LEFT |  |
| 0x5E46365B | LS |  |
| 0xE288ACC5 | LS |  |
| 0x419EB3F7 | LS |  |
| 0x5D1BFA76 | DPAD_RIGHT | Unhook |
| 0xB872A5B8 | X |  |
| 0x9F64627B | B |  |
| 0x41E80497 | DPAD_RIGHT |  |
| 0xBD4D8186 | B | Emergency Stop |
| 0x1FEA780A | Y | Open |
| 0xF8E0F3BE | LS_X |  |
| 0xB18D5F69 | LS_X |  |
| 0x09225611 | LS_X |  |
| 0x4E6DCD13 | A |  |
| 0xA77008C5 | LS |  |
| 0x5E38BAEB | X | Dock |
| 0x18D32FBE | X | Undock |
| 0x16C4FD80 | RT |  |
| 0x377FA74F | LT |  |
| 0x74E9074B | X |  |
| 0x8A97C7EF | X |  |
| 0x12AFF52C | B |  |
| 0x9046260A | DPAD_LEFT | Lane Assist |
| 0xAB8C1145 | B |  |
| 0x413686D7 | A |  |
| 0xEA6052C6 | X |  |
| 0xEADF6A33 | X | Control Upper Arm |
| 0xDA3B1676 | RB | Control Attachment |
| 0x231477F0 | LS_Y | Move Arm |
| 0xC2159568 | LT |  |
| 0xC70BFBB8 | B |  |
| 0xD5D78128 | B |  |
| 0xC64F875D | RT |  |
| 0x8440EEED | RT | Grab |
| 0x4D437B2C | B |  |
| 0x98F5E04C | B |  |
| 0xE7172434 | B |  |
| 0xAFF26B4E | LS_UP |  |
| 0x0527D704 | LS_DOWN |  |
| 0x29069856 | LS_LEFT |  |
| 0xEEC350BB | LS_RIGHT |  |
| 0xF6FFA20A | RS_LEFT |  |
| 0x5A0D179F | RS_RIGHT |  |
| 0xD085019C | RS_Y |  |
| 0xAAA3B5DE | RS_UP |  |
| 0xE45628F2 | RS_DOWN |  |
| 0x03DD9998 | LB |  |
| 0xF742C141 | LS_X |  |
| 0xD155CCCB | LS_Y |  |
| 0xBD2044F6 | RS_X |  |
| 0x1AAAE62A | RS_Y |  |
| 0x7E30D44E | LS |  |
| 0x88A0EB6E | RS |  |
| 0x91B52A34 | LS_X |  |
| 0x2732ADE4 | LS_Y |  |
| 0x6C1D0DCA | X | Retry |
| 0x0DFBE25B | X | Start Stunt |
| 0xCBBCB0CB | DPAD_LEFT |  |
| 0x69723D06 | DPAD_RIGHT |  |
| 0x31DD5833 | LS_LEFT |  |
| 0x3F8D1351 | LS_RIGHT |  |
| 0x45302126 | RS_Y |  |
| 0x91B043F1 | RS_X |  |
| 0x56B16645 | LB + LS_LEFT |  |
| 0xE4530F9E | RB + LS_RIGHT |  |
| 0x5909B64B | DPAD_RIGHT |  |
| 0xB67162ED | DPAD_LEFT |  |
| 0xCD8E8A8E | DPAD_RIGHT |  |
| 0x1560354B | DPAD_LEFT |  |
| 0xF88F25BE | Y |  |
| 0xEA083A83 | Y |  |
| 0x3DA2EC10 | DPAD_DOWN | Revive |
| 0x37E37FB3 | DPAD_RIGHT | Die |
| 0x540B2C5C | DPAD_LEFT | Focus |
| 0xF45318FB | RS | Show Info |
| 0x84B63514 | RB | Shoot |
| 0xF3B879F1 | DPAD_UP |  |
| 0x53391C87 | LS_X | Control Spin |
| 0xEFD855C7 | LS_Y | Power |
| 0x00C27653 | RS_X | Aim |
| 0xCF0B92E6 | RS_Y |  |
| 0x52BE9169 | DPAD_RIGHT |  |
| 0x7851FB31 | DPAD_LEFT |  |
| 0x1007C9C5 | X | Catch |
| 0x0A59034E | X | Catch |
| 0xCC3E622D | X |  |
| 0xE66974E6 | X |  |
| 0x79767699 | A |  |
| 0xE7D49E21 | B |  |
| 0xFFD753FB | X |  |
| 0x15147E75 | Y |  |
| 0xFA29AEAF | MENU |  |
| 0x71D60860 | X |  |
| 0xF4D1B1F8 | Y |  |
| 0x841EF93B | X |  |
| 0x11263883 | X |  |
| 0xA9F2F468 | B |  |
| 0x37D1E1CC | LT |  |
| 0x2D184891 |  | Comms |
| 0xB2336A91 | VIEW |  |
| 0x60D39471 | A |  |
| 0x0D1CAC3E | RT |  |
| 0xCE432E49 | LT |  |
| 0xD2C95F49 | A |  |
| 0x7E29E406 | RB |  |
| 0xB3FAEC5A | RB |  |
| 0x28CA46BF | X |  |
| 0x35FE20E3 | DPAD_RIGHT |  |
| 0x6951805B | RB |  |
| 0x3C99CA5C | DPAD_LEFT |  |
| 0x23B3BDBA | DPAD_RIGHT |  |
| 0x1533935D | LT | Paired Dance |
| 0xC1B5A276 | LS |  |
| 0xD4506299 | X |  |
| 0xB4E49505 | LS |  |
| 0xC708394C | RT |  |
| 0xCBCF42DA | X |  |
| 0xE98D7E56 | LB |  |
| 0x702C0B91 | B |  |
| 0xFEC1F0C6 | LT |  |
| 0x760BE640 | RT |  |
| 0x5422A26E | RB |  |
| 0xE0D4B4EC | LB |  |
| 0x4A0A61B0 |  | Vehicle Controls |
| 0x208E9128 | RS |  |
| 0x16746B2C | RT |  |
| 0x296AFCEA | LT |  |
| 0xD08EAF2E | RT |  |
| 0x39112E5D | LB |  |
| 0x13F461BB | LB |  |
| 0x61490738 | X |  |
| 0x1CEC45DA | LT |  |
| 0x17DA4117 | RT |  |
| 0x8EAE0B66 | RS_X / LS_X |  |
| 0xD0D80FBD | RS_Y / LS_Y |  |
| 0x096672B2 | LB |  |
| 0xB2915FE0 | LS_X |  |
| 0x597C337F | LS_Y |  |
| 0x83A3CD53 | DPAD_RIGHT |  |
| 0x72E56985 | A |  |
| 0x378D778F | X |  |
| 0xB3781BBE | Y |  |
| 0x1BC42A84 | B |  |
| 0x4F754720 | LS_Y |  |
| 0xB2F45B72 | LS_X |  |
| 0x0A44DCA3 | LS_Y |  |
| 0x5737D14A | A |  |
| 0xEAFAD9BA | RS_X |  |
| 0xBC588E2D | Y |  |
| 0x4AE7569E | RT |  |
| 0xC3F35F77 | RS_X |  |
| 0xD234FBFA | RS_Y |  |
| 0x7BF44E8B | RB |  |
| 0x1DFC62AF | RT |  |
| 0x038AC8CF | LT |  |
| 0x2401939B | X |  |
| 0xE356F3E4 | Y |  |
| 0x0907DC75 | B |  |
| 0x9B995AE2 | A |  |
| 0xA5EC10D8 | B |  |
| 0xEA422238 | B |  |
| 0x2C66CA1F | B |  |
| 0x3E3510F9 | A |  |
| 0x9352939D | DPAD_UP |  |
| 0xFF9D2E42 | X |  |
| 0x148F6FD6 | LS |  |
| 0xA3C6D24E | X |  |
| 0x532DC05E | DPAD_LEFT |  |
| 0x619669D1 | DPAD_RIGHT |  |
| 0x7043CA3E | RS_LEFT |  |
| 0x2CEB131B | RS_RIGHT |  |
| 0x69CF4B1F | RS_UP |  |
| 0x7E8DB55C | RS_DOWN |  |
| 0xE5840C9C | RS |  |
| 0xCB73EFB9 | DPAD_UP |  |
| 0x57260F88 | DPAD_DOWN |  |
| 0xBC0CA4DA | RS |  |
| 0xB0141808 | A |  |
| 0x1C698089 | DPAD_LEFT |  |
| 0x8E0362ED | DPAD_RIGHT |  |
| 0x5641487B | DPAD_UP |  |
| 0x29502FE5 | DPAD_DOWN |  |
| 0x9D7E7661 | A |  |
| 0xCD5E4FF4 | DPAD_LEFT |  |
| 0xA5904329 | LS_X |  |
| 0x5B52AEAF | LS_Y |  |
| 0x39CE21F8 | RS_X |  |
| 0x4B91C57F | RS_Y |  |
| 0x3117B2C4 | X |  |
| 0x51B5B887 | DPAD_RIGHT |  |
| 0xA09D7E9B | LT |  |
| 0xCBA22A8F | RT |  |
| 0x914437C7 | RS_Y |  |
| 0xD1ACDF77 | RS_X |  |
| 0xAEA8CF77 | LS_Y |  |
| 0x6140AF6C | LS_X |  |
| 0x2A0D44D3 | RS |  |
| 0x04F86F46 | LB |  |
| 0x034F3142 | RB |  |
| 0x663C539B | Y |  |
| 0xB8CF12DE | LB |  |
| 0x46493F28 | RB |  |
| 0x5482C195 | A |  |
| 0x20A15217 | A |  |
| 0x73AE2036 | DPAD_LEFT |  |
| 0xF2B5002A | DPAD_LEFT |  |
| 0x085E9AC1 | X |  |
| 0xED3BB0FF | B |  |
| 0x8CA2E22A | RS_X |  |
| 0xBBA2A415 | RS_Y |  |
| 0x69E6224A | LB |  |
| 0xB81A7688 | LB | Use |
| 0x654E0F5E | LS_DOWN |  |
| 0x23A58864 | Y |  |
| 0x514CDF47 | B | Exit |
| 0x2589EFAA | RT |  |
| 0xC0EF1871 | LT |  |
| 0x1036A436 | DPAD_LEFT |  |
| 0xC870B7ED | DPAD_RIGHT |  |
| 0xDE54E22B | X |  |
| 0xB727B129 | DPAD_LEFT |  |
| 0xE4FBA92E | DPAD_LEFT |  |
| 0x7358E790 | RB |  |
| 0x088CF0EB | LB | Markers |

With no button known either:

`0x2417F471` `0xB354ED77` `0x4CB3BBDF` `0xA7DF1D3F` `0x107EB417` `0x043AA3B7` `0x83BF2F8D` `0xDA1C059E` `0x5DBA410B` `0xF13835FB` `0x24F7989F` `0x744AEDD7` `0xD9961107` `0x93776CAE` `0xFD28D0F4` `0xDB16E702` `0xEFEC8FDE` `0xC8A381C5` `0x1B52E5FD` `0x1AB89562` `0xE0C80020` `0xE7F89C38` `0x16661AD0` `0x253DB87F` `0xEC93548E` `0x9AC130EB` `0xC10E180A` `0xCF4B3484` `0x1661FAB0` `0x96E87BBF` `0x0FF17F1D` `0x398ED257` `0x0B71D439` `0x19CA70EA` `0xE3B30955` `0xBDFF3DEA` `0x2545B0DE` `0xD43D0ECE` `0xEAB68397` `0x675B7CE3` `0xF2BB78BB` `0x4DADD5C3` `0xDD4D5A04` `0x47496305` `0xC231BB0F` `0x64E3D093` `0x685697D7` `0xC1D24F92`
