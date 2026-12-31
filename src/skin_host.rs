use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use std::{error::Error, sync::Arc, time::Duration};

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkinHost {
    Mojang,
    ElyBy,
    TLauncher,
}

#[derive(Debug, Clone)]
pub struct ResolvedSkin {
    pub skin_url: String,
    pub is_slim: bool,
}

#[derive(Deserialize)]
struct ProfileLookup {
    id: String,
}

#[derive(Deserialize)]
struct SessionProfile {
    properties: Vec<SessionProperty>,
}

#[derive(Deserialize)]
struct SessionProperty {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct Base64Payload {
    textures: Textures,
}

#[derive(Deserialize)]
struct Textures {
    #[serde(rename = "SKIN")]
    skin: Option<Texture>,
}

#[derive(Deserialize)]
struct Texture {
    url: String,
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Metadata {
    model: Option<String>,
}

pub fn agent() -> ureq::Agent {
    let tls = Arc::new(
        native_tls::TlsConnector::new().expect("Failed to initialize native TLS connector"),
    );
    ureq::AgentBuilder::new()
        .user_agent("HorizonSkinHost/0.3.5")
        .timeout(Duration::from_secs(15))
        .tls_connector(tls)
        .build()
}

fn skin_of(textures: Textures) -> Result<ResolvedSkin> {
    let skin = textures.skin.ok_or("this player has no skin")?;
    let is_slim = skin.metadata.and_then(|m| m.model).as_deref() == Some("slim");
    Ok(ResolvedSkin {
        skin_url: skin.url,
        is_slim,
    })
}

pub fn resolve(agent: &ureq::Agent, host: SkinHost, name: &str) -> Result<ResolvedSkin> {
    let result = lookup_skin(agent, host, name);
    match &result {
        Ok(skin) => eprintln!("[skin_host] found {name} ({host:?}): {}", skin.skin_url),
        Err(error) => eprintln!("[skin_host] not found {name} ({host:?}): {error}"),
    }
    result
}

fn lookup_skin(agent: &ureq::Agent, host: SkinHost, name: &str) -> Result<ResolvedSkin> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err("invalid player name".into());
    }
    match host {
        SkinHost::TLauncher => {
            let url = format!("https://auth.tlauncher.org/skin/profile/texture/login/{name}");
            skin_of(agent.get(&url).call()?.into_json()?)
        }
        SkinHost::Mojang => resolve_two_step(
            agent,
            &format!("https://api.minecraftservices.com/minecraft/profile/lookup/name/{name}"),
            "https://sessionserver.mojang.com/session/minecraft/profile",
        ),
        SkinHost::ElyBy => resolve_two_step(
            agent,
            &format!("https://authserver.ely.by/api/users/profiles/minecraft/{name}"),
            "https://authserver.ely.by/session/profile",
        ),
    }
}

fn resolve_two_step(
    agent: &ureq::Agent,
    lookup_url: &str,
    session_base: &str,
) -> Result<ResolvedSkin> {
    let lookup: ProfileLookup = agent.get(lookup_url).call()?.into_json()?;
    let session_url = format!("{session_base}/{}", lookup.id);
    let profile: SessionProfile = agent.get(&session_url).call()?.into_json()?;
    let property = profile
        .properties
        .iter()
        .find(|p| p.name == "textures")
        .ok_or("profile has no textures")?;
    let payload: Base64Payload = serde_json::from_slice(&STANDARD.decode(&property.value)?)?;
    skin_of(payload.textures)
}
