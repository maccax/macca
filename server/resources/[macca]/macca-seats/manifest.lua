
name 'macca-seats'
author 'Macca'
version '1.0.0'
description "Changer de place dans un véhicule par les touches des chiffres : 1 le volant, 2 à côté, 3 et plus derrière"

shared_scripts {
    'bootstrap/sh_main.lua',
    'locales/*.lua',
}

client_scripts {
    'modules/**/cl_*.lua',
}
