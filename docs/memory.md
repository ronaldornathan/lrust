# Notion sur la mémoire

- Stack:
    Permet de stocker des données dont la taille est fixe et connue dès la compilation

image illustrative: stack est une pile d'éléments

EX:

fn main() {
    let mut age: i32 = 28;
    age =20;
    println!("Hello, world! {age}");
}

pour notre variabel age dans la stack on aura une boîte qui va stocker la valeur de age .

Lorsq'un on crée d'autre variable alors les éléments s'empillent , lorsqu'on arrive à la fin du programme rust va libérer la mémoire des variables (éléménts ) plus utilisé
 
- Heap :
La heap (tas en fr) est une zone de mémoire utilisée pour stocker des données dont la taille n'est pas connue à l'avance ou peut changer pendant l'éxecution du programme

La stack stock la boîte portant le nom de notre variable ( ses réference) la heap stock la valeur de cette boîte 

age -> [stack]boîte_marqué_age ->[heap]valeur_boite_age

si on change la taille , on donne une nouvelle la heap sera libéré pour une nouvelle taille correspondant à la nouvelle valeur.

La satck et la heap travaillent ensemble.

- Ownership (propriété):

Ce principe veut à ce que chaque valeur soit associé à une propriété 

Règles:
 1. Chaque valeur a un propriétaire
    propriétaire->[stack]valeur->[heap]
 2. Un seul propriétaire à la fois
    - deux variable ne peuvent pas manipuler le même emplacement dans la mémoire 
 3. Le propriétaire disparait -> la valuer est liberée
    Lorsque le proprio disparait sa valeur aussi



pendant notre programme si:
on a nom1 et que on crée nom2 on l'a donnant la valeur de nom1 , nom1 gardera pas sa valeur elle sera transferer vers nom2, le Move


fn main() {
    let nom1 = String::from("Nathan");

    let nom2 = nom1;

    println!("nom2 = {nom2}");
    println!("nom1 = {nom1}");
}


Erreur de compilation
Rust va refuser ce programme !

Pourquoi ? Parce que String n'implémente pas Copy.

Quand tu écris :
let nom2 = nom1;


La propriété de la chaîne est transférée de nom1 vers nom2.

nom1 n'est donc plus utilisable.

Type	Affectation	Résultat
i32	let b = a	Copie
String	let b = a	Déplacement (move)
String	let b = a.clone()	Clonage

À retenir :
- Copy : la valeur est copiée, l'ancienne variable reste utilisable.
- Move : la propriété est transférée, l'ancienne variable ne peut plus être utilisée.
- Clone : une nouvelle copie indépendante est créée.



Note:

En Rust, avec un i32, la copie se fait automatiquement parce que ce type implémente le trait Copy donc y aura pas d'erreur avec les i(int).