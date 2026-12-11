use raylib::prelude::*;

mod logic;

const GRID_WIDTH: usize = 100;
const CELL_SIZE: i32 = 10;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1000, 1000)
        .title("doom-fire-rust")
        .build();

    rl.set_target_fps(15);

    let mut array = logic::make_array();

    while !rl.window_should_close() {
        logic::loop_through_array(&mut array);

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(logic::PALETTE[0]);

        for (i, &heat) in array.iter().enumerate() {
            let x = ((i % GRID_WIDTH) as i32) * CELL_SIZE;
            let y = ((i / GRID_WIDTH) as i32) * CELL_SIZE;

            let color_idx = heat.clamp(0, (logic::PALETTE.len() - 1) as i32) as usize;
            d.draw_rectangle(x, y, CELL_SIZE, CELL_SIZE, logic::PALETTE[color_idx]);
        }
    }
}