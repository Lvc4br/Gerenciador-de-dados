# Auditoria funcional inicial — GED

Data: 2026-12-01. Escopo: branch local `codex/phase0-ged`, antes de novas alterações de código.

## Identificação e preservação

- HEAD: `b0222c4` (`fix(ged): align Tauri API minor version`), upstream `origin/codex/phase0-ged`.
- Fotografia inicial (2026-12-01): alterações locais identificadas em `apps/desktop/src/App.tsx`, `docs/MATRIZ_TESTES_GED.md` e `docs/RELATORIO_FINAL_GED.md`.
- Atualização documental (2026-12-02): os quatro documentos desta auditoria estão presentes como arquivos não rastreados no Git; devem ser preservados até a decisão de versionamento.
- Tecnologias: React 18, TypeScript/Vite, Tauri 2/Rust, SQLite/FTS5; indexador Python está presente como serviço de biblioteca/teste, mas docs dizem que não é iniciado pelo executável.
- Toolchain Node/npm, Cargo e MSVC não disponível nesta máquina na verificação anterior; correção local não compilada. EXE/NSIS/MSI históricos e CI run `46447517267` não são evidência do código atual.
- Banco/catálogo existente contém cinco registros históricos referidos na auditoria anterior; preservá-los. Caminho efetivo fica no `app_data_dir` do Tauri (`ged.sqlite3`), não em `main` nem no diretório de instalação.
- Nenhum código, banco, configuração ou executável é compartilhado com PONTE.

## Estrutura e módulos

| Área | Implementação observada | Estado |
|---|---|---|
| Interface | `apps/desktop/src/App.tsx`, lista de arquivos, navegação e painel de detalhe | Ativa; todas as ações/telas exigem auditoria no executável atualizado |
| Cadastro de projetos/obras | tabelas `projects`, `project_roots`, `project_disciplines`, `project_file_links` e comandos Rust | Correto para GED; preservar |
| Ingestão/indexação | pastas, WalkDir, SHA-256, scan runs, arquivo/versões, FTS5, extração PDF | Backend real no Rust; revalidar pós-build |
| Pesquisa | conteúdo/filename FTS e filtros no front-end/backend | Implementação parcial; consultar `API_AND_BACKEND.md`; validar resultados reais |
| Metadados/revisão | sugestões e confirmações CSV, trilha de auditoria e metadados extraídos | Backend parcial; testar cada ação e persistência |
| Relações obra-documento | tabelas e comandos no módulo `projects.rs` | Backend existe; fluxo visual requer validação |
| Histórico/versões | `file_versions` por hash e dados de scan | Versões de conteúdo existem; comparação/detecção/divergência funcional não comprovada |
| Backup/restauração | backup SQLite via rusqlite no backend | Implementação requer teste integrado/restore seguro |
| Comparação, divergências e conhecimento organizacional | listadas na direção do produto/documentação; sem comprovação suficiente de fluxo na UI/backend atual | Adaptar/evoluir, não presumir entregues |

## Decisões de preservação

- Manter GED como biblioteca de documentos e conhecimento de obras, inclusive cadastro de obra, vínculos, catalogação, busca, hashes, extração, histórico e trilha.
- Adaptar somente ações visíveis sem backend/estado persistente demonstrado; prioridade a importação/indexação, pesquisa, associação, validação de metadados e recuperação.
- Não incorporar tabelas genéricas de custos/material, composições econômicas ou dados do PONTE.
- Preservar os cinco registros existentes e arquivos originais; indexação deve catalogar caminhos/hash e nunca reescrever originais.
- Não enviar branch, publicar release ou alterar `main` sem autorização específica.

## Pendências

- CI/build Windows para o `App.tsx` local atualizado e auditoria do novo artefato.
- Mapear cada controle às rotas Rust e distinguir ações sem efeito persistido.
- Testar em cópia: projetos, raízes, arquivos, busca por nome/conteúdo, metadados, vínculos, PDF, versões, backup/restauração e integridade.
- Inventariar todos os cinco registros e testar preservação; validar Windows 10/11 e múltiplas escalas quando houver hosts.
