# Condition dans Rust

Dans rust pour faire une condition , on le fait comme dans python c-à-d on se passe des parenthèse pour l'expréssion parcontre on garde les parenthèse pour la logique

```rust

if age >= 18{
    println!("Adulte");
}else{
    println!("Mineur");
}

let texte: &str = if age >= 18{
   "Adulte";
}else{
    "Mineur";
}

if age >= 18 && <= 50{
    println!("Adulte");
}
```
pour la deuxième version les deux éléments doivent être du même type.

Le matchm vérifier plusiers valeurs (switch dans d'autre langages)

```rust 

match age{
    0..=12 =>println!('Enfant'),
    13..=17 => println!('Ado'),
    _ =>println!('adulte')
}

// ..=  intervcal ou égal
// ..  intervcal ou égal

fn main() {
    let tt =2;

    let mut age: &str = match tt {
        0..=12 =>"ee",
        13..=17 => "ee2",
        _ =>"ee"
    };
    println!("Hello, world {age}");
}

```