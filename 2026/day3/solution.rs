use std::fs;

fn part1() {
    let contents = fs::read_to_string("puzzle.txt").expect("could not read puzzle.txt");
    let mut count: usize = 0;

    for (line_idx, line) in contents.lines().enumerate() {
        for (char_idx, elem) in line.chars().enumerate() {
            if elem == '#' {
                for (col, c) in line.chars().skip(char_idx + 1).enumerate() {
                    let col = col + char_idx + 1;  

                    if c == '#' { // pair on the same row
                        let dist = col - char_idx; 
                        let row_idx = line_idx + dist; 
                        if row_idx < contents.lines().count() {
                            let row = contents.lines().nth(row_idx).unwrap(); 
                            if row.chars().nth(char_idx) == Some('#') && row.chars().nth(col) == Some('#') {
                                count += 1; 
                            }
                        }
                            
                    }
                    
                }
            }
        }
    }

    println!("{}", count); 
}

fn part2() {
    let contents = fs::read_to_string("puzzle.txt").expect("could not read puzzle.txt");
    let mut count: usize = 0;
    let max_col = contents.lines().nth(0).unwrap().chars().count();
    let max_row = contents.lines().count();

    for (line_idx, line) in contents.lines().enumerate() {
        for (char_idx, elem) in line.chars().enumerate() {
            if elem == '#' {
                for (row, r) in contents.lines().skip(line_idx).enumerate() {
                    let row = row + line_idx; 
                    for (col, c) in r.chars().skip(char_idx + 1).enumerate() {
                        if c == '#' {
                            let col = col + char_idx + 1; 
                            let dx = col - char_idx; 
                            let dy = row - line_idx; 

                            if col >= dy && row + dx < max_row && char_idx >= dy && line_idx + dx < max_row {
                                let (x1, y1) = (col - dy, row + dx); 
                                let c1 = contents.lines().nth(y1).unwrap().chars().nth(x1).unwrap();
                                
                                let (x2, y2) = (char_idx - dy, line_idx + dx);
                                let c2 = contents.lines().nth(y2).unwrap().chars().nth(x2).unwrap();
                                
                                if c1 == '#' && c2 == '#' {
                                    count += 1; 
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("{}", count); 
}
    

fn main() {
    part1();
    part2();
}
