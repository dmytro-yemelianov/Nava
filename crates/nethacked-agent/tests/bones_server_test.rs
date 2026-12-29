//! The graveyard server carries the engine's bones files between games.

use nethacked_agent::bones::GraveyardState;
use nethacked_agent::bones::{create_bones_router, load_bones, sync_bones, BonesClient};
use nethacked_agent::AgentSession;
use nethacked_sim::bones::BonesBody;
use nethacked_sim::{EndHow, Killer, SimulationWorld, StoredLevel};
use std::sync::{Arc, Mutex};

async fn serve(state: Arc<Mutex<GraveyardState>>) -> BonesClient {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, create_bones_router(state))
            .await
            .unwrap();
    });
    BonesClient::new(&format!("127.0.0.1:{}", addr.port()))
}

fn body_of(world: &SimulationWorld) -> BonesBody {
    BonesBody {
        fruits: Default::default(),
        level: StoredLevel {
            level: world.level.clone(),
            monsters: Vec::new(),
            items: Vec::new(),
            tmstamp: 7,
        },
        worms: Default::default(),
        timers: Vec::new(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_file_one_game_keeps_reaches_the_next_and_is_taken_once() {
    let state = Arc::new(Mutex::new(GraveyardState::default()));
    let client = serve(state).await;

    let mut one = AgentSession::new(1).unwrap();
    let first = one.world_mut();
    let id = first.bonesid(first.u_uz());
    let mut events = Vec::new();
    assert!(first.keep_bones(&id, &body_of(first), &mut events));
    let graves = sync_bones(&one, &client, &events).unwrap();
    assert_eq!(graves.len(), 1);
    assert_eq!(client.fetch_stats().unwrap().active_bones_count, 1);

    let mut two = AgentSession::new(2).unwrap();
    assert_eq!(load_bones(&mut two, &client).unwrap(), 1);
    let second = two.world_mut();
    let mut events = Vec::new();
    let body = second.open_bones(&id, &mut events).unwrap().unwrap();
    assert_eq!(body.level.tmstamp, 7);
    assert!(second.take_bones(&id, &mut events));
    sync_bones(&two, &client, &events).unwrap();
    assert!(client.list_bones().unwrap().is_empty());
    assert!(client.fetch_bones(&id).unwrap().is_none());
    assert_eq!(
        client.fetch_grave(&graves[0].hero_name).unwrap().as_ref(),
        Some(&graves[0])
    );

    client.reset().unwrap();
    assert_eq!(client.fetch_stats().unwrap().total_graves, 0);
}

// GR38-7. C: topten.c formatkiller, which cuts a cause of over DTHSZ characters
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_bones_of_a_long_cause_are_kept() {
    let client = serve(Arc::new(Mutex::new(GraveyardState::default()))).await;
    let mut session = AgentSession::new(1).unwrap();
    let world = session.world_mut();
    let id = world.bonesid(world.u_uz());
    world.end_game(
        EndHow::Died,
        Killer::an(format!("jackal called {}", "Ж".repeat(120))),
    );
    let mut events = Vec::new();
    assert!(world.keep_bones(&id, &body_of(world), &mut events));
    let graves = sync_bones(&session, &client, &events).unwrap();
    assert_eq!(graves[0].killer.chars().count(), 100);
    assert!(graves[0].killer.starts_with("killed by a jackal called Ж"));
    assert_eq!(graves[0].ascii_headstone.matches("killed by").count(), 1);
    assert_eq!(client.fetch_stats().unwrap().active_bones_count, 1);
}
