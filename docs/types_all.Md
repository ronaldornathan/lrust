# 🦀 RUST — GUIDE COMPLET DES TYPES DE DONNÉES

# 1. LES TYPES INCONTOURNABLES À RETENIR

| Type | Catégorie | Rôle |
|---|---|---|
| `i8` | Entier signé | Petit entier positif ou négatif |
| `i16` | Entier signé | Entier signé sur 16 bits |
| `i32` | Entier signé | Entier généraliste par défaut |
| `i64` | Entier signé | Grand entier signé |
| `i128` | Entier signé | Très grand entier signé |
| `isize` | Entier signé | Taille dépendante de l'architecture |
| `u8` | Entier non signé | Entier de 0 à 255 |
| `u16` | Entier non signé | Entier positif sur 16 bits |
| `u32` | Entier non signé | Entier positif sur 32 bits |
| `u64` | Entier non signé | Grand entier positif |
| `u128` | Entier non signé | Très grand entier positif |
| `usize` | Entier non signé | Tailles et index en mémoire |
| `f32` | Flottant | Nombre décimal sur 32 bits |
| `f64` | Flottant | Nombre décimal sur 64 bits |
| `bool` | Booléen | `true` ou `false` |
| `char` | Caractère | Un caractère Unicode |
| `String` | Chaîne possédée | Texte modifiable |
| `&str` | Chaîne empruntée | Référence vers du texte |

---

# 2. LES ENTIERS SIGNÉS : i8 À i128

Le préfixe `i` signifie *integer signed*.

Un entier signé peut contenir :
- Des nombres négatifs.
- Zéro.
- Des nombres positifs.

Chaque type possède une taille précise en bits.

| Type | Taille | Valeur minimale | Valeur maximale |
|---|---:|---:|---:|
| `i8` | 8 bits | -128 | 127 |
| `i16` | 16 bits | -32 768 | 32 767 |
| `i32` | 32 bits | -2 147 483 648 | 2 147 483 647 |
| `i64` | 64 bits | -9 223 372 036 854 775 808 | 9 223 372 036 854 775 807 |
| `i128` | 128 bits | -2¹²⁷ | 2¹²⁷ - 1 |
| `isize` | 32 ou 64 bits | Dépend de la plateforme | Dépend de la plateforme |

### Comprendre les différences

- `i8` : valeurs très petites, comme certains nombres de température.
- `i16` : valeurs signées de petite taille.
- `i32` : choix général pour les nombres entiers.
- `i64` : grandes valeurs entières.
- `i128` : valeurs extrêmement grandes.
- `isize` : utilisé notamment pour représenter des distances et index signés liés à la mémoire.

### Exemple pratique

```rust
fn main() {
    let a: i8 = -100;
    let b: i16 = -30000;
    let c: i32 = 200000;
    let d: i64 = 9000000000;
    let e: i128 = 170000000000000000000;

    println!("{a}");
    println!("{b}");
    println!("{c}");
    println!("{d}");
    println!("{e}");
}
```

---

# 3. LES ENTIERS NON SIGNÉS : u8 À u128

Le préfixe `u` signifie *unsigned integer*.

Contrairement aux entiers signés, les entiers non signés ne peuvent pas contenir de valeurs négatives.

Ils commencent à zéro.

| Type | Taille | Valeur minimale | Valeur maximale |
|---|---:|---:|---:|
| `u8` | 8 bits | 0 | 255 |
| `u16` | 16 bits | 0 | 65 535 |
| `u32` | 32 bits | 0 | 4 294 967 295 |
| `u64` | 64 bits | 0 | 18 446 744 073 709 551 615 |
| `u128` | 128 bits | 0 | 2¹²⁸ - 1 |
| `usize` | 32 ou 64 bits | 0 | Dépend de la plateforme |

### Comprendre les différences

- `u8` : très utilisé pour représenter des octets.
- `u16` : petites valeurs positives.
- `u32` : nombres positifs de taille moyenne.
- `u64` : grands nombres positifs.
- `u128` : très grands nombres positifs.
- `usize` : particulièrement utilisé pour les index de tableaux et les tailles de collections.

### Exemple pratique

```rust
fn main() {
    let a: u8 = 255;
    let b: u16 = 60000;
    let c: u32 = 4000000000;
    let d: u64 = 18000000000000000000;
    let e: u128 = 300000000000000000000000000000;

    println!("{a}");
    println!("{b}");
    println!("{c}");
    println!("{d}");
    println!("{e}");
}
```

---

# 4. COMPRENDRE LES DIFFÉRENCES ENTRE i ET u

| Critère | i (signé) | u (non signé) |
|---|---|---|
| Négatif | Oui | Non |
| Zéro | Oui | Oui |
| Positif | Oui | Oui |
| Exemple | `i8` | `u8` |
| Plage sur 8 bits | -128 à 127 | 0 à 255 |

### Exemple

```rust
fn main() {
    let nombre1: i8 = -50;
    let nombre2: u8 = 200;

    println!("{nombre1}");
    println!("{nombre2}");
}
```

Attention :

```rust
let age: u8 = -20;
```

Cette déclaration provoque une erreur : `u8` ne peut pas contenir de nombre négatif.

---

# 5. LES NOMBRES FLOTTANTS : f32 ET f64

Les nombres flottants permettent de représenter des nombres avec une partie décimale.

| Type | Taille | Précision approximative |
|---|---:|---|
| `f32` | 32 bits | Environ 6 à 9 chiffres significatifs |
| `f64` | 64 bits | Environ 15 à 17 chiffres significatifs |

### f32

Utilise 32 bits.

```rust
let prix: f32 = 19.99;
```

### f64

Utilise 64 bits.

```rust
let distance: f64 = 1250.758963;
```

### Exemple complet

```rust
fn main() {
    let a: f32 = 3.14;
    let b: f64 = 3.141592653589793;

    println!("{a}");
    println!("{b}");
}
```

À retenir :
- `f32` consomme 4 octets.
- `f64` consomme 8 octets.
- `f64` est le type flottant par défaut en Rust.

Les flottants sont approximatifs : ils ne conviennent pas toujours aux calculs financiers exigeant une représentation décimale exacte.

---

# 6. LE TYPE BOOL

`bool` représente une valeur logique.

Il possède uniquement deux possibilités :

| Valeur | Signification |
|---|---|
| `true` | Vrai |
| `false` | Faux |

Taille : 1 octet en mémoire pour une valeur `bool`.

### Exemple

```rust
fn main() {
    let connecte: bool = true;
    let bloque: bool = false;

    println!("{connecte}");
    println!("{bloque}");
}
```

Utilisation :
- Conditions.
- Vérifications.
- États d'une application.
- Autorisations.
- Connexion d'un utilisateur.

---

# 7. LE TYPE CHAR

`char` représente un seul caractère Unicode.

Il occupe 4 octets.

Contrairement à certains langages, un `char` Rust peut représenter des caractères Unicode qui ne sont pas des lettres latines.

### Exemple

```rust
fn main() {
    let lettre: char = 'A';
    let symbole: char = '€';
    let emoji: char = '🦀';

    println!("{lettre}");
    println!("{symbole}");
    println!("{emoji}");
}
```

Attention à la syntaxe :

```rust
let a: char = 'A';
let b: &str = "A";
```

- `'A'` : un caractère.
- `"A"` : une chaîne de caractères.

---

# 8. LES CHAÎNES DE CARACTÈRES : STRING ET &str

Rust distingue les chaînes possédées et les références vers des chaînes.

## String

`String` est une chaîne de caractères possédée, modifiable et extensible.

Elle utilise une allocation dynamique sur le Heap.

```rust
fn main() {
    let mut nom = String::from("Nathan");

    nom.push_str(" Rust");

    println!("{nom}");
}
```

Résultat :

```text
Nathan Rust
```

## &str

`&str` est une référence vers une séquence de caractères UTF-8.

```rust
fn main() {
    let nom: &str = "Nathan";

    println!("{nom}");
}
```

### Différences

| String | &str |
|---|---|
| Possède les données | Emprunte les données |
| Peut être modifiée avec `mut` | Ne permet pas de modifier le texte |
| Peut grandir | Vue sur une séquence de longueur déterminée |
| Stockage dynamique possible sur le Heap | Référence vers des données UTF-8 |

---

# 9. LES TYPES COMPOSÉS

## Tuple

Un tuple regroupe plusieurs valeurs, qui peuvent être de types différents.

```rust
let utilisateur: (&str, i32, bool) = ("Nathan", 28, true);
```

Accès aux éléments :

```rust
println!("{}", utilisateur.0);
println!("{}", utilisateur.1);
println!("{}", utilisateur.2);
```

## Array

Un tableau contient des éléments de même type et possède une taille fixe.

```rust
let nombres: [i32; 4] = [10, 20, 30, 40];
```

Syntaxe :

`[Type; Nombre_d_elements]`

## Vec

Un vecteur est une collection dynamique.

```rust
let mut nombres: Vec<i32> = vec![10, 20, 30];

nombres.push(40);
```

Contrairement à un tableau classique, il peut grandir ou rétrécir.

---

# 10. LES TYPES OPTION ET RESULT

## Option<T>

Représente une valeur qui peut être présente ou absente.

- `Some(value)` : valeur présente.
- `None` : valeur absente.

```rust
let age: Option<i32> = Some(28);

let age_inconnu: Option<i32> = None;
```

## Result<T, E>

Représente le résultat d'une opération qui peut réussir ou échouer.

- `Ok(value)` : succès.
- `Err(error)` : erreur.

```rust
let resultat: Result<i32, String> = Ok(200);

let erreur: Result<i32, String> =
    Err(String::from("Une erreur est survenue"));
```

---

# 11. TABLEAU FINAL DE TOUS LES TYPES

| Type | Catégorie | Taille |
|---|---|---:|
| `i8` | Entier signé | 8 bits |
| `i16` | Entier signé | 16 bits |
| `i32` | Entier signé | 32 bits |
| `i64` | Entier signé | 64 bits |
| `i128` | Entier signé | 128 bits |
| `isize` | Entier signé dépendant de l'architecture | 32 ou 64 bits |
| `u8` | Entier non signé | 8 bits |
| `u16` | Entier non signé | 16 bits |
| `u32` | Entier non signé | 32 bits |
| `u64` | Entier non signé | 64 bits |
| `u128` | Entier non signé | 128 bits |
| `usize` | Entier non signé dépendant de l'architecture | 32 ou 64 bits |
| `f32` | Flottant | 32 bits |
| `f64` | Flottant | 64 bits |
| `bool` | Booléen | 1 octet |
| `char` | Caractère Unicode | 4 octets |
| `String` | Chaîne possédée | Dynamique |
| `&str` | Référence vers une chaîne | Taille d'une référence |
| `()` | Type unité | 0 octet |

---

# 12. COMMENT VÉRIFIER LA TAILLE D'UN TYPE EN PRATIQUE ?

Rust fournit `std::mem::size_of`.

Cette fonction permet de connaître la taille d'un type en octets.

```rust
use std::mem::size_of;

fn main() {
    println!("i8   : {} octets", size_of::<i8>());
    println!("i16  : {} octets", size_of::<i16>());
    println!("i32  : {} octets", size_of::<i32>());
    println!("i64  : {} octets", size_of::<i64>());
    println!("i128 : {} octets", size_of::<i128>());

    println!("u8   : {} octets", size_of::<u8>());
    println!("u16  : {} octets", size_of::<u16>());
    println!("u32  : {} octets", size_of::<u32>());
    println!("u64  : {} octets", size_of::<u64>());
    println!("u128 : {} octets", size_of::<u128>());

    println!("f32  : {} octets", size_of::<f32>());
    println!("f64  : {} octets", size_of::<f64>());

    println!("bool : {} octet", size_of::<bool>());
    println!("char : {} octets", size_of::<char>());
}
```

---

# 13. LES LIMITES DES TYPES : TESTER AVEC MIN ET MAX

Rust permet également de récupérer les limites numériques avec `MIN` et `MAX`.

```rust
fn main() {
    println!("i8 minimum : {}", i8::MIN);
    println!("i8 maximum : {}", i8::MAX);

    println!("i128 minimum : {}", i128::MIN);
    println!("i128 maximum : {}", i128::MAX);

    println!("u8 minimum : {}", u8::MIN);
    println!("u8 maximum : {}", u8::MAX);

    println!("u128 minimum : {}", u128::MIN);
    println!("u128 maximum : {}", u128::MAX);
}
```

Cela permet de vérifier directement les valeurs minimales et maximales supportées par chaque type entier.

---

# 14. À RETENIR ABSOLUMENT

1. `i` signifie entier signé : négatif, zéro ou positif.
2. `u` signifie entier non signé : zéro ou positif.
3. `8`, `16`, `32`, `64`, `128` représentent le nombre de bits.
4. `isize` et `usize` dépendent de l'architecture de la plateforme.
5. `f32` et `f64` représentent des nombres flottants.
6. `bool` représente vrai ou faux.
7. `char` représente un caractère Unicode.
8. `String` possède ses données.
9. `&str` est une référence vers du texte.
10. `Vec<T>` représente une collection dynamique.
11. `[T; N]` représente un tableau de taille fixe.
12. `Option<T>` représente une valeur éventuellement absente.
13. `Result<T, E>` représente une opération susceptible d'échouer.

**Important :** `i128` et `u128` sont les plus grands types entiers primitifs fournis par Rust. Pour représenter des nombres encore plus grands, il faut utiliser des bibliothèques spécialisées proposant des entiers de précision arbitraire.
