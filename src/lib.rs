pub mod cache;
pub mod skin_host;

use cache::{SkinCache, SkinState};
use mod_api::{
    ClientHost, ClientTickPostEvent, Hooks, Identifier, PlayerModel, PlayerSkinOverride,
    Registrar, RegistrationContext, ResolvePlayerSkinEvent, SettingSpec,
};
use skin_host::SkinHost;
use std::sync::{Mutex, OnceLock, RwLock};

pub const MOD_ID: &str = "skin_host";
pub const KEY_PROVIDER: &str = "provider";

static CURRENT_HOST: OnceLock<RwLock<SkinHost>> = OnceLock::new();

pub fn current_host() -> SkinHost {
    *CURRENT_HOST
        .get_or_init(|| RwLock::new(SkinHost::Mojang))
        .read()
        .unwrap()
}

fn fallback_username() -> Option<String> {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .ok()
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

#[derive(Default)]
struct State {
    shown: Option<(SkinHost, String)>,
    texture_created: bool,
    active: Option<PlayerSkinOverride>,
}

#[derive(Default)]
pub struct SkinHostMod {
    cache: SkinCache,
    state: Mutex<State>,
}

#[mod_api::horizon_mod]
impl Hooks for SkinHostMod {
    fn register(&self, reg: &mut dyn Registrar, _cx: &RegistrationContext) {
        let provider = SettingSpec::choice(
            KEY_PROVIDER,
            "skin_host.setting.provider",
            [
                "skin_host.option.mojang",
                "skin_host.option.elyby",
                "skin_host.option.tlauncher",
            ],
            0,
        );
        let _ = reg.register_setting(provider);
        let _ = reg.categorize_setting(KEY_PROVIDER, "Skin Host");
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _: &mut ClientTickPostEvent) {
        let provider = match host.setting_choice(KEY_PROVIDER) {
            Some(1) => SkinHost::ElyBy,
            Some(2) => SkinHost::TLauncher,
            _ => SkinHost::Mojang,
        };
        *CURRENT_HOST
            .get_or_init(|| RwLock::new(SkinHost::Mojang))
            .write()
            .unwrap() = provider;

        let Some(player) = host.local_player() else {
            return;
        };

        let name = host
            .client_session()
            .client_tab_list()
            .and_then(|list| {
                list.entries
                    .into_iter()
                    .find(|entry| entry.uuid == player.uuid())
                    .map(|entry| entry.name)
            })
            .or_else(fallback_username);

        let Some(name) = name else {
            return;
        };

        let key = (provider, name.clone());
        let SkinState::Ready(skin) = self.cache.poll(&key) else {
            return;
        };

        let mut st = self.state.lock().unwrap();
        if st.shown.as_ref() == Some(&key) {
            return;
        }

        let Ok(tex_id) = Identifier::from_parts(MOD_ID, "local_skin") else {
            return;
        };

        let upload = if st.texture_created {
            host.update_dynamic_texture(&tex_id, 64, 64, &skin.rgba)
        } else {
            host.create_dynamic_texture(&tex_id, 64, 64, &skin.rgba)
        };

        if upload.is_ok() {
            st.texture_created = true;
            st.shown = Some(key);
            let model = if skin.is_slim {
                PlayerModel::Slim
            } else {
                PlayerModel::Wide
            };
            st.active = Some(PlayerSkinOverride::new(tex_id, model));
        }
    }

    fn resolve_player_skin(&self, _host: &dyn ClientHost, event: &mut ResolvePlayerSkinEvent) {
        if let Some(ov) = self.state.lock().unwrap().active.clone() {
            *event.selection = Some(ov);
        }
    }
}

