<div align="center">
  <img src="docs/banner.png" width="100%" alt="FinanceFlow para Windows: vendas com leitor de código de barras, estoque, contas a pagar e a receber, relatórios e backup. Os dados ficam no seu PC.">

  <p><strong>O caixa e o estoque da sua loja, num programa de Windows.<br>Sem conta e sem internet: os dados ficam só no seu computador.</strong></p>

  <p>
    <a href="https://github.com/MorfyLabs/FinanceFlow/releases/latest"><img src="https://img.shields.io/github/v/release/MorfyLabs/FinanceFlow?style=for-the-badge&logo=github&color=10b981" alt="Última versão"></a>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10 e 11">
    <img src="https://img.shields.io/badge/Rust-stable-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  </p>

  <p>
    <a href="https://github.com/MorfyLabs/FinanceFlow/releases/latest"><img src="https://img.shields.io/badge/%E2%AC%87%20Baixar%20para%20Windows-10b981?style=for-the-badge" alt="Baixar para Windows" height="44"></a>
  </p>
</div>

---

## O que faz

| | |
| --- | --- |
| 🛒 **Vendas** | Busca por nome ou código (funciona com leitor de código de barras), desconto, forma de pagamento, parcelas e fiado. A venda baixa o estoque e entra no caixa. |
| 📦 **Estoque** | Produtos com preço, custo e estoque mínimo, ajustes e histórico de cada item. |
| 🚚 **Compras** | Abastecem o estoque, atualizam o custo e saem do caixa. |
| 💰 **Financeiro** | Lançamentos pagos e pendentes, contas a receber e a pagar, poupança, categorias e orçamentos. |
| 📊 **Relatórios** | Por mês, trimestre, ano ou período escolhido, com lucro bruto das vendas, CSV e PDF. |
| 💾 **Backup** | Cópia do banco de dados em Configurações. |

## Por dentro

![Dashboard](docs/dashboard.png)

| Vendas | Estoque |
| --- | --- |
| ![Vendas](docs/vendas.png) | ![Estoque](docs/estoque.png) |

As imagens usam dados de exemplo.

## Instalar

Baixe o `FinanceFlow-Setup` na [última versão](https://github.com/MorfyLabs/FinanceFlow/releases/latest). O instalador ainda não tem assinatura digital, então o Windows pode avisar antes de abrir.

Os dados ficam em `%LOCALAPPDATA%\MorfyLabs\FinanceFlow`. Atualizar ou desinstalar não os apaga.

## Desenvolver

Precisa do [Rust](https://rustup.rs) e, no Windows, das ferramentas de C++ do Visual Studio.

```sh
cargo test
cargo run --release
cargo run -- --capturas capturas   # fotos das telas com dados de exemplo
```

A fonte Inter é distribuída sob a licença OFL (`crates/app/assets/fonts/LICENSE-Inter.txt`).
