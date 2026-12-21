# Especificação do Benchmark — Motor C# vs Rust para GED
**ID:** EGT-BENCH-001  
**Versão:** 0.1.0  
**Status:** Plano aprovado para investigação; implementação e escolha de motor pendentes.

## 1. Pergunta que o benchmark deve responder

Para as cargas reais de indexação documental do GED, qual alternativa entrega o melhor equilíbrio entre correção, desempenho, memória, recuperação, compatibilidade Windows, integração com o host C# e custo de manutenção?

O teste não deve provar que uma linguagem é universalmente superior. Deve escolher a melhor opção para esta carga, neste hardware e neste produto.

## 2. Escopo funcional equivalente

Ambas as implementações devem executar exatamente o mesmo fluxo:
1. Descobrir arquivos em uma árvore de diretórios.
2. Filtrar arquivos conforme regras idênticas e documentadas.
3. Coletar metadados comuns (tamanho, extensão, datas disponíveis e caminho relativo).
4. Calcular SHA-256 do conteúdo.
5. Detectar duplicidades por hash e tamanho, com validação de igualdade conforme política definida.
6. Persistir resultados no mesmo schema SQLite.
7. Executar atualização incremental sem reprocessar desnecessariamente arquivos inalterados.
8. Retomar trabalho interrompido sem perda ou duplicação lógica.
9. Cancelar com segurança.
10. Reportar progresso, erros e métricas por contrato comum.

OCR e parsers complexos devem ser medidos em uma etapa separada, pois dependem de bibliotecas e motores próprios. Não misturar custo de OCR com benchmark do núcleo de indexação.

## 3. Regras de justiça

- Mesmo corpus, estrutura de diretórios e estado inicial do banco.
- Mesmo algoritmo, regras de exclusão, schema, índices, transações e política de checkpoint.
- Mesma versão de SQLite e configurações equivalentes.
- Mesma política de paralelismo; documentar limites e testar configurações equivalentes.
- Builds Release, versões de compilador/runtime registradas e configuração reproduzível.
- Nenhuma implementação pode omitir trabalho para parecer mais rápida.
- Validar igualdade dos resultados antes de aceitar qualquer medição de desempenho.
- Separar execução com cache frio e aquecido.
- Fazer aquecimento e múltiplas repetições; publicar todas as execuções e estatísticas, não apenas o melhor resultado.
- Registrar hardware, SO, sistema de arquivos, tipo de unidade, energia/perfil de desempenho e processos concorrentes.

## 4. Corpus e perfis de hardware

### Escalas progressivas
- 10.000 arquivos: validação inicial e depuração.
- 100.000 arquivos: carga intermediária.
- 500.000 arquivos: carga alta.
- 1.000.000+ arquivos: escala ampla.
- Amostra controlada representativa da biblioteca documental EGT, respeitando privacidade e autorização.

Variar distribuição de tamanhos, muitos arquivos pequenos, arquivos grandes, extensões comuns, nomes Unicode, diretórios profundos, arquivos inacessíveis, links quando aplicáveis e arquivos alterados durante a execução.

### Perfis
- **Legado:** CPU antiga de poucos núcleos, 8 GB RAM, HDD ou SSD e Windows efetivamente presente na EGT.
- **Intermediário:** CPU quad-core, 16 GB RAM e SSD.
- **Moderno:** CPU multicore, 32 GB RAM e SSD/NVMe.

Registrar configurações exatas; não tratar perfis genéricos como substitutos dos computadores reais. Não usar dados de produção sem cópia autorizada.

## 5. Métricas

| Dimensão | Medição |
|---|---|
| Tempo | tempo total e por etapa |
| Throughput | arquivos/s e MB/s |
| Memória | RAM média e pico |
| CPU | uso médio/pico e tempo de CPU |
| I/O | leitura/escrita, bytes e operações quando disponíveis |
| Banco | tamanho, tempo de transação, contenção e checkpoints |
| Incremental | tempo e bytes lidos para alterações pequenas |
| Robustez | erros, retomada, cancelamento e recuperação |
| Correção | hashes, metadados e registros equivalentes |
| Distribuição | tamanho, dependências, inicialização e instalação |
| Integração | custo e complexidade da chamada pelo host C# |
| Manutenção | clareza, testes, debugging, build e suporte |

Apresentar mediana, p95, dispersão e resultados brutos. Não usar somente média ou um único tempo de execução.

## 6. Testes de robustez obrigatórios

- Encerrar o processo em pontos controlados da execução e reiniciar.
- Cancelar durante leitura, hashing e escrita no banco.
- Simular arquivo bloqueado, removido ou alterado durante o processamento.
- Simular falta de espaço e falha de escrita.
- Validar banco após falha e testar integridade/recuperação.
- Verificar ausência de registros duplicados e consistência do checkpoint.
- Executar múltiplos workers conforme o desenho suportado.
- Repetir varredura sem alterações e com pequena fração alterada.
- Comparar saída completa entre motores.

## 7. Integração e distribuição

O teste deve incluir o caminho real de integração do motor com o host C#:
- API/ABI pequena e versionada.
- Tratamento explícito de erros e cancelamento.
- Progresso sem flood de mensagens.
- Ownership de buffers e liberação de recursos.
- Compatibilidade x64 e matriz Windows definida pelo produto.
- Publicação e execução em computador sem toolchain de desenvolvimento.
- Medição do tamanho final, cold start, RAM ociosa e RAM em carga.

## 8. Critérios de decisão

**Gates eliminatórios:** igualdade funcional; integridade do banco; ausência de perda/corrupção; cancelamento e recuperação aceitáveis; compatibilidade com o sistema-alvo; distribuição executável.

Após os gates, usar a seguinte ponderação inicial para discussão:
- Desempenho na carga real: 25%.
- Memória: 15%.
- Confiabilidade e recuperação: 20%.
- Integração com C# e contratos: 15%.
- Compatibilidade Windows/hardware: 10%.
- Manutenção e depuração: 10%.
- Distribuição: 5%.

Os pesos são provisórios e devem ser ratificados antes da rodada oficial. Se a diferença de desempenho for pequena, preferir a solução mais simples de integrar e manter. Um componente Rust só se justifica quando o ganho real superar o custo adicional de FFI, build, suporte e distribuição.

## 9. Entregáveis

1. Código-fonte dos dois motores e harness comum.
2. Gerador de corpus sintético e instruções para corpus controlado.
3. Scripts de execução automatizada.
4. Configuração e versões de ferramentas registradas.
5. Saídas brutas em CSV/JSON e relatório resumido.
6. Testes de correção, interrupção e recuperação.
7. Relatório final com decisão, limitações e evidências reproduzíveis.

## 10. Limites e decisões pendentes

- Nenhum resultado foi medido ainda; este documento não declara vencedor.
- O benchmark deve ser implementado como projeto isolado, sem alterar o motor do GED em produção.
- A versão inicial não deve testar OCR como parte do núcleo; OCR terá benchmark próprio se necessário.
- A matriz de SO deve refletir os computadores EGT efetivamente inventariados e os runtimes suportados.
- O benchmark não aprova nuvem, serviço central ou migração automática do GED.
