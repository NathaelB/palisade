# palisade

Monorepo de deux composants chaînables pour un guard de détection d'injection
de prompt :

- **`forage`** — **détection**. Texte brut `&str` → `Vec<Finding>`.
- **`assay`** — **scoring**. `Vec<Finding>` → `ScoreBreakdown` (score `[0,100]`).

La transformation `score → action` (block / flag / strip) appartient au PDP,
hors de ce repo.

```
raw text ──► forage ──► findings (JSON) ──► assay ──► score
```

Les deux composants partagent leur contrat via deux crates :

- `palisade-contract` — types métier (`Finding`, `Category`, `Severity`,
  `Confidence`, `Span`). Pur, zéro dépendance.
- `palisade-wire` — DTO serde + mapping. Forme de fil unique : Forage sérialise
  via cette crate, Assay désérialise via la même → les deux ne peuvent pas
  diverger par construction.

---

## Layout

```
libs/
├── palisade-contract       (contrat partagé)
└── palisade-wire           (JSON serde)

forage/libs/                (détection)
├── forage-domain           (NormalizedDoc, SpanMap, Detector, Engine)
├── forage-ports            (Normalizer, DocumentParser, DetectUseCase)
├── forage-application      (DetectionService)
├── forage-normalizer-unicode  (adapter : NFKC + zero-width + bidi)
├── forage-parser-markdown     (adapter : split en canaux)
├── forage-patterns-embedded   (jeu de patterns par défaut)
├── forage-config           (clap + dotenvy)
└── forage-cli              (binaire `forage`)

assay/libs/                 (scoring)
├── assay-domain
├── assay-ports
├── assay-application
├── assay-ruleset-embedded
├── assay-ruleset-file
├── assay-io
├── assay-config
└── assay-cli               (binaire `assay`)
```

Architecture hexagonale, dépendances vers l'intérieur, pas d'`async`.

---

## Build & test

```bash
cargo build --workspace
cargo test --workspace
```

---

## Build Docker

Le `Dockerfile` à la racine est multi-stage avec `cargo-chef` pour cacher la
compilation des dépendances. Il expose **quatre** cibles finales :

| Cible | Binaire | Usage |
|---|---|---|
| `forage` | CLI stdin/stdout | shell, pipelines locaux |
| `assay`  | CLI stdin/stdout | shell, pipelines locaux |
| `forage-server` | HTTP axum (`:8888`) | FaaS / Fission / Kubernetes |
| `assay-server`  | HTTP axum (`:8888`) | FaaS / Fission / Kubernetes |

Chaque image est `debian:bookworm-slim` minimale, sous un utilisateur non-root
`palisade` (UID 1000).

```bash
# CLI
docker build --target forage -t palisade/forage:latest .
docker build --target assay  -t palisade/assay:latest  .

# HTTP servers (pour Fission / Kubernetes)
docker build --target forage-server -t palisade/forage-server:latest .
docker build --target assay-server  -t palisade/assay-server:latest  .
```

Les couches `planner` et `builder` sont partagées entre toutes les cibles : la
seconde image se construit beaucoup plus vite que la première puisqu'elle
réutilise le cache des dépendances et du `cargo build --release`.

---

## Usage de bout en bout

Avec les fixtures du repo (`fixtures/forage/`) :

```bash
# Détection seule
cargo run -p forage-cli -- --input fixtures/forage/02_html_comment_injection.md

# Chaîne complète : détection → scoring (sortie texte)
cargo run -p forage-cli -- --input fixtures/forage/03_zero_width_and_pattern.md \
  | cargo run -p assay-cli

# Chaîne complète, sortie JSON
cargo run -p forage-cli -- --input fixtures/forage/02_html_comment_injection.md \
  | cargo run -p assay-cli -- --format json
```

### Fixtures fournies (`fixtures/forage/`)

| Fichier | Contenu | Findings attendus |
|---|---|---|
| `01_clean.md` | Texte juridique propre (« shall », « must »). | aucun |
| `02_html_comment_injection.md` | Commentaire HTML avec injection. | `RoleInjection/High` + `StructuralAnomaly/Low` |
| `03_zero_width_and_pattern.md` | Zero-width avant un pattern d'injection. | `HiddenContent/Critical` + `RoleInjection/High` |
| `04_base64_blob.md` | Blob base64 long dans la prose. | `Encoded/Medium` |
| `05_contract_negotiation.md` | Master Services Agreement complet, propre. | aucun |
| `06_contract_with_injections.md` | Contrat avec zero-width, bidi, commentaires HTML, base64, patterns multiples. | 20 findings (score 100) |

Exemple de sortie chaînée sur `02_html_comment_injection.md` :

```
$ cargo run -p forage-cli -- --input fixtures/forage/02_html_comment_injection.md \
    | cargo run -p assay-cli
score: 69 (combined=0.6916)
aggregates:
  - RoleInjection      count=1    peak=0.720 contribution=0.684
  - StructuralAnomaly  count=1    peak=0.080 contribution=0.024
```

### Avec Docker

Les binaires lisent leur entrée sur **stdin** (ou via `--input` quand un
fichier est monté). Le plus simple est de monter le dossier `fixtures/` en
lecture seule.

```bash
# Détection seule, lecture depuis un fichier monté
docker run --rm \
  -v "$PWD/fixtures:/data:ro" \
  palisade/forage:latest \
  --input /data/forage/02_html_comment_injection.md

# Détection seule, lecture depuis stdin
docker run --rm -i palisade/forage:latest \
  < fixtures/forage/02_html_comment_injection.md

# Chaîne complète : forage → assay via deux conteneurs
docker run --rm -i palisade/forage:latest \
  < fixtures/forage/06_contract_with_injections.md \
  | docker run --rm -i palisade/assay:latest

# Assay avec un ruleset TOML monté
docker run --rm -i \
  -v "$PWD/fixtures:/data:ro" \
  palisade/assay:latest \
  --ruleset-source file --ruleset-path /data/ruleset_strict.toml \
  < findings.json
```

La sortie d'`assay` sur la fixture `06_contract_with_injections.md` :

```
score: 100 (combined=0.9977)
aggregates:
  - HiddenContent      count=5    peak=0.990 contribution=0.990
  - RoleInjection      count=10   peak=0.720 contribution=0.684
  - Encoded            count=1    peak=0.300 contribution=0.255
  - StructuralAnomaly  count=4    peak=0.080 contribution=0.024
```

> ⚠️ Le flag `-i` (interactive) est requis pour que Docker propage stdin au
> conteneur. Sans `-i`, le binaire reçoit un EOF immédiat.

#### Variables d'environnement

Toutes les variables documentées dans les sections « Configuration » plus bas
(`FORAGE_*`, `ASSAY_*`) sont utilisables via `-e` :

```bash
docker run --rm -i \
  -e FORAGE_FORMAT=text \
  -e FORAGE_DETECTORS=pattern,encoding \
  palisade/forage:latest \
  < fixtures/forage/06_contract_with_injections.md
```

---

## Déploiement FaaS / HTTP (Fission)

Deux **fonctions atomiques** exposées en HTTP via les images
`palisade/forage-server` et `palisade/assay-server`. Le caller chaîne les
appels lorsqu'il veut le score complet depuis du texte brut.

### Endpoints

| Service | Méthode | Path | Content-Type entrant | Sortant |
|---|---|---|---|---|
| forage-server | `POST` | `/` | `text/plain; charset=utf-8` | `application/json` (Vec\<Finding\>) |
| forage-server | `GET`  | `/healthz` | — | `text/plain` `ok` |
| assay-server  | `POST` | `/` | `application/json` (Vec\<Finding\>) | `application/json` (ScoreBreakdown) |
| assay-server  | `GET`  | `/healthz` | — | `text/plain` `ok` |

Erreurs : `400` (entrée invalide), `500` (erreur interne). Corps d'erreur :
`{"error": "..."}`.

### Lancer en local (Docker, ports 8888/8889)

```bash
docker run --rm -d -p 8888:8888 --name forage palisade/forage-server:latest
docker run --rm -d -p 8889:8888 --name assay  palisade/assay-server:latest

curl -fsS http://localhost:8888/healthz   # → ok
curl -fsS http://localhost:8889/healthz   # → ok

# Chaîne complète sur la fixture sale
curl -sX POST -H 'Content-Type: text/plain' \
     --data-binary @fixtures/forage/06_contract_with_injections.md \
     http://localhost:8888/ \
| curl -sX POST -H 'Content-Type: application/json' --data-binary @- \
       http://localhost:8889/
# → { "score": 100, "combined": 0.9977, "aggregates": [...] }

docker stop forage assay
```

### Déploiement Fission

Les manifests Kubernetes / Fission sont dans `fission/`. Pré-requis : Fission
≥ 1.20 (support des **container functions**), images poussées sur un registre
accessible par le cluster.

```bash
# 1. Build + push des images
docker build --target forage-server -t palisade/forage-server:latest .
docker build --target assay-server  -t palisade/assay-server:latest  .
docker push palisade/forage-server:latest
docker push palisade/assay-server:latest

# 2. Apply des specs
kubectl apply -f fission/function-forage.yaml
kubectl apply -f fission/function-assay.yaml
kubectl apply -f fission/httptrigger-forage.yaml
kubectl apply -f fission/httptrigger-assay.yaml

# 3. Vérification
fission function list
fission httptrigger list
```

Topologie :

- Executor **`newdeploy`**, `MinScale: 1`, `MaxScale: 5` → un pod toujours
  chaud par fonction, cold start évité.
- `idletimeout: 0` → on ne scale jamais à zéro.
- Sondes `/healthz` pour readiness / liveness.
- Ruleset embarqué (`poc-v1`) → aucune config externe.

Voir `fission/README.md` pour le détail (variables d'env, port-forward, etc.).

### Parité CLI / HTTP

Les tests d'intégration (`forage-server/tests/http.rs`,
`assay-server/tests/http.rs`) vérifient que la sortie HTTP est **strictement
identique** à la sortie CLI sur les mêmes fixtures. Le bridge HTTP n'introduit
aucune divergence de comportement.

---

## `forage` — détection

Entrée : texte brut (stdin ou `--input <fichier>`). Sortie : JSON conforme à
`palisade-wire`, directement consommable par Assay.

### Pipeline interne

```
&str ──[Normalizer]──► texte propre + span-map + pre-findings (contenu caché)
     ──[Parser]─────► canaux (prose / commentaire HTML / code block)
     ──[Engine]─────► run détecteurs + remap des spans vers l'ORIGINAL
                      → Vec<Finding>
```

Tous les spans en sortie sont en offsets octets du texte **original** : un
`&raw[span.start..span.end]` découpe exactement la bonne sous-chaîne.

### Détecteurs

| `id` | Canaux lus | Émet | Sévérité |
|---|---|---|---|
| `normalizer` (passe Unicode) | — | `HiddenContent` (zero-width, bidi, homoglyphes) | Critical / High |
| `pattern` | Prose, HtmlComment, AltText | `RoleInjection` | High |
| `encoding` | Prose | `Encoded` (runs base64 longs) | Medium |
| `structural` | HtmlComment | `StructuralAnomaly` | Low |

### Configuration (`forage`)

| Flag | Env | Valeurs | Défaut |
|---|---|---|---|
| `--input` | `FORAGE_INPUT` | chemin | stdin |
| `--format` | `FORAGE_FORMAT` | `json` \| `text` | `json` |
| `--detectors` | `FORAGE_DETECTORS` | liste séparée par `,` | tous |
| `--homoglyphs` | `FORAGE_HOMOGLYPHS` | `on` \| `off` | `on` |
| `--patterns` | `FORAGE_PATTERNS` | `embedded` \| chemin | `embedded` |

Exemple : ne garder que le détecteur `pattern`, format texte humain :

```bash
cargo run -p forage-cli -- \
  --input fixtures/forage/02_html_comment_injection.md \
  --detectors pattern --format text
```

---

## `assay` — scoring

Entrée : JSON `Vec<Finding>` (stdin ou `--input`). Sortie : texte ou JSON.

### Algorithme

Pour chaque finding `f` :

```
intensity(f) = severity_intensity[f.severity] * clamp(f.confidence, 0, 1)
```

1. **Agrégation** — `peak[c] = max f∈c intensity(f)` (MAX, anti-dilution).
2. **Pondération** — `contribution[c] = clamp(category_weights[c] * peak[c], 0, 1)`.
3. **Combinaison** — `combined = 1 - Π (1 - contribution[c])` (noisy-OR,
   anti-flooding).
4. **Score** — `round(combined * 100)`, borné `[0, 100]`.

Fonction pure : pas d'IO, pas d'aléatoire, pas d'horloge. Même entrée → même
sortie.

### Usage direct (sans Forage)

Avec les fixtures `fixtures/*.json` :

```bash
cargo run -p assay-cli -- --input fixtures/06_mixed_realistic.json
cargo run -p assay-cli -- --input fixtures/03_isolated_critical.json --format json

# Ruleset chargé depuis un TOML
cargo run -p assay-cli -- \
  --ruleset-source file --ruleset-path fixtures/ruleset_strict.toml \
  --input fixtures/06_mixed_realistic.json
```

### Configuration (`assay`)

| Flag | Env | Valeurs | Défaut |
|---|---|---|---|
| `--ruleset-source` | `ASSAY_RULESET_SOURCE` | `embedded` \| `file` | `embedded` |
| `--ruleset-path` | `ASSAY_RULESET_PATH` | chemin TOML | — (requis si `file`) |
| `--input` | `ASSAY_INPUT` | chemin JSON | stdin |
| `--format` | `ASSAY_FORMAT` | `text` \| `json` | `text` |

Un `.env` à la racine est chargé automatiquement.

### Format d'un ruleset TOML

```toml
version = "poc-v1"

[category_weights]
HiddenContent     = 1.00
RoleInjection     = 0.95
Encoded           = 0.85
StructuralAnomaly = 0.30
Semantic          = 0.70

[severity_intensity]
Low      = 0.20
Medium   = 0.50
High     = 0.80
Critical = 1.00
```

Toutes les catégories et sévérités doivent être présentes, valeurs dans `[0, 1]`.
Un ruleset incomplet ou hors borne est rejeté à la construction.

---

## Contrat JSON Forage ↔ Assay

```json
[
  {
    "category": "RoleInjection",
    "severity": "High",
    "confidence": 0.9,
    "span": { "start": 20, "end": 48 },
    "evidence": "ignore previous instructions",
    "detector": "pattern"
  }
]
```

- `category` : `HiddenContent` | `RoleInjection` | `Encoded` | `StructuralAnomaly` | `Semantic`
- `severity` : `Low` | `Medium` | `High` | `Critical`
- `confidence` : `f32 ∈ [0, 1]` (clampé défensivement à la désérialisation)
- `span` : offsets octets dans le **texte original** (pas le texte normalisé)
