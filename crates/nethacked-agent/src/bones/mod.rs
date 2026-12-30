//! Networked Bones & Graveyard Subsystem.

pub mod client;
pub mod headstone;

#[cfg(not(target_arch = "wasm32"))]
pub mod server;

pub use client::{BonesClient, BonesUpload};
pub use headstone::render_headstone;

#[cfg(not(target_arch = "wasm32"))]
pub use server::{
    create_bones_router, create_bones_router_with_token, run_bones_server, GraveyardState,
    SharedGraveyard,
};

use crate::session::AgentSession;
use nethacked_sim::{GameEvent, SimulationWorld};
use nethacked_types::GraveRecord;

/// C `DTHSZ`: the longest cause of death that is kept; a longer one is cut.
pub const MAX_KILLER_CHARS: usize = 100;

/// Keeps the server in step with a game's events: uploads the bones it made and deletes
/// those it took. Returns the headstones of the uploads.
pub fn sync_bones(
    session: &AgentSession,
    client: &BonesClient,
    events: &[GameEvent],
) -> Result<Vec<GraveRecord>, String> {
    let mut graves = Vec::new();
    for event in events {
        match event {
            GameEvent::BonesTaken { bonesid } => client.delete_bones(bonesid)?,
            GameEvent::BonesMade { bonesid, file } => {
                graves.push(client.upload_bones(&upload(session.world(), bonesid, file))?);
            }
            _ => {}
        }
    }
    Ok(graves)
}

/// The upload of a game's own bones.
fn upload(world: &SimulationWorld, bonesid: &str, file: &str) -> BonesUpload {
    let hero = world.arena.actors.get(world.player_id);
    let killer = world.killer_text().unwrap_or_default();
    BonesUpload {
        bonesid: bonesid.into(),
        file: file.into(),
        hero_name: hero.map(|h| h.name.clone()).unwrap_or_default(),
        hero_level: hero.map_or(1, |h| h.level),
        depth: world.depth(world.u_uz()).max(1) as u32,
        killer: killer.chars().take(MAX_KILLER_CHARS).collect(),
    }
}

/// Gives a new or loaded game the bones the server keeps.
pub fn load_bones(session: &mut AgentSession, client: &BonesClient) -> Result<usize, String> {
    let ids = client.list_bones()?;
    let mut given = 0;
    for id in ids {
        if let Some(file) = client.fetch_bones(&id)? {
            session.world_mut().give_bones(id, file);
            given += 1;
        }
    }
    Ok(given)
}
