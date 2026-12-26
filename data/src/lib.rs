#[macro_use]
extern crate log;

#[macro_use]
pub mod localize;

pub mod app_graph;
pub mod config;
pub mod dir_manager;
pub mod file_watcher;
pub mod id;
pub mod node;
pub mod settings;
pub mod update;
pub mod utils;

use crate::{app_graph::AppGraph, config::Config};
use hardware::HardwareBridge;
use update::Update;

use crate::dir_manager::DirManager;

pub struct AppState<H: HardwareBridge> {
    pub dir_manager: DirManager,
    pub bridge: H,
    pub app_graph: AppGraph,
    pub update: Update,
    pub saved_config: Option<Config>,
}

impl<H: HardwareBridge> AppState<H> {
    pub fn mark_config_as_saved(&mut self) {
        self.saved_config = Some(Config::from_app_graph(&self.app_graph));
    }

    pub fn apply_saved_config(&mut self, config: Config) {
        self.update.set_valid_root_nodes_to_auto(
            &mut self.app_graph.nodes,
            &self.app_graph.root_nodes,
            &mut self.bridge,
        );
        self.app_graph.apply_config(config, self.bridge.hardware());
        self.mark_config_as_saved();
    }
}
