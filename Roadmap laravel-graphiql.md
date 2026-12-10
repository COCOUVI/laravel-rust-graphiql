# Roadmap laravel-graphiql pour Laravel Rust

Objectif : publier sur crates.io une première version (0.1.0) du crate `laravel-graphiql`, portage de [mll-lab/laravel-graphiql](https://github.com/mll-lab/laravel-graphiql) pour [Laravel Rust](https://laravel.com/rust). Le crate sert l'interface GraphiQL depuis une application Laravel Rust. Il ne contient pas de serveur GraphQL : il pointe vers celui de l'application, en général [laravel-lighthouse](https://github.com/ozkanozcan/laravel-lighthouse-rust) sur `/graphql`.

Le package d'origine est petit. La version 0.1.0 reprend ce qu'il fait par défaut et laisse le reste pour plus tard.

## Règles de travail

1. Travailler phase par phase, dans l'ordre. Ne pas commencer une phase tant que la précédente n'a pas passé son contrôle.
2. À la fin de chaque phase : un commit local, puis un compte rendu court (ce qui a été fait, ce qui bloque, la sortie de `cargo test`).
3. Ne jamais pousser sur GitHub, ne jamais lancer `cargo publish` sans `--dry-run`. C'est le développeur qui pousse et qui publie.
4. Avant d'écrire du code qui touche au framework, lire l'API réelle dans le code source de `laravel-rust` (version installée) ou sur docs.rs. Ne pas deviner une signature.
5. Ne rien ajouter qui n'est pas dans la phase en cours. Les idées en plus vont dans la section « Après la 0.1.0 ».
6. Garder `laravel-rust` sans ses fonctionnalités par défaut dans `[dependencies]`. Ce qui sert seulement aux tests va dans `[dev-dependencies]`.

## Ce que fait le package PHP

À reproduire en 0.1.0 :

- une route `GET /graphiql` qui renvoie une page HTML GraphiQL ;
- l'URL du serveur GraphQL que la page appelle, `/graphql` par défaut ;
- une URL optionnelle pour les abonnements (WebSocket), variable `GRAPHIQL_SUBSCRIPTION_ENDPOINT`, vide par défaut ;
- un interrupteur `GRAPHIQL_ENABLED`, vrai par défaut : à faux, la route n'est pas enregistrée ;
- une vue que l'application peut remplacer par la sienne ;
- les fichiers JS et CSS chargés depuis le CDN jsDelivr : React 18, ReactDOM 18, GraphiQL 4 et le plugin Explorer 4. Les URL exactes sont dans `src/GraphiQLAsset.php` du dépôt d'origine.

Laissé pour plus tard :

- plusieurs routes vers plusieurs serveurs GraphQL ;
- un middleware ou un groupe de routes choisi par configuration ;
- les fichiers JS et CSS servis par l'application au lieu du CDN (commande `graphiql:download-assets` côté PHP) ;
- la connexion par session avec jeton CSRF.

Fichiers d'origine à lire en premier : `src/graphiql.php` (config), `src/GraphiQLServiceProvider.php`, `src/routes.php`, `src/GraphiQLController.php`, `src/GraphiQLAsset.php`, `views/index.blade.php`, `README.md`.

## Phase 0. Préparation

But : connaître les deux côtés avant d'écrire du code.

1. Lire les fichiers d'origine listés plus haut.
2. Lire la page [Package Development](https://laravel.com/rust/docs/packages) de Laravel Rust : service provider, configuration, routes, vues, assets, tests.
3. Relever la dernière version de `laravel-rust` avec `cargo search laravel-rust` et la version de Rust demandée (1.99 ou plus d'après les packages existants).
4. Lire dans le code de laravel-lighthouse comment il enregistre sa route sans le groupe `web` (son option `LIGHTHOUSE_ROUTE_GROUP=none`). GraphiQL doit faire pareil, sans session ni CSRF, comme le package PHP par défaut.
5. Vérifier que le nom `laravel-graphiql` est toujours libre sur crates.io.

Contrôle : un court résumé qui donne la version de `laravel-rust` retenue, la façon d'enregistrer une route hors des groupes `web` et `api`, et la façon de rendre une vue de package.

## Phase 1. Squelette du crate

But : un crate qui compile et qui s'installe dans une application.

1. `cargo new --lib laravel-graphiql`.
2. `cargo add laravel-rust --no-default-features`.
3. `cargo add --dev laravel-rust --no-default-features --features minijinja` pour les tests de la vue.
4. Remplir `Cargo.toml` : nom, version `0.1.0`, description en anglais, licence `MIT`, dépôt, mots-clés (`laravel`, `graphql`, `graphiql`, `laravel-rust`), catégories, `rust-version`.
5. Créer un `GraphiQLServiceProvider` vide qui implémente `ServiceProvider`.
6. Ajouter `LICENSE` (MIT, au nom du développeur) et `NOTICE` qui cite mll-lab/laravel-graphiql (MIT, Copyright MLL) et GraphiQL (MIT, GraphQL Contributors).

Contrôle : `cargo build`, `cargo clippy --all-targets -- -D warnings` et `cargo fmt --check` passent.

## Phase 2. Configuration

But : les réglages du package PHP, lus depuis le `.env`.

1. Créer `GraphiQLConfig` avec `#[derive(Debug, Clone, Section)]` :
   - `enabled` : `GRAPHIQL_ENABLED`, vrai par défaut ;
   - `path` : `GRAPHIQL_PATH`, `/graphiql` par défaut ;
   - `endpoint` : `GRAPHIQL_ENDPOINT`, `/graphql` par défaut ;
   - `subscription_endpoint` : `GRAPHIQL_SUBSCRIPTION_ENDPOINT`, optionnel.
2. Charger la section dans `ServiceProvider::config` avec `config.discover(env!("CARGO_CRATE_NAME"), env)`.
3. Rendre la section publique pour que l'application puisse la modifier avec `section_mut::<GraphiQLConfig>()` dans `with_config`.

Contrôle : un test unitaire qui vérifie les valeurs par défaut et une valeur changée par variable d'environnement.

## Phase 3. Route et page GraphiQL

But : `GET /graphiql` renvoie la page qui marche.

1. Écrire `resources/views/index.html` en reprenant `views/index.blade.php` d'origine, traduit pour MiniJinja. Variables : `url` et `subscription_url`. Elles doivent être échappées pour JavaScript, pas seulement pour HTML.
2. Enregistrer la vue sous l'espace de noms `graphiql` avec `app.views().namespace("graphiql", laravel::embed!("resources/views"))`. L'application peut alors la remplacer par `resources/views/vendor/graphiql/index.html`.
3. Écrire un handler `pub` qui lit `GraphiQLConfig` et rend `graphiql::index`.
4. Dans `register`, ne rien enregistrer si `enabled` est faux. Sinon, enregistrer la route sur `path`, hors des groupes `web` et `api` (voir phase 0).
5. Garder les URL CDN de `GraphiQLAsset.php` dans des constantes Rust.

Contrôle : dans une application Laravel Rust de test reliée au crate par `cargo add --path`, avec laravel-lighthouse installé, ouvrir `/graphiql` dans le navigateur, lancer une requête et voir la réponse du serveur.

## Phase 4. Tests

But : une suite qui protège le comportement avant la publication.

Dans `tests/package.rs`, avec des helpers `configure()` et `create()` qui construisent l'application par `for_testing(env!("CARGO_MANIFEST_DIR"))` et `with_providers`, puis `#[laravel::test(app = create)]` :

1. `GET /graphiql` répond 200, en HTML, et la page contient `/graphql`.
2. Avec `GRAPHIQL_ENABLED=false`, `GET /graphiql` répond 404.
3. Avec `GRAPHIQL_PATH=/explorer`, la page répond sur `/explorer` et plus sur `/graphiql`.
4. Avec `GRAPHIQL_ENDPOINT=/api/graphql`, la page contient `/api/graphql`.
5. Avec `GRAPHIQL_SUBSCRIPTION_ENDPOINT` renseigné, la page contient cette URL.
6. Une URL qui contient une apostrophe ou `</script>` ne casse pas la page (test d'échappement).
7. La réponse ne pose pas de cookie de session.

Contrôle : `cargo test`, `cargo clippy --all-targets -- -D warnings` et `cargo fmt --check` passent.

## Phase 5. Documentation

But : un README qu'on lit en deux minutes, en anglais, sur le modèle des autres packages Laravel Rust.

1. Une phrase qui dit ce que fait le crate, avec la mention qu'il ne contient pas de serveur GraphQL et un lien vers laravel-lighthouse.
2. La mention « community package, not an official Laravel package » et le crédit à mll-lab/laravel-graphiql.
3. Installation : `cargo add laravel-graphiql`, puis l'ajout du provider dans `src/app.rs`.
4. Tableau des variables d'environnement avec leurs valeurs par défaut.
5. Remplacer la vue : où placer le fichier.
6. Sécurité : désactiver en production avec `GRAPHIQL_ENABLED=false`.
7. Différences avec le package PHP : une seule route, pas de téléchargement local des fichiers, pas de middleware configurable en 0.1.0.
8. Tableau de compatibilité : version du crate, version de `laravel-rust`, version de Rust.
9. Un `CHANGELOG.md` avec l'entrée 0.1.0.

Contrôle : relecture par le développeur.

## Phase 6. Préparation de la publication

But : tout prêt pour que le développeur publie.

1. `cargo package --list` : vérifier que `resources/views/index.html`, `LICENSE`, `NOTICE` et `README.md` sont dans le paquet et qu'aucun fichier inutile n'y est.
2. `cargo publish --dry-run`.
3. Ajouter un workflow GitHub Actions qui lance tests, clippy et fmt.
4. Préparer le texte de la release GitHub 0.1.0.
5. Préparer la fiche pour le site [package-port.laravel.cloud](https://package-port.laravel.cloud/ports) selon le `CONTRIBUTING.md` de tighten/laravel-package-port (« Reporting a port »), pour le package `mll-lab/laravel-graphiql`, statut Ported, Community.

Contrôle : le développeur publie lui-même avec `cargo publish`, pousse le dépôt et ouvre la PR sur tighten/laravel-package-port.

## Après la 0.1.0

À traiter dans l'ordre, une version mineure à la fois :

1. 0.2.0 : plusieurs routes, chacune vers son serveur GraphQL, réglées dans `with_config`.
2. 0.3.0 : fichiers JS et CSS embarqués dans le crate derrière une fonctionnalité Cargo `local-assets`, servis sous `/vendor/graphiql/` avec `app.routing().assets(..)`, pour les applications sans accès au CDN.
3. 0.4.0 : groupe de routes et middleware au choix (`web` pour la session et le jeton CSRF, ou un middleware de protection).
4. Exemple complet avec laravel-lighthouse et meridias-beacon dans `examples/`.
