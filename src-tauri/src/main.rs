// En Windows, no abrir una consola negra junto al programa
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tienda_pc_lib::run()
}
