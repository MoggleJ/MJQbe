// Pas de console en plus sous Windows en release (sans effet sous Linux).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mjqbe_lib::run();
}
