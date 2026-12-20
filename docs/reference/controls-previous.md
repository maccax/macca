# Controls of the previous game

A script of the previous game names a control by its number: `IsControlJustPressed(0, 38)`. Macca keeps these numbers, from 0 to 360, in `IsControlPressed`,
`IsControlJustPressed`, `IsControlJustReleased`, `IsControlReleased`, their `IsDisabled...` versions, `DisableControlAction`, `EnableControlAction`,
`GetControlNormal` and `GetDisabledControlNormal`. It reads the key or the button below by itself.

- **The key follows its place**: the table names the keys of an American keyboard. On a French one, Q is the key A. In a help text, `~INPUT_COVER~` shows the right one.
- **The last column** says whether the game has a control of the same name. `DisableControlAction` cuts that one in the game too, and the axes are read from it.
- **The buttons of the mouse and of the gamepad** need a launcher that passes them on ([bridge-host](../contracts/bridge-host.md#version-6), version 6).
  `Macca.exe` does not yet: with it, only the keyboard answers.
- **The mouse wheel is not read yet**: a control that only has the wheel never answers.
- A control of the game goes by its name: see [controls.md](controls.md).

| Number | Name | Keyboard and mouse | Controller | In the game |
|---|---|---|---|---|
| 0 | `INPUT_NEXT_CAMERA` | V | View | yes |
| 1 | `INPUT_LOOK_LR` | an axis |  | yes |
| 2 | `INPUT_LOOK_UD` | an axis |  | yes |
| 3 | `INPUT_LOOK_UP_ONLY` | an axis |  | yes |
| 4 | `INPUT_LOOK_DOWN_ONLY` | an axis |  | yes |
| 5 | `INPUT_LOOK_LEFT_ONLY` | an axis |  | yes |
| 6 | `INPUT_LOOK_RIGHT_ONLY` | an axis |  | yes |
| 7 | `INPUT_CINEMATIC_SLOWMO` | L | right stick press | yes |
| 8 | `INPUT_SCRIPTED_FLY_UD` | S |  | yes |
| 9 | `INPUT_SCRIPTED_FLY_LR` | D |  | yes |
| 10 | `INPUT_SCRIPTED_FLY_ZUP` | Page Up | LT | yes |
| 11 | `INPUT_SCRIPTED_FLY_ZDOWN` | Page Down | RT | yes |
| 12 | `INPUT_WEAPON_WHEEL_UD` | an axis |  |  |
| 13 | `INPUT_WEAPON_WHEEL_LR` | an axis |  |  |
| 14 | `INPUT_WEAPON_WHEEL_NEXT` | wheel down | D-pad right |  |
| 15 | `INPUT_WEAPON_WHEEL_PREV` | wheel up | D-pad left |  |
| 16 | `INPUT_SELECT_NEXT_WEAPON` | wheel down |  | yes |
| 17 | `INPUT_SELECT_PREV_WEAPON` | wheel up |  | yes |
| 18 | `INPUT_SKIP_CUTSCENE` | Enter, left mouse button, Space | A | yes |
| 19 | `INPUT_CHARACTER_WHEEL` | left Alt | D-pad down | yes |
| 20 | `INPUT_MULTIPLAYER_INFO` | Z | D-pad down | yes |
| 21 | `INPUT_SPRINT` | left Shift | A | yes |
| 22 | `INPUT_JUMP` | Space | X | yes |
| 23 | `INPUT_ENTER` | F | Y | yes |
| 24 | `INPUT_ATTACK` | left mouse button | RT | yes |
| 25 | `INPUT_AIM` | right mouse button | LT | yes |
| 26 | `INPUT_LOOK_BEHIND` | C | right stick press | yes |
| 27 | `INPUT_PHONE` | up arrow, middle mouse button | D-pad up | yes |
| 28 | `INPUT_SPECIAL_ABILITY` |  | left stick press | yes |
| 29 | `INPUT_SPECIAL_ABILITY_SECONDARY` | B | right stick press |  |
| 30 | `INPUT_MOVE_LR` | D |  | yes |
| 31 | `INPUT_MOVE_UD` | S |  | yes |
| 32 | `INPUT_MOVE_UP_ONLY` | W |  | yes |
| 33 | `INPUT_MOVE_DOWN_ONLY` | S |  | yes |
| 34 | `INPUT_MOVE_LEFT_ONLY` | A |  | yes |
| 35 | `INPUT_MOVE_RIGHT_ONLY` | D |  | yes |
| 36 | `INPUT_DUCK` | left Ctrl | left stick press | yes |
| 37 | `INPUT_SELECT_WEAPON` | Tab | LB |  |
| 38 | `INPUT_PICKUP` | E | LB | yes |
| 39 | `INPUT_SNIPER_ZOOM` | [ |  | yes |
| 40 | `INPUT_SNIPER_ZOOM_IN_ONLY` | ] |  | yes |
| 41 | `INPUT_SNIPER_ZOOM_OUT_ONLY` | [ |  | yes |
| 42 | `INPUT_SNIPER_ZOOM_IN_SECONDARY` | ] | D-pad up | yes |
| 43 | `INPUT_SNIPER_ZOOM_OUT_SECONDARY` | [ | D-pad down | yes |
| 44 | `INPUT_COVER` | Q | RB | yes |
| 45 | `INPUT_RELOAD` | R | B | yes |
| 46 | `INPUT_TALK` | E | D-pad right | yes |
| 47 | `INPUT_DETONATE` | G | D-pad left | yes |
| 48 | `INPUT_HUD_SPECIAL` | Z | D-pad down | yes |
| 49 | `INPUT_ARREST` | F | Y | yes |
| 50 | `INPUT_ACCURATE_AIM` | wheel down | right stick press | yes |
| 51 | `INPUT_CONTEXT` | E | D-pad right | yes |
| 52 | `INPUT_CONTEXT_SECONDARY` | Q | D-pad left | yes |
| 53 | `INPUT_WEAPON_SPECIAL` |  | Y | yes |
| 54 | `INPUT_WEAPON_SPECIAL_TWO` | E | D-pad right | yes |
| 55 | `INPUT_DIVE` | Space | RB | yes |
| 56 | `INPUT_DROP_WEAPON` | F9 | Y | yes |
| 57 | `INPUT_DROP_AMMO` | F10 | B | yes |
| 58 | `INPUT_THROW_GRENADE` | G | D-pad left |  |
| 59 | `INPUT_VEH_MOVE_LR` | D |  | yes |
| 60 | `INPUT_VEH_MOVE_UD` | left Ctrl |  | yes |
| 61 | `INPUT_VEH_MOVE_UP_ONLY` | left Shift |  | yes |
| 62 | `INPUT_VEH_MOVE_DOWN_ONLY` | left Ctrl |  | yes |
| 63 | `INPUT_VEH_MOVE_LEFT_ONLY` | A |  | yes |
| 64 | `INPUT_VEH_MOVE_RIGHT_ONLY` | D |  | yes |
| 65 | `INPUT_VEH_SPECIAL` |  |  |  |
| 66 | `INPUT_VEH_GUN_LR` | an axis |  | yes |
| 67 | `INPUT_VEH_GUN_UD` | an axis |  | yes |
| 68 | `INPUT_VEH_AIM` | right mouse button | LB | yes |
| 69 | `INPUT_VEH_ATTACK` | left mouse button | RB | yes |
| 70 | `INPUT_VEH_ATTACK2` | right mouse button | A |  |
| 71 | `INPUT_VEH_ACCELERATE` | W | RT | yes |
| 72 | `INPUT_VEH_BRAKE` | S | LT | yes |
| 73 | `INPUT_VEH_DUCK` | X | A | yes |
| 74 | `INPUT_VEH_HEADLIGHT` | H | D-pad right | yes |
| 75 | `INPUT_VEH_EXIT` | F | Y | yes |
| 76 | `INPUT_VEH_HANDBRAKE` | Space | RB | yes |
| 77 | `INPUT_VEH_HOTWIRE_LEFT` | W | LT |  |
| 78 | `INPUT_VEH_HOTWIRE_RIGHT` | S | RT |  |
| 79 | `INPUT_VEH_LOOK_BEHIND` | C | right stick press |  |
| 80 | `INPUT_VEH_CIN_CAM` | R | B |  |
| 81 | `INPUT_VEH_NEXT_RADIO` | . |  | yes |
| 82 | `INPUT_VEH_PREV_RADIO` | , |  | yes |
| 83 | `INPUT_VEH_NEXT_RADIO_TRACK` | = |  | yes |
| 84 | `INPUT_VEH_PREV_RADIO_TRACK` | - |  | yes |
| 85 | `INPUT_VEH_RADIO_WHEEL` | Q | D-pad left |  |
| 86 | `INPUT_VEH_HORN` | E | left stick press | yes |
| 87 | `INPUT_VEH_FLY_THROTTLE_UP` | W | RT | yes |
| 88 | `INPUT_VEH_FLY_THROTTLE_DOWN` | S | LT | yes |
| 89 | `INPUT_VEH_FLY_YAW_LEFT` | A | LB | yes |
| 90 | `INPUT_VEH_FLY_YAW_RIGHT` | D | RB | yes |
| 91 | `INPUT_VEH_PASSENGER_AIM` | right mouse button | LT | yes |
| 92 | `INPUT_VEH_PASSENGER_ATTACK` | left mouse button | RT | yes |
| 93 | `INPUT_VEH_SPECIAL_ABILITY_FRANKLIN` |  | right stick press |  |
| 94 | `INPUT_VEH_STUNT_UD` |  |  | yes |
| 95 | `INPUT_VEH_CINEMATIC_UD` | an axis |  |  |
| 96 | `INPUT_VEH_CINEMATIC_UP_ONLY` | numpad -, wheel up |  |  |
| 97 | `INPUT_VEH_CINEMATIC_DOWN_ONLY` | numpad +, wheel down |  |  |
| 98 | `INPUT_VEH_CINEMATIC_LR` | an axis |  |  |
| 99 | `INPUT_VEH_SELECT_NEXT_WEAPON` | wheel up | X | yes |
| 100 | `INPUT_VEH_SELECT_PREV_WEAPON` | [ |  | yes |
| 101 | `INPUT_VEH_ROOF` | H | D-pad right | yes |
| 102 | `INPUT_VEH_JUMP` | Space | RB | yes |
| 103 | `INPUT_VEH_GRAPPLING_HOOK` | E | D-pad right | yes |
| 104 | `INPUT_VEH_SHUFFLE` | H | D-pad right | yes |
| 105 | `INPUT_VEH_DROP_PROJECTILE` | X | A | yes |
| 106 | `INPUT_VEH_MOUSE_CONTROL_OVERRIDE` | left mouse button |  | yes |
| 107 | `INPUT_VEH_FLY_ROLL_LR` | numpad 6 |  | yes |
| 108 | `INPUT_VEH_FLY_ROLL_LEFT_ONLY` | numpad 4 |  | yes |
| 109 | `INPUT_VEH_FLY_ROLL_RIGHT_ONLY` | numpad 6 |  | yes |
| 110 | `INPUT_VEH_FLY_PITCH_UD` | numpad 5 |  | yes |
| 111 | `INPUT_VEH_FLY_PITCH_UP_ONLY` | numpad 8 |  | yes |
| 112 | `INPUT_VEH_FLY_PITCH_DOWN_ONLY` | numpad 5 |  | yes |
| 113 | `INPUT_VEH_FLY_UNDERCARRIAGE` | G | left stick press |  |
| 114 | `INPUT_VEH_FLY_ATTACK` | right mouse button | A | yes |
| 115 | `INPUT_VEH_FLY_SELECT_NEXT_WEAPON` | wheel up | D-pad left | yes |
| 116 | `INPUT_VEH_FLY_SELECT_PREV_WEAPON` | [ |  | yes |
| 117 | `INPUT_VEH_FLY_SELECT_TARGET_LEFT` | numpad 7 | LB | yes |
| 118 | `INPUT_VEH_FLY_SELECT_TARGET_RIGHT` | numpad 9 | RB | yes |
| 119 | `INPUT_VEH_FLY_VERTICAL_FLIGHT_MODE` | E | D-pad right | yes |
| 120 | `INPUT_VEH_FLY_DUCK` | X | A |  |
| 121 | `INPUT_VEH_FLY_ATTACK_CAMERA` | Insert | right stick press | yes |
| 122 | `INPUT_VEH_FLY_MOUSE_CONTROL_OVERRIDE` | left mouse button |  | yes |
| 123 | `INPUT_VEH_SUB_TURN_LR` | numpad 6 |  | yes |
| 124 | `INPUT_VEH_SUB_TURN_LEFT_ONLY` | numpad 4 |  | yes |
| 125 | `INPUT_VEH_SUB_TURN_RIGHT_ONLY` | numpad 6 |  | yes |
| 126 | `INPUT_VEH_SUB_PITCH_UD` | numpad 5 |  | yes |
| 127 | `INPUT_VEH_SUB_PITCH_UP_ONLY` | numpad 8 |  | yes |
| 128 | `INPUT_VEH_SUB_PITCH_DOWN_ONLY` | numpad 5 |  | yes |
| 129 | `INPUT_VEH_SUB_THROTTLE_UP` | W | RT | yes |
| 130 | `INPUT_VEH_SUB_THROTTLE_DOWN` | S | LT | yes |
| 131 | `INPUT_VEH_SUB_ASCEND` | left Shift | X | yes |
| 132 | `INPUT_VEH_SUB_DESCEND` | left Ctrl | A | yes |
| 133 | `INPUT_VEH_SUB_TURN_HARD_LEFT` | A | LB | yes |
| 134 | `INPUT_VEH_SUB_TURN_HARD_RIGHT` | D | RB | yes |
| 135 | `INPUT_VEH_SUB_MOUSE_CONTROL_OVERRIDE` | left mouse button |  | yes |
| 136 | `INPUT_VEH_PUSHBIKE_PEDAL` | W | A | yes |
| 137 | `INPUT_VEH_PUSHBIKE_SPRINT` | Caps Lock | A | yes |
| 138 | `INPUT_VEH_PUSHBIKE_FRONT_BRAKE` | Q | LT | yes |
| 139 | `INPUT_VEH_PUSHBIKE_REAR_BRAKE` | S | RT | yes |
| 140 | `INPUT_MELEE_ATTACK_LIGHT` | R | B | yes |
| 141 | `INPUT_MELEE_ATTACK_HEAVY` | Q | A | yes |
| 142 | `INPUT_MELEE_ATTACK_ALTERNATE` | left mouse button | RT |  |
| 143 | `INPUT_MELEE_BLOCK` | Space | X | yes |
| 144 | `INPUT_PARACHUTE_DEPLOY` | F, left mouse button | Y | yes |
| 145 | `INPUT_PARACHUTE_DETACH` | F | Y | yes |
| 146 | `INPUT_PARACHUTE_TURN_LR` | D |  | yes |
| 147 | `INPUT_PARACHUTE_TURN_LEFT_ONLY` | A |  | yes |
| 148 | `INPUT_PARACHUTE_TURN_RIGHT_ONLY` | D |  | yes |
| 149 | `INPUT_PARACHUTE_PITCH_UD` | S |  | yes |
| 150 | `INPUT_PARACHUTE_PITCH_UP_ONLY` | W |  | yes |
| 151 | `INPUT_PARACHUTE_PITCH_DOWN_ONLY` | S |  | yes |
| 152 | `INPUT_PARACHUTE_BRAKE_LEFT` | Q | LB | yes |
| 153 | `INPUT_PARACHUTE_BRAKE_RIGHT` | E | RB | yes |
| 154 | `INPUT_PARACHUTE_SMOKE` | X | A | yes |
| 155 | `INPUT_PARACHUTE_PRECISION_LANDING` | left Shift |  | yes |
| 156 | `INPUT_MAP` | M |  | yes |
| 157 | `INPUT_SELECT_WEAPON_UNARMED` | 1 |  | yes |
| 158 | `INPUT_SELECT_WEAPON_MELEE` | 2 |  | yes |
| 159 | `INPUT_SELECT_WEAPON_HANDGUN` | 6 |  | yes |
| 160 | `INPUT_SELECT_WEAPON_SHOTGUN` | 3 |  | yes |
| 161 | `INPUT_SELECT_WEAPON_SMG` | 7 |  | yes |
| 162 | `INPUT_SELECT_WEAPON_AUTO_RIFLE` | 8 |  | yes |
| 163 | `INPUT_SELECT_WEAPON_SNIPER` | 9 |  | yes |
| 164 | `INPUT_SELECT_WEAPON_HEAVY` | 4 |  | yes |
| 165 | `INPUT_SELECT_WEAPON_SPECIAL` | 5 |  | yes |
| 166 | `INPUT_SELECT_CHARACTER_MICHAEL` | F5 |  |  |
| 167 | `INPUT_SELECT_CHARACTER_FRANKLIN` | F6 |  |  |
| 168 | `INPUT_SELECT_CHARACTER_TREVOR` | F7 |  |  |
| 169 | `INPUT_SELECT_CHARACTER_MULTIPLAYER` | F8 |  |  |
| 170 | `INPUT_SAVE_REPLAY_CLIP` | F3 | B | yes |
| 171 | `INPUT_SPECIAL_ABILITY_PC` | Caps Lock |  | yes |
| 172 | `INPUT_CELLPHONE_UP` | up arrow | D-pad up |  |
| 173 | `INPUT_CELLPHONE_DOWN` | down arrow | D-pad down |  |
| 174 | `INPUT_CELLPHONE_LEFT` | left arrow | D-pad left |  |
| 175 | `INPUT_CELLPHONE_RIGHT` | right arrow | D-pad right |  |
| 176 | `INPUT_CELLPHONE_SELECT` | Enter, left mouse button | A |  |
| 177 | `INPUT_CELLPHONE_CANCEL` | Backspace, Esc, right mouse button | B | yes |
| 178 | `INPUT_CELLPHONE_OPTION` | Delete | Y |  |
| 179 | `INPUT_CELLPHONE_EXTRA_OPTION` | Space | X |  |
| 180 | `INPUT_CELLPHONE_SCROLL_FORWARD` | wheel down |  |  |
| 181 | `INPUT_CELLPHONE_SCROLL_BACKWARD` | wheel up |  |  |
| 182 | `INPUT_CELLPHONE_CAMERA_FOCUS_LOCK` | L | RT |  |
| 183 | `INPUT_CELLPHONE_CAMERA_GRID` | G | RB |  |
| 184 | `INPUT_CELLPHONE_CAMERA_SELFIE` | E | right stick press |  |
| 185 | `INPUT_CELLPHONE_CAMERA_DOF` | F | LB |  |
| 186 | `INPUT_CELLPHONE_CAMERA_EXPRESSION` | X | left stick press |  |
| 187 | `INPUT_FRONTEND_DOWN` | down arrow | D-pad down | yes |
| 188 | `INPUT_FRONTEND_UP` | up arrow | D-pad up | yes |
| 189 | `INPUT_FRONTEND_LEFT` | left arrow | D-pad left | yes |
| 190 | `INPUT_FRONTEND_RIGHT` | right arrow | D-pad right | yes |
| 191 | `INPUT_FRONTEND_RDOWN` | Enter | A | yes |
| 192 | `INPUT_FRONTEND_RUP` | Tab | Y | yes |
| 193 | `INPUT_FRONTEND_RLEFT` | Space | X | yes |
| 194 | `INPUT_FRONTEND_RRIGHT` | Backspace | B | yes |
| 195 | `INPUT_FRONTEND_AXIS_X` | D |  | yes |
| 196 | `INPUT_FRONTEND_AXIS_Y` | S |  | yes |
| 197 | `INPUT_FRONTEND_RIGHT_AXIS_X` | ] |  | yes |
| 198 | `INPUT_FRONTEND_RIGHT_AXIS_Y` | wheel down |  | yes |
| 199 | `INPUT_FRONTEND_PAUSE` | P | Menu | yes |
| 200 | `INPUT_FRONTEND_PAUSE_ALTERNATE` | Esc |  | yes |
| 201 | `INPUT_FRONTEND_ACCEPT` | Enter | A | yes |
| 202 | `INPUT_FRONTEND_CANCEL` | Backspace, Esc | B | yes |
| 203 | `INPUT_FRONTEND_X` | Space | X | yes |
| 204 | `INPUT_FRONTEND_Y` | Tab | Y | yes |
| 205 | `INPUT_FRONTEND_LB` | Q | LB | yes |
| 206 | `INPUT_FRONTEND_RB` | E | RB | yes |
| 207 | `INPUT_FRONTEND_LT` | Page Down | LT | yes |
| 208 | `INPUT_FRONTEND_RT` | Page Up | RT | yes |
| 209 | `INPUT_FRONTEND_LS` | left Shift | left stick press | yes |
| 210 | `INPUT_FRONTEND_RS` | left Ctrl | right stick press | yes |
| 211 | `INPUT_FRONTEND_LEADERBOARD` | Tab | RB | yes |
| 212 | `INPUT_FRONTEND_SOCIAL_CLUB` | Home | View | yes |
| 213 | `INPUT_FRONTEND_SOCIAL_CLUB_SECONDARY` | Home | RB | yes |
| 214 | `INPUT_FRONTEND_DELETE` | Delete | X | yes |
| 215 | `INPUT_FRONTEND_ENDSCREEN_ACCEPT` | Enter | A | yes |
| 216 | `INPUT_FRONTEND_ENDSCREEN_EXPAND` | Space | X | yes |
| 217 | `INPUT_FRONTEND_SELECT` | Caps Lock | View | yes |
| 218 | `INPUT_SCRIPT_LEFT_AXIS_X` | D |  | yes |
| 219 | `INPUT_SCRIPT_LEFT_AXIS_Y` | S |  | yes |
| 220 | `INPUT_SCRIPT_RIGHT_AXIS_X` | an axis |  | yes |
| 221 | `INPUT_SCRIPT_RIGHT_AXIS_Y` | an axis |  | yes |
| 222 | `INPUT_SCRIPT_RUP` | right mouse button | Y | yes |
| 223 | `INPUT_SCRIPT_RDOWN` | left mouse button | A | yes |
| 224 | `INPUT_SCRIPT_RLEFT` | left Ctrl | X | yes |
| 225 | `INPUT_SCRIPT_RRIGHT` | right mouse button | B | yes |
| 226 | `INPUT_SCRIPT_LB` |  | LB | yes |
| 227 | `INPUT_SCRIPT_RB` |  | RB | yes |
| 228 | `INPUT_SCRIPT_LT` |  | LT | yes |
| 229 | `INPUT_SCRIPT_RT` | left mouse button | RT | yes |
| 230 | `INPUT_SCRIPT_LS` |  | left stick press | yes |
| 231 | `INPUT_SCRIPT_RS` |  | right stick press | yes |
| 232 | `INPUT_SCRIPT_PAD_UP` | W | D-pad up | yes |
| 233 | `INPUT_SCRIPT_PAD_DOWN` | S | D-pad down | yes |
| 234 | `INPUT_SCRIPT_PAD_LEFT` | A | D-pad left | yes |
| 235 | `INPUT_SCRIPT_PAD_RIGHT` | D | D-pad right | yes |
| 236 | `INPUT_SCRIPT_SELECT` | V | View | yes |
| 237 | `INPUT_CURSOR_ACCEPT` | left mouse button |  | yes |
| 238 | `INPUT_CURSOR_CANCEL` | right mouse button |  | yes |
| 239 | `INPUT_CURSOR_X` | an axis |  | yes |
| 240 | `INPUT_CURSOR_Y` | an axis |  | yes |
| 241 | `INPUT_CURSOR_SCROLL_UP` | wheel up |  | yes |
| 242 | `INPUT_CURSOR_SCROLL_DOWN` | wheel down |  | yes |
| 243 | `INPUT_ENTER_CHEAT_CODE` | ` |  | yes |
| 244 | `INPUT_INTERACTION_MENU` | M | View |  |
| 245 | `INPUT_MP_TEXT_CHAT_ALL` | T |  | yes |
| 246 | `INPUT_MP_TEXT_CHAT_TEAM` | Y |  | yes |
| 247 | `INPUT_MP_TEXT_CHAT_FRIENDS` |  |  | yes |
| 248 | `INPUT_MP_TEXT_CHAT_CREW` |  |  | yes |
| 249 | `INPUT_PUSH_TO_TALK` | N |  | yes |
| 250 | `INPUT_CREATOR_LS` | R | left stick press |  |
| 251 | `INPUT_CREATOR_RS` | F | right stick press |  |
| 252 | `INPUT_CREATOR_LT` | X | LT |  |
| 253 | `INPUT_CREATOR_RT` | C | RT |  |
| 254 | `INPUT_CREATOR_MENU_TOGGLE` | left Shift |  |  |
| 255 | `INPUT_CREATOR_ACCEPT` | Space | A |  |
| 256 | `INPUT_CREATOR_DELETE` | Delete | X |  |
| 257 | `INPUT_ATTACK2` | left mouse button | RT |  |
| 258 | `INPUT_RAPPEL_JUMP` |  | A |  |
| 259 | `INPUT_RAPPEL_LONG_JUMP` |  | X |  |
| 260 | `INPUT_RAPPEL_SMASH_WINDOW` |  | RT |  |
| 261 | `INPUT_PREV_WEAPON` | wheel up | D-pad left | yes |
| 262 | `INPUT_NEXT_WEAPON` | wheel down | D-pad right | yes |
| 263 | `INPUT_MELEE_ATTACK1` | R | B |  |
| 264 | `INPUT_MELEE_ATTACK2` | Q | A |  |
| 265 | `INPUT_WHISTLE` |  |  |  |
| 266 | `INPUT_MOVE_LEFT` | A |  |  |
| 267 | `INPUT_MOVE_RIGHT` | D |  |  |
| 268 | `INPUT_MOVE_UP` | W |  |  |
| 269 | `INPUT_MOVE_DOWN` | S |  |  |
| 270 | `INPUT_LOOK_LEFT` | an axis |  |  |
| 271 | `INPUT_LOOK_RIGHT` | an axis |  |  |
| 272 | `INPUT_LOOK_UP` | an axis |  |  |
| 273 | `INPUT_LOOK_DOWN` | an axis |  |  |
| 274 | `INPUT_SNIPER_ZOOM_IN` | ] |  | yes |
| 275 | `INPUT_SNIPER_ZOOM_OUT` | [ |  | yes |
| 276 | `INPUT_SNIPER_ZOOM_IN_ALTERNATE` | ] |  | yes |
| 277 | `INPUT_SNIPER_ZOOM_OUT_ALTERNATE` | [ |  | yes |
| 278 | `INPUT_VEH_MOVE_LEFT` | A |  |  |
| 279 | `INPUT_VEH_MOVE_RIGHT` | D |  |  |
| 280 | `INPUT_VEH_MOVE_UP` | left Shift |  |  |
| 281 | `INPUT_VEH_MOVE_DOWN` | left Ctrl |  |  |
| 282 | `INPUT_VEH_GUN_LEFT` | an axis |  |  |
| 283 | `INPUT_VEH_GUN_RIGHT` | an axis |  |  |
| 284 | `INPUT_VEH_GUN_UP` | an axis |  |  |
| 285 | `INPUT_VEH_GUN_DOWN` | an axis |  |  |
| 286 | `INPUT_VEH_LOOK_LEFT` | an axis |  |  |
| 287 | `INPUT_VEH_LOOK_RIGHT` | an axis |  |  |
| 288 | `INPUT_REPLAY_START_STOP_RECORDING` | F1 | A | yes |
| 289 | `INPUT_REPLAY_START_STOP_RECORDING_SECONDARY` | F2 | X | yes |
| 290 | `INPUT_SCALED_LOOK_LR` | an axis |  |  |
| 291 | `INPUT_SCALED_LOOK_UD` | an axis |  |  |
| 292 | `INPUT_SCALED_LOOK_UP_ONLY` | an axis |  |  |
| 293 | `INPUT_SCALED_LOOK_DOWN_ONLY` | an axis |  |  |
| 294 | `INPUT_SCALED_LOOK_LEFT_ONLY` | an axis |  |  |
| 295 | `INPUT_SCALED_LOOK_RIGHT_ONLY` | an axis |  |  |
| 296 | `INPUT_REPLAY_MARKER_DELETE` | Delete | X | yes |
| 297 | `INPUT_REPLAY_CLIP_DELETE` | Delete | Y | yes |
| 298 | `INPUT_REPLAY_PAUSE` | Space | A | yes |
| 299 | `INPUT_REPLAY_REWIND` | down arrow | LB | yes |
| 300 | `INPUT_REPLAY_FFWD` | up arrow | RB | yes |
| 301 | `INPUT_REPLAY_NEWMARKER` | M | A | yes |
| 302 | `INPUT_REPLAY_RECORD` | S |  | yes |
| 303 | `INPUT_REPLAY_SCREENSHOT` | U | D-pad up | yes |
| 304 | `INPUT_REPLAY_HIDEHUD` | H | right stick press | yes |
| 305 | `INPUT_REPLAY_STARTPOINT` | B |  | yes |
| 306 | `INPUT_REPLAY_ENDPOINT` | N |  | yes |
| 307 | `INPUT_REPLAY_ADVANCE` | right arrow | D-pad right | yes |
| 308 | `INPUT_REPLAY_BACK` | left arrow | D-pad left | yes |
| 309 | `INPUT_REPLAY_TOOLS` | T | D-pad down | yes |
| 310 | `INPUT_REPLAY_RESTART` | R | View | yes |
| 311 | `INPUT_REPLAY_SHOWHOTKEY` | K | D-pad down | yes |
| 312 | `INPUT_REPLAY_CYCLEMARKERLEFT` | [ | D-pad left | yes |
| 313 | `INPUT_REPLAY_CYCLEMARKERRIGHT` | ] | D-pad right | yes |
| 314 | `INPUT_REPLAY_FOVINCREASE` | numpad + | RB | yes |
| 315 | `INPUT_REPLAY_FOVDECREASE` | numpad - | LB | yes |
| 316 | `INPUT_REPLAY_CAMERAUP` | Page Up |  | yes |
| 317 | `INPUT_REPLAY_CAMERADOWN` | Page Down |  | yes |
| 318 | `INPUT_REPLAY_SAVE` | F5 | Menu | yes |
| 319 | `INPUT_REPLAY_TOGGLETIME` | C |  | yes |
| 320 | `INPUT_REPLAY_TOGGLETIPS` | V |  | yes |
| 321 | `INPUT_REPLAY_PREVIEW` | Space |  | yes |
| 322 | `INPUT_REPLAY_TOGGLE_TIMELINE` | Esc |  | yes |
| 323 | `INPUT_REPLAY_TIMELINE_PICKUP_CLIP` | X |  | yes |
| 324 | `INPUT_REPLAY_TIMELINE_DUPLICATE_CLIP` | C |  | yes |
| 325 | `INPUT_REPLAY_TIMELINE_PLACE_CLIP` | V |  | yes |
| 326 | `INPUT_REPLAY_CTRL` | left Ctrl |  | yes |
| 327 | `INPUT_REPLAY_TIMELINE_SAVE` | F5 |  | yes |
| 328 | `INPUT_REPLAY_PREVIEW_AUDIO` | Space | A | yes |
| 329 | `INPUT_VEH_DRIVE_LOOK` | left mouse button |  | yes |
| 330 | `INPUT_VEH_DRIVE_LOOK2` | right mouse button |  | yes |
| 331 | `INPUT_VEH_FLY_ATTACK2` | right mouse button | A |  |
| 332 | `INPUT_RADIO_WHEEL_UD` | an axis |  |  |
| 333 | `INPUT_RADIO_WHEEL_LR` | an axis |  |  |
| 334 | `INPUT_VEH_SLOWMO_UD` | wheel down |  | yes |
| 335 | `INPUT_VEH_SLOWMO_UP_ONLY` | wheel up |  | yes |
| 336 | `INPUT_VEH_SLOWMO_DOWN_ONLY` | wheel down |  | yes |
| 337 | `INPUT_VEH_HYDRAULICS_CONTROL_TOGGLE` | X | A |  |
| 338 | `INPUT_VEH_HYDRAULICS_CONTROL_LEFT` | A |  |  |
| 339 | `INPUT_VEH_HYDRAULICS_CONTROL_RIGHT` | D |  |  |
| 340 | `INPUT_VEH_HYDRAULICS_CONTROL_UP` | left Shift |  |  |
| 341 | `INPUT_VEH_HYDRAULICS_CONTROL_DOWN` | left Ctrl |  |  |
| 342 | `INPUT_VEH_HYDRAULICS_CONTROL_LR` | D |  |  |
| 343 | `INPUT_VEH_HYDRAULICS_CONTROL_UD` | left Ctrl |  |  |
| 344 | `INPUT_SWITCH_VISOR` | F11 | D-pad right |  |
| 345 | `INPUT_VEH_MELEE_HOLD` | X | A |  |
| 346 | `INPUT_VEH_MELEE_LEFT` | left mouse button | LB |  |
| 347 | `INPUT_VEH_MELEE_RIGHT` | right mouse button | RB |  |
| 348 | `INPUT_MAP_POI` | middle mouse button | Y | yes |
| 349 | `INPUT_REPLAY_SNAPMATIC_PHOTO` | Tab | X |  |
| 350 | `INPUT_VEH_CAR_JUMP` | E | left stick press |  |
| 351 | `INPUT_VEH_ROCKET_BOOST` | E | left stick press |  |
| 352 | `INPUT_VEH_FLY_BOOST` | left Shift | left stick press |  |
| 353 | `INPUT_VEH_PARACHUTE` | Space | A |  |
| 354 | `INPUT_VEH_BIKE_WINGS` | X | A |  |
| 355 | `INPUT_VEH_FLY_BOMB_BAY` | E | D-pad right |  |
| 356 | `INPUT_VEH_FLY_COUNTER` | E | D-pad left |  |
| 357 | `INPUT_VEH_TRANSFORM` | X | A |  |
| 358 | `INPUT_QUAD_LOCO_REVERSE` |  | RB |  |
| 359 | `INPUT_RESPAWN_FASTER` |  |  |  |
| 360 | `INPUT_HUDMARKER_SELECT` |  |  |  |
