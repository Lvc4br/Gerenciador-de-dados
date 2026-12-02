# Matriz de preservação funcional — GED

Avaliação da branch `codex/phase0-ged`, HEAD `b0222c4`; nenhuma remoção ou alteração de dados autorizada por esta classificação.

| Função/módulo | Classe | Justificativa técnica / ação | Evidência/limite |
|---|---|---|---|
| Catálogo SQLite, migrations, hashes, originais | MANTER | Fonte de rastreabilidade e segurança do GED; não alterar conteúdo original | Schema Rust/FTS5; cinco registros históricos preservados |
| Obras/projetos, raízes e disciplinas | MANTER | Contexto de recuperação documental; responsabilidade expressa do GED | Schema e módulo `projects.rs` |
| Importação/indexação recursiva | MANTER | Principal mecanismo de entrada; hash, versões e scan run devem permanecer | Rust/WalkDir; falta regressão no binário atualizado |
| Pesquisa por nome/conteúdo, filtros | MANTER + ADAPTAR | Núcleo da biblioteca; validar relevância e ações da UI com dados reais | FTS5/controles; execução atual pendente |
| PDF e extração textual | MANTER + ADAPTAR | Torna documentos pesquisáveis; documentar limites por formato/OCR | backend tem parser; testes do build atual pendentes |
| Associação documento–obra | MANTER | Contextualiza evidência e conhecimento anterior | schema/comandos; interface não validada nesta versão |
| Metadados, sugestões, revisão e auditoria | MANTER + ADAPTAR | Preserva proveniência e decisão humana | módulo `suggestions.rs`; validar estado e rollback |
| Histórico/versionamento | MANTER + ADAPTAR | `file_versions` preserva hashes; comparação semântica deve ser comprovada | versão binária atual pendente |
| Divergências/comparação técnica | ADAPTAR | Requisito de produto não comprovado end-to-end; implementar apenas com evidência e revisão | documentação/roadmap, sem aceite atual |
| Backup/restauração/relatórios | MANTER + ADAPTAR | Requisitos de resiliência e recuperação; testar sobre cópia e validar hash/integridade | código existente, sem teste atualizado |
| Tabelas genéricas de custos/materiais | RETIRAR da finalidade GED | Mistura responsabilidades; manter dados/código preexistentes até comprovar dependência e plano de migração | Não identificada como módulo funcional no catálogo atual |
| Conhecimento (problema, causa, solução, resultado, evidências) | ADAPTAR | Evolução documental contextual, sem virar banco universal | Requer modelagem rastreável e consentimento de negócio |

Não inferir funcionalidade entregue a partir de schema, protótipo visual, unit tests ou artefato histórico.
