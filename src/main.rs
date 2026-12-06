use std::io;

enum ReadResult {
    Number(i128),
    Stop,
    Invalid,
}

fn main() {
    let mut total: i128 = 0;

    loop {
        match read() {
            ReadResult::Number(num) => total += num,
            ReadResult::Stop => break,
            ReadResult::Invalid => {
                println!("NaN");
                return;
            }
        }
    }

    println!("{}", total);
}

fn read() -> ReadResult {
    loop {
        let mut input = String::new();
        let bytes = io::stdin().read_line(&mut input).expect("Error!");

        if bytes == 0 {
            return ReadResult::Stop;
        }

        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }

        return match trimmed.parse::<i128>() {
            Ok(-1) => ReadResult::Stop,
            Ok(num) if num > 0 => ReadResult::Number(num),
            _ => ReadResult::Invalid,
        };
    }
}
