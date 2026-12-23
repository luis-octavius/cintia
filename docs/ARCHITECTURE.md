# Cintia - Documentação de Arquitetura e Roteiro de Desenvolvimento

## 1. Visão Geral

O **Cintia** é uma aplicação web multi-usuário para organização pessoal, estudos, notas e gerenciamento de tarefas com foco em redução de fricção cognitiva (especialmente para pessoas com TDAH). O sistema centraliza quatro pilares em uma interface unificada baseada em buffers de texto:

- **Inbox**: Captura rápida de pensamentos com conversão direta para Tarefa ou Nota.
- **Notas**: Visualização e edição de notas avulsas ou vinculadas a tarefas.
- **Tarefas e Pomodoro**: Gestão de tarefas diárias, subtarefas hierárquicas, sessões Pomodoro (25 ou 50 minutos) com soma de tempo das subtarefas na tarefa pai, e histórico de concluídas.
- **Estudo**: Árvore hierárquica de pastas e documentos com editor de buffers unificado (estilo Emacs/Org) e suporte a importação de Org-mode, Markdown, HTML e texto puro.

---

## 2. Stack Tecnológica

| Camada | Tecnologia | Papel na Arquitetura |
| :--- | :--- | :--- |
| Linguagem | Rust (Edition 2024) | Linguagem única no backend, domínio, parsers e frontend. |
| Frontend (WASM) | Dioxus (Web / WebAssembly) | Interface declarativa em Rust compilada para `wasm32-unknown-unknown`, com possibilidade futura de portabilidade para Android/Desktop. |
| Backend (HTTP) | Axum + Tokio | Servidor HTTP assíncrono, roteamento tipado, middlewares e extractors. |
| Banco de Dados | PostgreSQL + SQLx | Arquitetura cliente-servidor com migrações versionadas e validação de queries SQL em tempo de compilação. |
| Autenticação | Argon2 + JWT / Cookies HttpOnly | Cadastro, login e isolamento de dados por `user_id`. |
| Parsers | `orgize`, `pulldown-cmark`, `ammonia` | Conversão e sanitização de Org-mode, Markdown, HTML e texto puro em Rust puro. |
| Empacotamento | Docker (multi-stage) | Build de produção servindo a API Axum e os assets estáticos WASM do Dioxus. |

---

## 3. Arquitetura do Sistema

O projeto adota um **Cargo Workspace** organizado segundo os princípios da **Arquitetura Hexagonal (Ports and Adapters)**. O compilador garante que o núcleo de negócio não dependa de banco de dados, framework web ou DOM do navegador.

```mermaid
flowchart TB
    subgraph Client["Navegador (WebAssembly)"]
        DX["cintia-frontend\n(Dioxus + Buffer Editor + Timer Pomodoro)"]
    end

    subgraph Shared["Crates Puras (Native + wasm32-unknown-unknown)"]
        DOM["cintia-domain\n(Entidades, Value Objects, Regras, Ports)"]
        PAR["cintia-parsers\n(Org / Markdown / HTML / TXT -> HTML Sanitizado)"]
    end

    subgraph Server["Servidor Nativo"]
        API["cintia-backend\n(Axum, Use Cases, Auth, SQLx Repos)"]
        PG[("PostgreSQL")]
    end

    DX --> DOM
    DX --> PAR
    DX -- "REST JSON (HTTPS)" --> API
    API --> DOM
    API --> PAR
    API --> PG
```

### Responsabilidade das Crates

1. **`crates/cintia-domain`** (Nativo e WASM, zero I/O):
   - Define os tipos centrais (`UserId`, `TaskId`, `NoteId`, `InboxItemId`, `StudyNodeId`, `PomodoroSessionId`) usando o padrão *Newtype* para evitar mistura de IDs em tempo de compilação.
   - Contém as entidades (`Task`, `PomodoroSession`, `Note`, `InboxItem`, `StudyNode`, `User`, `Buffer`), erros de domínio (`DomainError`) e regras puras (como conversão única de `InboxItem` e cálculo recursivo `total_focus_seconds` com proteção contra ciclos).
   - Define as *traits* de repositório (`ports.rs`) que funcionam como portas de saída da Arquitetura Hexagonal.

2. **`crates/cintia-parsers`** (Nativo e WASM, zero I/O):
   - Implementa a conversão de texto bruto nos formatos `Org`, `Markdown`, `Html` e `PlainText` para HTML seguro (sanitizado via `ammonia`).
   - Por compilar para `wasm32-unknown-unknown`, permite preview instantâneo no navegador durante a edição em buffer, além de validação/importação no servidor.

3. **`crates/cintia-backend`** (Binário Nativo):
   - Implementa os casos de uso da aplicação, autenticação multi-usuário (`argon2` + sessão) e os adaptadores concretos das traits de repositório usando `sqlx` e PostgreSQL.
   - Expõe a API REST JSON (`/api/v1/...`) e, em produção, serve os arquivos estáticos compilados do frontend.

4. **`crates/cintia-frontend`** (Dioxus -> WebAssembly):
   - Implementa a interface baseada nos esboços em `docs/telas-esboço.png`: barra lateral de navegação, telas de Inbox, Notas, Tarefas, Estudo e o motor de Buffers abertos em abas.
   - Executa o cronômetro Pomodoro (25/50 min) no cliente e sincroniza sessões com o backend.

---

## 4. Modelo de Dados (PostgreSQL)

```mermaid
erDiagram
    USERS ||--o{ INBOX_ITEMS : owns
    USERS ||--o{ NOTES : owns
    USERS ||--o{ TASKS : owns
    USERS ||--o{ STUDY_NODES : owns
    TASKS ||--o{ TASKS : "subtasks (parent_id)"
    TASKS ||--o{ NOTES : "linked notes"
    TASKS ||--o{ POMODORO_SESSIONS : tracks

    USERS {
        uuid id PK
        text email UK
        text name
        text password_hash
        timestamptz created_at
    }

    INBOX_ITEMS {
        uuid id PK
        uuid user_id FK
        text content
        text status
        timestamptz created_at
    }

    TASKS {
        uuid id PK
        uuid user_id FK
        uuid parent_id FK "nullable"
        text title
        text body_content
        text format
        boolean is_today
        boolean is_completed
        timestamptz completed_at
        timestamptz created_at
    }

    POMODORO_SESSIONS {
        uuid id PK
        uuid user_id FK
        uuid task_id FK
        int preset_minutes "25 or 50"
        int elapsed_seconds
        timestamptz started_at
        timestamptz ended_at
    }

    NOTES {
        uuid id PK
        uuid user_id FK
        uuid task_id FK "nullable"
        text title
        text content
        text format
        timestamptz updated_at
    }

    STUDY_NODES {
        uuid id PK
        uuid user_id FK
        uuid parent_id FK "nullable"
        text title
        text node_type "folder or document"
        text content
        text format
        int sort_order
    }
```

### Decisões de Modelagem

- **Sessões de Pomodoro separadas (`pomodoro_sessions`)**: Armazenar cada sessão individualmente permite somar automaticamente o tempo de foco das subtarefas na tarefa pai sem risco de dessincronia e possibilita gerar estatísticas por período.
- **Notas vinculadas (`notes.task_id`)**: Permite criar notas independentes ou associadas diretamente à criação/conclusão de uma tarefa.
- **Árvore de Estudos (`study_nodes`)**: Auto-relacionamento via `parent_id` com distinção entre `folder` (sem conteúdo textual) e `document` (editável em buffer).

---

## 5. Lista de Tarefas do Projeto

### Marco 1 - Fundação do Workspace e Domínio Puro (Concluído)

- [x] Verificar toolchain Rust (`rustc` e `cargo`) no ambiente de desenvolvimento.
- [x] Configurar o Cargo Workspace raiz (`Cargo.toml`).
- [x] Criar a crate `crates/cintia-domain`.
- [x] Implementar IDs fortemente tipados com macro (`ids.rs`).
- [x] Implementar erros tipados de domínio (`error.rs`).
- [x] Implementar `ContentFormat`, `BufferTarget` e `Buffer` (`content.rs`).
- [x] Implementar `InboxItem` e regras de conversão única (`inbox.rs`).
- [x] Implementar `Task`, `PomodoroPreset`, `PomodoroSession` e roll-up `total_focus_seconds` (`task.rs`).
- [x] Implementar `Note`, `StudyNode` e `User` (`note.rs`, `study.rs`, `user.rs`).
- [x] Definir traits de repositório da Arquitetura Hexagonal (`ports.rs`).
- [x] Escrever e validar testes unitários de domínio (`cargo test -p cintia-domain`).

### Marco 2 - Parsers e Compatibilidade WebAssembly (Concluído)

- [x] Instalar o target `wasm32-unknown-unknown` via `rustup` e validar compilação de `cintia-domain` para WASM.
- [x] Criar a estrutura da crate `crates/cintia-parsers` e registrá-la no `Cargo.toml` raiz.
- [x] Adicionar dependências `cintia-domain`, `pulldown-cmark`, `orgize` e `ammonia` em `cintia-parsers`.
- [x] Implementar a função pública `render_to_html(input: &str, format: ContentFormat) -> String` cobrindo Org, Markdown, HTML e PlainText com sanitização.
- [x] Escrever testes unitários para os 4 formatos em `cintia-parsers`.
- [x] Validar `cargo test -p cintia-parsers` e `cargo check -p cintia-parsers --target wasm32-unknown-unknown`.

### Marco 3 - Backend Axum, PostgreSQL e Multi-usuário (Em Andamento)

- [ ] Configurar `docker-compose.yml` com serviço PostgreSQL local para desenvolvimento.
- [ ] Criar a crate `crates/cintia-backend` e registrá-la no Workspace.
- [ ] Configurar `sqlx-cli` e criar as migrações iniciais (`users`, `inbox_items`, `tasks`, `pomodoro_sessions`, `notes`, `study_nodes`).
- [ ] Implementar os adaptadores PostgreSQL para as traits definidas em `cintia-domain/src/ports.rs`.
- [ ] Implementar sistema de autenticação multi-usuário (registro, login, hash Argon2, emissão/validação de token ou cookie de sessão, extractor de usuário autenticado no Axum).
- [ ] Implementar endpoints REST para Inbox, Notas, Tarefas/Subtarefas, Sessões Pomodoro e Árvore de Estudos.
- [ ] Escrever testes de integração do backend contra banco PostgreSQL de teste.

### Marco 4 - Frontend Dioxus (WASM) e Sistema de Buffers (Pendente)

- [ ] Instalar `dioxus-cli` (`dx`) e criar a crate `crates/cintia-frontend`.
- [ ] Estruturar layout base conforme `docs/telas-esboço.png` (barra lateral fixa, cabeçalho com opções, área principal e barra inferior de estatísticas).
- [ ] Implementar fluxo de autenticação no frontend (telas de login/cadastro e armazenamento seguro de sessão).
- [ ] Implementar cliente HTTP tipado consumindo a API REST com os modelos de `cintia-domain`.
- [ ] Implementar tela de **Inbox** (captura rápida e botões para converter em Tarefa ou Nota).
- [ ] Implementar tela de **Notas** (grid de cartões, criação vinculada a tarefa e abertura em buffer).
- [ ] Implementar tela de **Tarefas** (filtro "para hoje", criação de subtarefas, cronômetro Pomodoro de 25/50 min integrado e seção de concluídas com estatísticas).
- [ ] Implementar tela de **Estudo** (árvore navegável de pastas e documentos na barra lateral).
- [ ] Implementar o **Motor de Buffers** unificado (abas de buffers abertos, edição em texto puro Org/Markdown, preview em tempo real usando `cintia-parsers`, e importação de arquivos `.org`, `.md`, `.html` e `.txt`).

### Marco 5 - Empacotamento e Deploy em Produção (Pendente)

- [ ] Configurar o servidor Axum para servir os assets estáticos gerados pelo `dx build --release`.
- [ ] Criar `Dockerfile` multi-stage para build otimizado do frontend WASM e do binário backend.
- [ ] Configurar variáveis de ambiente de produção (`DATABASE_URL`, segredos de autenticação, CORS/TLS).
- [ ] Realizar deploy em provedor na nuvem (Fly.io, Railway ou VPS) conectado a uma instância PostgreSQL gerenciada.
- [ ] Executar validação ponta a ponta em ambiente de produção.

---

## 6. Comandos Úteis de Verificação

```bash
# Rodar testes do domínio e parsers
cargo test -p cintia-domain
cargo test -p cintia-parsers

# Verificar compatibilidade WebAssembly das crates compartilhadas
cargo check -p cintia-domain -p cintia-parsers --target wasm32-unknown-unknown
```
