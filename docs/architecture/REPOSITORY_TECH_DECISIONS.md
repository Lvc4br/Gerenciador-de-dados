# ADR — Arquitetura e benchmark do GED

**Status:** Direção proposta; motor de indexação ainda não selecionado definitivamente.  
**Relacionado:** EGT-STD-001.

## Contexto
O GED visa gestão documental local em escala estimada de 1–5 TB, com indexação, hashes, metadados, OCR e suporte futuro a formatos Office, PDF, CAD e BIM. Há branches de desenvolvimento divergentes; este ADR não as reconcilia nem as mescla.

## Decisão
- Manter o GED como produto local-first, preservando originais e separando arquivos de metadados/banco.
- SQLite é a referência inicial para catálogo local, sujeito a testes de volume, concorrência, integridade e recuperação.
- C#/.NET é candidato a host desktop e orquestração quando compatível com os sistemas-alvo.
- C# e Rust serão comparados em igualdade funcional para o motor de varredura, hashing, indexação e processamento de arquivos.
- Python permanece opção para OCR e parsers especializados, sem assumir automaticamente o caminho crítico.
- Não decidir o motor apenas por microbenchmark; incluir custo de integração, memória, estabilidade, recuperação, empacotamento e manutenção.
- Não executar benchmark sobre a biblioteca original de produção sem cópia controlada e política de leitura segura.

## Plano mínimo de benchmark
1. Implementar dois motores equivalentes, com mesmo algoritmo, regras, schema SQLite, índices, transações e corpus.
2. Medir varredura, SHA-256, metadados, deduplicação, escrita no SQLite, reindexação, execução incremental e retomada.
3. Testar corpus sintético e real anonimizado em escalas progressivas: 10 mil, 100 mil, 500 mil e 1 milhão ou mais de arquivos, evoluindo para amostra de volume representativo.
4. Perfis: hardware antigo (CPU de poucos núcleos, 8 GB RAM e HDD/SSD), intermediário e moderno.
5. Repetir medições com cache frio e aquecido; registrar mediana, p95, throughput, RAM máxima, CPU, I/O, erros e divergência de resultados.
6. Testar cancelamento, interrupção, retomada, corrupção controlada, concorrência e restauração.
7. Validar executáveis, dependências, tempo de inicialização e integração com host C#.
8. Publicar código, scripts, versões de ferramentas, configuração, corpus gerado e resultados reproduzíveis.

## Critérios de decisão
A correção e a integridade são gates eliminatórios. Depois, ponderar desempenho real, memória, confiabilidade/recuperação, compatibilidade Windows, integração com C#, manutenção e distribuição. Um resultado mais rápido não vence se comprometer integridade, estabilidade ou operação no hardware-alvo.

## Fora do escopo
Este documento não escolhe C# ou Rust, não autoriza migração do GED e não aprova nuvem ou banco central.
