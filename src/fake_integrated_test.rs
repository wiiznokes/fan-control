use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use crate::args::Args;
use crate::integrated_test::init_test_logging;
use data::app_graph::AppGraph;
use data::dir_manager::DirManager;
use data::{AppState, update::Update};
use hardware::HardwareBridge;

#[test]
fn test_config() {
    init_test_logging();

    let args = Args {
        config_dir_path: Some(PathBuf::from("./configs-examples")),
        config_name: Some("fake".into()),
        ..Default::default()
    };

    let dir_manager = DirManager::new(&args.config_dir_path, &args.config_name);

    let bridge = hardware::fake_hardware::FakeHardwareBridge::new().unwrap();

    let config = dir_manager.get_config().unwrap();

    let app_graph = AppGraph::from_config(config, bridge.hardware());

    let app_state = AppState {
        dir_manager,
        app_graph,
        update: Update::new(),
        bridge,
        saved_config: None,
        config_watcher: Default::default(),
    };

    run(app_state)
}

fn run<H: HardwareBridge>(mut app_state: AppState<H>) {
    for _ in 0..20 {
        if let Err(e) = app_state.bridge.update() {
            error!("{e}");
            break;
        }

        app_state
            .update
            .optimized(
                &mut app_state.app_graph.nodes,
                &app_state.app_graph.root_nodes,
                &mut app_state.bridge,
                app_state.dir_manager.settings().inactive,
            )
            .unwrap();
        debug!("\n");
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn test_reload_config() {
    init_test_logging();

    let dir = std::env::temp_dir().join("fan-control-test-reload-config");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("test.toml");

    let replace_config = |content: &str| {
        fs::write(dir.join("tmp"), content).unwrap();
        fs::rename(dir.join("tmp"), &path).unwrap();
    };
    let flat = |value: u16| {
        format!(
            r#"
            [[Flat]]
            name = "flat"
            value = {value}

            [[Control]]
            name = "control"
            id = "control1"
            input = "flat"
            active = true
            "#
        )
    };

    replace_config(&flat(10));

    let dir_manager = DirManager::new(&Some(dir.clone()), &Some("test".into()));
    let bridge = hardware::fake_hardware::FakeHardwareBridge::new().unwrap();
    let app_graph = AppGraph::from_config(dir_manager.get_config().unwrap(), bridge.hardware());

    let mut app_state = AppState {
        dir_manager,
        app_graph,
        update: Update::new(),
        bridge,
        saved_config: None,
        config_watcher: Default::default(),
    };
    app_state.mark_config_as_saved();

    assert!(!reload(&mut app_state));

    replace_config(&flat(20));
    assert!(reload(&mut app_state));
    assert_eq!(flat_value(&mut app_state), &mut 20);
    assert!(
        app_state
            .app_graph
            .nodes
            .values()
            .all(|node| node.node_type.is_valid())
    );

    replace_config("not a config");
    assert!(!reload(&mut app_state));

    // unsaved edits are kept
    *flat_value(&mut app_state) = 30;
    replace_config(&flat(40));
    assert!(!reload(&mut app_state));
    assert_eq!(flat_value(&mut app_state), &mut 30);

    fs::remove_dir_all(&dir).unwrap();
}

fn reload<H: HardwareBridge>(app_state: &mut AppState<H>) -> bool {
    (0..20).any(|_| {
        thread::sleep(Duration::from_millis(50));
        app_state.reload_config()
    })
}

fn flat_value<H: HardwareBridge>(app_state: &mut AppState<H>) -> &mut u16 {
    let node = app_state.app_graph.nodes.values_mut().next().unwrap();
    &mut node.node_type.unwrap_flat_mut().value
}
