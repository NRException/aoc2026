/// Gets next instruction in sequence and adds distance to data_pointer
/// O(N)
fn get_instruction_distance(data_pointer: &mut usize, instruction: char, data: &String) {
    //let trimmed_data_split: Vec<char> = data.split_at(*data_pointer).1.chars().collect();
    let data_chars: Vec<char> = data.chars().collect();
    let mut count = 0;

    for i in *data_pointer..data_chars.len()-1 {
        count += 1;
        if data_chars[i] == instruction {
            // Found our next instruction
            println!("found instruction {} at {}", instruction, *data_pointer+count);
            *data_pointer += count;
            break;
        } 
    }
}

/// Solves day 2
pub fn solve() {
    let track = (0..1000).map(|_| "roygbv").collect::<String>();

    let data = crate::common::read_file("data/day_two_input.txt").expect("oops");
    let data_line = &data[0]; 
    let mut data_pointer: usize = 0;

    for i in data_line.chars() {
        get_instruction_distance(&mut data_pointer, i, &track);
        println!("total_distance:{}", &data_pointer-1);
    }

}
