# OrderBook en Rust

## Description du projet
Un OrderBook est un système de marché qui enregistre les ordres d’achat et de vente. Chaque ordre a un type (Bid pour achat, Ask pour vente), un prix et une quantité. Le moteur :
- trie les bids du prix le plus élevé au plus bas ;
- trie les asks du prix le plus bas au plus haut ;
- produit un trade dès qu’un bid est supérieur ou égal à un ask.

Le programme affiche la profondeur (depth), le meilleur bid / meilleur ask, et l’état complet du carnet.

## Exemple d’entrée / sortie
Input :
```
book.add_order(Bid, 100.0, 5);
book.add_order(Ask, 98.0, 3);
book.add_order(Bid, 101.0, 2);
```
Output :
```
Matched trade: 98.0 x 3
Remaining order: Bid 101.0 x 2
Orderbook:
  Best Bid: 101.0
  Best Ask: none
```

## Schéma de fonctionnement
```
          incoming order
                 |
   +-------------------------------+
   |    Is it a Bid or an Ask ?    |
   +-------------------------------+
         |                    |
       Bid                  Ask
         |                    |
Sort descending        Sort ascending
Match if bid >= ask    Match if bid >= ask
         |                    |
       Trade               Trade
```

## Structure du projet
TD4_Rust_Overbook/
│
├── src/
│   ├── main.rs         # interface console + scénario de test
│   ├── interfaces.rs   # structures d’ordres, enums, traits
│   ├── orderbook.rs    # moteur du carnet + matching
│   └── benchmarks.rs   # tests de performance

## Matching algorithm
- Lorsqu’un Bid arrive : il est comparé au plus bas Ask ; si bid_price >= ask_price, il y a un match.
- Lorsqu’un Ask arrive : il est comparé au plus haut Bid ; si ask_price <= bid_price, il y a un match.
- Le moteur répète jusqu’à ce que l’ordre soit entièrement exécuté ; sinon, l’ordre restant est ajouté au carnet.

## Compilation et exécution
- Compiler et lancer : `cargo run`
- Lancer les benchmarks : `cargo bench`

## Tableau de complexité
| Operation          | Complexity                        |
|--------------------|-----------------------------------|
| Insert Bid         | O(log n)                          |
| Insert Ask         | O(log n)                          |
| Match              | O(1) pour best bid/ask, O(log n) pour updates |
| Full depth dump    | O(n)                              |
