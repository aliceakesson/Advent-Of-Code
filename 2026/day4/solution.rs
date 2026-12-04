use std::fs;
use std::collections::HashSet;

fn part1() {
    let contents = fs::read_to_string("example.txt").expect("could not read puzzle.txt");
    let mut count: usize = 0; 
    for line in contents.lines() {
        println!("-----  {} -----", line);
        for chunk_size in 1..line.chars().count()+1 {
            let head: String = line.chars().take(chunk_size).collect();
            let chunks = line.as_bytes()
                .chunks(chunk_size)
                .map(str::from_utf8)
                .collect::<Result<Vec<&str>, _>>()
                .unwrap();
            let unique: HashSet<&str> = chunks.iter().cloned().collect();
            if unique.len() == 1 {
                count += chunk_size; 
                println!("FOUND head {}", head);
                break; 
            } else if unique.len() == 2 {
                let obj1 = unique.iter().nth(0).unwrap();
                let obj2 = unique.iter().nth(1).unwrap();
                if *obj1 == head {
                    let (first, last) = obj1.split_at(obj2.len()); 
                    if first == *obj2 {
                        count += chunk_size;
                        println!("FOUND head {}", head);
                        break; 
                    } 
                } else if *obj2 == head {
                    let (first, last) = obj2.split_at(obj1.len()); 
                    if first == *obj1 {
                        count += chunk_size;
                        println!("FOUND head {}", head);
                        break; 
                    } 
                }
            }
            
        }
    }
    println!("count: {}", count);
}
    

fn main() {
    part1();
}
