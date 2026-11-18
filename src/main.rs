fn main() {
    let tt =25;

    let mut age: &str = match tt {
        0..=12 =>"ee",
        13..=17 => "ee2",
        19..25 => "ee2d",
        _ =>"ee"
    };
    println!("Hello, world {age}");
}
