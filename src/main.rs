use std::io;

fn main() {
   let password = loop {
        println!("password");
        let mut ss: String = String::new();
        io::stdin().read_line(&mut ss).expect("Mauvais password");

        if ss.trim() == "111" {
            "Success";
            break ss.trim().to_string();
        }
        {
            println!("error");
        }
    };

    println!("le mot de passe était {password}")
}
