# Cintia

![Rust](https://img.shields.io/badge/Rust-Edition_2024-000000?style=flat&logo=rust&logoColor=white)
![WebAssembly](https://img.shields.io/badge/WebAssembly-WASM-654FF0?style=flat&logo=webassembly&logoColor=white)
![Dioxus](https://img.shields.io/badge/Frontend-Dioxus-E8590C?style=flat)
![Axum](https://img.shields.io/badge/Backend-Axum-2B2B2B?style=flat)
![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL-4169E1?style=flat&logo=postgresql&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-green?style=flat)

Aplicação web multi-usuário para organização pessoal, estudos, notas e gerenciamento de tarefas com Pomodoro, construída de ponta a ponta em **Rust** (Axum, PostgreSQL/SQLx e Dioxus em WebAssembly).

## Documentação

- [Arquitetura e Roteiro de Desenvolvimento](docs/ARCHITECTURE.md)
- [Esboço das Telas](docs/telas-esboço.png)

## Comandos Rápidos

```bash
# Rodar testes do domínio e parsers
cargo test -p cintia-domain
cargo test -p cintia-parsers

# Verificar compilação para WebAssembly
cargo check -p cintia-domain -p cintia-parsers --target wasm32-unknown-unknown
```
