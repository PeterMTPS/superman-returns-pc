//! Installs the port from the player's own disc image and starts it.
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod city;
mod compile;
mod disc;
mod download;
mod install;
mod paths;
mod play;
mod sources;
mod toolchain;
mod unpack;
mod win;

fn main() {
    if let Err(error) = app::run() {
        win::message(&format!("O launcher não conseguiu abrir a janela.\n\n{error}"));
    }
}
