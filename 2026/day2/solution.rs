use std::fs;
use std::collections::HashMap;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v']; 

fn part1() {
    let contents = fs::read_to_string("puzzle.txt").expect("could not read puzzle.txt");
    for line in contents.lines() {
        let mut idx = 0; 
        let mut distance = 0; 
        for c in line.chars() {
            let char_idx = COLORS.iter().position(|&x| x == c).expect("could not find char in list"); 
            let mut diff = (char_idx + 6 - idx) % 6;
            if char_idx == idx { diff = 6; } 
            distance += diff; 
            idx = char_idx;
        }
        println!("{}", distance); 
    }
}

fn part2() {
    let contents = fs::read_to_string("puzzle.txt").expect("could not read puzzle.txt");
    for line in contents.lines() {
        let mut idx = 0; 
        let mut distance = 0; 
        let mut chars: Vec<char> = line.chars().collect();
        let mut m: HashMap<char, usize>; 
        while chars.len() > 0 {
            m = HashMap::new();
            let left: Vec<char> = COLORS.iter().filter(|&&c| chars.contains(&c)).cloned().collect();
            for color in left {
                let char_idx = COLORS.iter().position(|&x| x == color).expect("could not find char in list"); 
                let mut diff = (char_idx + 6 - idx) % 6;
                if char_idx == idx { diff = 6; } 
                m.insert(color, diff);
            }

            let (&max_color, &max_diff) = m.iter().max_by_key(|(_, &v)| v).unwrap(); 
           
            if let Some(i) = chars.iter().position(|&x| x == max_color) {
                chars.remove(i); 
                distance += max_diff; 
                let char_idx = COLORS.iter().position(|&x| x == max_color).expect("could not find char in list"); 
                idx = char_idx; 
            }
        }

        println!("{}", distance); 
    }
}
    

fn main() {
    part1();
    part2();
}
