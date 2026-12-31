use crate::skin_host::{self, ResolvedSkin, Result, SkinHost};
use std::collections::HashMap;
use std::io::Read;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const RETRY_AFTER: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct RgbaSkin {
    pub rgba: Vec<u8>,
    pub is_slim: bool,
}

#[derive(Clone)]
pub enum SkinState {
    Loading,
    Ready(Arc<RgbaSkin>),
    Failed(Instant),
}

#[derive(Default)]
pub struct SkinCache {
    entries: Arc<Mutex<HashMap<(SkinHost, String), SkinState>>>,
}

impl SkinCache {
    pub fn poll(&self, key: &(SkinHost, String)) -> SkinState {
        let mut map = self.entries.lock().unwrap();
        match map.get(key) {
            Some(SkinState::Failed(at)) if at.elapsed() >= RETRY_AFTER => {}
            Some(state) => return state.clone(),
            None => {}
        }
        map.insert(key.clone(), SkinState::Loading);

        let entries = Arc::clone(&self.entries);
        let key = key.clone();
        std::thread::spawn(move || {
            let state = match download(key.0, &key.1) {
                Ok(skin) => SkinState::Ready(Arc::new(skin)),
                Err(error) => {
                    eprintln!("[skin_host] {:?} skin of {}: {error}", key.0, key.1);
                    SkinState::Failed(Instant::now())
                }
            };
            entries.lock().unwrap().insert(key, state);
        });
        SkinState::Loading
    }
}

fn download(host: SkinHost, name: &str) -> Result<RgbaSkin> {
    let agent = skin_host::agent();
    let resolved = skin_host::resolve(&agent, host, name)?;
    let mut bytes = Vec::new();
    agent
        .get(&resolved.skin_url)
        .call()?
        .into_reader()
        .read_to_end(&mut bytes)?;

    let img = image::load_from_memory(&bytes)?.to_rgba8();
    let (w, h) = img.dimensions();
    if w != 64 || (h != 64 && h != 32) {
        return Err("Unexpected skin dimensions".into());
    }

    let mut rgba = vec![0u8; 64 * 64 * 4];
    let raw = img.into_raw();
    rgba[..raw.len()].copy_from_slice(&raw);

    Ok(RgbaSkin {
        rgba,
        is_slim: resolved.is_slim,
    })
}

#[derive(Clone)]
enum RemoteUrlState {
    Loading,
    Ready(ResolvedSkin),
    Failed(Instant),
}

static REMOTE_URLS: OnceLock<Arc<Mutex<HashMap<(SkinHost, String), RemoteUrlState>>>> =
    OnceLock::new();

pub fn poll_remote_skin(host: SkinHost, name: &str) -> Option<ResolvedSkin> {
    let store = REMOTE_URLS.get_or_init(|| Arc::new(Mutex::new(HashMap::new())));
    let key = (host, name.to_owned());
    let mut map = store.lock().unwrap();
    match map.get(&key) {
        Some(RemoteUrlState::Ready(res)) => return Some(res.clone()),
        Some(RemoteUrlState::Failed(at)) if at.elapsed() < RETRY_AFTER => return None,
        Some(RemoteUrlState::Loading) => return None,
        _ => {}
    }
    map.insert(key.clone(), RemoteUrlState::Loading);

    let store_bg = Arc::clone(store);
    let username = name.to_owned();
    std::thread::spawn(move || {
        let agent = skin_host::agent();
        let next = match skin_host::resolve(&agent, host, &username) {
            Ok(res) => RemoteUrlState::Ready(res),
            Err(error) => {
                eprintln!("[skin_host] {host:?} skin of {username}: {error}");
                RemoteUrlState::Failed(Instant::now())
            }
        };
        store_bg.lock().unwrap().insert(key, next);
    });
    None
}
