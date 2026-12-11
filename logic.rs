use raylib::prelude::Color;

pub const PALETTE: [Color; 37] = [
    Color::new(7, 7, 7, 255),
    Color::new(31, 7, 7, 255),
    Color::new(47, 15, 7, 255),
    Color::new(71, 15, 7, 255),
    Color::new(87, 23, 7, 255),
    Color::new(103, 31, 7, 255),
    Color::new(119, 31, 7, 255),
    Color::new(143, 39, 7, 255),
    Color::new(159, 47, 7, 255),
    Color::new(175, 63, 7, 255),
    Color::new(191, 71, 7, 255),
    Color::new(199, 71, 7, 255),
    Color::new(223, 79, 7, 255),
    Color::new(223, 87, 7, 255),
    Color::new(223, 87, 7, 255),
    Color::new(215, 95, 7, 255),
    Color::new(215, 95, 7, 255),
    Color::new(215, 103, 15, 255),
    Color::new(207, 111, 15, 255),
    Color::new(207, 119, 15, 255),
    Color::new(207, 127, 15, 255),
    Color::new(207, 135, 23, 255),
    Color::new(199, 135, 23, 255),
    Color::new(199, 143, 23, 255),
    Color::new(199, 151, 31, 255),
    Color::new(191, 159, 31, 255),
    Color::new(191, 159, 31, 255),
    Color::new(191, 167, 39, 255),
    Color::new(191, 167, 39, 255),
    Color::new(191, 175, 47, 255),
    Color::new(183, 175, 47, 255),
    Color::new(183, 183, 47, 255),
    Color::new(183, 183, 55, 255),
    Color::new(207, 207, 111, 255),
    Color::new(223, 223, 159, 255),
    Color::new(239, 239, 199, 255),
    Color::new(255, 255, 255, 255),
];

pub fn make_array() -> [i32; 10000] {
    let mut array = [0_i32; 10000];
    fill_array(&mut array);
    array
}

pub fn fill_array(array: &mut [i32; 10000]) {
    for i in 9900..10000 {
        array[i] = 36;
    }
}

pub fn loop_through_array(array: &mut [i32; 10000]) {
    for i in (0..9900).rev() {
        let random = rand::random_range(0..=3);
        let below_cell = array[i + 100];
        let mut target_i = i.saturating_sub(random as usize);

        if target_i / 100 != i / 100 {
            target_i += 100;
        }

        array[target_i] = (below_cell - random).max(0);
    }
}
