name 'macca-example-natives'
author 'Macca'
version '1.0.0'
description 'Example: calling the natives of the game from Lua (position, heading, health, time of the game)'

client_scripts {
    'bootstrap/cl_main.lua',
    'modules/**/cl_*.lua',
}
