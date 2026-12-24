name 'macca-world'
author 'Macca'
version '1.0.0'
description "The shared world: the time, the weather and the police, the same for every player; how many people and cars (population_*Density)"

shared_scripts {
    'bootstrap/sh_main.lua',
    'locales/*.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}

server_scripts {
    'bootstrap/sv_main.lua',
    'modules/**/sv_*.lua',
}
