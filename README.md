<p align="center"><img src="docs/logo.png" width="96" alt="FinanceFlow"></p>

# FinanceFlow

Financeiro e estoque de uma loja, num programa de Windows. Os dados ficam só no seu computador: não precisa de conta nem de internet.

![Dashboard](docs/dashboard.png)

## O que faz

- **Vendas**: busca por nome ou código (funciona com leitor de código de barras), desconto, forma de pagamento, parcelas e fiado. A venda baixa o estoque e entra no caixa.
- **Estoque**: produtos com preço, custo e estoque mínimo, ajustes e histórico de cada item.
- **Compras**: abastecem o estoque, atualizam o custo e saem do caixa.
- **Financeiro**: lançamentos pagos e pendentes, contas a receber e a pagar, poupança, categorias e orçamentos.
- **Relatórios**: por mês, trimestre, ano ou período escolhido, com lucro bruto das vendas, CSV e PDF.
- **Backup**: cópia do banco de dados em Configurações.

| Vendas | Estoque |
| --- | --- |
| ![Vendas](docs/vendas.png) | ![Estoque](docs/estoque.png) |

As imagens usam dados de exemplo.

## Instalar

Baixe o `FinanceFlow-Setup` em [Releases](https://github.com/MorfyLabs/FinanceFlow/releases). O instalador ainda não tem assinatura digital, então o Windows pode avisar antes de abrir.

Os dados ficam em `%LOCALAPPDATA%\MorfyLabs\FinanceFlow`. Atualizar ou desinstalar não os apaga.

## Desenvolver

Precisa do [Rust](https://rustup.rs) e, no Windows, das ferramentas de C++ do Visual Studio.

```sh
cargo test
cargo run --release
cargo run -- --capturas capturas   # fotos das telas com dados de exemplo
```

A fonte Inter é distribuída sob a licença OFL (`crates/app/assets/fonts/LICENSE-Inter.txt`).
