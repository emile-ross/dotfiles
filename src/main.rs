use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let argument = args.get(1).expect("expected at least one program to backup");
    println!("{argument}");
}
