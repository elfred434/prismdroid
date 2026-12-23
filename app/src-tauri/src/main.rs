//! Prism entry point. The whole shell lives in the library (`prism_app_lib`) so the
//! Android build can load it as a cdylib (`System.loadLibrary` in the generated
//! `TauriActivity`); this binary just calls into it on desktop.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    prism_app_lib::run()
}
