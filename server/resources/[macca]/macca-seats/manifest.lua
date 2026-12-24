name 'macca-seats'
author 'Macca'
version '1.0.0'
description "Change seats in a vehicle with the number keys: 1 at the wheel, 2 next to it, 3 and more in the back"

shared_scripts {
    'bootstrap/sh_main.lua',
    'locales/*.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
