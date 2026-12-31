fn remote_skins(game: &mut Game<'_>) {
    let host = ::horizon_skin_host::current_host();
    let Some(r) = game.remote.as_mut() else {
        return;
    };
    for (&uuid, tab) in &r.tab_players {
        let Some(resolved) = ::horizon_skin_host::cache::poll_remote_skin(host, &tab.name) else {
            continue; // todavia cargando, o no tiene skin en este proveedor
        };
        // ya tiene esta misma skin: no repetir ni llenar el log
        if r.skin_textures
            .get(&uuid)
            .is_some_and(|s| s.textures.skin.as_deref() == Some(resolved.skin_url.as_str()))
        {
            continue;
        }
        eprintln!(
            "[skin_host] applied {} ({:?}): {}",
            tab.name, host, resolved.skin_url
        );
        let mut tex = ::horizon_client::skins::Textures::default();
        tex.skin = Some(resolved.skin_url);
        tex.slim = resolved.is_slim;
        // Horizon muestra la skin default a otros jugadores si no va como firmada
        tex.signed = true;
        r.skin_textures.insert(
            uuid,
            super::StoredTextures {
                textures: tex,
                property: None,
                verified: true,
            },
        );
    }
}
