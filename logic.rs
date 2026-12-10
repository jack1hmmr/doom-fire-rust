fn main() {
    let mut array = [0; 10_000];
    fill_array(&mut array);
    loop_through_array(&mut array);
}

fn fill_array(array: &mut [i32; 10000]) {
    for i in 9900..10000 {
        array[i] = 37;
    }
}

fn loop_through_array(array: &mut [i32; 10000]) {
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

