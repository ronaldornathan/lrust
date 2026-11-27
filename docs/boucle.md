# 🦀 RUST — LES BOUCLES (LOOPS)

Les boucles permettent de répéter un bloc d'instructions plusieurs fois sans avoir à réécrire le même code.

Rust propose principalement trois types de boucles :

1. `while` : répète tant qu'une condition est vraie.
2. `for` : parcourt une plage de valeurs ou une collection.
3. `loop` : répète indéfiniment jusqu'à ce qu'on lui demande de s'arrêter.

---

# 1. LA BOUCLE WHILE

## Définition

`while` signifie « tant que ».

Elle permet d'exécuter un bloc de code tant qu'une condition est vraie (`true`).

Dès que la condition devient fausse (`false`), la boucle s'arrête automatiquement.

### Syntaxe

```rust
while condition {
    // Instructions à répéter
}
```

### Exemple

```rust
fn main() {
    let mut vie: i32 = 3;

    while vie < 13 {
        println!("{vie}");
        vie += 1;
    }
}
```

### Résultat

```text
3
4
5
6
7
8
9
10
11
12
```

### Explication du fonctionnement

1. `let mut vie: i32 = 3;` : on crée une variable mutable initialisée à 3.
2. `while vie < 13` : Rust vérifie si `vie` est inférieur à 13.
3. `println!("{vie}");` : si la condition est vraie, on affiche la valeur.
4. `vie += 1;` : on augmente la valeur de 1.
5. Rust revient vérifier la condition.
6. Lorsque `vie` atteint 13, la condition devient fausse et la boucle s'arrête.

**Attention :** si tu oublies `vie += 1`, la condition restera toujours vraie et ta boucle risque de tourner indéfiniment.

### À quoi sert while ?

- Répéter une action jusqu'à ce qu'une condition change.
- Attendre qu'un utilisateur effectue une action.
- Parcourir une situation dont on ne connaît pas forcément le nombre d'itérations à l'avance.
- Gérer des compteurs et des états.

---

# 2. LA BOUCLE FOR

## Définition

`for` permet de parcourir une plage de valeurs ou une collection.

Contrairement à `while`, on n'a généralement pas besoin de gérer manuellement un compteur.

### Exemple simple

```rust
fn main() {
    for i in 1..10 {
        println!("{i}");
    }
}
```

### Résultat

```text
1
2
3
4
5
6
7
8
9
```

### Explication

- `for` : démarre une boucle.
- `i` : variable qui reçoit chaque valeur de la plage.
- `in` : indique la plage ou collection à parcourir.
- `1..10` : plage commençant à 1 et s'arrêtant avant 10.

À chaque itération, `i` reçoit la valeur suivante.

## 2.1 Comprendre les plages : .. et ..=

Rust utilise deux opérateurs importants pour définir des plages.

| Syntaxe  | Signification | Exemple de valeurs |
| -------- | ------------- | ------------------ |
| `1..10`  | 10 est exclu  | 1 à 9              |
| `1..=10` | 10 est inclus | 1 à 10             |
| `0..5`   | 5 est exclu   | 0 à 4              |
| `0..=5`  | 5 est inclus  | 0 à 5              |

Exemple :

```rust
fn main() {
    for i in 1..=10 {
        println!("{i}");
    }
}
```

Ici, 10 sera également affiché.

---

# 3. STEP_BY : CONTRÔLER LES PAS D'UNE BOUCLE

## Définition

`step_by()` permet de définir le nombre de positions à avancer entre deux itérations.

C'est pratique lorsqu'on veut sauter certaines valeurs.

### Exemple

```rust
fn main() {
    for i in (1..10).step_by(2) {
        println!("{i}");
    }
}
```

### Résultat

```text
1
3
5
7
9
```

### Explication

- `(1..10)` : crée une plage de 1 à 9.
- `.step_by(2)` : avance de 2 positions à chaque itération.

On obtient donc :

| Itération | Valeur de i |
| --------- | ----------: |
| 1         |           1 |
| 2         |           3 |
| 3         |           5 |
| 4         |           7 |
| 5         |           9 |

Autres exemples :

```rust
fn main() {
    // Avance de 1
    for i in (0..10).step_by(1) {
        println!("{i}");
    }

    // Avance de 2
    for i in (0..10).step_by(2) {
        println!("{i}");
    }

    // Avance de 3
    for i in (0..10).step_by(3) {
        println!("{i}");
    }
}
```

Résultats respectifs :

```text
0 1 2 3 4 5 6 7 8 9

0 2 4 6 8

0 3 6 9
```

**À retenir :** `step_by()` définit un intervalle de progression, pas un nombre de valeurs à supprimer.

---

# 4. CONTINUE : PASSER À L'ITÉRATION SUIVANTE

## Définition

`continue` permet d'interrompre immédiatement l'itération actuelle et de passer directement à la suivante.

Cela permet d'exclure certaines valeurs sans arrêter complètement la boucle.

### Exemple

```rust
fn main() {
    for i in 0..10 {
        if i == 5 {
            continue;
        }

        println!("{i}");
    }
}
```

### Résultat

```text
0
1
2
3
4
6
7
8
9
```

La valeur 5 n'est pas affichée.

### Explication

Lorsque `i == 5` :

1. Rust entre dans le `if`.
2. `continue` est exécuté.
3. Le reste du code de cette itération est ignoré.
4. La boucle reprend avec la valeur suivante.

### Exemple : ton cas avec 2036

```rust
fn main() {
    for i in (0..100).step_by(1) {
        if 2026 + i == 2036 {
            println!("Un saut !");
            continue;
        }

        println!("Bonne année {}", 2026 + i);
    }
}
```

Résultat autour de l'année recherchée :

```text
Bonne année 2034
Bonne année 2035
Un saut !
Bonne année 2037
Bonne année 2038
```

**Important :** après `continue`, Rust ne revient pas au début du programme. Il passe simplement à l'itération suivante de la boucle.

---

# 5. BREAK : ARRÊTER UNE BOUCLE

## Définition

Contrairement à `continue`, `break` arrête complètement la boucle dans laquelle il est exécuté.

### Exemple

```rust
fn main() {
    for i in 0..10 {
        if i == 5 {
            break;
        }

        println!("{i}");
    }
}
```

### Résultat

```text
0
1
2
3
4
```

Lorsque `i` atteint 5, la boucle s'arrête.

### Différence entre continue et break

| Instruction | Fonctionnement                                    |
| ----------- | ------------------------------------------------- |
| `continue`  | Ignore l'itération actuelle et continue la boucle |
| `break`     | Quitte immédiatement la boucle                    |

À retenir :

- `continue` = passer.
- `break` = arrêter.

---

# 6. LES BOUCLES IMBRIQUÉES (NESTED LOOPS)

## Définition

Une boucle imbriquée est une boucle placée à l'intérieur d'une autre boucle.

La boucle intérieure s'exécute entièrement pour chaque itération de la boucle extérieure.

### Exemple : table de multiplication

```rust
fn main() {
    for table in 0..=10 {
        for j in 0..=10 {
            println!("{} x {} = {}", table, j, table * j);
        }
    }
}
```

### Explication

- `table` représente la première valeur.
- `j` représente la deuxième valeur.
- `table * j` effectue la multiplication.

Pour chaque valeur de `table`, la boucle `j` parcourt toutes les valeurs de 0 à 10.

Par exemple :

```text
0 x 0 = 0
0 x 1 = 0
0 x 2 = 0
...
1 x 0 = 0
1 x 1 = 1
1 x 2 = 2
...
2 x 0 = 0
2 x 1 = 2
2 x 2 = 4
```

Cette boucle produit 121 multiplications, car chaque boucle effectue 11 itérations.

### Utilisations

- Tables de multiplication.
- Parcours de matrices.
- Traitement de tableaux à plusieurs dimensions.
- Comparaison de plusieurs éléments.

---

# 7. LA BOUCLE LOOP

## Définition

`loop` est une boucle qui se répète indéfiniment.

Elle ressemble à :

```rust
while true {
    // Instructions
}
```

Mais Rust propose directement le mot-clé `loop`.

Elle ne s'arrête pas toute seule : il faut utiliser `break` pour la quitter.

### Syntaxe

```rust
loop {
    // Instructions à répéter

    if condition {
        break;
    }
}
```

### Exemple simple

```rust
fn main() {
    let mut compteur = 0;

    loop {
        compteur += 1;

        println!("{compteur}");

        if compteur == 5 {
            break;
        }
    }
}
```

Résultat :

```text
1
2
3
4
5
```

### Pourquoi utiliser loop ?

Elle est particulièrement utile lorsqu'on ne sait pas exactement combien de répétitions seront nécessaires.

Exemples :

- Attendre une réponse utilisateur.
- Maintenir un menu interactif.
- Faire tourner une boucle de jeu.
- Répéter une opération jusqu'à obtenir un résultat valide.
- Maintenir un processus actif jusqu'à un événement précis.

---

# 8. LOOP AVEC UNE ENTRÉE UTILISATEUR

Rust permet de récupérer les informations saisies dans le terminal grâce au module `std::io`.

## Comprendre use std::io

```rust
use std::io;
```

Cette instruction importe le module `io` de la bibliothèque standard de Rust.

Il permet notamment de gérer les entrées et sorties.

Quelques éléments importants :

| Élément       | Rôle                                               |
| ------------- | -------------------------------------------------- |
| `std`         | Bibliothèque standard de Rust                      |
| `io`          | Module consacré aux entrées et sorties             |
| `use`         | Permet d'importer un élément                       |
| `stdin()`     | Accède à l'entrée standard du programme            |
| `read_line()` | Lit une ligne saisie par l'utilisateur             |
| `expect()`    | Provoque une panique si le résultat est une erreur |

### Exemple : demander un mot de passe

```rust
use std::io;

fn main() {
    loop {
        println!("Mot de passe :");

        let mut ss = String::new();

        io::stdin()
            .read_line(&mut ss)
            .expect("Erreur de lecture");

        if ss.trim() == "111" {
            println!("Success !");
            break;
        }

        println!("Error !");
    }
}
```

### Explication détaillée

**1. `let mut ss = String::new();`**

On crée une chaîne vide et mutable.

Pourquoi `mut` ?

Parce que `read_line()` doit pouvoir modifier la chaîne pour y enregistrer ce que l'utilisateur saisit.

**2. `io::stdin()`**

On récupère l'entrée standard du terminal.

C'est l'endroit où l'utilisateur saisit ses informations.

**3. `.read_line(&mut ss)`**

Cette méthode récupère une ligne et l'ajoute dans `ss`.

Pourquoi `&mut` ?

Parce qu'on transmet une référence mutable à la chaîne. La fonction peut donc modifier son contenu sans prendre sa propriété.

**4. `.expect("Erreur de lecture")`**

`read_line()` retourne un `Result`.

`expect()` vérifie que l'opération s'est bien déroulée. Si elle échoue, le programme s'arrête avec un message d'erreur.

**5. `ss.trim()`**

Supprime les espaces blancs au début et à la fin, notamment le caractère de retour à la ligne ajouté lors de la saisie.

Sans `trim()`, la comparaison avec `"111"` pourrait échouer à cause du retour à la ligne.

**6. `break`**

Si le mot de passe correspond, on quitte la boucle.

Sinon, on affiche `Error !` et on recommence.

---

# 9. LOOP PEUT RETOURNER UNE VALEUR !

C'est une fonctionnalité particulièrement intéressante de Rust.

Une boucle `loop` peut être utilisée comme une expression et retourner une valeur grâce à `break`.

### Exemple

```rust
use std::io;

fn main() {
    let password = loop {
        println!("Mot de passe :");

        let mut ss = String::new();

        io::stdin()
            .read_line(&mut ss)
            .expect("Erreur de lecture");

        if ss.trim() == "111" {
            break ss.trim().to_string();
        }

        println!("Error !");
    };

    println!("Le mot de passe saisi était {password}");
}
```

### Comprendre le fonctionnement

La différence importante se trouve ici :

```rust
let password = loop {
    // ...
    break ss.trim().to_string();
};
```

Normalement, `break` sert à arrêter une boucle.

Mais ici, on lui donne également une valeur à retourner.

Cette valeur devient le résultat de l'expression `loop`.

Ainsi :

1. Le programme demande une saisie.
2. L'utilisateur entre une valeur.
3. Si elle est incorrecte, la boucle recommence.
4. Si elle est correcte, `break` retourne la chaîne.
5. Cette chaîne est affectée à `password`.
6. Le programme continue après la boucle.

**Attention :** cet exemple est uniquement destiné à illustrer le fonctionnement de `loop` et de `break` avec une valeur. Dans une véritable application, il ne faut pas conserver ni afficher un mot de passe en clair.

---

# 10. DIFFÉRENCE ENTRE LES TROIS BOUCLES

| Caractéristique                  | while                               | for                              | loop                |
| -------------------------------- | ----------------------------------- | -------------------------------- | ------------------- |
| Fonctionnement                   | Tant qu'une condition est vraie     | Parcourt une plage ou collection | Répète indéfiniment |
| Arrêt automatique                | Oui, si la condition devient fausse | Oui, à la fin du parcours        | Non                 |
| `break`                          | Oui                                 | Oui                              | Oui                 |
| `continue`                       | Oui                                 | Oui                              | Oui                 |
| Compteur manuel                  | Souvent nécessaire                  | Généralement inutile             | Selon le besoin     |
| Retourne une valeur avec `break` | Non                                 | Non                              | Oui                 |

---

# 11. LES INSTRUCTIONS ET MÉTHODES À CONNAÎTRE

| Élément      | Rôle                                       |
| ------------ | ------------------------------------------ |
| `while`      | Répète tant qu'une condition est vraie     |
| `for`        | Parcourt une plage ou une collection       |
| `loop`       | Crée une boucle infinie                    |
| `break`      | Quitte une boucle                          |
| `continue`   | Passe à l'itération suivante               |
| `in`         | Introduit la plage ou collection parcourue |
| `..`         | Crée une plage avec borne finale exclue    |
| `..=`        | Crée une plage avec borne finale incluse   |
| `step_by(n)` | Définit le pas de progression              |
| `println!()` | Affiche avec retour à la ligne             |
| `print!()`   | Affiche sans retour à la ligne automatique |

---

# 12. PETITES EXPÉRIENCES POUR S'ENTRAÎNER

## Expérience 1 : while

Afficher les nombres de 1 à 20 avec `while`.

## Expérience 2 : for

Afficher les nombres pairs de 0 à 50 avec `step_by()`.

## Expérience 3 : continue

Afficher les nombres de 1 à 20 en excluant 10 et 15.

## Expérience 4 : break

Afficher les nombres de 1 à 100, mais arrêter la boucle dès que le compteur atteint 25.

## Expérience 5 : boucles imbriquées

Créer une table de multiplication de 1 à 5.

## Expérience 6 : loop

Demander une saisie à l'utilisateur jusqu'à ce qu'il entre le mot `exit`.

## Expérience 7 : loop avec retour

Créer une boucle qui demande un nombre jusqu'à ce que l'utilisateur saisisse un nombre supérieur à 100, puis retourner ce nombre à une variable.

---

# CONCLUSION

Les trois boucles de Rust répondent à des besoins différents :

- `while` : je répète tant que ma condition est vraie.
- `for` : je parcours une série de valeurs.
- `loop` : je continue jusqu'à ce que je décide de m'arrêter.

Les instructions `break` et `continue` permettent de contrôler précisément le déroulement des boucles.

Enfin, `loop` possède une particularité intéressante : elle peut retourner une valeur avec `break`, ce qui permet de l'utiliser directement comme une expression dans Rust.
