# Les variables

On définit une variable dans rust avec le mot clé let:

```rust
let age:i32 = 26;
```

la précision du type est optionnel mais pour une bonne praitique il avut mieux la préciser.
Par défaut chaque variable est immuable
elle ne peut pas se voir écraser sa valeur sans la lui donner le type d'une variable immuable (constante dans d'autres langages):

```rust
let age: i32 = 28;
// Error: cannot assign twice to immutable variable `age`
age =20;

pour le rendre possible il suffit d'ajouter le mot clé `mut` juste après le mot let :

   let mut age: i32 = 28;
    age =20;

```
