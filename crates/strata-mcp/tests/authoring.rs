//! Exercise the public MCP surface, including the data an agent would read back.
use serde_json::{json, Value};
use strata_core::MapDocument;
use strata_mcp::{
    server::Strata,
    tools::{call, CallError},
};

fn editor() -> Strata {
    Strata::headless_only(MapDocument::new("Workshop", 32, 32))
}

fn run(s: &Strata, name: &str, args: Value) -> Value {
    serde_json::from_str(&call(s, name, &args).unwrap()).unwrap()
}

fn fails(s: &Strata, name: &str, args: Value, message: &str) {
    let err = call(s, name, &args).unwrap_err();
    assert!(
        matches!(err, CallError::Failed(ref e) if e.contains(message)),
        "{err:?}"
    );
}

#[test]
fn melee_bases_are_opt_in_and_reject_incompatible_settings_before_replacing_the_map() {
    let s = editor();
    run(&s, "map_new", json!({}));
    let before = run(&s, "map_summary", json!({}));
    assert_eq!(before["counts"]["points"], 0);
    fails(&s, "map_new", json!({"melee_bases":true,"melee":false}), "requires melee");
    fails(&s, "map_new", json!({"melee_bases":true,"height":40}), "48");
    assert_eq!(run(&s, "map_summary", json!({})), before);
    run(&s, "map_new", json!({"melee_bases":true,"width":48,"height":64}));
    let map = run(&s, "map_summary", json!({}));
    assert_eq!(map["counts"]["points"], 2);
    assert_eq!(map["counts"]["units"], 20);
    assert_eq!(map["players"][0]["start_location"], json!([18.5,18.5]));
    assert_eq!(map["players"][1]["start_location"], json!([29.5,45.5]));
    assert_eq!(run(&s, "validate_map", json!({}))["problems"], json!([]));
}

#[test]
fn pathing_uses_the_containing_cell() {
    let s = editor();
    run(
        &s,
        "terrain_brush",
        json!({"tool":"pathing","flags":["unwalkable"],"x":3.5,"y":4.5,"radius":0.5}),
    );
    let samples = run(
        &s,
        "sample_height",
        json!({"points":[[3.5,4.5],[3.99,4.99],[4,5]]}),
    );
    assert_eq!(samples["samples"][0]["pathing"], json!(["unwalkable"]));
    assert_eq!(samples["samples"][1]["pathing"], json!(["unwalkable"]));
    assert_eq!(samples["samples"][2]["pathing"], json!([]));
}

#[test]
fn typo_in_nested_action_is_not_silently_discarded() {
    let s = editor();
    fails(
        &s,
        "create_trigger",
        json!({"name":"Intro","actions":[{"if":true,"thne":["return"]}]}),
        "thne",
    );
    fails(
        &s,
        "create_trigger",
        json!({"name":"Intro","events":[{"function":"TriggerAddEventTimeElapsed","agrs":[5,0]}]}),
        "agrs",
    );
    assert_eq!(
        run(&s, "map_summary", json!({}))["history"]["can_undo"],
        false
    );
}

#[test]
fn invalid_strength_does_not_change_the_map() {
    let s = editor();
    fails(
        &s,
        "terrain_brush",
        json!({"tool":"raise","x":12,"y":10,"strength":2}),
        "strength",
    );
    assert_eq!(
        run(&s, "map_summary", json!({}))["terrain"]["max_height"],
        12.0
    );
}

#[test]
fn mirror_rejects_invalid_player_pairs() {
    let s = editor();
    for pair in [json!([257, 2]), json!([1, null, 2])] {
        fails(
            &s,
            "mirror_map",
            json!({"symmetry":"mirror_x","keep":"west","players":[pair]}),
            "players",
        );
    }
}
#[test]
fn compose_preview_apply_and_undo_a_wave() {
    let s = editor();
    run(
        &s,
        "map_new",
        json!({"width":32,"height":32,"tileset":"Agria","melee":false,"base_level":3}),
    );
    let before = run(&s, "map_summary", json!({}));
    assert_eq!(before["counts"]["triggers"], 0);
    assert_eq!(before["terrain"]["min_height"], 14.0);
    let lookup = run(
        &s,
        "search_trigger_functions",
        json!({"query":"UnitCreate","kind":"action","limit":1}),
    );
    let f = &lookup["functions"][0];
    assert_eq!(f["function"], "UnitCreate");
    assert_eq!(f["params"][1]["required"], true);
    let example: Value = serde_json::from_str(include_str!("../examples/wave.json")).unwrap();
    let steps = &example["steps"];
    assert_eq!(
        steps[4]["arguments"]["actions"][0]["function"],
        f["function"]
    );
    let preview = run(&s, "preview_edits", json!({"steps":steps}));
    assert_eq!(preview["preview"], true);
    assert_eq!(preview["validation"]["errors"], 0, "{preview}");
    assert_eq!(preview["validation"]["warnings"], 0, "{preview}");
    assert_eq!(preview["height_range"], json!([14.0, 17.0]));
    assert_eq!(run(&s, "map_summary", json!({})), before);
    let applied = run(
        &s,
        "apply_edits",
        json!({"steps":steps,"label":"Spawn wave"}),
    );
    assert_eq!(applied["result"]["steps"], preview["steps"]);
    let t = run(&s, "get_trigger", json!({"name":"Wave"}));
    assert_eq!(t["trigger"]["comment"], steps[4]["arguments"]["comment"]);
    assert_eq!(t["trigger"]["actions"].as_array().unwrap().len(), 2);
    let script = t["galaxy"].as_str().unwrap();
    assert!(
        script.contains("TriggerAddEventTimePeriodic(gt_Wave, 10.0, c_timeGame)"),
        "{script}"
    );
    assert!(
        script.contains("PointFromId(") && script.contains("UnitCreate(lv_"),
        "{script}"
    );
    let sample = run(
        &s,
        "sample_height",
        json!({"points":[[10,10],[18,18],[19,19]]}),
    );
    assert_eq!(sample["samples"][0]["height"], 17.0);
    assert_eq!(sample["samples"][1]["textures"][0]["layer"], 1);
    assert_eq!(sample["samples"][2]["height"], 14.0);
    assert_eq!(run(&s, "undo", json!({}))["undid"], json!(["Spawn wave"]));
    let after = run(&s, "map_summary", json!({}));
    assert_eq!(after["terrain"], before["terrain"]);
    assert_eq!(after["counts"], before["counts"]);
    run(&s, "redo", json!({}));
    assert_eq!(run(&s, "get_trigger", json!({"name":"Wave"})), t);
    run(
        &s,
        "update_trigger",
        json!({"name":"Wave","trigger":t["trigger"]}),
    );
    assert_eq!(run(&s, "get_trigger", json!({"name":"Wave"})), t);
}

#[test]
fn failed_batches_leave_no_edits_or_id_gaps() {
    let s = editor();
    let before = run(&s, "map_summary", json!({}));
    for bad in [
        json!({"tool":"place_object","arguments":{"type_id":"Marine","x":999,"y":9}}),
        json!({"tool":"map_new","arguments":{}}),
        json!({"tool":"apply_edits","arguments":{"steps":[]}}),
        json!({"tool":"terrain_brush","arguments":{"tool":"raise","rect":[3,3,2,2]}}),
        json!({"tool":"create_trigger","arguments":{"name":"Foo","actions":[{"function":"UnitCreate","args":{}}]}}),
        json!({"tool":"place_object","arguments":{"typo":true}}),
        json!({"tool":"not_a_tool","arguments":{}}),
    ] {
        let args = json!({"steps":[
            {"tool":"place_object","arguments":{"type_id":"Marine","x":4,"y":6}}, bad
        ]});
        fails(&s, "apply_edits", args.clone(), "steps[1]");
        fails(&s, "preview_edits", args, "steps[1]");
        assert_eq!(run(&s, "map_summary", json!({})), before);
    }
    let place = |s: &Strata| run(s, "place_object", json!({"type_id":"Marine","x":1,"y":2}));
    assert_eq!(place(&s), place(&editor()));
}

#[test]
fn rectangular_pathing_covers_enclosed_cells_only() {
    let s = editor();
    run(
        &s,
        "terrain_brush",
        json!({"tool":"pathing","flags":["unwalkable"],"rect":[30,29,32,32]}),
    );
    let stats = run(&s, "terrain_stats", json!({"rect":[30,29,32,32]}));
    assert_eq!(stats["pathing"]["cells"], 6);
    assert_eq!(stats["pathing"]["unwalkable_percent"], 100.0);
    let outside = run(&s, "terrain_stats", json!({"rect":[29,29,30,32]}));
    assert_eq!(outside["pathing"]["unwalkable_percent"], 0.0);
    fails(
        &s,
        "terrain_brush",
        json!({"tool":"smooth","rect":[1,2,4,5],"x":1,"y":2}),
        "omit",
    );
    fails(
        &s,
        "terrain_brush",
        json!({"tool":"noise","points":[[0,0],[1e12,4]],"passes":50}),
        "dabs",
    );
}

#[test]
fn validation_reports_missing_map_references_and_text_inside_nested_actions() {
    let s = editor();
    let trigger = json!({"name":"Missing","events":["TriggerAddEventMapInit"],"actions":[
        {"if":true,"then":[
            {"function":"UnitCreate","args":{"type":{"string":"Marine"},"pos":{"point":"Landing"}}},
            {"function":"UIDisplayMessage","args":{"message":{"text":"Intro/Message"}}}
        ]}
    ]});
    run(&s, "create_trigger", trigger);
    let issues = run(&s, "validate_map", json!({})).to_string();
    assert!(
        issues.contains("Landing") && issues.contains("Intro/Message"),
        "{issues}"
    );
    run(
        &s,
        "place_object",
        json!({"kind":"point","name":"Landing","x":16,"y":12}),
    );
    run(
        &s,
        "set_string",
        json!({"key":"Intro/Message","value":"Ready"}),
    );
    let fixed = run(&s, "validate_map", json!({})).to_string();
    assert!(
        !fixed.contains("Landing") && !fixed.contains("Intro/Message"),
        "{fixed}"
    );
}

#[test]
fn custom_map_round_trips_through_sc2_archive() {
    let s = editor();
    run(
        &s,
        "map_new",
        json!({"name":"Workshop","melee":false,"width":64,"height":64,"tileset":"Agria"}),
    );
    let steps = json!([
        {"tool":"terrain_brush","arguments":{"tool":"cliff","rect":[8,8,22,22],"level":3}},
        {"tool":"terrain_brush","arguments":{"tool":"pathing","rect":[20,26,24,27],"flags":["unwalkable"]}},
        {"tool":"place_object","arguments":{"kind":"point","name":"Arrival","x":13,"y":16}},
        {"tool":"place_object","arguments":{"kind":"point","name":"West","type_id":"StartLoc","x":11,"y":31}},
        {"tool":"set_player","arguments":{"id":1,"start_location":[11,31]}},
        {"tool":"set_player","arguments":{"id":2,"start_location":[52,33]}},
        {"tool":"create_trigger","arguments":{"name":"Arrive","events":["TriggerAddEventMapInit"],
            "actions":[{"function":"UnitCreate","args":{"type":{"string":"Marine"},"pos":{"point":"Arrival"}}}]}}
    ]);
    run(&s, "apply_edits", json!({"steps":steps}));
    let temp = std::env::temp_dir().join(format!(
        "strata-workshop-{}-{}.SC2Map",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    run(&s, "map_save", json!({"path":temp}));
    let saved = run(&s, "get_trigger", json!({"name":"Arrive"}));
    let reopened = editor();
    let load = call(&reopened, "map_open", &json!({"path":temp}));
    load.unwrap();
    run(
        &reopened,
        "set_player",
        json!({"id":1,"start_location":null}),
    );
    run(&reopened, "map_save", json!({"path":temp}));
    let cleared = editor();
    let load = call(&cleared, "map_open", &json!({"path":temp}));
    std::fs::remove_file(temp).unwrap();
    load.unwrap();
    assert!(run(&cleared, "map_summary", json!({}))["players"][1]["start_location"].is_null());
    run(&reopened, "undo", json!({}));
    assert_eq!(
        run(&reopened, "get_trigger", json!({"name":"Arrive"})),
        saved
    );
    let summary = run(&reopened, "map_summary", json!({}));
    let issues = run(&reopened, "validate_map", json!({}));
    assert_eq!(issues["errors"], 0, "{issues}");
    assert_eq!(summary["players"][1]["start_location"], json!([11.0, 31.0]));
    assert_eq!(summary["players"][2]["start_location"], json!([52.0, 33.0]));
    assert_eq!(summary["counts"]["points"], 3);
    assert_eq!(summary["counts"]["triggers"], 1);
    assert_eq!(summary["terrain"]["texture_layers"][0], "AgriaDirt");
    let samples = run(
        &reopened,
        "sample_height",
        json!({"points":[[15,15],[21.5,26.5]]}),
    );
    assert_eq!(samples["samples"][0]["cliff_level"], 3);
    assert_eq!(samples["samples"][1]["pathing"], json!(["unwalkable"]));
}

#[test]
fn start_assignment_follows_moves_deletions_and_undo() {
    let s = editor();
    let slot = || run(&s, "map_summary", json!({}))["players"][0]["start_location"].clone();
    run(&s, "set_player", json!({"id":1,"start_location":[10,11]}));
    let point = run(&s, "list_objects", json!({"kind":"point"}))["objects"][0].clone();
    assert_eq!(point["type_id"], "StartLoc");
    run(&s, "move_object", json!({"id":point["id"],"x":15,"y":19}));
    assert_eq!(slot(), json!([15.0, 19.0]));
    run(&s, "delete_objects", json!({"ids":[point["id"]]}));
    assert!(slot().is_null());
    run(&s, "undo", json!({}));
    assert_eq!(slot(), json!([15.0, 19.0]));
    run(&s, "undo", json!({}));
    assert_eq!(slot(), json!([10.0, 11.0]));
    run(&s, "undo", json!({}));
    assert!(slot().is_null());
    assert_eq!(run(&s, "map_summary", json!({}))["counts"]["points"], 0);
}
