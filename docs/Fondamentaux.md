# 🦀 RUST — LES FONDAMENTAUX À MAÎTRISER

# 1. LES INCONTOURNABLES À RETENIR

Avant de mémoriser tous les types, il faut connaître ces notions. Elles constituent la base de Rust.

| Notion | Rôle | À retenir |
|---|---|---|
| `let` | Déclare une variable | Variable immuable par défaut |
| `mut` | Rend une variable modifiable | Autorise la modification de sa valeur |
| `const` | Déclare une constante | Valeur obligatoire à la déclaration |
| `i32` | Entier signé | Peut être positif ou négatif |
| `u32` | Entier non signé | Uniquement positif ou nul |
| `f32` | Nombre décimal | Précision simple |
| `f64` | Nombre décimal | Précision double, type flottant par défaut |
| `bool` | Valeur booléenne | `true` ou `false` |
| `char` | Caractère Unicode | Utilise des apostrophes simples |
| `String` | Chaîne de caractères modifiable | Stockage dynamique sur le Heap |
| `&str` | Référence vers une chaîne de caractères | Généralement une chaîne empruntée |
| `Copy` | Copie automatique de certaines valeurs | L'ancienne variable reste utilisable |
| `Move` | Transfert de propriété | L'ancienne variable n'est plus utilisable |
| `Clone` | Crée une copie indépendante | L'original reste utilisable |
| `&` | Emprunt immuable | Permet de lire sans prendre la propriété |
| `&mut` | Emprunt mutable | Permet de modifier sans prendre la propriété |
| `fn` | Déclare une fonction | Permet de structurer le programme |
| `if / else` | Conditions | Exécute du code selon une condition |
| `loop` | Boucle infinie | Continue jusqu'à un `break` |
| `while` | Boucle conditionnelle | Continue tant que la condition est vraie |
| `for` | Boucle d'itération | Parcourt une collection ou une plage |
| `match` | Correspondance de motifs | Permet de traiter plusieurs possibilités |
| `Option<T>` | Valeur éventuellement absente | `Some` ou `None` |
| `Result<T, E>` | Résultat pouvant échouer | `Ok` ou `Err` |
| `struct` | Structure de données | Regroupe plusieurs champs |
| `enum` | Énumération | Définit plusieurs variantes possibles |
| `impl` | Bloc d'implémentation | Associe des méthodes à un type |
| `trait` | Comportement partagé | Définit des fonctionnalités communes |
| `mod` | Module | Organise le code |
| `pub` | Visibilité publique | Rend un élément accessible depuis l'extérieur |
| `use` | Importation | Permet d'utiliser un élément sans son chemin complet |

---

# 2. LES TYPES NUMÉRIQUES EN RUST

Rust distingue principalement deux catégories d'entiers :

- Les entiers signés : `i`
- Les entiers non signés : `u`

## 2.1 Les entiers signés : i8, i16, i32, i64, i128, isize

Le préfixe `i` signifie *integer signed*.

Ces types peuvent stocker des nombres négatifs, zéro et des nombres positifs.

| Type | Taille mémoire | Valeur minimale | Valeur maximale |
|---|---:|---:|---:|
| `i8` | 8 bits | -128 | 127 |
| `i16` | 16 bits | -32 768 | 32 767 |
| `i32` | 32 bits | -2 147 483 648 | 2 147 483 647 |
| `i64` | 64 bits | -2⁶³ | 2⁶³ - 1 |
| `i128` | 128 bits | -2¹²⁷ | 2¹²⁷ - 1 |
| `isize` | Architecture dépendante | Dépend de la plateforme | Dépend de la plateforme |

### Exemple

```rust
fn main() {
    let temperature: i8 = -10;
    let age: i32 = 28;
    let population: i64 = 1_000_000;

    println!("Température : {temperature}");
    println!("Âge : {age}");
    println!("Population : {population}");
}
```

**Quand les utiliser ?**

- `i8` : petites valeurs signées.
- `i16` : valeurs signées nécessitant davantage de capacité.
- `i32` : entier généraliste, type entier par défaut.
- `i64` : grandes valeurs entières.
- `i128` : calculs nécessitant de très grandes valeurs.
- `isize` : tailles et index liés à l'architecture mémoire.

## 2.2 Les entiers non signés : u8, u16, u32, u64, u128, usize

Le préfixe `u` signifie *unsigned integer*.

Ces types ne peuvent pas représenter de nombres négatifs.

| Type | Taille mémoire | Valeur minimale | Valeur maximale |
|---|---:|---:|---:|
| `u8` | 8 bits | 0 | 255 |
| `u16` | 16 bits | 0 | 65 535 |
| `u32` | 32 bits | 0 | 4 294 967 295 |
| `u64` | 64 bits | 0 | 2⁶⁴ - 1 |
| `u128` | 128 bits | 0 | 2¹²⁸ - 1 |
| `usize` | Architecture dépendante | 0 | Dépend de la plateforme |

### Exemple

```rust
fn main() {
    let age: u8 = 28;
    let score: u16 = 1500;
    let population: u64 = 8_000_000_000;

    println!("Âge : {age}");
    println!("Score : {score}");
    println!("Population : {population}");
}
```

**Quand les utiliser ?**

- `u8` : octets, valeurs comprises entre 0 et 255.
- `u16` : petites valeurs positives.
- `u32` : valeurs positives de taille moyenne.
- `u64` : grandes valeurs positives.
- `u128` : très grandes valeurs positives.
- `usize` : index de tableaux, vecteurs et tailles de collections.

### Différence entre i8 et u8

```rust
let nombre1: i8 = -10;
let nombre2: u8 = 10;
```

Ceci est valide.

En revanche :

```rust
let nombre: u8 = -10;
```

Provoque une erreur : `u8` ne peut pas représenter une valeur négative.

---

# 3. LES NOMBRES À VIRGULE : f32 ET f64

Rust possède deux principaux types flottants.

| Type | Taille | Description |
|---|---:|---|
| `f32` | 32 bits | Précision simple |
| `f64` | 64 bits | Précision double |

`f64` est le type flottant utilisé par défaut lorsque Rust doit inférer le type d'un nombre décimal.

### Exemple

```rust
fn main() {
    let prix: f32 = 19.99;
    let distance: f64 = 1250.758;

    println!("Prix : {prix}");
    println!("Distance : {distance}");
}
```

### Différence

- `f32` consomme moins de mémoire.
- `f64` offre généralement une meilleure précision.
- Pour les calculs scientifiques, `f64` est souvent préférable.

Attention : les nombres flottants ne représentent pas toujours exactement les nombres décimaux. Pour les calculs financiers, il est souvent préférable d'utiliser des entiers représentant les unités minimales (par exemple, les centimes).

---

# 4. LES TYPES DE DONNÉES SIMPLES

## 4.1 bool

Représente une valeur logique.

Il existe uniquement deux possibilités :

- `true` : vrai.
- `false` : faux.

```rust
fn main() {
    let est_connecte: bool = true;
    let est_majeur: bool = false;

    println!("{est_connecte}");
    println!("{est_majeur}");
}
```

Utilisation : conditions, authentification, vérifications, états, etc.

## 4.2 char

Représente un caractère Unicode.

Il utilise des apostrophes simples.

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

Attention à ne pas confondre :

```rust
let lettre: char = 'A';
let texte: &str = "A";
```

`char` représente un caractère Unicode, tandis que `&str` représente une chaîne de caractères.

---

# 5. LES CHAÎNES DE CARACTÈRES : STRING ET &str

C'est une distinction très importante en Rust.

## 5.1 String

`String` représente une chaîne de caractères possédée et modifiable.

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

## 5.2 &str

`&str` est une référence vers une séquence de caractères UTF-8.

```rust
fn main() {
    let nom: &str = "Nathan";

    println!("{nom}");
}
```

Une chaîne littérale comme `"Nathan"` possède généralement une durée de vie statique.

## 5.3 Différence entre String et &str

| String | &str |
|---|---|
| Possède ses données | Emprunte des données |
| Peut être modifiée si déclarée `mut` | Ne permet pas de modifier les caractères |
| Stockage dynamique possible sur le Heap | Référence vers une séquence UTF-8 |
| Peut grandir | Ne possède pas de capacité de croissance |

---

# 6. COPY, MOVE ET CLONE : LA PROPRIÉTÉ EN RUST

C'est l'un des concepts les plus importants du langage.

## 6.1 Copy

Certains types implémentent automatiquement le trait `Copy`.

Lorsqu'on affecte une valeur à une autre variable, Rust copie la valeur.

```rust
fn main() {
    let age1: i32 = 28;

    let age2 = age1;

    println!("age1 : {age1}");
    println!("age2 : {age2}");
}
```

Résultat :

```text
age1 : 28
age2 : 28
```

Les deux variables restent utilisables.

Exemples de types qui implémentent généralement `Copy` :

- Entiers : `i8`, `i16`, `i32`, `i64`, `i128`, `u8`, `u16`, `u32`, `u64`, `u128`, `isize`, `usize`.
- Flottants : `f32`, `f64`.
- Booléens : `bool`.
- Caractères : `char`.
- Certains types composés de valeurs `Copy`, comme les tuples dont tous les éléments sont `Copy`.

## 6.2 Move

Le Move transfère la propriété d'une valeur d'une variable vers une autre.

```rust
fn main() {
    let nom1 = String::from("Nathan");

    let nom2 = nom1;

    println!("{nom2}");
}
```

Résultat :

```text
Nathan
```

Mais si on ajoute :

```rust
println!("{nom1}");
```

Rust provoque une erreur de compilation.

Pourquoi ?

Parce que `nom1` a transféré sa propriété à `nom2`.

## 6.3 Clone

`clone()` permet de créer une copie indépendante.

```rust
fn main() {
    let nom1 = String::from("Nathan");

    let nom2 = nom1.clone();

    println!("nom1 : {nom1}");
    println!("nom2 : {nom2}");
}
```

Résultat :

```text
nom1 : Nathan
nom2 : Nathan
```

Les deux variables possèdent désormais leur propre chaîne.

---

# 7. LES RÉFÉRENCES ET LES EMPRUNTS

Rust permet d'utiliser une valeur sans en transférer la propriété.

C'est ce qu'on appelle le borrowing (emprunt).

## 7.1 Référence immuable : &

```rust
fn main() {
    let nom = String::from("Nathan");

    let reference = &nom;

    println!("{nom}");
    println!("{reference}");
}
```

La référence permet de consulter la valeur sans en devenir propriétaire.

## 7.2 Référence mutable : &mut

```rust
fn main() {
    let mut nom = String::from("Nathan");

    let reference = &mut nom;

    reference.push_str(" Rust");

    println!("{nom}");
}
```

Résultat :

```text
Nathan Rust
```

La référence mutable permet de modifier la valeur empruntée.

## 7.3 Les règles fondamentales du borrowing

À un instant donné, Rust autorise :

- Plusieurs références immuables (`&T`).
- OU une seule référence mutable (`&mut T`).

Il interdit de combiner simultanément des références immuables et une référence mutable sur la même donnée lorsque leurs emprunts se chevauchent.

Ces règles permettent notamment d'éviter certaines erreurs de mémoire et de concurrence.

---

# 8. LES TYPES COMPOSÉS

Rust possède deux grandes catégories de types composés : les tuples et les tableaux.

## 8.1 Tuple

Un tuple permet de regrouper plusieurs valeurs de types différents.

```rust
fn main() {
    let utilisateur = ("Nathan", 28, true);

    println!("{:?}", utilisateur);
}
```

On peut accéder aux éléments avec leur index :

```rust
fn main() {
    let utilisateur = ("Nathan", 28, true);

    let nom = utilisateur.0;
    let age = utilisateur.1;
    let connecte = utilisateur.2;

    println!("{nom}");
    println!("{age}");
    println!("{connecte}");
}
```

## 8.2 Array (tableau)

Un tableau contient plusieurs éléments du même type.

Sa taille est fixe.

```rust
fn main() {
    let nombres: [i32; 4] = [10, 20, 30, 40];

    println!("{}", nombres[0]);
    println!("{}", nombres[1]);
}
```

Syntaxe :

```rust
let nom_tableau: [type; taille] = [valeurs];
```

Exemple :

```rust
let ages: [u8; 3] = [18, 20, 25];
```

## 8.3 Vector (Vec)

Un vecteur ressemble à un tableau, mais sa taille peut évoluer.

```rust
fn main() {
    let mut nombres: Vec<i32> = vec![10, 20, 30];

    nombres.push(40);

    println!("{:?}", nombres);
}
```

Résultat :

```text
[10, 20, 30, 40]
```

Différence :

| Array | Vec |
|---|---|
| Taille fixe | Taille dynamique |
| Même type pour tous les éléments | Même type pour tous les éléments |
| Type `[T; N]` | Type `Vec<T>` |

---

# 9. LES TYPES PARTICULIERS : OPTION ET RESULT

## 9.1 Option<T>

Permet de représenter une valeur qui peut être présente ou absente.

Deux variantes :

- `Some(value)` : une valeur existe.
- `None` : aucune valeur.

```rust
fn main() {
    let age: Option<i32> = Some(28);

    let age_inconnu: Option<i32> = None;

    println!("{:?}", age);
    println!("{:?}", age_inconnu);
}
```

Pourquoi Option ?

Rust ne possède pas de valeur `null` universelle comme certains autres langages.

`Option<T>` permet de gérer explicitement l'absence d'une valeur.

## 9.2 Result<T, E>

Permet de représenter une opération qui peut réussir ou échouer.

Deux variantes :

- `Ok(value)` : opération réussie.
- `Err(error)` : opération échouée.

```rust
fn division(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("Division par zéro impossible"));
    }

    Ok(a / b)
}

fn main() {
    let resultat = division(10.0, 2.0);

    println!("{:?}", resultat);
}
```

Résultat :

```text
Ok(5.0)
```

---

# 10. LES STRUCTURES ET LES ÉNUMÉRATIONS

## 10.1 struct

Une structure permet de regrouper plusieurs informations sous un même type.

```rust
struct Utilisateur {
    nom: String,
    age: u8,
    actif: bool,
}

fn main() {
    let utilisateur = Utilisateur {
        nom: String::from("Nathan"),
        age: 28,
        actif: true,
    };

    println!("{}", utilisateur.nom);
}
```

## 10.2 enum

Une énumération permet de définir plusieurs variantes possibles.

```rust
enum Statut {
    EnAttente,
    EnCours,
    Termine,
}

fn main() {
    let statut = Statut::EnCours;

    match statut {
        Statut::EnAttente => println!("En attente"),
        Statut::EnCours => println!("En cours"),
        Statut::Termine => println!("Terminé"),
    }
}
```

---

# 11. LES FONCTIONS

Une fonction permet de regrouper des instructions réutilisables.

```rust
fn saluer() {
    println!("Bonjour !");
}

fn main() {
    saluer();
}
```

## Fonction avec paramètres

```rust
fn addition(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let resultat = addition(10, 20);

    println!("{resultat}");
}
```

À retenir :

- `fn` : déclaration d'une fonction.
- `a: i32` : paramètre avec son type.
- `-> i32` : type de retour.
- `a + b` : expression retournée implicitement.

---

# 12. LES CONDITIONS ET LES BOUCLES

## if / else

```rust
fn main() {
    let age = 20;

    if age >= 18 {
        println!("Majeur");
    } else {
        println!("Mineur");
    }
}
```

## loop

Boucle infinie jusqu'à `break`.

```rust
fn main() {
    let mut compteur = 0;

    loop {
        compteur += 1;

        if compteur == 5 {
            break;
        }
    }
}
```

## while

```rust
fn main() {
    let mut compteur = 0;

    while compteur < 5 {
        compteur += 1;
    }
}
```

## for

```rust
fn main() {
    for nombre in 1..5 {
        println!("{nombre}");
    }
}
```

Attention :

- `1..5` va de 1 à 4.
- `1..=5` va de 1 à 5.

---

# 13. LES MOTS-CLÉS IMPORTANTS

| Mot-clé | Rôle |
|---|---|
| `let` | Déclarer une variable |
| `mut` | Autoriser la modification |
| `const` | Déclarer une constante |
| `fn` | Déclarer une fonction |
| `return` | Retourner une valeur |
| `if` | Condition |
| `else` | Alternative |
| `match` | Correspondance de motifs |
| `loop` | Boucle infinie |
| `while` | Boucle conditionnelle |
| `for` | Boucle d'itération |
| `break` | Quitter une boucle |
| `continue` | Passer à l'itération suivante |
| `struct` | Déclarer une structure |
| `enum` | Déclarer une énumération |
| `impl` | Implémenter des méthodes |
| `trait` | Définir un comportement |
| `pub` | Rendre public |
| `use` | Importer |
| `mod` | Déclarer un module |
| `self` | Référence à l'instance courante ou au module courant selon le contexte |
| `Self` | Type de l'implémentation courante |
| `as` | Conversion ou renommage selon le contexte |
| `type` | Définir un alias de type |
| `where` | Ajouter des contraintes de types |
| `unsafe` | Entrer dans un contexte unsafe |
| `async` | Déclarer une fonction ou un bloc asynchrone |
| `await` | Attendre une opération asynchrone |

---

# 14. CONVERSIONS DE TYPES

Rust ne convertit pas automatiquement tous les types numériques.

On utilise notamment `as` pour certaines conversions.

```rust
fn main() {
    let age: i32 = 28;

    let age_decimal: f64 = age as f64;

    println!("{age_decimal}");
}
```

Attention : certaines conversions peuvent entraîner une perte de données ou un changement de valeur.

Pour les conversions contrôlées, on peut aussi utiliser les méthodes comme `try_from()`.

```rust
use std::convert::TryFrom;

fn main() {
    let nombre: i32 = 100;

    let resultat = u8::try_from(nombre);

    println!("{:?}", resultat);
}
```

---

# 15. TABLEAU RÉCAPITULATIF GÉNÉRAL

| Famille | Types | Utilisation |
|---|---|---|
| Entiers signés | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | Nombres négatifs et positifs |
| Entiers non signés | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | Nombres positifs et zéro |
| Flottants | `f32`, `f64` | Nombres décimaux |
| Booléen | `bool` | Vrai ou faux |
| Caractère | `char` | Un caractère Unicode |
| Chaîne possédée | `String` | Texte possédé et modifiable |
| Chaîne empruntée | `&str` | Référence vers du texte |
| Tableau | `[T; N]` | Collection de taille fixe |
| Vecteur | `Vec<T>` | Collection dynamique |
| Tuple | `(T1, T2, ...)` | Regroupement de valeurs |
| Option | `Option<T>` | Valeur facultative |
| Result | `Result<T, E>` | Résultat avec possibilité d'erreur |
| Structure | `struct` | Regroupement de champs |
| Énumération | `enum` | Plusieurs variantes |

---

# 16. CE QU'IL FAUT ABSOLUMENT MAÎTRISER AVANT D'ALLER PLUS LOIN

Voici l'ordre dans lequel je recommande d'apprendre Rust :

1. Variables : `let`, `mut`, `const`.
2. Types primitifs : `i32`, `u32`, `f64`, `bool`, `char`.
3. Chaînes : `String` et `&str`.
4. Ownership : propriété des données.
5. Copy, Move et Clone.
6. Borrowing : `&` et `&mut`.
7. Fonctions et paramètres.
8. Conditions et boucles.
9. Tuples, tableaux et vecteurs.
10. Structures et énumérations.
11. Option et Result.
12. Traits, méthodes et modules.
13. Gestion des erreurs.
14. Génériques et lifetimes.
15. Programmation asynchrone.

**CONSEIL FINAL :**

Ne cherche pas uniquement à mémoriser les noms des types. Essaie de comprendre pourquoi Rust possède chacun d'eux, comment ils occupent la mémoire et comment ils interagissent avec l'ownership.

C'est cette compréhension qui te permettra de programmer efficacement en Rust.
