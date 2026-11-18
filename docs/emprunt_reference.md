# Emprunt et reference

Dans Rust lorsqu'on passe la valeur d'une variable a1 à a2 a1 se voit transférer sa propriétés mais avec la notion ce comportement va changer car la variable a1 sera une passerelle pour la variable a2, ça ne duplique pas la valeur dans la mémoire 

pour ce faire la syntaxe est :

```rust 

let a: String = String::from("a");
let a2: String = &a;

```
& (la réference) indique à rust l'emprunt &String indique à rust un string emprunté

pour rendre mutable un emprunt : 
```rust
let a2 = &mut a;
```

En sus , plusieurs boîte une seule valeur