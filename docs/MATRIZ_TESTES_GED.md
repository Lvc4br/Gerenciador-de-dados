# Matriz de testes GED — estado desta execução

| Caso | Status | Evidencia / limitacao |
|---|---|---|
| `git diff --check` | PASS | Nenhum erro de whitespace ou aviso na verificacao atual. |
| Build TypeScript/Vite | NAO EXECUTADO | Node/npm indisponiveis localmente. |
| `cargo check` e testes Rust | NAO EXECUTADO | Rust/Cargo indisponiveis localmente. |
| Build Tauri NSIS/MSI | NAO EXECUTADO | MSVC e toolchain local ausentes; CI precisa receber a correcao. |
| Seletor nativo: abertura e selecao | NAO VALIDADO | Correcao ainda nao compilada para o app desktop. |
| Cancelar seletor/confirmação | NAO VALIDADO | Codigo retorna sem invocar indexacao; falta teste no binario atual. |
| Cliques repetidos/erro do plugin | NAO VALIDADO | Trava `useRef` e captura de excecao adicionadas; sem teste automatizado. |
| Pasta vazia, sem permissao, caminho invalido | NAO EXECUTADO | Requer diretorios descartaveis e app corrigido. |
| Indexacao recursiva, hashes, duplicados e persistencia | NAO VALIDADO NESTA VERSAO | Nao reutilizar resultados da build historica. |
| Busca, filtros, ordenacao e paginacao | NAO VALIDADO NESTA VERSAO | Regressao pendente. |
| PDF (texto, scan, vazio, corrompido, protegido) | NAO VALIDADO NESTA VERSAO | OCR nao deve ser presumido; extração existente nao foi testada aqui. |
| Backup, restauracao e `integrity_check` | NAO VALIDADO NESTA VERSAO | Requer base descartavel e teste explicito. |
| Dados originais e cinco registros existentes | PRESERVADOS | Nenhuma importacao, exclusao ou escrita nesta etapa. |

`NAO VALIDADO NESTA VERSAO` indica ausencia de evidencia para o codigo atual, mesmo quando havia build/teste anterior.
