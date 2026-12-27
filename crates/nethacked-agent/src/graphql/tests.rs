use super::*;

#[tokio::test]
async fn test_graphql_query_player_state_and_bestiary() {
    let schema = create_schema(AppState::new(42).unwrap());

    let res = schema
        .execute("{ playerState { hp ac } bestiary { name } roles { name baseHp } }")
        .await;
    assert!(res.is_ok());
    let data = res.data.into_json().unwrap();
    assert_eq!(data["playerState"]["hp"], 16); // C u_init: role infix + race infix (Valkyrie 14 + human 2)
    assert!(data["bestiary"].as_array().unwrap().len() >= 10);
    assert_eq!(data["roles"].as_array().unwrap().len(), 13);
}

#[tokio::test]
async fn test_graphql_races_and_item_catalog() {
    let schema = create_schema(AppState::new(42).unwrap());

    let res = schema
        .execute("{ races { name } itemCatalog { name } }")
        .await;
    assert!(res.is_ok());
    let data = res.data.into_json().unwrap();
    assert_eq!(data["races"].as_array().unwrap().len(), 5);
    assert!(data["itemCatalog"].as_array().unwrap().len() >= 20);
}

#[tokio::test]
async fn test_graphql_mutation_step_action() {
    let schema = create_schema(AppState::new(42).unwrap());

    let res = schema
        .execute(r#"mutation { stepAction(action: "wait") { success turn } }"#)
        .await;
    assert!(res.is_ok());
    let data = res.data.into_json().unwrap();
    assert_eq!(data["stepAction"]["success"], true);
}

#[tokio::test]
async fn test_graphql_mutation_reset_with_barbarian() {
    let schema = create_schema(AppState::new(42).unwrap());

    let res = schema
        .execute(r#"mutation { resetWithCharacter(role: "barbarian", race: "orc") { hp maxHp } }"#)
        .await;
    assert!(res.is_ok());
    let data = res.data.into_json().unwrap();
    assert_eq!(data["resetWithCharacter"]["hp"], 15); // C u_init: Barbarian 14 + orc 1
    assert_eq!(data["resetWithCharacter"]["maxHp"], 15);
}

#[tokio::test]
async fn test_graphql_unknown_action_is_error() {
    let schema = create_schema(AppState::new(42).unwrap());
    let res = schema
        .execute(r#"mutation { stepAction(action: "dance") { success } }"#)
        .await;
    assert!(!res.errors.is_empty());
    let res = schema
        .execute(r#"mutation { resetWithCharacter(role: "convict") { hp } }"#)
        .await;
    assert!(!res.errors.is_empty());
}

#[tokio::test]
async fn files_are_given_to_a_game_and_got_back() {
    let schema = create_schema(AppState::new(42).unwrap());
    let given = r#"mutation { giveFiles(files: {bones: {D0_3: "head"}}) }"#;
    assert!(schema.execute(given).await.errors.is_empty());
    let got = schema.execute("{ hostFiles }").await;
    assert!(got.errors.is_empty(), "{:?}", got.errors);
    let got = got.data.into_json().unwrap();
    assert_eq!(got["hostFiles"]["bones"]["D0_3"], "head", "{got}");
    assert_eq!(got["hostFiles"]["record"], "");
}
